// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Entity ids that no longer belong to a live entity.
//!
//! A merge is permanent. When one entity is merged into another, the merged
//! id is recorded in `entities/retired.json` with the directory it occupied
//! and the id it was merged into. No new entity is ever created under a
//! merged id, and derived readers can resolve the merged id to the entity
//! that absorbed it.
//!
//! The file sits directly under `entities/` beside the other journal-level
//! entity files and is not a directory, so every reader that lists entity
//! directories ignores it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Map, Value, json};
use solstone_core_journal_io::{JsonWriteOptions, write_json};

use solstone_core_journal_io::{contained_path, path_lexists};

pub const RETIRED_ENTITIES_FILE: &str = "entities/retired.json";

/// One merged entity id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergedEntity {
    /// The directory the merged entity occupied; derived indexes key on it.
    pub dir: String,
    /// The id of the entity it was merged into.
    pub successor: String,
    pub name: Option<String>,
    pub merge_id: Option<String>,
    pub at: Option<String>,
}

/// What `entities/retired.json` currently holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetiredEntities {
    Absent,
    Loaded(BTreeMap<String, MergedEntity>),
    /// The file was read but is not a valid record.
    Malformed(String),
    /// The file exists but could not be read.
    Unreadable(String),
}

impl RetiredEntities {
    /// Merged entries a reader may rely on. A damaged record yields none and
    /// is reported once in the log.
    pub fn merged(&self) -> BTreeMap<String, MergedEntity> {
        match self {
            Self::Loaded(entries) => entries.clone(),
            Self::Absent => BTreeMap::new(),
            Self::Malformed(detail) | Self::Unreadable(detail) => {
                log::warn!(
                    "{RETIRED_ENTITIES_FILE} could not be used ({detail}); merged entity ids are not being redirected"
                );
                BTreeMap::new()
            }
        }
    }

    fn damage(&self) -> Option<&str> {
        match self {
            Self::Malformed(detail) | Self::Unreadable(detail) => Some(detail),
            _ => None,
        }
    }
}

fn retired_path(journal_root: &Path) -> Option<PathBuf> {
    contained_path(journal_root, RETIRED_ENTITIES_FILE).ok()
}

/// Read `entities/retired.json`. Entries with a state other than `merged`
/// are ignored, so a later state never makes an older reader treat the file
/// as damaged.
pub fn read_retired_entities(journal_root: &Path) -> RetiredEntities {
    let Some(path) = retired_path(journal_root) else {
        return RetiredEntities::Absent;
    };
    match solstone_core_journal_io::read_optional_text(&path) {
        Ok(Some(text)) => parse_retired_entities(&text),
        Ok(None) => RetiredEntities::Absent,
        Err(error) => RetiredEntities::Unreadable(error.to_string()),
    }
}

fn parse_retired_ids(text: &str) -> Result<Map<String, Value>, String> {
    let root = match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(root)) => root,
        Ok(_) => return Err("not a JSON object".to_owned()),
        Err(error) => return Err(error.to_string()),
    };
    match root.get("ids") {
        Some(Value::Object(ids)) => Ok(ids.clone()),
        _ => Err("missing ids object".to_owned()),
    }
}

fn read_retired_ids(journal_root: &Path) -> Result<Option<Map<String, Value>>, String> {
    let path = contained_path(journal_root, RETIRED_ENTITIES_FILE)
        .map_err(|error| damaged_record_detail(&error.to_string()))?;
    let text = match solstone_core_journal_io::read_optional_text(&path) {
        Ok(Some(text)) => text,
        Ok(None) => return Ok(None),
        Err(error) => return Err(damaged_record_detail(&error.to_string())),
    };
    parse_retired_ids(&text)
        .map(Some)
        .map_err(|detail| damaged_record_detail(&detail))
}

pub fn parse_retired_entities(text: &str) -> RetiredEntities {
    let ids = match parse_retired_ids(text) {
        Ok(ids) => ids,
        Err(detail) => return RetiredEntities::Malformed(detail),
    };
    let text_field = |entry: &Map<String, Value>, key: &str| {
        entry
            .get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let mut entries = BTreeMap::new();
    for (id, entry) in ids {
        let Some(entry) = entry.as_object() else {
            continue;
        };
        if entry.get("state").and_then(Value::as_str) != Some("merged") {
            continue;
        }
        let (Some(dir), Some(successor)) =
            (text_field(entry, "dir"), text_field(entry, "successor"))
        else {
            continue;
        };
        entries.insert(
            id.clone(),
            MergedEntity {
                dir,
                successor,
                name: text_field(entry, "name"),
                merge_id: text_field(entry, "merge_id"),
                at: text_field(entry, "at"),
            },
        );
    }
    RetiredEntities::Loaded(entries)
}

/// The id `identity_id` was merged into, or `None` when it was never merged
/// or the record says it was deleted.
///
/// Merges recorded before `entities/retired.json` existed are found in the
/// merge audit log, `logs/entity-merges.jsonl`, so a merged id is never
/// created again whichever build merged it. A damaged record refuses: no id
/// may be created while it can't be checked.
pub fn merged_successor(journal_root: &Path, identity_id: &str) -> Result<Option<String>, String> {
    let retired = read_retired_entities(journal_root);
    if let Some(detail) = retired.damage() {
        return Err(damaged_record_detail(detail));
    }
    if let Some(entry) = retired.merged().remove(identity_id) {
        return Ok(Some(entry.successor));
    }
    // A record entry answers for its id: a delete is newer than any merge the
    // log holds for it, since only a live entity can be deleted. (A build too
    // old to read the record could merge the id again; that build is gone.)
    if deleted_entities(journal_root)?
        .iter()
        .any(|(id, dir)| id == identity_id || dir == identity_id)
    {
        return Ok(None);
    }
    Ok(logged_merge_target(journal_root, identity_id))
}

/// The most recent logged merge target for `source_id`, read from the merge
/// audit log. Unreadable lines are skipped; the log only ever grows.
fn logged_merge_target(journal_root: &Path, source_id: &str) -> Option<String> {
    logged_merge_targets(journal_root).remove(source_id)
}

/// Every source id in the merge audit log with its most recent target.
fn logged_merge_targets(journal_root: &Path) -> BTreeMap<String, String> {
    let Ok((rows, _)) = read_merge_log(journal_root) else {
        return BTreeMap::new();
    };
    let mut targets = BTreeMap::new();
    for row in rows {
        // A line with an empty target still records the merge, so its source
        // stays reserved; it just leads nowhere.
        targets.insert(row.source_id, row.target_id);
    }
    targets
}

/// One stored edge key to read as another entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityEdgeAlias {
    /// The directory or id stored in edge rows for a merged entity.
    pub raw: String,
    /// The directory of the live entity it was merged into.
    pub canonical: String,
    /// That live entity's name.
    pub name: Option<String>,
}

static DAMAGED_RECORD_WARNED: AtomicBool = AtomicBool::new(false);
static IDENTITY_MAP_WARNED: AtomicBool = AtomicBool::new(false);

fn warn_once(flag: &AtomicBool, detail: &str) {
    if !flag.swap(true, Ordering::Relaxed) {
        log::warn!("entity connections: {detail}");
    }
}

