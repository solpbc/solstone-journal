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
    ReviewOwnerError, read_entity_identity, read_identity_group_map, read_identity_map,
    resolve_entity_dir, save_entity_identity,
};
use solstone_core_entity_matching::{entity_slug, normalize_resolution_query};
use solstone_core_time::Precision;

use crate::hold_facet_trust_lock;

use solstone_core_entity::facet_links::LinkDirs;

use super::error::FacetEntityWriteError;
use super::identity::read_facet_entity_link;
use super::map::list_facet_entity_directories;
use super::write::{save_facet_entity_link, set_facet_entity_link_detached};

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
    let mut entities = Vec::new();
    for relationship_dir in list_facet_entity_directories(journal_root, facet_dir)? {
        let Some(link) = read_facet_entity_link(journal_root, facet_dir, &relationship_dir)? else {
            continue;
        };
        let detached = link.value().get("detached") == Some(&Value::Bool(true));
        if detached && !include_detached {
            continue;
        }
        let entity_id = link.entity_id().to_owned();
        let Some(entity_dir) = resolved.get(&entity_id) else {
            continue;
        };
        let Some(identity) = read_entity_identity(journal_root, entity_dir)? else {
            continue;
        };
        let blocked = identity.value().get("blocked") == Some(&Value::Bool(true));
        if blocked && !include_blocked {
            continue;
        }
        entities.push(ScopedFacetEntity {
            entity_id,
            entity_dir: entity_dir.clone(),
            relationship_dir,
            relationship: link.value().clone(),
            identity: identity.value().clone(),
            detached,
            blocked,
        });
    }
    Ok(entities)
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
    let mut entities = Vec::new();
    for relationship_dir in list_facet_entity_directories(journal_root, facet_dir)? {
        let Some(link) = read_facet_entity_link(journal_root, facet_dir, &relationship_dir)? else {
            continue;
        };
        let detached = link.value().get("detached") == Some(&Value::Bool(true));
        if detached && !include_detached {
            continue;
        }
        let entity_id = link.entity_id().to_owned();
        let Some((entity_dir, identity)) = resolved_identities.get(&entity_id) else {
            continue;
        };
        let blocked = identity.get("blocked") == Some(&Value::Bool(true));
        if blocked && !include_blocked {
            continue;
        }
        entities.push(ScopedFacetEntity {
            entity_id,
            entity_dir: entity_dir.clone(),
            relationship_dir,
            relationship: link.value().clone(),
            identity: identity.clone(),
            detached,
            blocked,
        });
    }
    Ok(entities)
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
    let mut entities = Vec::new();
    for relationship_dir in list_facet_entity_directories(journal_root, facet_dir)? {
        let link = match read_facet_entity_link(journal_root, facet_dir, &relationship_dir) {
            Ok(Some(link)) => link,
            Ok(None) | Err(_) => continue,
        };
        let detached = link.value().get("detached") == Some(&Value::Bool(true));
        if detached && !include_detached {
            continue;
        }
        let entity_id = link.entity_id().to_owned();
        let Some(entity_dir) = resolved.get(&entity_id) else {
            continue;
        };
        let identity = match read_entity_identity(journal_root, entity_dir) {
            Ok(Some(identity)) => identity,
            Ok(None) | Err(_) => continue,
        };
        let blocked = identity.value().get("blocked") == Some(&Value::Bool(true));
        if blocked && !include_blocked {
            continue;
        }
        entities.push(ScopedFacetEntity {
            entity_id,
            entity_dir: entity_dir.clone(),
            relationship_dir,
            relationship: link.value().clone(),
            identity: identity.value().clone(),
            detached,
            blocked,
        });
    }
    Ok(entities)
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
    let mut entities = Vec::new();
    for relationship_dir in list_facet_entity_directories(journal_root, facet_dir)? {
        let link = match read_facet_entity_link(journal_root, facet_dir, &relationship_dir) {
            Ok(Some(link)) => link,
            Ok(None) | Err(_) => continue,
        };
        let detached = link.value().get("detached") == Some(&Value::Bool(true));
        if detached && !include_detached {
            continue;
        }
        let entity_id = link.entity_id().to_owned();
        let Some((entity_dir, identity)) = resolved_identities.get(&entity_id) else {
            continue;
        };
        let blocked = identity.get("blocked") == Some(&Value::Bool(true));
        if blocked && !include_blocked {
            continue;
        }
        entities.push(ScopedFacetEntity {
            entity_id,
            entity_dir: entity_dir.clone(),
            relationship_dir,
            relationship: link.value().clone(),
            identity: identity.clone(),
            detached,
            blocked,
        });
    }
    Ok(entities)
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
    )
}

