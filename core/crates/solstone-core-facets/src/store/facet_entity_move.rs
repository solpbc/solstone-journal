// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Safe movement of facet-scoped entity directories.

use std::collections::BTreeSet;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value};
use solstone_core_entity::facet_links::{
    FolderState, LinkDirs, LinkEntry, LinkFieldPolicy, LinkFolderError,
};
use solstone_core_entity::{identity_names, read_entity_identity, read_identity_map};
use solstone_core_entity_matching::{entity_slug, ids_for_name, normalize_resolution_query};
use solstone_core_time::Precision;

use crate::hold_facet_trust_lock;

use super::declaration::require_declared_facet;
use super::error::FacetEntityWriteError;
use super::facet_entities::ScopedFacetEntity;
use super::hidden_names::queue_facet_detections;
use super::identity::read_facet_entity_link;
use super::write::save_facet_entity_link;

/// Options controlling how a facet-scoped entity move resolves its source and
/// updates the source and destination links.
#[derive(Debug, Clone, Default)]
pub struct FacetEntityMoveOptions<'a> {
    /// Exact journal entity id when known; falls back to `entity_name` matching.
    pub entity_id: Option<&'a str>,
    /// Written entity name (or folder name for legacy unlinked folders).
    pub entity_name: Option<&'a str>,
    /// Whether to fold into an existing link/folder in `to_facet`.
    pub merge: bool,
    /// When `true`, write a clean 0-note detached link in `from_facet` after
    /// moving out all folders so auto-promotion does not re-add the entity.
    pub leave_detached: bool,
    /// When `true` and the entity is not hidden (blocked), strip `detached` and
    /// `detached_by` on the destination link so the moved entity is live there.
    pub reactivate_destination: bool,
}

/// Outcome of moving one facet-scoped entity directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacetEntityMoveResult {
    pub entity_dir: String,
    pub moved_from: String,
    pub moved_to: String,
    pub merged: bool,
    pub left_detached: bool,
}

fn is_named(identity: &Value, name: &str) -> bool {
    let own = identity.get("name").and_then(Value::as_str);
    normalize_resolution_query(own.unwrap_or_default()) == normalize_resolution_query(name)
}

/// The entity a written name links, if any, among a facet's readable `links`.
///
/// The link folder is a label, not an identity: a name can change after the
/// link is written, so the linked identities are matched by name first.
fn linked_entity_for_name(
    journal_root: &Path,
    links: &[LinkEntry],
    entity_name: &str,
) -> Result<Option<String>, FacetEntityWriteError> {
    let live = read_identity_map(journal_root)?.resolved;
    let mut named = Vec::new();
    for link in links {
        if let Some(entity_dir) = live.get(&link.entity_id)
            && let Some(identity) = read_entity_identity(journal_root, entity_dir)?
            && is_named(identity.value(), entity_name)
        {
            named.push(ScopedFacetEntity {
                entity_id: link.entity_id.clone(),
                entity_dir: entity_dir.clone(),
                relationship_dir: link.dir.clone(),
                relationship: link.value.clone(),
                detached: link.detached(),
                blocked: identity.value().get("blocked") == Some(&Value::Bool(true)),
                identity: identity.value().clone(),
            });
        }
    }
    Ok(one_named(entity_name, named)?.map(|entity| entity.entity_id))
}

/// Every live entity that has a written name, linked in the facet or not.
fn live_entities_named(
    journal_root: &Path,
    entity_name: &str,
) -> Result<BTreeSet<String>, FacetEntityWriteError> {
    let mut named = BTreeSet::new();
    for (entity_id, entity_dir) in read_identity_map(journal_root)?.resolved {
        if read_entity_identity(journal_root, &entity_dir)?
            .is_some_and(|identity| is_named(identity.value(), entity_name))
        {
            named.insert(entity_id);
        }
    }
    Ok(named)
}

/// The live entity the folder of a written name links, when it goes by another
/// name now.
fn linked_entity_for_folder(
    journal_root: &Path,
    from: &LinkDirs,
    folder: &str,
) -> Result<Option<String>, FacetEntityWriteError> {
    let FolderState::Link(link) = from.state(folder)? else {
        return Ok(None);
    };
    let live = read_identity_map(journal_root)?.resolved;
    Ok(live.contains_key(&link.entity_id).then_some(link.entity_id))
}