/// Edge keys of merged entities, each mapped to the live entity that absorbed
/// it, so connections recorded before a merge count under the survivor.
///
/// Merges come from `entities/retired.json` and from the merge audit log,
/// which also covers merges made before the record existed. The record wins
/// for an id it holds, whether merged or deleted; among log lines the latest
/// wins. A chain of merges is
/// followed to the first live entity. A key that is a live entity directory
/// is never aliased, so a merged id that is live again keeps its own
/// connections. A damaged record contributes nothing and the log still
/// does; that is warned once per process.
///
/// Every connection read calls this, so it reads only what the merges name:
/// a survivor is looked for in the directory named by its id, and the whole
/// identity map is read only when it isn't there.
pub fn entity_edge_aliases(journal_root: &Path) -> Vec<EntityEdgeAlias> {
    let recorded = match read_retired_entities(journal_root) {
        RetiredEntities::Loaded(entries) => entries,
        RetiredEntities::Absent => BTreeMap::new(),
        RetiredEntities::Malformed(detail) | RetiredEntities::Unreadable(detail) => {
            warn_once(
                &DAMAGED_RECORD_WARNED,
                &format!(
                    "{RETIRED_ENTITIES_FILE} could not be used ({detail}); merges are read from the merge log only"
                ),
            );
            BTreeMap::new()
        }
    };
    let mut logged = logged_merge_targets(journal_root);
    if recorded.is_empty() && logged.is_empty() {
        return Vec::new();
    }
    // Any record entry answers for its id, so a deleted id takes nothing
    // from the log. A damaged record was warned about above.
    for (id, dir) in deleted_entities(journal_root).unwrap_or_default() {
        logged.remove(&id);
        logged.remove(&dir);
    }
    let successor = |id: &str| -> Option<&str> {
        recorded
            .get(id)
            .map(|entry| entry.successor.as_str())
            .or_else(|| logged.get(id).map(String::as_str))
    };
    let mut identity_map = None;
    // The directory an id lives in, when it is live. An entity that wrote its
    // own id into the directory of that name owns it, as in the identity
    // map. Anything else falls back to reading the whole map once.
    let mut live_directory_of = |id: &str| -> Option<String> {
        if let Ok(Some(identity)) = super::identity::read_entity_identity(journal_root, id)
            && identity.was_written()
            && identity.entity_id() == id
        {
            return Some(id.to_owned());
        }
        let map = identity_map.get_or_insert_with(|| {
            super::map::read_identity_map(journal_root)
                .map_err(|error| {
                    warn_once(
                        &IDENTITY_MAP_WARNED,
                        &format!(
                            "entity identities could not be read ({error}); some merged entities show separately"
                        ),
                    )
                })
                .ok()
        });
        map.as_ref()?.resolved.get(id).cloned()
    };
    let mut names = BTreeMap::<String, Option<String>>::new();
    let mut aliases = BTreeMap::<String, String>::new();
    let sources: BTreeSet<&str> = recorded
        .keys()
        .chain(logged.keys())
        .map(String::as_str)
        .collect();
    for source in sources {
        let mut current = successor(source);
        let mut canonical = None;
        for _ in 0..16 {
            // An empty target (a malformed log line) leads nowhere.
            let Some(id) = current.filter(|id| !id.is_empty()) else {
                break;
            };
            // A merged id that is not live leads on without a lookup: merged
            // ids are never created again, so only a live-again one (caught
            // by its own directory) could stop the chain here.
            if let Some(next) = successor(id)
                && !is_live_entity_dir(journal_root, id)
            {
                current = Some(next);
                continue;
            }
            if let Some(dir) = live_directory_of(id) {
                canonical = Some(dir);
                break;
            }
            current = successor(id);
        }
        let Some(canonical) = canonical else { continue };
        let mut raws = vec![source.to_owned()];
        if let Some(entry) = recorded.get(source) {
            raws.push(entry.dir.clone());
        }
        for raw in raws {
            if raw == canonical || is_live_entity_dir(journal_root, &raw) {
                continue;
            }
            aliases.insert(raw, canonical.clone());
        }
    }
    aliases
        .into_iter()
        .map(|(raw, canonical)| {
            let name = names
                .entry(canonical.clone())
                .or_insert_with(|| entity_name(journal_root, &canonical))
                .clone();
            EntityEdgeAlias {
                raw,
                canonical,
                name,
            }
        })
        .collect()
}

/// Whether `entities/<dir>/` holds an `entity.json`, readable or not. A
/// check that fails counts as live, so an entity is never folded away on a
/// read error.
fn is_live_entity_dir(journal_root: &Path, dir: &str) -> bool {
    if matches!(dir, "" | "." | "..") || dir.contains(['/', '\\', '\0']) {
        return false;
    }
    match contained_path(journal_root, &format!("entities/{dir}/entity.json")) {
        Ok(path) => path_lexists(&path).unwrap_or(true),
        Err(_) => false,
    }
}

fn entity_name(journal_root: &Path, entity_dir: &str) -> Option<String> {
    super::identity::read_entity_identity(journal_root, entity_dir)
        .ok()
        .flatten()?
        .value()
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// The survivor for an id that was merged away and is not a live entity now.
/// `None` for a live id or one that was never merged. A merged id that is
/// live again (re-created before merges were permanent) keeps its own
/// identity.
pub fn merged_away(journal_root: &Path, identity_id: &str) -> Result<Option<String>, String> {
    let Some(successor) = merged_successor(journal_root, identity_id)? else {
        return Ok(None);
    };
    let map = super::map::read_identity_map(journal_root).map_err(|e| e.to_string())?;
    if map.resolved.contains_key(identity_id) {
        return Ok(None);
    }
    Ok(Some(successor))
}

/// Follow a merge chain from `successor` to the live entity at its end, if
/// any. Used only to name the survivor to the owner.
pub fn live_merge_successor(journal_root: &Path, successor: &str) -> Option<String> {
    let map = super::map::read_identity_map(journal_root).ok()?;
    live_merge_successor_in(journal_root, &map, successor)
}

/// [`live_merge_successor`] against an identity map the caller already read,
/// so following many ids reads the journal's entities once.
pub fn live_merge_successor_in(
    journal_root: &Path,
    map: &super::map::EntityIdentityMap,
    successor: &str,
) -> Option<String> {
    let mut current = successor.to_owned();
    for _ in 0..16 {
        if map.resolved.contains_key(&current) {
            return Some(current);
        }
        current = merged_successor(journal_root, &current).ok().flatten()?;
    }
    None
}

/// Owner-facing explanation for a record that can't be used.
pub fn damaged_record_detail(detail: &str) -> String {
    format!(
        "your journal's record of merged and deleted entities ({RETIRED_ENTITIES_FILE}) can't be read: {detail}."
    )
}

/// Deleted entity ids by id, each with the directory it occupied. A damaged
/// record is an error: nothing may be created while it can't be checked.
pub(super) fn deleted_entities(journal_root: &Path) -> Result<BTreeMap<String, String>, String> {
    let Some(ids) = read_retired_ids(journal_root)? else {
        return Ok(BTreeMap::new());
    };
    Ok(ids
        .iter()
        .filter_map(|(id, entry)| {
            let entry = entry.as_object()?;
            (entry.get("state").and_then(Value::as_str) == Some("deleted")).then(|| {
                let dir = entry
                    .get("dir")
                    .and_then(Value::as_str)
                    .filter(|dir| !dir.is_empty())
                    .unwrap_or(id);
                (id.clone(), dir.to_owned())
            })
        })
        .collect())
}

/// Entity ids that must not appear in activity participant projections:
/// - ids marked `deleted` in `entities/retired.json` that are not currently live
///   in `read_identity_map` (so recovering a trashed entity restores it immediately);
/// - live `blocked`, principal (owner), and non-`Person` entities in `entities/`.
///
/// Unretired ids absent from `entities/` (for example historical day-detected
/// slugs) are intentionally NOT included.
pub fn hidden_participation_entity_ids(journal_root: &Path) -> BTreeSet<String> {
    let live = super::journal_entities::live_journal_entities(journal_root).unwrap_or_default();
    hidden_participation_ids_for_live(journal_root, &live)
}

/// Compute participation exclusions from the same identities the caller is projecting.
pub fn hidden_participation_ids_for_live(
    journal_root: &Path,
    live: &[(String, super::JournalEntity)],
) -> BTreeSet<String> {
    let mut hidden = BTreeSet::new();
    let live_ids: BTreeSet<&str> = live.iter().map(|(_, entity)| entity.id.as_str()).collect();
    match deleted_entities(journal_root) {
        Ok(deleted) => {
            for (id, dir) in deleted {
                if !live_ids.contains(id.as_str()) {
                    hidden.insert(id.clone());
                    if dir != id && !live_ids.contains(dir.as_str()) {
                        hidden.insert(dir);
                    }
                }
            }
        }
        Err(detail) => {
            warn_once(&DAMAGED_RECORD_WARNED, &detail);
        }
    }
    for (dir, entity) in live {
        let eid = &entity.id;
        let val = &entity.value;
        let blocked = entity.is_blocked();
        let is_principal = crate::identity_is_principal(val);
        let kind = val
            .get("type")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let is_person = kind.is_none_or(|k| k.eq_ignore_ascii_case("person"));
        if blocked || is_principal || !is_person {
            hidden.insert(eid.clone());
            if dir != eid && !live_ids.contains(dir.as_str()) {
                hidden.insert(dir.clone());
            }
        }
    }
    hidden
}

/// Why an id that is not a live entity can't be created again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetiredState {
    /// Merged into `successor`.
    Merged { successor: String },
    /// Deleted by the owner.
    Deleted,
}

/// Whether `identity_id` is retired. `None` for a live id or one that was
/// never merged or deleted: a merged or deleted id that is live again (re-
/// created before this record existed) keeps its own identity. A deleted
/// entity is matched by its id or by the directory it occupied.
pub fn retired_state(
    journal_root: &Path,
    identity_id: &str,
) -> Result<Option<RetiredState>, String> {
    // A live entity in the directory named by its id answers at once.
    if let Ok(Some(identity)) = super::identity::read_entity_identity(journal_root, identity_id)
        && identity.entity_id() == identity_id
    {
        return Ok(None);
    }
    // Then the record and the merge log, both small. Only an id they name
    // needs the whole identity map, to tell a live-again id from a retired one.
    let deleted = deleted_entities(journal_root);
    let merged = merged_successor(journal_root, identity_id);
    let (deleted, merged) = match (deleted, merged) {
        (Ok(deleted), Ok(merged)) => (deleted, merged),
        (Err(error), _) | (_, Err(error)) => {
            // A damaged record can't answer, except for an id that is live.
            let map = super::map::read_identity_map(journal_root).map_err(|e| e.to_string())?;
            if map.resolved.contains_key(identity_id) {
                return Ok(None);
            }
            return Err(error);
        }
    };
    // A delete is always newer than a merge of the same id: only a live
    // entity can be deleted, and a merged id was live again first.
    let state =
        if deleted.contains_key(identity_id) || deleted.values().any(|dir| dir == identity_id) {
            RetiredState::Deleted
        } else if let Some(successor) = merged {
            RetiredState::Merged { successor }
        } else {
            return Ok(None);
        };
    let map = super::map::read_identity_map(journal_root).map_err(|e| e.to_string())?;
    if map.resolved.contains_key(identity_id) {
        return Ok(None);
    }
    // A tombstone whose own id is still live was left by a delete that
    // stopped before removing anything; it retires nothing.
    if state == RetiredState::Deleted
        && deleted
            .iter()
            .filter(|(id, dir)| *id == identity_id || *dir == identity_id)
            .all(|(id, _)| map.resolved.contains_key(id))
    {
        return Ok(None);
    }
    Ok(Some(state))
}