/// The owner's attach. It differs from the model's in one place: a name whose
/// id was deleted, or merged into an entity that no longer exists, becomes a
/// new entity under a suffixed id (`name_2`) with the same display name. The
/// model never re-creates such an entity; its attach refuses it.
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
    )
}

/// The id an owner's new entity takes for `slug`: the slug itself unless it
/// was deleted or merged into an entity that is gone, when it is suffixed. A
/// slug merged into a live entity stays as it is, so the create refuses and
/// names that entity.
fn owner_entity_id(journal_root: &Path, slug: &str) -> Result<String, FacetEntityWriteError> {
    let invalid = |detail: String| {
        FacetEntityWriteError::EntityWrite(
            solstone_core_entity::EntityWriteError::InvalidIdentity {
                identity_id: slug.to_owned(),
                detail,
            },
        )
    };
    let suffix = match solstone_core_entity::retired_state(journal_root, slug).map_err(invalid)? {
        None => false,
        Some(solstone_core_entity::RetiredState::Deleted) => true,
        Some(solstone_core_entity::RetiredState::Merged { successor }) => {
            solstone_core_entity::live_merge_successor(journal_root, &successor).is_none()
        }
    };
    if suffix {
        solstone_core_entity::fresh_entity_id(journal_root, slug).map_err(invalid)
    } else {
        Ok(slug.to_owned())
    }
}

/// The id a new entity of `slug` is made under: the slug itself, unless it
/// is kept from an entity the owner deleted, when it is the next free one, so
/// the new entity never inherits what still names the one deleted. A slug
/// merged away stays as it is, and its create refuses.
pub(crate) fn new_entity_id(journal_root: &Path, slug: &str) -> Result<String, String> {
    match solstone_core_entity::retired_state(journal_root, slug)? {
        Some(solstone_core_entity::RetiredState::Deleted) => {
            solstone_core_entity::fresh_entity_id(journal_root, slug)
        }
        _ => Ok(slug.to_owned()),
    }
}