fn needs_repair(dirs: &LinkDirs, folder: &str) -> FacetEntityWriteError {
    LinkFolderError::NeedsRepair {
        entities: dirs.entities_rel().to_owned(),
        entity_id: folder.to_owned(),
    }
    .into()
}

/// Refuse while a folder whose link can't be read could be this entity's,
/// since the move would leave its notes behind. That is one named for its id
/// or for a name it has now.
fn check_unreadable_folders(
    journal_root: &Path,
    from: &LinkDirs,
    entity_id: &str,
    unreadable: &[String],
) -> Result<(), FacetEntityWriteError> {
    if unreadable.is_empty() {
        return Ok(());
    }
    let mut own = vec![entity_id.to_owned()];
    if let Some(entity_dir) = read_identity_map(journal_root)?.resolved.get(entity_id)
        && let Some(identity) = read_entity_identity(journal_root, entity_dir)?
    {
        let entity_type = identity.value().get("type").and_then(Value::as_str);
        own.extend(
            identity_names(identity.value()).flat_map(|name| ids_for_name(name, entity_type)),
        );
    }
    match unreadable.iter().find(|folder| own.contains(folder)) {
        Some(folder) => Err(needs_repair(from, folder)),
        None => Ok(()),
    }
}

/// Remove a folder whose notes the other facet has now. One that is gone but
/// couldn't be queued for search is removed all the same.
fn remove_moved_folder(from: &LinkDirs, folder: &str) -> Result<(), FacetEntityWriteError> {
    let Err(error) = from.remove_folder(folder) else {
        return Ok(());
    };
    if from.state(folder)? != FolderState::Absent {
        return Err(FacetEntityWriteError::FacetStore(error.into()));
    }
    log::warn!(
        "{} was moved but search was not queued: {error}",
        from.folder_rel(folder)
    );
    Ok(())
}

/// The first of the linked entities `named` by a name with no type. A person
/// and a thing that share it are refused: neither is the obvious one.
pub fn one_named(
    name: &str,
    named: Vec<ScopedFacetEntity>,
) -> Result<Option<ScopedFacetEntity>, FacetEntityWriteError> {
    let is_person = |entity: &ScopedFacetEntity| {
        solstone_core_entity::entity_type_is_person(
            entity.identity.get("type").and_then(Value::as_str),
        )
    };
    if named.iter().any(is_person) && !named.iter().all(is_person) {
        let ids: BTreeSet<_> = named.into_iter().map(|entity| entity.entity_id).collect();
        return Err(FacetEntityWriteError::NameUnclear {
            name: name.to_owned(),
            ids: ids.into_iter().collect(),
        });
    }
    Ok(named.into_iter().next())
}

fn entity_is_blocked(journal_root: &Path, entity_id: &str) -> bool {
    let Ok(map) = read_identity_map(journal_root) else {
        return false;
    };
    let Some(entity_dir) = map.resolved.get(entity_id) else {
        return false;
    };
    read_entity_identity(journal_root, entity_dir)
        .ok()
        .flatten()
        .is_some_and(|identity| identity.value().get("blocked") == Some(&Value::Bool(true)))
}

fn now_iso() -> String {
    solstone_core_time::utc_z(Timestamp::now(), Precision::Micros)
}

/// Move an entity's facet memory to another facet without dropping a note.
///
/// A linked entity brings every folder that links it, and lands in the folder
/// named by its id, folding into the link the destination already has. Notes
/// under a name no link claims move by that name's folder, and join only a
/// folder that is nobody's or the same entity's. Without `merge`, a destination
/// that already holds the entity refuses.
pub fn move_facet_entity(
    journal_root: &Path,
    entity_name: &str,
    from_facet: &str,
    to_facet: &str,
    merge: bool,
) -> Result<FacetEntityMoveResult, FacetEntityWriteError> {
    move_facet_entity_with_options(
        journal_root,
        from_facet,
        to_facet,
        FacetEntityMoveOptions {
            entity_id: None,
            entity_name: Some(entity_name),
            merge,
            leave_detached: false,
            reactivate_destination: false,
        },
    )
}