/// The id a new entity of `entity_type` wants, given the one its name makes:
/// that one, unless it's a person's and a place has it or it was merged into a
/// place, when it says it's a person's. It can still be taken.
pub fn own_entity_id(
    journal_root: &Path,
    id: &str,
    entity_type: Option<&str>,
) -> Result<String, String> {
    let beside = solstone_core_entity_matching::id_beside(id, entity_type);
    if beside == id {
        return Ok(beside);
    }
    let map = super::map::read_identity_map(journal_root).map_err(|e| e.to_string())?;
    let holder = if map.resolved.contains_key(id) {
        Some(id.to_owned())
    } else {
        merged_successor(journal_root, id)?
            .and_then(|successor| live_merge_successor_in(journal_root, &map, &successor))
    };
    let place = holder.is_some_and(|holder| map.places.contains(&holder));
    Ok(if place { beside } else { id.to_owned() })
}

/// A new entity id for `base`: `base` itself when it is free, else the first
/// free `base_2`, `base_3`, … An id is free when no entity directory holds it
/// (live, lost to a collision, malformed or half removed), no identity claims
/// it, it was never merged or deleted, and no facet link uses it as a folder
/// or an `entity_id`. Reviving a deleted name, or giving a second entity the
/// same display name, is an owner action and gets such an id.
pub fn fresh_entity_id(journal_root: &Path, base: &str) -> Result<String, String> {
    fresh_entity_id_excluding(journal_root, base, &std::collections::BTreeSet::new())
}

pub fn fresh_entity_id_excluding(
    journal_root: &Path,
    base: &str,
    reserved: &std::collections::BTreeSet<String>,
) -> Result<String, String> {
    let map = super::map::read_identity_map(journal_root).map_err(|e| e.to_string())?;
    let deleted = deleted_entities(journal_root)?;
    let linked = linked_entity_ids(journal_root)?;
    let taken = |candidate: &str| -> Result<bool, String> {
        if reserved.contains(candidate) {
            return Ok(true);
        }
        let occupied = match contained_path(journal_root, &format!("entities/{candidate}")) {
            Ok(path) => path_lexists(&path).map_err(|e| e.to_string())?,
            Err(error) => return Err(error.to_string()),
        };
        Ok(occupied
            || map.resolved.contains_key(candidate)
            || merged_successor(journal_root, candidate)?.is_some()
            || deleted.contains_key(candidate)
            || deleted.values().any(|dir| dir == candidate)
            || linked.contains(candidate))
    };
    if !taken(base)? {
        return Ok(base.to_owned());
    }
    for suffix in 2..10_000 {
        let candidate = format!("{base}_{suffix}");
        if !taken(&candidate)? {
            return Ok(candidate);
        }
    }
    Err(format!("no free entity id for '{base}'"))
}

/// Every facet link folder name and link `entity_id` in the journal.
fn linked_entity_ids(journal_root: &Path) -> Result<BTreeSet<String>, String> {
    use solstone_core_journal_io::{DirEntryKind, list_dir_entries};
    let mut ids = BTreeSet::new();
    let Ok(facets) = contained_path(journal_root, "facets") else {
        return Ok(ids);
    };
    let facet_entries = match list_dir_entries(&facets) {
        Ok(entries) => entries,
        Err(_) if !path_lexists(&facets).unwrap_or(true) => return Ok(ids),
        Err(error) => return Err(error.to_string()),
    };
    for facet in facet_entries {
        if facet.kind != DirEntryKind::Directory {
            continue;
        }
        let dirs =
            super::facet_links::LinkDirs::for_facet(journal_root, &facet.name.to_string_lossy());
        for folder in dirs.all_folders().map_err(|e| e.to_string())? {
            if let Ok(Some(link)) = dirs.read_link(&folder)
                && link.id_written
            {
                ids.insert(link.entity_id);
            }
            ids.insert(folder);
        }
    }
    Ok(ids)
}

/// Reserve the id of an entity the owner deletes, before anything of it
/// moves, so no new entity ever takes it and inherits what still names it.
/// The entry keeps the id and its directory, never the name. An id already
/// recorded as deleted is left as it is, so a delete that resumes after a
/// stop records nothing twice. A damaged record refuses. The entry is never
/// removed: a recovered entity is live again, and every reader checks live
/// first.
pub fn record_deleted_entity(
    journal_root: &Path,
    identity_id: &str,
    entity_dir: &str,
) -> Result<(), String> {
    let path = retired_path(journal_root).ok_or("entities/retired.json path is invalid")?;
    let mut root = match solstone_core_journal_io::read_optional_text(&path) {
        Ok(Some(text)) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(root)) if matches!(root.get("ids"), Some(Value::Object(_))) => root,
            Ok(_) => return Err(damaged_record_detail("missing ids object")),
            Err(error) => return Err(damaged_record_detail(&error.to_string())),
        },
        Ok(None) => {
            let mut root = Map::new();
            root.insert("ids".to_owned(), Value::Object(Map::new()));
            root
        }
        Err(error) => return Err(damaged_record_detail(&error.to_string())),
    };
    let ids = root
        .get_mut("ids")
        .and_then(Value::as_object_mut)
        .expect("ids object checked above");
    // A resumed delete finds its own entry and records nothing twice. Any
    // other entry for the id (a merge of an id that was live again) is older
    // than this delete, which replaces it.
    if ids
        .get(identity_id)
        .and_then(|entry| entry.get("state"))
        .and_then(Value::as_str)
        == Some("deleted")
    {
        return Ok(());
    }
    let value = json!({
        "state": "deleted",
        "dir": entity_dir,
        "at": solstone_core_time::utc_z(
            jiff::Timestamp::now(),
            solstone_core_time::Precision::Secs,
        ),
    });
    ids.insert(identity_id.to_owned(), value);
    write_json(
        &path,
        &Value::Object(root),
        JsonWriteOptions {
            mode: Some(0o600),
            indent: Some(2),
            sort_keys: false,
        },
    )
    .map_err(|error| error.to_string())
}

/// A merge that still stands for its source, as the record holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StandingMerge {
    pub target: String,
    pub merge_id: String,
}

/// The merge `source_id` stands merged by, answered from the record only.
///
/// The merge log is not consulted: builds before the record could undo a
/// merge, move its payload or create its source again without touching the
/// log, so a log row can't say a merge still stands. The record holds one
/// entry per id, replaced by every writer, and no build that writes it can
/// undo. An answer is given only when it is certain: a `merged` entry with
/// its successor, merge id and directory, not seeded, nothing at the source's
/// directory or holding its id there, and no entity anywhere answering to it. A record that can't be read or is damaged is an error.
pub(crate) fn standing_merge(
    journal_root: &Path,
    source_id: &str,
) -> Result<Option<StandingMerge>, String> {
    let Some(ids) = read_retired_ids(journal_root)? else {
        return Ok(None);
    };
    let Some(entry) = ids.get(source_id).and_then(Value::as_object) else {
        return Ok(None);
    };
    let field = |key: &str| {
        entry
            .get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
    };
    // Only a merge this journal committed answers; an entry written from
    // any other source (marked `seeded`) is not proof that a merge stands.
    if field("state") != Some("merged") || entry.contains_key("seeded") {
        return Ok(None);
    }
    let (Some(target), Some(merge_id), Some(dir)) =
        (field("successor"), field("merge_id"), field("dir"))
    else {
        return Ok(None);
    };
    // The merged source's own directory, left behind or restored, means the
    // merge can't be taken as standing.
    let dir_path = contained_path(journal_root, &format!("entities/{dir}"))
        .map_err(|error| error.to_string())?;
    if path_lexists(&dir_path).map_err(|error| error.to_string())? {
        return Ok(None);
    }
    // A folder named by the id may hold another entity, which says nothing
    // about this one. It counts unless its identity names another id.
    if dir != source_id && !holds_another_entity(journal_root, source_id)? {
        return Ok(None);
    }
    // Nor does any folder hold an entity that answers to the id.
    let map = super::map::read_identity_map(journal_root).map_err(|error| error.to_string())?;
    if map.resolved.contains_key(source_id) {
        return Ok(None);
    }
    Ok(Some(StandingMerge {
        target: target.to_owned(),
        merge_id: merge_id.to_owned(),
    }))
}

enum EntityDirOwner {
    Absent,
    OtherEntity,
    SameOrUncertain(String),
}