fn attach_or_reactivate(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    owner: bool,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    let query = normalize_resolution_query(name);
    let scoped = list_scoped_facet_entities(journal_root, facet_dir, true, true)?;
    if let Some(mut entity) = scoped
        .into_iter()
        .find(|entity| identity_name(&entity.identity) == query)
    {
        if entity.blocked {
            return Err(FacetEntityWriteError::EntityBlocked {
                entity_id: entity.entity_id,
            });
        }
        // The entity's own link, preferring the folder named by its id; a
        // link still in the facet under any folder means it is attached.
        let links =
            LinkDirs::for_facet(journal_root, facet_dir).folders_for_strict(&entity.entity_id)?;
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
        if entity.identity.get("type").and_then(Value::as_str) != Some(entity_type) {
            let mut identity = entity.identity;
            identity
                .as_object_mut()
                .expect("identity reader returns object")
                .insert("type".to_owned(), Value::String(entity_type.to_owned()));
            save_entity_identity(
                journal_root,
                &entity.entity_id,
                &identity,
                Some(&operation(EntityOperationKind::Update, json!({}))),
            )?;
        }
        return Ok(FacetEntityAttachResult {
            relationship: Value::Object(relationship),
            reactivated: true,
        });
    }

    let groups = read_identity_group_map(journal_root)?;
    let mut winners = Vec::new();
    let mut loser = None;
    for (entity_id, directories) in groups.groups {
        for (index, entity_dir) in directories.iter().enumerate() {
            let Some(identity) = read_entity_identity(journal_root, entity_dir)? else {
                continue;
            };
            if identity_name(identity.value()) != query {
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
    if winners.len() > 1 {
        return Err(FacetEntityWriteError::EntityExists {
            name: name.to_owned(),
        });
    }
    let slug = entity_slug(name);
    if winners.is_empty()
        && let Some(entity_dir) = read_identity_map(journal_root)?
            .resolved
            .get(&slug)
            .cloned()
    {
        // The name's slug is already a live entity's id under a different
        // display name. An id match is an identity match: attach that entity
        // and never rewrite its identity, which would wipe its aliases,
        // emails and principal status.
        return attach_existing_identity(
            journal_root,
            facet_dir,
            &slug,
            &entity_dir,
            name,
            description,
        );
    }
    let created = winners.is_empty();
    let (entity_id, identity) = if let Some((entity_id, identity)) = winners.pop() {
        (entity_id, identity)
    } else {
        let entity_id = if owner {
            owner_entity_id(journal_root, &slug)?
        } else {
            new_entity_id(journal_root, &slug).map_err(|detail| {
                FacetEntityWriteError::EntityWrite(
                    solstone_core_entity::EntityWriteError::InvalidIdentity {
                        identity_id: slug.clone(),
                        detail,
                    },
                )
            })?
        };
        let (entity_id, _, stored) =
            create_identity(journal_root, facet_dir, entity_id, entity_type, name)?;
        (entity_id, stored)
    };
    if identity.get("blocked") == Some(&Value::Bool(true)) {
        return Err(FacetEntityWriteError::EntityBlocked { entity_id });
    }
    let _ = created;
    let (_, object) = link_new(journal_root, facet_dir, &entity_id, name, description)?;
    Ok(FacetEntityAttachResult {
        relationship: Value::Object(object),
        reactivated: false,
    })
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
    let relationship = json!({"entity_id": entity_id, "description": description, "attached_at": now_iso(), "updated_at": now_iso()});
    let object = object_clone(&relationship)?;
    let relationship_dir = place_link(journal_root, facet_dir, entity_id, name, &object)?;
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
///   a tie between identities counts, since either may be the one meant;
/// - its slug is a live identity's id, or one merged away;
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
    let slug = entity_slug(name);
    let NameClaim::Unclaimed { deleted_slug } =
        classify_name_claim(journal_root, entity_type, name, &slug, false)?
    else {
        return Ok(FacetEntityCreateOutcome::Exists);
    };
    let entity_id = allocate_new_entity_id(journal_root, &slug, deleted_slug)?;
    let (entity_id, _, _) = create_identity(journal_root, facet_dir, entity_id, entity_type, name)?;
    let (_, relationship) = link_new(journal_root, facet_dir, &entity_id, name, description)?;
    Ok(FacetEntityCreateOutcome::Created {
        entity_id,
        relationship: Value::Object(relationship),
    })
}

/// Atomically create a new entity or attach a uniquely matched existing
/// same-type identity into `facet_dir` under facet and entity trust locks.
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
    if !name.trim().is_empty() && hides.is_hidden(name) {
        return Ok(FacetEntityEnsureOutcome::Declined);
    }

    let slug = entity_slug(name);
    match classify_name_claim(journal_root, entity_type, name, &slug, true)? {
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
            if identity.get("type").and_then(Value::as_str) != Some(entity_type) {
                return Ok(FacetEntityEnsureOutcome::Declined);
            }
            let display_name = identity_display_name(&identity);
            let aliases = identity_aliases(&identity);
            let emails = identity_emails(&identity);
            let matched_hidden = std::iter::once(entity_id.as_str())
                .chain(std::iter::once(display_name.as_str()))
                .chain(aliases.iter().map(String::as_str))
                .chain(emails.iter().map(String::as_str))
                .any(|value| !value.trim().is_empty() && hides.is_hidden(value));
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
        NameClaim::Unclaimed { deleted_slug } => {
            if slug.is_empty() {
                return Ok(FacetEntityEnsureOutcome::Declined);
            }
            let entity_id = allocate_new_entity_id(journal_root, &slug, deleted_slug)?;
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
    slug: &str,
    deleted_slug: bool,
) -> Result<String, FacetEntityWriteError> {
    if deleted_slug {
        solstone_core_entity::fresh_entity_id(journal_root, slug)
            .map_err(|detail| FacetEntityWriteError::Io(io::Error::other(detail)))
    } else {
        Ok(slug.to_owned())
    }
}

enum NameClaim {
    Unclaimed {
        deleted_slug: bool,
    },
    MatchedWinner {
        entity_id: String,
        entity_dir: String,
        identity: Value,
    },
    Unavailable,
}

struct ClaimMatch {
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
    slug: &str,
    check_middle_name: bool,
) -> Result<NameClaim, FacetEntityWriteError> {
    let query_norm = normalize_resolution_query(name);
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
        let val_slug = entity_slug(value);
        owner_names.iter().any(|owner_name| {
            owner_name == value
                || (!norm.is_empty() && normalize_resolution_query(owner_name) == norm)
                || (!val_slug.is_empty() && entity_slug(owner_name) == val_slug)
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
    for directories in groups.groups.values() {
        let group_collided = directories.len() > 1;
        for (index, entity_dir) in directories.iter().enumerate() {
            let Some(identity) = read_entity_identity(journal_root, entity_dir)? else {
                continue;
            };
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
            let matched = text_matches(&display_name)
                || aliases.iter().any(|alias| text_matches(alias))
                || text_matches(entity_id)
                || (query_is_email
                    && !query_norm.is_empty()
                    && emails.iter().any(|email| {
                        !email.is_empty() && normalize_resolution_query(email) == query_norm
                    }))
                || (!slug.is_empty() && entity_id == slug);

            // An exact claim anywhere wins. A middle word alone cannot
            // justify either attaching to a person or creating another.
            if let Some((first, middle, last)) = person
                && identity.value().get("type").and_then(Value::as_str) == Some("Person")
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
                    entity_id: entity_id.to_owned(),
                    entity_dir: entity_dir.clone(),
                    identity: identity.value().clone(),
                    is_winner: index == 0,
                    group_collided,
                });
            }
        }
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
            let matches_owner = owner_matches_name(&matched.entity_id)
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
    let mut deleted_slug = false;
    if !slug.is_empty() {
        let retired = solstone_core_entity::retired_state(journal_root, slug)
            .map_err(|detail| FacetEntityWriteError::Io(io::Error::other(detail)))?;
        // A merged name redirects; one kept from a delete is created anew.
        if matches!(
            retired,
            Some(solstone_core_entity::RetiredState::Merged { .. })
        ) {
            return Ok(NameClaim::Unavailable);
        }
        deleted_slug = matches!(retired, Some(solstone_core_entity::RetiredState::Deleted));
    }
    Ok(NameClaim::Unclaimed { deleted_slug })
}

/// The owner's attach of the entity a page shows. It goes by that entity's id,
/// so another one with its name is never attached in its place.
pub fn attach_chosen_entity(
    journal_root: &Path,
    facet_dir: &str,
    entity: ChosenEntity<'_>,
    name: &str,
    description: &str,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    let entity_dir =
        resolve_entity_dir(journal_root, entity).map_err(FacetEntityWriteError::EntityLifecycle)?;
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
            reactivated: true,
        });
    }
    let (_, object) = link_new(journal_root, facet_dir, entity_id, name, description)?;
    Ok(FacetEntityAttachResult {
        relationship: Value::Object(object),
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
    let _facet = hold_facet_trust_lock(root).map_err(|e| e.to_string())?;
    let _entity = solstone_core_entity::hold_entity_trust_lock(root).map_err(|e| e.to_string())?;
    let query = normalize_resolution_query(name);
    // The freeze has to cover every namespace the promotion resolves against,
    // or it reports no change over the one it cannot see.  `prepare_review_promotion`
    // consults the display name and then the minted id, so both are captured here.
    let slug = entity_slug(name);
    let groups = read_identity_group_map(root).map_err(|e| e.to_string())?;
    let mut identities = Vec::new();
    for directories in groups.groups.values() {
        for directory in directories {
            let Some(identity) =
                read_entity_identity(root, directory).map_err(|e| e.to_string())?
            else {
                continue;
            };
            if identity_name(identity.value()) == query || identity.entity_id() == slug {
                identities.push(json!({"directory":directory,"identity":identity.value()}));
            }
        }
    }
    identities.sort_by_key(Value::to_string);
    let mut links = Vec::new();
    for entity in list_scoped_facet_entities(root, facet, true, true).map_err(|e| e.to_string())? {
        if identity_name(&entity.identity) == query
            || entity.relationship_dir == slug
            || entity.entity_id == slug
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
        .is_hidden(name);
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
    // an exact name match still decides first.
    let slug = entity_slug(name);
    let scoped = list_scoped_facet_entities(root, facet, true, true).map_err(|e| e.to_string())?;
    let existing = scoped
        .iter()
        .find(|entity| identity_name(&entity.identity) == query)
        .or_else(|| {
            scoped
                .iter()
                .find(|entity| !slug.is_empty() && entity.entity_id == slug)
        });
    let mut relationship_dir = slug.clone();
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
        for directories in groups.groups.values() {
            for (index, directory) in directories.iter().enumerate() {
                let Some(identity) =
                    read_entity_identity(root, directory).map_err(|e| e.to_string())?
                else {
                    continue;
                };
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
        let found = if matches.len() > 1 {
            // The id namespace disambiguates the name namespace too.  The store
            // has minted `_2`/`_3` suffixes for same-named identities, so at
            // most one of them holds the id this name derives, and that one is
            // the identity every other reader resolves the name to.  Refusing
            // on the count alone left whole duplicate families permanently
            // unpromotable; refusing when no member holds the id keeps the
            // ambiguity refusal where it is still the honest answer.
            let Some(index) = matches.iter().position(|(id, _)| *id == slug) else {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::NameMatchesMultiple,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.name.matches.multiple",
                        [("name", &format!("{name:?}")), ("count", &matches.len())],
                    ),
                ));
            };
            Some(matches.swap_remove(index))
        } else {
            matches.pop()
        };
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
        } else if let Some(directories) = groups.groups.get(&slug) {
            // The id namespace already holds this promotion.  `entity_slug` is
            // the key the store's own identity map is keyed on, so an id match
            // is an identity match -- the same tier review eligibility already
            // treats as high confidence before any name reaches here.  Adopt
            // the group's winner, the directory `read_identity_map` resolves
            // the id to; its collision losers stay lost.  Refusing here is what
            // made the identity uncreatable, and the refusal was permanent.
            let directory = directories.first().ok_or("malformed identity group")?;
            let Some(owner) = read_entity_identity(root, directory).map_err(|e| e.to_string())?
            else {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::IdentityUnreadable,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.identity.unreadable",
                        [
                            ("name", &format!("{name:?}")),
                            ("slug", &format!("{slug:?}")),
                            ("directory", &format!("{directory:?}")),
                        ],
                    ),
                ));
            };
            (owner.entity_id().to_owned(), owner.value().clone())
        } else {
            // A slug kept from a deleted entity gives way to the next free id.
            let id = new_entity_id(root, &slug)?;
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
    if before_link
        .as_ref()
        .is_some_and(|link| link.get("detached") == Some(&Value::Bool(true)))
    {
        identity
            .as_object_mut()
            .ok_or("malformed promotion identity")?
            .insert("type".into(), Value::String(entity_type.into()));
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
        adopt_folder =
            solstone_core_entity::facet_links::adoptable_name_folder(root, facet, &entity_id, name)
                .map_err(|e| e.to_string())?;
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
    if hides.is_hidden(identity_name(identity.value()).as_str()) {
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
    for entity in &entities {
        // The reference's guard filters detached AND blocked candidates before
        // comparing. Blocking an entity is what frees its name for reuse, so a
        // blocked entity must not reserve an alias against a live one.
        if entity.entity_id == entity_id || entity.detached || entity.blocked {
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
    expected_entity_id: Option<&str>,
    metadata: Value,
    checkpoint: impl FnOnce(&Value) -> Result<(), FacetEntityWriteError>,
) -> Result<Value, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    let entities = list_scoped_facet_entities(journal_root, facet_dir, true, true)?;
    let old_query = normalize_resolution_query(old_name);
    let target = entities
        .iter()
        .find(|entity| !entity.detached && identity_name(&entity.identity) == old_query)
        .ok_or_else(|| FacetEntityWriteError::EntityNotFound {
            entity_id: old_name.to_owned(),
        })?;
    if let Some(expected) = expected_entity_id
        && target.entity_id != expected
    {
        return Err(FacetEntityWriteError::EntityNotFound {
            entity_id: expected.to_owned(),
        });
    }
    checkpoint(&target.identity)?;
    let new_query = normalize_resolution_query(new_name);
    for entity in &entities {
        if entity.entity_id != target.entity_id
            && !entity.detached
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
            if entity.entity_id == target.entity_id || entity.detached || entity.blocked {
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
fn place_link(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    name: &str,
    link: &Map<String, Value>,
) -> Result<String, FacetEntityWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let name_folder = solstone_core_entity::facet_links::adoptable_name_folder(
        journal_root,
        facet_dir,
        entity_id,
        name,
    )?;
    let (relationship_dir, _) = LinkDirs::for_facet(journal_root, facet_dir).place(
        entity_id,
        name_folder.as_deref(),
        link,
        &mut |_| Ok(()),
    )?;
    Ok(relationship_dir)
}

fn object_clone(value: &Value) -> Result<Map<String, Value>, FacetEntityWriteError> {
    value.as_object().cloned().ok_or_else(|| {
        FacetEntityWriteError::FacetStore(super::error::FacetStoreError::EntityLinkNotObject {
            path: std::path::PathBuf::new(),
        })
    })
}