/// Move an entity's facet memory to another facet with explicit options for
/// id-based lookup, leaving a clean 0-note detached guard in the source facet,
/// and reactivating a detached destination link.
pub fn move_facet_entity_with_options(
    journal_root: &Path,
    from_facet: &str,
    to_facet: &str,
    options: FacetEntityMoveOptions<'_>,
) -> Result<FacetEntityMoveResult, FacetEntityWriteError> {
    // A move into the facet it is already in would take the folder in and
    // then remove it as the source, however the name is spelled.
    let facet_dir = |facet: &str| {
        solstone_core_journal_io::contained_path(journal_root, &format!("facets/{facet}"))
            .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))
    };
    let same = from_facet == to_facet
        || solstone_core_journal_io::same_directory(&facet_dir(from_facet)?, &facet_dir(to_facet)?)
            .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    if same {
        return Err(FacetEntityWriteError::SameFacet {
            facet: to_facet.to_owned(),
        });
    }
    let outcome = {
        let _trust = hold_facet_trust_lock(journal_root)?;
        require_declared_facet(journal_root, to_facet)?;
        let from = LinkDirs::for_facet(journal_root, from_facet);
        let to = LinkDirs::for_facet(journal_root, to_facet);
        let result =
            |entity_dir: String, merged: bool, left_detached: bool| FacetEntityMoveResult {
                entity_dir,
                moved_from: from_facet.to_owned(),
                moved_to: to_facet.to_owned(),
                merged,
                left_detached,
            };
        let requested_id = options.entity_id.map(str::trim).filter(|id| !id.is_empty());
        let requested_name = options
            .entity_name
            .map(str::trim)
            .filter(|name| !name.is_empty());
        let display_label = requested_name.or(requested_id).unwrap_or("");
        let (links, unreadable) = from.scan()?;
        let resolved_id = match requested_id {
            Some(id) => Some(id.to_owned()),
            None => match requested_name {
                Some(name) => {
                    // A damaged folder can be the only one that says who was
                    // meant, so it is looked for before anyone is chosen.
                    if !unreadable.is_empty() {
                        for entity_id in live_entities_named(journal_root, name)? {
                            check_unreadable_folders(journal_root, &from, &entity_id, &unreadable)?;
                        }
                    }
                    match linked_entity_for_name(journal_root, &links, name)? {
                        Some(entity_id) => Some(entity_id),
                        None => linked_entity_for_folder(journal_root, &from, &entity_slug(name))?,
                    }
                }
                None => {
                    return Err(FacetEntityWriteError::EntityNotFound {
                        entity_id: String::new(),
                    });
                }
            },
        };

        let moved = match resolved_id {
            None => {
                let entity_name = requested_name.unwrap_or("");
                let entity_dir = entity_slug(entity_name);
                let not_found = || FacetEntityWriteError::EntityNotFound {
                    entity_id: entity_name.to_owned(),
                };
                // A name with no letters or digits has no folder of its own, and
                // the path without one is the folder of everybody's.
                if entity_dir.is_empty() {
                    return Err(not_found());
                }
                // An unlinked folder is the entity's it is named for.
                let entity_id = match from.state(&entity_dir)? {
                    FolderState::Absent => return Err(not_found()),
                    FolderState::Link(link) => link.entity_id,
                    FolderState::Orphan => entity_dir.clone(),
                    FolderState::Unreadable | FolderState::NotADirectory => {
                        return Err(needs_repair(&from, &entity_dir));
                    }
                };
                let target = to.state(&entity_dir)?;
                if target == FolderState::Absent {
                    let store_error = |error: solstone_core_journal_io::PathError| {
                        FacetEntityWriteError::FacetStore(error.into())
                    };
                    solstone_core_journal_io::ensure_directory(
                        &solstone_core_journal_io::contained_path(journal_root, to.entities_rel())
                            .map_err(store_error)?,
                    )
                    .map_err(store_error)?;
                    solstone_core_journal_io::rename_within(
                        journal_root,
                        &from.folder_rel(&entity_dir),
                        &to.folder_rel(&entity_dir),
                    )
                    .map_err(store_error)?;
                    result(entity_dir, false, false)
                } else {
                    if !options.merge {
                        return Err(FacetEntityWriteError::EntityExists {
                            name: entity_name.to_owned(),
                        });
                    }
                    match target {
                        FolderState::Orphan => {}
                        FolderState::Link(link) if link.entity_id == entity_id => {}
                        _ => return Err(needs_repair(&to, &entity_dir)),
                    }
                    to.fold_into(
                        &from,
                        &entity_dir,
                        &entity_dir,
                        LinkFieldPolicy::Merge,
                        &mut |_| Ok(()),
                    )?;
                    remove_moved_folder(&from, &entity_dir)?;
                    result(entity_dir, true, false)
                }
            }
            Some(entity_id) => {
                check_unreadable_folders(journal_root, &from, &entity_id, &unreadable)?;
                let mut folders: Vec<String> = links
                    .into_iter()
                    .filter(|link| link.entity_id == entity_id)
                    .map(|link| link.dir)
                    .collect();
                // The folder named by the id leads, so its fields stand.
                folders.sort_by_key(|dir| *dir != entity_id);
                if folders.is_empty() {
                    return Err(FacetEntityWriteError::EntityNotFound {
                        entity_id: display_label.to_owned(),
                    });
                }
                // Notes under the entity's id that no link claimed go with it too.
                if from.state(&entity_id)? == FolderState::Orphan {
                    folders.push(entity_id.clone());
                }
                let incoming: Vec<(&LinkDirs, &str)> =
                    folders.iter().map(|dir| (&from, dir.as_str())).collect();
                // Checked before anything is written, so a refusal changes nothing.
                to.check_take_in_all(&entity_id, &incoming)?;
                if options.leave_detached {
                    // The guard goes in the folder named by the id, which can
                    // be someone else's.
                    from.check_placeable(&entity_id)?;
                }
                let occupied =
                    to.find(&entity_id)?.is_some() || to.state(&entity_id)? != FolderState::Absent;
                if occupied && !options.merge {
                    return Err(FacetEntityWriteError::EntityExists {
                        name: display_label.to_owned(),
                    });
                }
                // Every folder that links the entity leaves together, so it never ends up
                // split between two facets.
                let (entity_dir, _) =
                    to.take_in_all(&entity_id, &incoming, LinkFieldPolicy::Merge, &mut |_| {
                        Ok(())
                    })?;

                // If the owner asked to reactivate the destination link (for example
                // moving saved notes out of a detached source into another facet),
                // clear detached markers unless the entity itself is hidden.
                if options.reactivate_destination
                    && !entity_is_blocked(journal_root, &entity_id)
                    && let Some(link) = read_facet_entity_link(journal_root, to_facet, &entity_dir)?
                    && let Some(object) = link.value().as_object()
                    && (object.get("detached") == Some(&Value::Bool(true))
                        || object.contains_key("detached_by"))
                {
                    let mut updated = object.clone();
                    updated.remove("detached");
                    updated.remove("detached_by");
                    updated.insert("updated_at".to_owned(), Value::String(now_iso()));
                    save_facet_entity_link(
                        journal_root,
                        to_facet,
                        &entity_dir,
                        &entity_id,
                        &updated,
                    )?;
                }

                for dir in &folders {
                    remove_moved_folder(&from, dir)?;
                }

                // Leave a clean 0-note detached guard in `from_facet` so daily
                // review respects the owner's move and does not re-attach it there.
                let mut left_detached = false;
                if options.leave_detached {
                    let mut guard = Map::new();
                    guard.insert("detached".to_owned(), Value::Bool(true));
                    guard.insert("updated_at".to_owned(), Value::String(now_iso()));
                    save_facet_entity_link(
                        journal_root,
                        from_facet,
                        &entity_id,
                        &entity_id,
                        &guard,
                    )?;
                    left_detached = true;
                }

                result(entity_dir, occupied, left_detached)
            }
        };
        for folder in &unreadable {
            log::warn!(
                "the link in {} can't be read, so it was left out of a move",
                from.folder_rel(folder)
            );
        }
        moved
    };
    let _ = queue_facet_detections(journal_root, from_facet);
    let _ = queue_facet_detections(journal_root, to_facet);
    Ok(outcome)
}