fn inspect_entity_dir_owner(
    journal_root: &Path,
    identity_id: &str,
) -> Result<EntityDirOwner, String> {
    if !is_valid_dir_component(identity_id) {
        return Err(format!("invalid entity id '{identity_id}'"));
    }
    let folder = contained_path(journal_root, &format!("entities/{identity_id}"))
        .map_err(|error| error.to_string())?;
    if !path_lexists(&folder).map_err(|error| error.to_string())? {
        return Ok(EntityDirOwner::Absent);
    }
    let path = super::paths::identity_path(journal_root, identity_id)
        .map_err(|error| error.to_string())?;
    let text = match solstone_core_journal_io::read_optional_text(&path) {
        Ok(Some(text)) => text,
        Ok(None) => {
            return Ok(EntityDirOwner::SameOrUncertain(format!(
                "entity directory '{identity_id}' exists without a readable identity"
            )));
        }
        Err(error) => {
            return Ok(EntityDirOwner::SameOrUncertain(format!(
                "entity '{identity_id}' identity could not be read: {error}"
            )));
        }
    };
    let value = match serde_json::from_str::<Value>(&text) {
        Ok(value) => value,
        Err(error) => {
            return Ok(EntityDirOwner::SameOrUncertain(format!(
                "entity '{identity_id}' identity is malformed: {error}"
            )));
        }
    };
    let Some(found_id) = value
        .as_object()
        .and_then(|object| object.get("id"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    else {
        return Ok(EntityDirOwner::SameOrUncertain(format!(
            "entity directory '{identity_id}' exists without an explicit id"
        )));
    };
    if found_id == identity_id {
        return Ok(EntityDirOwner::SameOrUncertain(format!(
            "entity directory '{identity_id}' still holds '{identity_id}' while not live"
        )));
    }
    Ok(EntityDirOwner::OtherEntity)
}

/// Whether `entities/<id>` is absent, or holds an entity whose identity
/// names a different id. A folder whose identity is missing or can't be read
/// could be this entity, so it doesn't count as another.
fn holds_another_entity(journal_root: &Path, identity_id: &str) -> Result<bool, String> {
    Ok(!matches!(
        inspect_entity_dir_owner(journal_root, identity_id)?,
        EntityDirOwner::SameOrUncertain(_)
    ))
}

/// Confirmed entity merge lineage loaded once for refusal matching.
///
/// Anchored strictly in confirmed merge identities from `entities/retired.json`
/// and un-undone legacy rows in `logs/entity-merges.jsonl`. Fails closed on
/// pending merge recovery, damaged records or logs, corrupt/lingering source or
/// legacy-target directories, malformed `merge_undo` history, and merge cycles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfirmedMerges {
    edges: BTreeMap<String, String>,
}

impl ConfirmedMerges {
    /// Load confirmed merge edges once for a refusal check or candidate pass.
    pub fn load(journal_root: &Path) -> Result<Self, String> {
        if super::merge_rollback::entity_merge_recovery_pending(journal_root) {
            return Err("entity merge recovery is pending".to_owned());
        }
        let (recorded_merges, retired_keys, deleted_dirs) =
            read_retired_for_confirmed_merges(journal_root)?;
        let mut logged_merges = read_merge_log_strict(journal_root)?;
        logged_merges.retain(|source_id, _| {
            !retired_keys.contains(source_id) && !deleted_dirs.contains(source_id)
        });
        if recorded_merges.is_empty() && logged_merges.is_empty() {
            return Ok(Self::default());
        }
        let map = super::map::read_identity_map(journal_root).map_err(|error| error.to_string())?;
        let mut edges = BTreeMap::new();
        for (id, (dir, successor)) in recorded_merges {
            if map.resolved.contains_key(&id) {
                continue;
            }
            let dir_path = contained_path(journal_root, &format!("entities/{dir}"))
                .map_err(|error| error.to_string())?;
            if path_lexists(&dir_path).map_err(|error| error.to_string())? {
                return Err(format!(
                    "merged entity directory '{dir}' still exists while '{id}' is not live"
                ));
            }
            if dir != id {
                strict_folder_absent_or_other_entity(journal_root, &id)?;
            }
            edges.insert(id, successor);
        }
        let mut history_cache: BTreeMap<String, Vec<super::history::HistoryEvent>> =
            BTreeMap::new();
        for (source_id, (target_id, merge_id)) in logged_merges {
            if map.resolved.contains_key(&source_id) {
                continue;
            }
            strict_folder_absent_or_other_entity(journal_root, &source_id)?;
            if let Some(target_dir) = map.resolved.get(&target_id) {
                if !history_cache.contains_key(target_dir) {
                    let events = super::history::read_visible_history(journal_root, target_dir)
                        .map_err(|error| error.to_string())?;
                    history_cache.insert(target_dir.clone(), events);
                }
                let events = history_cache
                    .get(target_dir)
                    .expect("target history cached above");
                if legacy_merge_was_undone(events, &source_id, &target_id, merge_id.as_deref())? {
                    continue;
                }
            } else {
                strict_folder_absent_or_other_entity(journal_root, &target_id)?;
            }
            edges.insert(source_id, target_id);
        }
        Ok(Self { edges })
    }

    /// Follow confirmed merges from `id` to its current canonical entity id.
    /// Returns an error if the chain enters a cycle.
    pub fn canonical_id<'a>(&'a self, id: &'a str) -> Result<&'a str, String> {
        let mut current = id;
        let mut visited = BTreeSet::new();
        while let Some(next) = self.edges.get(current) {
            if !visited.insert(current) {
                return Err(format!(
                    "entity merge history contains a cycle involving '{current}'"
                ));
            }
            current = next.as_str();
        }
        Ok(current)
    }

    /// Ordered canonical pair for `(first, second)`, or `None` when both resolve
    /// to the same entity id.
    pub fn canonical_pair(
        &self,
        first: &str,
        second: &str,
    ) -> Result<Option<(String, String)>, String> {
        let left = self.canonical_id(first)?;
        let right = self.canonical_id(second)?;
        if left == right {
            return Ok(None);
        }
        Ok(Some(if left <= right {
            (left.to_owned(), right.to_owned())
        } else {
            (right.to_owned(), left.to_owned())
        }))
    }

    /// Whether `(first, second)` and `(left, right)` represent the same distinct
    /// pair of entities after following confirmed merges.
    pub fn pairs_match(
        &self,
        first: &str,
        second: &str,
        left: &str,
        right: &str,
    ) -> Result<bool, String> {
        let Some(wanted) = self.canonical_pair(first, second)? else {
            return Ok(false);
        };
        let Some(candidate) = self.canonical_pair(left, right)? else {
            return Ok(false);
        };
        Ok(wanted == candidate)
    }

    /// Build a set of canonical pairs for batch refusal matching.
    pub fn canonical_pair_set<'a>(
        &self,
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<BTreeSet<(String, String)>, String> {
        let mut set = BTreeSet::new();
        for (first, second) in pairs {
            if let Some(pair) = self.canonical_pair(first, second)? {
                set.insert(pair);
            }
        }
        Ok(set)
    }
}

fn is_valid_dir_component(value: &str) -> bool {
    !matches!(value, "" | "." | "..") && !value.contains(['/', '\\', '\0'])
}

type ConfirmedRetiredTables = (
    BTreeMap<String, (String, String)>,
    BTreeSet<String>,
    BTreeSet<String>,
);

fn read_retired_for_confirmed_merges(
    journal_root: &Path,
) -> Result<ConfirmedRetiredTables, String> {
    let Some(ids) = read_retired_ids(journal_root)? else {
        return Ok((BTreeMap::new(), BTreeSet::new(), BTreeSet::new()));
    };
    let mut recorded_merges = BTreeMap::new();
    let mut retired_keys = BTreeSet::new();
    let mut deleted_dirs = BTreeSet::new();
    for (id, entry) in ids {
        if id.is_empty() {
            return Err(damaged_record_detail("empty entity id"));
        }
        let Some(entry) = entry.as_object() else {
            return Err(damaged_record_detail("retired entry is not an object"));
        };
        let Some(state) = entry
            .get("state")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        else {
            return Err(damaged_record_detail("retired entry missing state"));
        };
        retired_keys.insert(id.clone());
        match state {
            "merged" => {
                if entry.contains_key("seeded") {
                    continue;
                }
                let Some(dir) = entry
                    .get("dir")
                    .and_then(Value::as_str)
                    .filter(|value| is_valid_dir_component(value))
                else {
                    return Err(damaged_record_detail("merged entry missing valid dir"));
                };
                let Some(successor) = entry
                    .get("successor")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                else {
                    return Err(damaged_record_detail("merged entry missing successor"));
                };
                recorded_merges.insert(id, (dir.to_owned(), successor.to_owned()));
            }
            "deleted" => {
                let dir = match entry.get("dir") {
                    Some(value) => value
                        .as_str()
                        .filter(|value| is_valid_dir_component(value))
                        .ok_or_else(|| damaged_record_detail("deleted entry has invalid dir"))?
                        .to_owned(),
                    None => {
                        if !is_valid_dir_component(&id) {
                            return Err(damaged_record_detail("deleted entry has invalid id"));
                        }
                        id
                    }
                };
                deleted_dirs.insert(dir);
            }
            _ => {}
        }
    }
    Ok((recorded_merges, retired_keys, deleted_dirs))
}

fn read_merge_log_strict(
    journal_root: &Path,
) -> Result<BTreeMap<String, (String, Option<String>)>, String> {
    let (parsed, malformed) = read_merge_log_parsed(journal_root)?;
    if let Some((line_number, _)) = malformed.first() {
        return Err(format!(
            "logs/entity-merges.jsonl:{line_number}: malformed merge log entry"
        ));
    }
    let mut latest = BTreeMap::new();
    for entry in parsed {
        if entry.row.target_id.is_empty() {
            return Err(format!(
                "logs/entity-merges.jsonl:{}: empty target_id",
                entry.line_number
            ));
        }
        if entry.invalid_merge_id {
            return Err(format!(
                "logs/entity-merges.jsonl:{}: invalid merge_id",
                entry.line_number
            ));
        }
        latest.insert(
            entry.row.source_id,
            (entry.row.target_id, entry.row.merge_id),
        );
    }
    Ok(latest)
}

fn strict_folder_absent_or_other_entity(
    journal_root: &Path,
    entity_id: &str,
) -> Result<(), String> {
    match inspect_entity_dir_owner(journal_root, entity_id)? {
        EntityDirOwner::Absent | EntityDirOwner::OtherEntity => Ok(()),
        EntityDirOwner::SameOrUncertain(reason) => Err(reason),
    }
}

fn strict_history_seq(event: &super::history::HistoryEvent) -> Result<i128, String> {
    match event.value().get("seq") {
        Some(Value::Number(number)) => number
            .as_i64()
            .map(i128::from)
            .or_else(|| number.as_u64().map(i128::from))
            .ok_or_else(|| "history event seq must be an integer".to_owned()),
        _ => Err("history event seq must be an integer".to_owned()),
    }
}

fn legacy_merge_was_undone(
    events: &[super::history::HistoryEvent],
    source_id: &str,
    target_id: &str,
    merge_id: Option<&str>,
) -> Result<bool, String> {
    if let Some(merge_id) = merge_id {
        let mut malformed: Option<String> = None;
        for event in events {
            let value = event.value();
            if value.get("kind").and_then(Value::as_str) != Some("merge_undo") {
                continue;
            }
            let Some(undo_of) = value
                .get("operation")
                .and_then(Value::as_object)
                .and_then(|operation| operation.get("undo_of"))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            else {
                malformed.get_or_insert_with(|| {
                    "merge_undo history event is missing a valid operation.undo_of".to_owned()
                });
                continue;
            };
            if undo_of == merge_id {
                return Ok(true);
            }
        }
        if let Some(error) = malformed {
            return Err(error);
        }
        return Ok(false);
    }

    let mut latest_match: Option<(i128, bool)> = None;
    for event in events {
        let value = event.value();
        let Some(kind) = value.get("kind").and_then(Value::as_str) else {
            continue;
        };
        if kind != "merge" && kind != "merge_undo" {
            continue;
        }
        let seq = strict_history_seq(event)?;
        let Some(operation) = value.get("operation").and_then(Value::as_object) else {
            return Err(format!("{kind} history event is missing operation object"));
        };
        let (Some(op_source), Some(op_target)) = (
            operation
                .get("source_id")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty()),
            operation
                .get("target_id")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty()),
        ) else {
            return Err(format!(
                "{kind} history event is missing operation source_id/target_id"
            ));
        };
        if op_source == source_id && op_target == target_id {
            let is_undo = kind == "merge_undo";
            if latest_match.is_none_or(|(prev_seq, _)| seq >= prev_seq) {
                latest_match = Some((seq, is_undo));
            }
        }
    }
    Ok(matches!(latest_match, Some((_, true))))
}

/// One line of the merge audit log, `logs/entity-merges.jsonl`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeLogRow {
    pub source_id: String,
    pub source_name: Option<String>,
    pub target_id: String,
    pub merge_id: Option<String>,
    pub suggestion_id: Option<String>,
    pub source_facet_ids: Vec<String>,
    /// Milliseconds since the epoch, when the line carries them.
    pub ts_ms: Option<i64>,
}

struct ParsedMergeLogRow {
    line_number: usize,
    row: MergeLogRow,
    invalid_merge_id: bool,
}

type ParsedMergeLog = (Vec<ParsedMergeLogRow>, Vec<(usize, String)>);

fn read_merge_log_parsed(journal_root: &Path) -> Result<ParsedMergeLog, String> {
    let path = contained_path(journal_root, "logs/entity-merges.jsonl")
        .map_err(|error| error.to_string())?;
    let Some(text) =
        solstone_core_journal_io::read_optional_text(&path).map_err(|error| error.to_string())?
    else {
        return Ok((Vec::new(), Vec::new()));
    };
    let mut rows = Vec::new();
    let mut malformed = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_number = index + 1;
        let Ok(Value::Object(record)) = serde_json::from_str::<Value>(line) else {
            malformed.push((line_number, line.to_owned()));
            continue;
        };
        match (
            record
                .get("source_id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty()),
            record.get("target_id").and_then(Value::as_str),
        ) {
            (Some(source), Some(target)) => {
                let (merge_id, invalid_merge_id) = match record.get("merge_id") {
                    None | Some(Value::Null) => (None, false),
                    Some(Value::String(value)) if !value.is_empty() => (Some(value.clone()), false),
                    Some(Value::String(value)) => (Some(value.clone()), true),
                    Some(_) => (None, true),
                };
                rows.push(ParsedMergeLogRow {
                    line_number,
                    row: MergeLogRow {
                        source_id: source.to_owned(),
                        source_name: record
                            .get("source_display_name")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                        target_id: target.to_owned(),
                        merge_id,
                        suggestion_id: record
                            .get("suggestion_id")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                        source_facet_ids: record
                            .get("source_facet_ids")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect(),
                        ts_ms: record.get("ts").and_then(Value::as_i64),
                    },
                    invalid_merge_id,
                });
            }
            _ => malformed.push((line_number, line.to_owned())),
        }
    }
    Ok((rows, malformed))
}

/// Every line of the merge audit log, and the lines that couldn't be read as
/// one (a caller must treat an id they mention as possibly merged). An absent
/// log has no lines; a log that exists but can't be read is an error, never
/// an empty log.
pub fn read_merge_log(journal_root: &Path) -> Result<(Vec<MergeLogRow>, Vec<String>), String> {
    let (parsed, malformed) = read_merge_log_parsed(journal_root)?;
    Ok((
        parsed.into_iter().map(|entry| entry.row).collect(),
        malformed.into_iter().map(|(_, line)| line).collect(),
    ))
}

/// Whether the record exists but can't be used; the detail is owner-readable.
pub fn retired_record_damage(journal_root: &Path) -> Option<String> {
    read_retired_entities(journal_root)
        .damage()
        .map(damaged_record_detail)
}

/// Record a merge. Called inside the merge transaction, after the rollback
/// has captured the file, so a failed merge restores it exactly.
pub(crate) fn record_merged_entity(
    journal_root: &Path,
    source_id: &str,
    entry: &MergedEntity,
) -> Result<(), String> {
    let path = retired_path(journal_root).ok_or("entities/retired.json path is invalid")?;
    let mut root = match solstone_core_journal_io::read_optional_text(&path) {
        Ok(Some(text)) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(root)) if matches!(root.get("ids"), Some(Value::Object(_))) => root,
            Ok(_) => return Err(damaged_record_detail("missing ids object")),
            Err(error) => return Err(damaged_record_detail(&error.to_string())),
        },
        Ok(None) => {
            let mut root = Map::new();
            root.insert("ids".to_owned(), Value::Object(Map::new()));
            root
        }
        Err(error) => return Err(damaged_record_detail(&error.to_string())),
    };
    let ids = root
        .get_mut("ids")
        .and_then(Value::as_object_mut)
        .expect("ids object checked above");
    if let Some(existing) = ids.get(source_id)
        && existing.get("state").and_then(Value::as_str) == Some("merged")
        && existing.get("successor").and_then(Value::as_str) != Some(entry.successor.as_str())
    {
        return Err(format!(
            "'{source_id}' is already recorded as merged into a different entity"
        ));
    }
    let mut value = json!({
        "state": "merged",
        "dir": entry.dir,
        "successor": entry.successor,
    });
    let object = value.as_object_mut().expect("json object");
    for (key, field) in [
        ("name", &entry.name),
        ("merge_id", &entry.merge_id),
        ("at", &entry.at),
    ] {
        if let Some(field) = field {
            object.insert(key.to_owned(), Value::String(field.clone()));
        }
    }
    ids.insert(source_id.to_owned(), value);
    write_json(
        &path,
        &Value::Object(root),
        JsonWriteOptions {
            mode: Some(0o600),
            indent: Some(2),
            sort_keys: false,
        },
    )
    .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::disallowed_methods)]

    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{
        EntityEdgeAlias, MergedEntity, RetiredEntities, entity_edge_aliases, parse_retired_entities,
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    fn journal() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "solstone-edge-aliases-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("entities")).unwrap();
        root
    }

    fn live(root: &Path, dir: &str, body: &str) {
        fs::create_dir_all(root.join("entities").join(dir)).unwrap();
        fs::write(root.join("entities").join(dir).join("entity.json"), body).unwrap();
    }

    fn person(root: &Path, dir: &str, name: &str) {
        live(root, dir, &format!(r#"{{"id":"{dir}","name":"{name}"}}"#));
    }

    fn record(root: &Path, body: &str) {
        fs::write(root.join("entities/retired.json"), body).unwrap();
    }

    fn log(root: &Path, merges: &[(&str, &str)]) {
        fs::create_dir_all(root.join("logs")).unwrap();
        let lines: String = merges
            .iter()
            .map(|(source, target)| {
                format!(r#"{{"source_id":"{source}","target_id":"{target}"}}"#) + "\n"
            })
            .collect();
        fs::write(root.join("logs/entity-merges.jsonl"), lines).unwrap();
    }

    fn pairs(root: &Path) -> Vec<(String, String)> {
        entity_edge_aliases(root)
            .into_iter()
            .map(|alias| (alias.raw, alias.canonical))
            .collect()
    }

    fn pair(raw: &str, canonical: &str) -> (String, String) {
        (raw.to_owned(), canonical.to_owned())
    }

    #[test]
    fn a_recorded_merge_aliases_its_id_and_directory_to_the_survivor() {
        let root = journal();
        person(&root, "solstone", "Solstone");
        record(
            &root,
            r#"{"ids":{"sunstone":{"state":"merged","dir":"sun_stone","successor":"solstone"}}}"#,
        );
        assert_eq!(
            entity_edge_aliases(&root),
            vec![
                EntityEdgeAlias {
                    raw: "sun_stone".to_owned(),
                    canonical: "solstone".to_owned(),
                    name: Some("Solstone".to_owned()),
                },
                EntityEdgeAlias {
                    raw: "sunstone".to_owned(),
                    canonical: "solstone".to_owned(),
                    name: Some("Solstone".to_owned()),
                },
            ]
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nothing_merged_gives_no_aliases() {
        let root = journal();
        person(&root, "solstone", "Solstone");
        assert!(entity_edge_aliases(&root).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_merged_id_that_is_live_again_keeps_its_own_connections() {
        let root = journal();
        person(&root, "jane_doe", "Jane Doe");
        person(&root, "jane", "Jane");
        log(&root, &[("jane", "jane_doe")]);
        assert!(pairs(&root).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_live_directory_that_can_not_be_read_or_lost_a_collision_is_not_aliased() {
        let root = journal();
        person(&root, "target", "Target");
        live(&root, "broken", "{nope");
        // Also claims the id `target`: one of the two directories loses the
        // collision, and both are still live directories.
        live(&root, "loser", r#"{"id":"target","name":"Loser"}"#);
        log(&root, &[("broken", "target"), ("loser", "target")]);
        assert!(pairs(&root).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn chains_end_at_the_first_live_entity_and_broken_chains_alias_nothing() {
        let root = journal();
        person(&root, "c", "C");
        log(
            &root,
            &[("a", "b"), ("b", "c"), ("x", "y"), ("p", "q"), ("q", "p")],
        );
        assert_eq!(pairs(&root), vec![pair("a", "c"), pair("b", "c")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_log_line_without_a_target_aliases_nothing_but_still_reserves_its_id() {
        let root = journal();
        log(&root, &[("sunstone", "")]);
        assert!(pairs(&root).is_empty());
        assert_eq!(
            super::merged_successor(&root, "sunstone"),
            Ok(Some(String::new()))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_delete_is_recorded_once_without_a_name_and_retires_the_id_and_its_directory() {
        let root = journal();
        person(&root, "live", "Live");
        super::record_deleted_entity(&root, "bob", "bob_dir").unwrap();
        super::record_deleted_entity(&root, "bob", "other").unwrap();
        let text = fs::read_to_string(root.join("entities/retired.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["ids"]["bob"]["state"], "deleted");
        assert_eq!(value["ids"]["bob"]["dir"], "bob_dir");
        assert!(value["ids"]["bob"].get("name").is_none());
        let deleted = Ok(Some(super::RetiredState::Deleted));
        assert_eq!(super::retired_state(&root, "bob"), deleted);
        assert_eq!(super::retired_state(&root, "bob_dir"), deleted);
        assert_eq!(super::retired_state(&root, "live"), Ok(None));
        // A deleted id that is live again keeps its identity.
        person(&root, "bob", "Bob again");
        assert_eq!(super::retired_state(&root, "bob"), Ok(None));
        // A deleted id is never a connection alias.
        assert!(pairs(&root).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_deleted_id_is_retired_even_when_another_entity_holds_a_directory_of_that_name() {
        let root = journal();
        // `robert` lives in directory `bob`; the deleted `bob` lived in `bob_old`.
        live(&root, "bob", r#"{"id":"robert","name":"Robert"}"#);
        super::record_deleted_entity(&root, "bob_id", "bob_old").unwrap();
        fs::write(
            root.join("entities/retired.json"),
            r#"{"ids":{"bob":{"state":"deleted","dir":"bob_old"}}}"#,
        )
        .unwrap();
        assert_eq!(
            super::retired_state(&root, "bob"),
            Ok(Some(super::RetiredState::Deleted))
        );
        assert_eq!(super::retired_state(&root, "robert"), Ok(None));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_tombstone_left_for_a_live_entity_retires_neither_its_id_nor_its_directory() {
        let root = journal();
        live(&root, "ann_dir", r#"{"id":"ann","name":"Ann"}"#);
        super::record_deleted_entity(&root, "ann", "ann_dir").unwrap();
        assert_eq!(super::retired_state(&root, "ann"), Ok(None));
        assert_eq!(super::retired_state(&root, "ann_dir"), Ok(None));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_newer_delete_replaces_an_older_merge_of_the_same_id() {
        let root = journal();
        record(
            &root,
            r#"{"ids":{"sam":{"state":"merged","dir":"sam","successor":"samuel"}}}"#,
        );
        super::record_deleted_entity(&root, "sam", "sam").unwrap();
        assert_eq!(
            super::retired_state(&root, "sam"),
            Ok(Some(super::RetiredState::Deleted))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_damaged_record_refuses_to_record_a_delete() {
        let root = journal();
        record(&root, "{nope");
        assert!(super::record_deleted_entity(&root, "bob", "bob").is_err());
        assert_eq!(
            fs::read_to_string(root.join("entities/retired.json")).unwrap(),
            "{nope"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_fresh_id_skips_every_way_an_id_can_be_taken() {
        let root = journal();
        assert_eq!(super::fresh_entity_id(&root, "bob").unwrap(), "bob");
        super::record_deleted_entity(&root, "bob", "bob").unwrap();
        // A directory, even one without a readable identity.
        fs::create_dir_all(root.join("entities/bob_2")).unwrap();
        // A merge recorded only in the merge log.
        log(&root, &[("bob_3", "someone")]);
        // A facet link folder, and a link's entity_id.
        fs::create_dir_all(root.join("facets/work/entities/bob_4")).unwrap();
        fs::write(
            root.join("facets/work/entities/x/entity.json"),
            r#"{"entity_id":"bob_5"}"#,
        )
        .unwrap_or_else(|_| {
            fs::create_dir_all(root.join("facets/work/entities/x")).unwrap();
            fs::write(
                root.join("facets/work/entities/x/entity.json"),
                r#"{"entity_id":"bob_5"}"#,
            )
            .unwrap();
        });
        assert_eq!(super::fresh_entity_id(&root, "bob").unwrap(), "bob_6");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_deleted_survivor_leaves_the_merged_id_unaliased() {
        let root = journal();
        log(&root, &[("sunstone", "solstone")]);
        assert!(pairs(&root).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_record_wins_and_the_latest_log_line_wins_over_earlier_ones() {
        let root = journal();
        person(&root, "b", "B");
        person(&root, "c", "C");
        person(&root, "d", "D");
        // `a` was merged into `b`, that was undone, and then `a` was merged into `c`.
        log(&root, &[("a", "b"), ("a", "c"), ("e", "b")]);
        record(
            &root,
            r#"{"ids":{"e":{"state":"merged","dir":"e","successor":"d"}}}"#,
        );
        assert_eq!(pairs(&root), vec![pair("a", "c"), pair("e", "d")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_deleted_record_entry_answers_for_its_id_over_an_older_logged_merge() {
        let root = journal();
        person(&root, "b", "B");
        // `a` was merged into `b` by an older build, the merge was undone, and
        // then `a` was deleted.
        log(&root, &[("a", "b")]);
        record(&root, r#"{"ids":{"a":{"state":"deleted","dir":"a"}}}"#);
        assert!(pairs(&root).is_empty());
        assert_eq!(super::merged_successor(&root, "a"), Ok(None));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_damaged_record_still_reads_merges_from_the_log() {
        let root = journal();
        person(&root, "solstone", "Solstone");
        log(&root, &[("sunstone", "solstone")]);
        record(&root, "{nope");
        assert_eq!(pairs(&root), vec![pair("sunstone", "solstone")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_survivor_id_claimed_by_two_directories_resolves_as_the_identity_map_does() {
        let root = journal();
        // `solstone/` falls back to its directory name; `sol_dir/` wrote the
        // id, so it owns `solstone` in the identity map.
        live(&root, "solstone", r#"{"name":"Solstone fallback"}"#);
        live(&root, "sol_dir", r#"{"id":"solstone","name":"Solstone"}"#);
        log(&root, &[("sunstone", "solstone")]);
        assert_eq!(pairs(&root), vec![pair("sunstone", "sol_dir")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_survivor_is_found_by_id_and_aliased_to_its_directory() {
        let root = journal();
        live(&root, "sol_dir", r#"{"id":"solstone","name":"Solstone"}"#);
        log(&root, &[("sunstone", "solstone")]);
        assert_eq!(pairs(&root), vec![pair("sunstone", "sol_dir")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn only_merged_entries_are_read_and_later_states_are_ignored() {
        let parsed = parse_retired_entities(
            r#"{"ids":{
                "sunstone":{"state":"merged","dir":"sunstone","successor":"solstone","name":"Sunstone"},
                "bob":{"state":"deleted","dir":"bob"},
                "half":{"state":"merged","dir":"half"},
                "odd":"not an object"
            }}"#,
        );
        let RetiredEntities::Loaded(entries) = parsed else {
            panic!("loaded");
        };
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries["sunstone"],
            MergedEntity {
                dir: "sunstone".to_owned(),
                successor: "solstone".to_owned(),
                name: Some("Sunstone".to_owned()),
                merge_id: None,
                at: None,
            }
        );
        assert!(matches!(
            parse_retired_entities("{nope"),
            RetiredEntities::Malformed(_)
        ));
        assert!(matches!(
            parse_retired_entities(r#"{"x":1}"#),
            RetiredEntities::Malformed(_)
        ));
    }

    #[test]
    fn hidden_participation_entity_ids_hides_deleted_and_non_admissible_and_restores_on_untrash() {
        let root = journal();
        live(
            &root,
            "owner",
            r#"{"id":"owner","name":"Will Sterling","type":"Person","is_principal":true}"#,
        );
        person(&root, "alice", "Alice");
        live(
            &root,
            "blocked_p",
            r#"{"id":"blocked_p","name":"Blocked","type":"Person","blocked":true}"#,
        );
        live(
            &root,
            "acme",
            r#"{"id":"acme","name":"Acme","type":"Company"}"#,
        );
        // Mark `trashed_p` as deleted in retired.json with no live directory.
        record(
            &root,
            r#"{"ids":{"trashed_p":{"state":"deleted","dir":"trashed_p_dir","name":"Trashed"}}}"#,
        );

        let hidden = super::hidden_participation_entity_ids(&root);
        assert!(hidden.contains("trashed_p"));
        assert!(hidden.contains("trashed_p_dir"));
        assert!(hidden.contains("owner"));
        assert!(hidden.contains("blocked_p"));
        assert!(hidden.contains("acme"));
        // Live unblocked Person stays visible.
        assert!(!hidden.contains("alice"));
        // Unretired absent historical IDs stay visible.
        assert!(!hidden.contains("anne"));
        assert!(!hidden.contains("other_will"));

        // Restoring `trashed_p` into live entities/ makes it visible immediately
        // even while retired.json still retains its historical entry.
        person(&root, "trashed_p", "Trashed");
        let restored = super::hidden_participation_entity_ids(&root);
        assert!(!restored.contains("trashed_p"));
        assert!(!restored.contains("trashed_p_dir"));
        fs::remove_dir_all(root).unwrap();
    }

    fn write_history_event(root: &Path, entity_dir: &str, filename: &str, body: &str) {
        let events = root
            .join("entities")
            .join(entity_dir)
            .join("history/events");
        fs::create_dir_all(&events).unwrap();
        fs::write(events.join(filename), body).unwrap();
    }

    #[test]
    fn confirmed_merges_handles_directions_chains_blocked_deleted_restored_and_namesakes() {
        let root = journal();
        person(&root, "alex_chen_lee", "Alex Chen Lee");
        person(&root, "alex_smith", "Alex Smith");
        person(&root, "alex_chen_2", "Alex Chen"); // Unrelated namesake
        live(
            &root,
            "blocked_surv",
            r#"{"id":"blocked_surv","name":"Blocked Survivor","type":"Person","blocked":true}"#,
        );
        live(
            &root,
            "blocked_live_src",
            r#"{"id":"blocked_live_src","name":"Blocked Live","type":"Person","blocked":true}"#,
        );
        record(
            &root,
            r#"{"ids":{
                "alex_c":{"state":"merged","dir":"alex_c","successor":"alex_chen"},
                "alex_chen":{"state":"merged","dir":"alex_chen","successor":"alex_chen_lee"},
                "alex":{"state":"merged","dir":"alex","successor":"alex_smith"},
                "prior_blocked":{"state":"merged","dir":"prior_blocked","successor":"blocked_surv"},
                "blocked_live_src":{"state":"merged","dir":"blocked_live_src","successor":"alex_chen_lee"},
                "del_src":{"state":"deleted","dir":"del_src"},
                "restored_del":{"state":"deleted","dir":"restored_del"},
                "merged_into_del":{"state":"merged","dir":"merged_into_del","successor":"del_surv"},
                "del_surv":{"state":"deleted","dir":"del_surv"}
            }}"#,
        );
        // Deleted record overrides older log line for del_src.
        log(&root, &[("del_src", "alex_chen_lee")]);
        // restored_del came back from Trash as live.
        person(&root, "restored_del", "Restored Deleted");

        let merges = super::ConfirmedMerges::load(&root).unwrap();
        // Either side, reversed pair, both sides merged, multi-hop.
        assert!(
            merges
                .pairs_match("alex_chen_lee", "alex_smith", "alex_c", "alex")
                .unwrap()
        );
        assert!(
            merges
                .pairs_match("alex_smith", "alex_chen_lee", "alex", "alex_chen")
                .unwrap()
        );
        assert_eq!(
            merges.canonical_pair("alex_c", "alex_chen_lee").unwrap(),
            None
        );
        // Blocked survivor still receives carried refusal; blocked live source is NOT merged away.
        assert!(
            merges
                .pairs_match("blocked_surv", "alex_smith", "prior_blocked", "alex")
                .unwrap()
        );
        assert_eq!(
            merges.canonical_id("blocked_live_src").unwrap(),
            "blocked_live_src"
        );
        assert!(
            !merges
                .pairs_match("alex_chen_lee", "alex_smith", "blocked_live_src", "alex")
                .unwrap()
        );
        // Deleted source and deleted+restored source keep their own ids.
        assert_eq!(merges.canonical_id("del_src").unwrap(), "del_src");
        assert!(
            !merges
                .pairs_match("alex_chen_lee", "alex_smith", "del_src", "alex")
                .unwrap()
        );
        assert_eq!(merges.canonical_id("restored_del").unwrap(), "restored_del");
        // Survivor deleted then restored from Trash still inherits prior merged source.
        assert!(
            merges
                .pairs_match("del_surv", "alex_smith", "merged_into_del", "alex")
                .unwrap()
        );
        person(&root, "del_surv", "Restored Survivor");
        let after_restore = super::ConfirmedMerges::load(&root).unwrap();
        assert!(
            after_restore
                .pairs_match("del_surv", "alex_smith", "merged_into_del", "alex")
                .unwrap()
        );
        // Unrelated namesake does NOT inherit refusal.
        assert!(
            !merges
                .pairs_match("alex_chen_2", "alex_smith", "alex_chen", "alex")
                .unwrap()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn confirmed_merges_fails_closed_on_cycles_and_damaged_history() {
        // Cycles: touching cycle fails closed; unrelated dead cycle does not break valid pair;
        // live-first loop (live_a -> b in log, then b -> live_a) is NOT a cycle.
        {
            let root = journal();
            person(&root, "alex_chen_lee", "Alex Chen Lee");
            person(&root, "alex", "Alex");
            person(&root, "live_a", "Live A");
            log(
                &root,
                &[
                    ("alex_chen", "alex_chen_lee"),
                    ("cyc_a", "cyc_b"),
                    ("cyc_b", "cyc_a"),
                    ("self_loop", "self_loop"),
                    ("live_a", "old_b"),
                    ("old_b", "live_a"),
                ],
            );
            let merges = super::ConfirmedMerges::load(&root).unwrap();
            assert!(
                merges
                    .pairs_match("alex_chen_lee", "alex", "alex_chen", "alex")
                    .unwrap()
            );
            assert!(merges.canonical_id("cyc_a").is_err());
            assert!(merges.canonical_id("self_loop").is_err());
            assert!(
                merges
                    .pairs_match("cyc_a", "alex", "alex_chen_lee", "alex")
                    .is_err()
            );
            assert_eq!(merges.canonical_id("old_b").unwrap(), "live_a");
            assert_eq!(merges.canonical_id("live_a").unwrap(), "live_a");
            fs::remove_dir_all(root).unwrap();
        }

        // Pending health/entity-merge-recovery fails closed.
        {
            let root = journal();
            fs::create_dir_all(root.join("health/entity-merge-recovery")).unwrap();
            assert!(super::ConfirmedMerges::load(&root).is_err());
            fs::remove_dir_all(root).unwrap();
        }

        // Damaged retired.json cases.
        for bad_retired in [
            "{not json",
            "[]",
            r#"{"other":1}"#,
            r#"{"ids":{"":{"state":"deleted","dir":"x"}}}"#,
            r#"{"ids":{"a":"not-object"}}"#,
            r#"{"ids":{"a":{"dir":"a"}}}"#,
            r#"{"ids":{"a":{"state":"merged","dir":"a"}}}"#,
            r#"{"ids":{"a":{"state":"merged","successor":"b"}}}"#,
            r#"{"ids":{"a":{"state":"merged","dir":"../a","successor":"b"}}}"#,
            r#"{"ids":{"a":{"state":"deleted","dir":"../a"}}}"#,
            r#"{"ids":{"../a":{"state":"deleted"}}}"#,
            r#"{"ids":{"a":{"state":"deleted","dir":""}}}"#,
        ] {
            let root = journal();
            record(&root, bad_retired);
            assert!(
                super::ConfirmedMerges::load(&root).is_err(),
                "expected error for retired.json={bad_retired}"
            );
            fs::remove_dir_all(root).unwrap();
        }

        // Damaged logs/entity-merges.jsonl cases.
        for bad_log in [
            "{broken\n",
            "\"not-object\"\n",
            "{\"source_id\":\"\",\"target_id\":\"b\"}\n",
            "{\"source_id\":\"a\",\"target_id\":\"\"}\n",
            "{\"source_id\":\"a\",\"target_id\":\"b\",\"merge_id\":\"\"}\n",
            "{\"source_id\":\"a\",\"target_id\":\"b\",\"merge_id\":42}\n",
        ] {
            let root = journal();
            fs::create_dir_all(root.join("logs")).unwrap();
            fs::write(root.join("logs/entity-merges.jsonl"), bad_log).unwrap();
            assert!(
                super::ConfirmedMerges::load(&root).is_err(),
                "expected error for log={bad_log}"
            );
            // Damaged legacy merge log must NOT disable normal unrelated identity actions.
            crate::save_entity_identity(
                &root,
                "unrelated",
                &serde_json::json!({"id":"unrelated","name":"Unrelated Person","type":"Person"}),
                None,
            )
            .unwrap();
            assert!(
                crate::read_identity_map(&root)
                    .unwrap()
                    .resolved
                    .contains_key("unrelated")
            );
            fs::remove_dir_all(root).unwrap();
        }

        // Lingering merged dir while source not live; corrupt source entity.json; corrupt legacy target.
        {
            let root = journal();
            person(&root, "target", "Target");
            record(
                &root,
                r#"{"ids":{"src":{"state":"merged","dir":"src_dir","successor":"target"}}}"#,
            );
            live(&root, "src_dir", "{broken");
            assert!(super::ConfirmedMerges::load(&root).is_err());
            fs::remove_dir_all(root).unwrap();
        }
        {
            let root = journal();
            person(&root, "target", "Target");
            log(&root, &[("src", "target")]);
            live(&root, "src", "{broken");
            assert!(super::ConfirmedMerges::load(&root).is_err());
            fs::remove_dir_all(root).unwrap();
        }
        {
            let root = journal();
            log(&root, &[("src", "corrupt_target")]);
            live(&root, "corrupt_target", "{broken");
            assert!(super::ConfirmedMerges::load(&root).is_err());
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn confirmed_merges_handles_legacy_undo_states_seeded_and_query_cost() {
        use super::super::test_counters::test_instrumentation as counters;

        // Fast path: no merges -> zero entities/ dir listings and zero history reads.
        {
            let root = journal();
            person(&root, "alex", "Alex");
            counters::reset_test_counters();
            let merges = super::ConfirmedMerges::load(&root).unwrap();
            assert_eq!(merges.canonical_id("alex").unwrap(), "alex");
            assert_eq!(counters::entities_dir_listing_count(), 0);
            assert_eq!(counters::total_visible_history_read_count(), 0);
            fs::remove_dir_all(root).unwrap();
        }

        // Legacy undo states A/B/C/D + seeded + single-pass query cost.
        {
            let root = journal();
            person(&root, "target", "Target");
            person(&root, "state_a", "State A"); // State A: undone & restored live
            fs::create_dir_all(root.join("logs")).unwrap();
            fs::write(
                root.join("logs/entity-merges.jsonl"),
                concat!(
                    "{\"source_id\":\"state_a\",\"target_id\":\"target\",\"merge_id\":\"em_a\"}\n",
                    "{\"source_id\":\"state_b\",\"target_id\":\"target\",\"merge_id\":\"em_b\"}\n",
                    "{\"source_id\":\"state_c\",\"target_id\":\"target\",\"merge_id\":\"em_c\"}\n",
                    "{\"source_id\":\"state_d\",\"target_id\":\"target\",\"merge_id\":\"em_d1\"}\n",
                    "{\"source_id\":\"state_d\",\"target_id\":\"target\",\"merge_id\":\"em_d2\"}\n",
                    "{\"source_id\":\"no_mid_undone\",\"target_id\":\"target\"}\n",
                    "{\"source_id\":\"seeded_src\",\"target_id\":\"target\",\"merge_id\":\"em_seed\"}\n",
                    "{\"source_id\":\"confirmed_legacy\",\"target_id\":\"target\",\"merge_id\":\"em_ok\"}\n",
                ),
            )
            .unwrap();
            record(
                &root,
                r#"{"ids":{
                    "state_c":{"state":"deleted","dir":"state_c"},
                    "seeded_src":{"state":"merged","dir":"seeded_src","successor":"target","merge_id":"em_seed","seeded":true}
                }}"#,
            );
            write_history_event(
                &root,
                "target",
                "00000000000000000001-vh_a.json",
                r#"{"seq":1,"kind":"merge_undo","operation":{"source_id":"state_b","target_id":"target","undo_of":"em_b"}}"#,
            );
            write_history_event(
                &root,
                "target",
                "00000000000000000002-vh_b.json",
                r#"{"seq":2,"kind":"merge_undo","operation":{"source_id":"state_d","target_id":"target","undo_of":"em_d1"}}"#,
            );
            write_history_event(
                &root,
                "target",
                "00000000000000000003-vh_c.json",
                r#"{"seq":3,"kind":"merge","operation":{"source_id":"no_mid_undone","target_id":"target"}}"#,
            );
            write_history_event(
                &root,
                "target",
                "00000000000000000004-vh_d.json",
                r#"{"seq":4,"kind":"merge_undo","operation":{"source_id":"no_mid_undone","target_id":"target","undo_of":"em_legacy"}}"#,
            );

            counters::reset_test_counters();
            let merges = super::ConfirmedMerges::load(&root).unwrap();
            assert_eq!(counters::entities_dir_listing_count(), 1);
            assert_eq!(counters::visible_history_read_count("target"), 1);

            // A/B/C/no_mid_undone/seeded do NOT resolve to target.
            assert_eq!(merges.canonical_id("state_a").unwrap(), "state_a");
            assert_eq!(merges.canonical_id("state_b").unwrap(), "state_b");
            assert_eq!(merges.canonical_id("state_c").unwrap(), "state_c");
            assert_eq!(
                merges.canonical_id("no_mid_undone").unwrap(),
                "no_mid_undone"
            );
            assert_eq!(merges.canonical_id("seeded_src").unwrap(), "seeded_src");
            // D (re-merged after undo) and confirmed_legacy DO resolve to target.
            assert_eq!(merges.canonical_id("state_d").unwrap(), "target");
            assert_eq!(merges.canonical_id("confirmed_legacy").unwrap(), "target");
            fs::remove_dir_all(root).unwrap();
        }

        // Malformed merge_undo (missing/empty undo_of) and boolean seq fail closed.
        {
            let root = journal();
            person(&root, "target", "Target");
            fs::create_dir_all(root.join("logs")).unwrap();
            fs::write(
                root.join("logs/entity-merges.jsonl"),
                "{\"source_id\":\"src\",\"target_id\":\"target\",\"merge_id\":\"em_1\"}\n",
            )
            .unwrap();
            write_history_event(
                &root,
                "target",
                "00000000000000000001-vh_bad.json",
                r#"{"seq":1,"kind":"merge_undo","operation":{"source_id":"src","target_id":"target","undo_of":""}}"#,
            );
            assert!(super::ConfirmedMerges::load(&root).is_err());
            fs::remove_dir_all(root).unwrap();
        }
        {
            let root = journal();
            person(&root, "target", "Target");
            log(&root, &[("src", "target")]);
            write_history_event(
                &root,
                "target",
                "00000000000000000001-vh_bool.json",
                r#"{"seq":true,"kind":"merge_undo","operation":{"source_id":"src","target_id":"target"}}"#,
            );
            assert!(super::ConfirmedMerges::load(&root).is_err());
            fs::remove_dir_all(root).unwrap();
        }
    }
}
