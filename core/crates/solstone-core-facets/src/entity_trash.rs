// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A person or topic in the trash: its entity folder and every facet link to
//! it, as one thing.
//!
//! The trash (`solstone-core-trash`) moves the files; this is the entity's side
//! of it. An entity is:
//!
//! - its folder, `entities/<dir>/`, with its identity, history and voice;
//! - every link folder `facets/<f>/entities/<folder>/` whose link names its id,
//!   with the notes kept there.
//!
//! Its hold is the facet and entity trust locks, so nothing writes an entity or
//! a link while it moves, and an entity merge that stopped part way is settled
//! first. Going, its id is kept in `entities/retired.json` before anything
//! moves, so no new entity takes it and inherits what still names it (labels,
//! corrections, speaker rows). The id stays kept after a recover: a recovered
//! entity is live again, and every reader checks live first.
//!
//! Its references:
//!
//! - **Ambiguities**: going, each row naming it is rewritten as a delete
//!   always rewrote it (the candidate stripped, a choice of it reopened), and
//!   what the rewrite took is kept with the item. Coming back, each row gets
//!   back only the fields that were taken, where nothing has replaced them.
//! - **Open duplicate suggestions** naming it are removed going, and not put
//!   back: discovery suggests the pair again once it returns. The owner's
//!   answers (dismissed, accepted) are kept.
//! - **Entity search** and any obsolete identity-map cache, notified and
//!   retired.
//! - **The search index**, told about every file that left or came back.
//!
//! What else names the id (labels, corrections, activity participation) is
//! left as it is: a reader shows an id with no entity as nobody, and once the
//! entity is back it points at it again.

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use solstone_core_entity::facet_links::LinkDirs;
use solstone_core_entity::{ChosenEntity, EntityLifecycleError, resolve_entity_dir};
use solstone_core_entity_matching::entity_slug;
use solstone_core_journal_io::MalformedPolicy;
use solstone_core_removals::{Action, Surface, Unit};
use solstone_core_retention::notify::IndexNotify;
use solstone_core_retention::receipt::RemovedPath;
use solstone_core_trash::{Change, Chosen, Hold, Item, Kind, State, TrashError};

// Every refusal is a small JSON object naming its `code`, with any fields the
// trash page needs to word it; the page never shows these strings.

/// The owner's own entity can't be deleted.
pub const PRINCIPAL: &str = r#"{"code":"principal"}"#;

/// The record that keeps deleted ids from being given out again couldn't be
/// written, so nothing moved.
pub const RECORD_DAMAGED: &str = r#"{"code":"record_damaged"}"#;

/// Another change to entities is under way, or an entity merge that stopped
/// part way couldn't be finished.
pub const BUSY: &str = r#"{"code":"busy"}"#;

/// The entity isn't in the journal.
pub const GONE: &str = r#"{"code":"gone"}"#;

/// The entity isn't the one the owner chose any more: another folder has its
/// id, or its folder has another. Nothing moves.
pub const CHANGED: &str = r#"{"code":"changed"}"#;

/// A facet link couldn't be read, so what the entity holds can't be told.
pub const LINK_UNREADABLE: &str = r#"{"code":"link_unreadable"}"#;

/// The ambiguity rows can't be read, so the rewrite a move makes there can't
/// be made or undone; nothing moves.
pub const AMBIGUITIES_UNREADABLE: &str = r#"{"code":"ambiguities_unreadable"}"#;

/// A recover waits: its id belongs to another entity in the journal now.
pub const TAKEN: &str = r#"{"code":"taken"}"#;

/// The code of a refusal from this kind: `principal`, `record_damaged`,
/// `busy`, `gone`, `changed`, `taken`, `waits_facets`, `link_unreadable`,
/// `ambiguities_unreadable`, or `failed`
/// for anything that isn't a refusal.
pub fn refusal_code(error: &TrashError) -> String {
    match error {
        TrashError::Missing(_) | TrashError::NotInTrash => "gone".to_owned(),
        TrashError::InFlight | TrashError::Unfinished(_) => "busy".to_owned(),
        TrashError::Held(words) => serde_json::from_str::<Value>(words)
            .ok()
            .and_then(|value| value.get("code").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or_else(|| "busy".to_owned()),
        TrashError::UnknownKind | TrashError::Io(_) => "failed".to_owned(),
    }
}

/// Where entity folders live.
const ENTITIES: &str = "entities";

/// What the ambiguity rewrite took, kept with the item under this name and a
/// number, one per detach run that took something.
const KEPT_AMBIGUITIES: &str = "ambiguities";

/// The most kept ambiguity records one item carries.
const KEPT_LIMIT: usize = 64;

/// What the page shows before a delete: the entity's type, how many facets
/// link it, and whether it has a voice.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct EntityPreview {
    #[serde(rename = "type")]
    pub entity_type: Option<String>,
    pub facets: usize,
    pub voice: bool,
    /// The entity is hidden.
    pub hidden: bool,
}

/// [`EntityPreview`] for `entity`, or why it can't be deleted.
pub fn preview<'a>(
    journal: &Path,
    entity: impl Into<ChosenEntity<'a>>,
) -> Result<EntityPreview, TrashError> {
    let entity = entity.into();
    let unreadable = |_| TrashError::Held(LINK_UNREADABLE.to_owned());
    let dir = resolve_entity_dir(journal, entity).map_err(not_chosen)?;
    let identity = solstone_core_entity::read_entity_identity(journal, &dir)
        .map_err(|error| unreadable(error.to_string()))?;
    let voice = solstone_core_entity::entity_voiceprints_path(journal, &dir)
        .is_ok_and(|path| path.is_file());
    Ok(EntityPreview {
        entity_type: identity.as_ref().and_then(|identity| {
            identity
                .value()
                .get("type")
                .and_then(Value::as_str)
                .map(str::to_owned)
        }),
        facets: link_paths(journal, entity.id).map_err(unreadable)?.len(),
        voice,
        hidden: identity
            .as_ref()
            .is_some_and(|identity| solstone_core_entity::entity_is_hidden(identity.value())),
    })
}

/// Why an entity the owner chose has no folder to take.
fn not_chosen(error: EntityLifecycleError) -> TrashError {
    match error {
        EntityLifecycleError::EntityNotFound { .. } => TrashError::Missing("entity".to_owned()),
        EntityLifecycleError::EntityChanged { .. } => TrashError::Held(CHANGED.to_owned()),
        _ => TrashError::Held(LINK_UNREADABLE.to_owned()),
    }
}

/// What the trash page shows of an entity in the trash.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct EntityTrashView {
    pub entity_type: Option<String>,
    /// The facet links it holds.
    pub facets: usize,
    /// Another entity of the same name is in the journal now; recovering this
    /// one puts it back beside that one.
    pub same_name: bool,
    /// The entity was hidden, and recovering it puts it back hidden.
    pub hidden: bool,
}

/// The names in the journal now, read once for every item a trash page shows:
/// the live entity ids holding each name key. Nothing is read until an item
/// asks.
#[derive(Default)]
pub struct LiveNames(std::cell::OnceCell<HashMap<String, Vec<String>>>);

impl LiveNames {
    /// Live entity ids whose name has `slug` as its key.
    fn with_slug(&self, journal: &Path, slug: &str) -> &[String] {
        self.0
            .get_or_init(|| live_ids_by_slug(journal))
            .get(slug)
            .map_or(&[], Vec::as_slice)
    }
}

/// [`EntityTrashView`] for an entity item. `live` is the names in the journal
/// now, read once (every identity in it) for as many items as share it: a
/// page makes one and passes it for each of its items.
pub fn trash_view(journal: &Path, item: &Item, live: &LiveNames) -> EntityTrashView {
    let identity = item_identity(journal, item);
    let entity_type = identity
        .as_ref()
        .and_then(|(_, value)| value.get("type").and_then(Value::as_str))
        .map(str::to_owned);
    let facets = item
        .paths
        .iter()
        .filter(|path| link_of(path).is_some())
        .count();
    let hidden = identity
        .as_ref()
        .is_some_and(|(_, value)| solstone_core_entity::entity_is_hidden(value));
    let own_id = identity.map(|(id, _)| id);
    let same_name = item
        .label
        .as_deref()
        .map(entity_slug)
        .filter(|slug| !slug.is_empty())
        .is_some_and(|slug| {
            live.with_slug(journal, &slug)
                .iter()
                .any(|id| Some(id) != own_id.as_ref())
        });
    EntityTrashView {
        entity_type,
        facets,
        same_name,
        hidden,
    }
}

/// Callback invoked after an entity detaches to the trash (`(journal_root, entity_id)`).
pub type EntityDetachedHook<'a> = &'a dyn Fn(&Path, &str);

/// The trash's kind for entities.
pub struct Entities<'a> {
    index: &'a dyn IndexNotify,
    on_detached: Option<EntityDetachedHook<'a>>,
    /// What a delete read under its hold, for as long as that hold lasts.
    /// Finding one id's folder reads every identity and finding its links reads
    /// every facet link; the trust locks its hold keeps mean one read of each
    /// stands for every check under that hold.
    held: Held,
    /// The id each folder was chosen for, so a move takes that entity or
    /// nothing. A set that a stop interrupted is finished without it.
    chosen: std::cell::RefCell<HashMap<String, String>>,
}

struct HeldDelete {
    entities: Option<solstone_core_entity::EntityIdentityMap>,
    links: Option<(String, Vec<String>)>,
}

type Held = std::cell::RefCell<Option<HeldDelete>>;

impl<'a> Entities<'a> {
    pub fn new(index: &'a dyn IndexNotify) -> Self {
        Self {
            index,
            on_detached: None,
            held: Held::default(),
            chosen: std::cell::RefCell::default(),
        }
    }

    /// Register an additional reference-cleanup hook called after an entity
    /// detaches to the trash (for example, pruning speaker review candidates
    /// and discovery caches owned by higher crates). It runs under the
    /// delete's hold, before post-change entity notifications fire: it must
    /// not create, move or remove an entity's folder.
    #[must_use]
    pub fn with_on_detached(mut self, hook: EntityDetachedHook<'a>) -> Self {
        self.on_detached = Some(hook);
        self
    }

    /// The folder entity `id` resolves to: from what its delete's hold read,
    /// while one is kept, else from a read of the journal's entities.
    fn winner(&self, journal: &Path, id: &str) -> Result<Option<String>, String> {
        match self
            .held
            .borrow()
            .as_ref()
            .and_then(|held| held.entities.as_ref())
        {
            Some(held) => Ok(held.resolved.get(id).cloned()),
            None => winner(journal, id),
        }
    }

    /// Every link folder naming `id`: from what its delete's hold read when it
    /// checked `id`, else from a read of every facet's links.
    fn links(&self, journal: &Path, id: &str) -> Result<Vec<String>, String> {
        if let Some(held) = self.held.borrow().as_ref()
            && let Some((held_id, paths)) = held.links.as_ref()
            && held_id == id
        {
            return Ok(paths.clone());
        }
        link_paths(journal, id)
    }

    /// What deleting `entity` takes, as the trash is given it.
    fn choose_one(
        &self,
        journal: &Path,
        entity: ChosenEntity<'_>,
        resolved: &HashMap<String, String>,
        links: &dyn Fn(&str) -> Result<Vec<String>, String>,
    ) -> Result<Chosen, TrashError> {
        let unreadable = |_| TrashError::Held(LINK_UNREADABLE.to_owned());
        let dir = entity.dir_in(journal, resolved).map_err(not_chosen)?;
        let label = entity_name(journal, &dir).map_err(unreadable)?;
        let mut paths = vec![entity_rel(&dir)];
        paths.extend(links(entity.id).map_err(unreadable)?);
        self.chosen.borrow_mut().insert(dir, entity.id.to_owned());
        Ok(Chosen {
            unit: Unit::Entity,
            paths,
            label,
        })
    }

    /// What deleting each of `entities` takes, or why it can't be deleted, from
    /// one read of the journal's entities and one read of its facet links:
    /// finding one entity's folder or links reads them all, so a set finds them
    /// together. Each move still checks its own entity and links under its hold.
    pub fn choose(
        &self,
        journal: &Path,
        entities: &[ChosenEntity<'_>],
    ) -> Vec<Result<Chosen, TrashError>> {
        if entities.is_empty() {
            return Vec::new();
        }
        let map = solstone_core_entity::read_identity_map(journal);
        let links = std::cell::OnceCell::new();
        entities
            .iter()
            .map(|entity| {
                let map = map
                    .as_ref()
                    .map_err(|_| TrashError::Held(LINK_UNREADABLE.to_owned()))?;
                self.choose_one(journal, *entity, &map.resolved, &|id| {
                    links
                        .get_or_init(|| all_link_paths(journal))
                        .as_ref()
                        .map(|by_entity| by_entity.get(id).cloned().unwrap_or_default())
                        .map_err(Clone::clone)
                })
            })
            .collect()
    }

    /// Move `entity` to the trash, as the owner's `action` from `surface`.
    pub fn trash<'e>(
        &self,
        journal: &Path,
        entity: impl Into<ChosenEntity<'e>>,
        action: Action,
        surface: Surface,
    ) -> Result<Item, TrashError> {
        let map = solstone_core_entity::read_identity_map(journal)
            .map_err(|_| TrashError::Held(LINK_UNREADABLE.to_owned()))?;
        let chosen = self.choose_one(journal, entity.into(), &map.resolved, &|id| {
            link_paths(journal, id)
        })?;
        solstone_core_trash::detach_labelled(
            journal,
            self,
            chosen.unit,
            action,
            surface,
            chosen.paths,
            chosen.label,
        )
    }
}

/// The trust locks, held for the length of a move.
struct EntityHold<'h> {
    held: &'h Held,
    _facet: solstone_core_entity::FacetTrustLock,
    _entity: solstone_core_entity::EntityTrustLock,
}

impl Drop for EntityHold<'_> {
    fn drop(&mut self) {
        // What was read under the locks is good only while they are kept.
        self.held.take();
    }
}

impl Hold for EntityHold<'_> {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

impl Kind for Entities<'_> {
    fn handles(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Entity)
    }

    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        let facet =
            solstone_core_entity::hold_facet_trust_lock(journal).map_err(|_| BUSY.to_owned())?;
        let entity =
            solstone_core_entity::hold_entity_trust_lock(journal).map_err(|_| BUSY.to_owned())?;
        // A merge that stopped part way may put back this entity, or the
        // owner's mark, so it is settled before anything is judged.
        if solstone_core_entity::recover_interrupted_entity_merge(journal).is_err() {
            return Err(BUSY.to_owned());
        }
        // The move rewrites ambiguity rows after its files have moved; rows
        // that can't be read would stop it there, so it doesn't start.
        if solstone_core_entity::read_ambiguities(journal, MalformedPolicy::Raise).is_err() {
            return Err(AMBIGUITIES_UNREADABLE.to_owned());
        }
        let hold = EntityHold {
            held: &self.held,
            _facet: facet,
            _entity: entity,
        };
        if item.state == State::Detaching {
            // Read after the merge above is settled. Entities that can't be
            // read leave `entities: None`, and each check reads for itself.
            *self.held.borrow_mut() = Some(HeldDelete {
                entities: solstone_core_entity::read_identity_map(journal).ok(),
                links: None,
            });
            let links = hold_going(journal, item, &self.chosen.borrow(), &|id| {
                self.winner(journal, id)
            })?;
            if let Some(held) = self.held.borrow_mut().as_mut() {
                held.links = links;
            }
        } else {
            hold_returning(journal, item)?;
        }
        Ok(Box::new(hold))
    }

    fn current_paths(
        &self,
        journal: &Path,
        _unit: &Unit,
        chosen: &[String],
    ) -> Option<Vec<String>> {
        // Only answer under a delete's hold. A set also asks before the hold
        // for kinds whose hold leases per-path targets; this kind locks the
        // whole store and only names its folder from `chosen[0]`, and
        // `detach_as` asks again right after the hold is taken. Answering
        // unheld would scan every entity and link an extra time per entity and
        // hide an unreadable link behind an empty path list before the hold
        // could refuse it.
        if self.held.borrow().is_none() {
            return None;
        }
        // The entity is the one whose folder was chosen, as it is now.
        let dir = chosen.first().and_then(|path| entity_dir_of(path))?;
        let Ok(Some(identity)) = solstone_core_entity::read_entity_identity(journal, dir) else {
            return Some(Vec::new());
        };
        let id = identity.entity_id().to_owned();
        match self.winner(journal, &id) {
            Ok(Some(live)) if live == dir => {}
            _ => return Some(Vec::new()),
        }
        let Ok(links) = self.links(journal, &id) else {
            return Some(Vec::new());
        };
        let mut paths = vec![entity_rel(dir)];
        paths.extend(links);
        Some(paths)
    }

    fn present(&self, journal: &Path, path: &str) -> bool {
        if let Some(dir) = entity_dir_of(path) {
            // An identity that can't be placed is no entity; one whose presence
            // can't be read counts as there, so it is never taken for gone.
            return solstone_core_entity::entity_identity_path(journal, dir).is_ok_and(
                |identity| solstone_core_journal_io::path_lexists(&identity).unwrap_or(true),
            );
        }
        link_of(path).is_some() && journal.join(path).is_dir()
    }

    fn returns(&self, journal: &Path, _item: &Item, path: &str) -> bool {
        // A link comes back only to a facet still in the journal.
        match link_of(path) {
            // Asked of the declaration's file, not its reading: a declaration
            // that can't be read, or was set aside, is still a facet's.
            Some((facet, _)) => !matches!(crate::facet_declaration_entry(journal, facet), Ok(None)),
            None => true,
        }
    }

    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        files: &[String],
    ) -> Result<(), String> {
        let (id, _) = item_identity(journal, item)
            .ok_or_else(|| format!("trash item {}: its entity can't be read", item.id))?;
        match change {
            Change::Detached => {
                // Asked before its own rows go: what's left of them may no
                // longer have an answer.
                let named = solstone_core_entity::review_names_entity(journal, &id);
                solstone_core_entity::remove_entity_ambiguity_references_keeping(
                    journal,
                    &id,
                    &mut |records| keep_ambiguities(journal, &item.id, records),
                )
                .map_err(|error| format!("its ambiguities weren't rewritten: {error}"))?;
                // Open duplicate suggestions naming it go; answered ones stay.
                // Nothing is kept to put back: once it returns, discovery
                // finds the pair again. The duplicate review leaves out a pair
                // whose entity is gone, so a failure here hides nothing.
                if let Err(error) =
                    solstone_core_entity::remove_open_merge_candidates_for(journal, &id)
                {
                    log::warn!("trash: {id}'s open duplicate suggestions weren't removed: {error}");
                }
                if named {
                    look_again(journal, &id);
                }
                if let Some(hook) = self.on_detached {
                    hook(journal, &id);
                }
                solstone_core_entity::notify_entity_change(journal)
                    .map_err(|error| format!("the entity map wasn't rewritten: {error}"))?;
                let removed: Vec<RemovedPath> =
                    files.iter().cloned().map(RemovedPath::confirmed).collect();
                self.index
                    .paths_removed(&removed)
                    .map_err(|error| format!("search was not updated: {}", error.reason))?;
                queue_moved_links_detections(journal, files)
            }
            Change::Attached => {
                solstone_core_entity::faceprints::prune_unavailable_segments(journal, &id)?;
                // Voices drawn from recordings removed while it waited go too.
                if let Err(error) =
                    solstone_core_entity::prune_removed_recording_voiceprints(journal, Some(&id))
                {
                    log::warn!(
                        "trash: {id}'s voices weren't checked for removed recordings: {error}"
                    );
                }
                self.index
                    .paths_returned(files)
                    .map_err(|error| format!("search was not updated: {}", error.reason))?;
                solstone_core_entity::notify_entity_change(journal)
                    .map_err(|error| format!("the entity map wasn't rewritten: {error}"))?;
                let kept = kept_ambiguities(journal, &item.id)?;
                solstone_core_entity::restore_entity_ambiguity_references(journal, &id, &kept)
                    .map_err(|error| format!("its ambiguities weren't put back: {error}"))?;
                if solstone_core_entity::review_names_entity(journal, &id) {
                    look_again(journal, &id);
                }
                queue_moved_links_detections(journal, files)
            }
        }
    }

    fn prepare_erase(&self, journal: &Path, _item: &Item) -> Result<(), String> {
        let entities = solstone_core_journal_io::contained_path(journal, ENTITIES)
            .map_err(|error| format!("the obsolete identity cache couldn't be checked: {error}"))?;
        let present =
            solstone_core_journal_io::path_lexists(&entities.join(".identity-map-cache.json"))
                .map_err(|error| {
                    format!("the obsolete identity cache couldn't be checked: {error}")
                })?;
        if !present {
            return Ok(());
        }
        let _entity = solstone_core_entity::try_hold_entity_trust_lock(
            journal,
            std::time::Duration::from_millis(250),
        )
        .map_err(|error| format!("the entity trust lock couldn't be taken: {error}"))?;
        solstone_core_entity::retire_obsolete_identity_map_cache(journal)
            .map_err(|error| format!("the obsolete identity cache wasn't removed: {error}"))
    }

    fn erasing(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let Some((id, _)) = held_identity(journal, item) else {
            return Ok(());
        };
        solstone_core_entity::linkedin::forget_person(journal, &id)
            .map_err(|error| format!("what was said about its connections stayed: {error}"))
    }
}

/// Set aside or reopen what asks about an entity that came or went. Its files
/// have moved by now, so a failure is noted and the daily look tries again.
fn look_again(journal: &Path, id: &str) {
    if let Err(error) = solstone_core_entity::refresh_entity_review_policy(journal) {
        log::warn!("trash: questions about {id} weren't looked at again: {error}");
    }
}

/// Queue the detections of each facet whose link moved: a hidden entity's
/// name is hidden in a facet only while its link is there, so its detections
/// there come back while it's in the trash and go again when it returns.
fn queue_moved_links_detections(journal: &Path, files: &[String]) -> Result<(), String> {
    // `files` names each moved file, so a link's files sit below its folder.
    let mut facets: Vec<&str> = files
        .iter()
        .filter_map(|path| {
            let mut parts = path.split('/');
            match (parts.next(), parts.next(), parts.next(), parts.next()) {
                (Some("facets"), Some(facet), Some("entities"), Some(folder))
                    if !facet.is_empty() && !folder.is_empty() =>
                {
                    Some(facet)
                }
                _ => None,
            }
        })
        .collect();
    facets.sort_unstable();
    facets.dedup();
    for facet in facets {
        if !crate::queue_facet_detections(journal, facet) {
            return Err(format!(
                "search was not updated: the detections of '{facet}' weren't queued"
            ));
        }
    }
    Ok(())
}

/// Going: refuse the owner's own entity, one that isn't who was `chosen` in
/// its folder any more, and a link that can't be read, then
/// keep the id before anything moves. Returns the live entity's id and verified
/// link paths so `current_paths` under the same hold can reuse them.
fn hold_going(
    journal: &Path,
    item: &Item,
    chosen: &HashMap<String, String>,
    winner: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<Option<(String, Vec<String>)>, String> {
    let Some(dir) = item.paths.first().and_then(|path| entity_dir_of(path)) else {
        return Err(GONE.to_owned());
    };
    let live =
        solstone_core_entity::read_entity_identity(journal, dir).map_err(|_| BUSY.to_owned())?;
    let (id, dir, links) = match live {
        Some(identity) => {
            let principal = identity.value().get("is_principal").is_some_and(truthy)
                || identity.had_stray_principal_flag();
            if principal {
                return Err(PRINCIPAL.to_owned());
            }
            let id = identity.entity_id().to_owned();
            let is_live = matches!(winner(&id), Ok(Some(live)) if live == dir);
            match chosen.get(dir) {
                Some(chosen) if !is_live || *chosen != id => return Err(CHANGED.to_owned()),
                // A folder that lost its id to another isn't the entity:
                // nothing is kept, and the move finds nothing to take.
                None if !is_live => return Ok(None),
                _ => {}
            }
            let links = link_paths(journal, &id).map_err(|_| LINK_UNREADABLE.to_owned())?;
            (id, dir.to_owned(), Some(links))
        }
        // Already moved, by a detach a stop interrupted: the id was kept then.
        None => match held_identity(journal, item) {
            Some((id, _)) => (id, dir.to_owned(), None),
            None => return Ok(None),
        },
    };
    solstone_core_entity::record_deleted_entity(journal, &id, &dir)
        .map_err(|_| RECORD_DAMAGED.to_owned())?;
    Ok(links.map(|paths| (id, paths)))
}

/// Coming back: refuse while its id belongs to another live entity, or while a
/// facet one of its links needs is in the trash itself.
fn hold_returning(journal: &Path, item: &Item) -> Result<(), String> {
    let Some(dir) = item.paths.first().and_then(|path| entity_dir_of(path)) else {
        return Err(GONE.to_owned());
    };
    // Its own identity, from the copy it holds: a different entity sitting in
    // its folder now is never taken for it. Once its files are back (a
    // recovery that stopped after the move) the copy in the journal is its own.
    let Some((id, _)) = held_identity(journal, item).or_else(|| {
        (item.state == solstone_core_trash::State::Attaching)
            .then(|| item_identity(journal, item))
            .flatten()
    }) else {
        // A stopped recovery whose files have all left the trash has nothing
        // left to move: let it finish rather than wait for good.
        if item.state == solstone_core_trash::State::Attaching {
            return Ok(());
        }
        return Err(GONE.to_owned());
    };
    match winner(journal, &id) {
        Ok(Some(live)) if live != dir => return Err(TAKEN.to_owned()),
        Ok(_) => {}
        Err(_) => return Err(BUSY.to_owned()),
    }
    // Each facet a link needs that waits in the trash, by its own item.
    let mut waiting: Vec<(String, String)> = Vec::new();
    for path in &item.paths {
        let Some((facet, _)) = link_of(path) else {
            continue;
        };
        let holders = solstone_core_trash::holders(journal, &format!("facets/{facet}"), &item.id)
            .map_err(|_| BUSY.to_owned())?;
        if let Some(holder) = holders.into_iter().next()
            && !waiting.iter().any(|(held, _)| held == facet)
        {
            waiting.push((facet.to_owned(), holder));
        }
    }
    let Some((facet, holder)) = waiting.first() else {
        return Ok(());
    };
    let title = solstone_core_trash::item(journal, holder)
        .ok()
        .flatten()
        .and_then(|holder| holder.label)
        .unwrap_or_else(|| facet.clone());
    Err(serde_json::json!({
        "code": "waits_facets",
        "title": title,
        "others": waiting.len() - 1,
    })
    .to_string())
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Bool(flag) => *flag,
        Value::Null => false,
        Value::Number(number) => number.as_f64().is_some_and(|number| number != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(fields) => !fields.is_empty(),
    }
}

fn entity_rel(dir: &str) -> String {
    format!("{ENTITIES}/{dir}")
}

/// The entity folder `path` is, if it is one.
fn entity_dir_of(path: &str) -> Option<&str> {
    let dir = path.strip_prefix("entities/")?;
    (!dir.is_empty() && !dir.contains('/') && dir != "." && dir != "..").then_some(dir)
}

/// The facet and folder a link path is, if it is one.
fn link_of(path: &str) -> Option<(&str, &str)> {
    let rest = path.strip_prefix("facets/")?;
    let (facet, rest) = rest.split_once('/')?;
    let folder = rest.strip_prefix("entities/")?;
    (!facet.is_empty() && !folder.is_empty() && !folder.contains('/')).then_some((facet, folder))
}

/// The folder a live entity id resolves to. One call reads every identity in
/// the journal: never once per item of a list.
fn winner(journal: &Path, entity_id: &str) -> Result<Option<String>, String> {
    let map =
        solstone_core_entity::read_identity_map(journal).map_err(|error| error.to_string())?;
    Ok(map.resolved.get(entity_id).cloned())
}

/// The name of the entity in folder `dir`, if it has one.
fn entity_name(journal: &Path, dir: &str) -> Result<Option<String>, String> {
    Ok(solstone_core_entity::read_entity_identity(journal, dir)
        .map_err(|error| error.to_string())?
        .and_then(|identity| {
            identity
                .value()
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        }))
}

/// Every link folder naming `entity_id`, in every facet. A link that can't be
/// read is an error, never an absence.
fn link_paths(journal: &Path, entity_id: &str) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    for facet in crate::list_facet_directories(journal).map_err(|error| error.to_string())? {
        let dirs = LinkDirs::for_facet(journal, &facet);
        for link in dirs
            .folders_for_strict(entity_id)
            .map_err(|error| error.to_string())?
        {
            paths.push(dirs.folder_rel(&link.dir));
        }
    }
    Ok(paths)
}

/// Every link folder in every facet, grouped by the entity id it names.
/// Matches [`link_paths`] in order (facet by facet, each entity's own-named
/// folder first in a facet, then name order) and in strictness: a link that
/// can't be read anywhere fails the read, never reads as an absence.
fn all_link_paths(journal: &Path) -> Result<HashMap<String, Vec<String>>, String> {
    let mut by_entity: HashMap<String, Vec<String>> = HashMap::new();
    for facet in crate::list_facet_directories(journal).map_err(|error| error.to_string())? {
        let dirs = LinkDirs::for_facet(journal, &facet);
        let mut in_facet: HashMap<String, Vec<String>> = HashMap::new();
        for dir in dirs.link_folders().map_err(|error| error.to_string())? {
            if let Some(link) = dirs.read_link(&dir).map_err(|error| error.to_string())? {
                in_facet.entry(link.entity_id).or_default().push(link.dir);
            }
        }
        for (entity_id, mut folders) in in_facet {
            folders.sort_by_key(|dir| *dir != entity_id);
            by_entity
                .entry(entity_id)
                .or_default()
                .extend(folders.into_iter().map(|dir| dirs.folder_rel(&dir)));
        }
    }
    Ok(by_entity)
}

/// Every live entity id under its name's key, from one read of the entities.
/// Entities that can't be listed are no names at all, as a failed lookup was.
fn live_ids_by_slug(journal: &Path) -> HashMap<String, Vec<String>> {
    let mut ids: HashMap<String, Vec<String>> = HashMap::new();
    let Ok((_, live)) =
        solstone_core_entity::every_journal_entity_with_resolved_identities(journal)
    else {
        return ids;
    };
    for (id, (_, identity)) in live {
        if let Some(name) = identity.get("name").and_then(Value::as_str) {
            ids.entry(entity_slug(name)).or_default().push(id);
        }
    }
    ids
}

/// The item's entity id and identity: from its folder in the journal, or the
/// copy in the trash.
fn item_identity(journal: &Path, item: &Item) -> Option<(String, Value)> {
    let dir = item.paths.first().and_then(|path| entity_dir_of(path))?;
    if let Ok(Some(identity)) = solstone_core_entity::read_entity_identity(journal, dir) {
        return Some((identity.entity_id().to_owned(), identity.value().clone()));
    }
    held_identity(journal, item)
}

/// The identity the item holds in the trash.
fn held_identity(journal: &Path, item: &Item) -> Option<(String, Value)> {
    let first = item.paths.first()?;
    let dir = entity_dir_of(first)?;
    // The item's files sit at their journal names below this root.
    let held = solstone_core_trash::held_file(journal, &item.id, first).ok()?;
    let root = held.parent()?.parent()?;
    let identity = solstone_core_entity::entity_identity_path(root, dir).ok()?;
    let value: Value = serde_json::from_slice(&std::fs::read(identity).ok()?).ok()?;
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or(dir)
        .to_owned();
    Some((id, value))
}

/// Keep what one rewrite took, under the next free name: a detach a stop
/// interrupted keeps again what it takes then, and putting back is safe to
/// repeat, so a record kept twice does no harm.
fn keep_ambiguities(journal: &Path, item: &str, records: &[Value]) -> Result<(), String> {
    let bytes = serde_json::to_vec(records).map_err(|error| error.to_string())?;
    for number in 0..KEPT_LIMIT {
        let name = format!("{KEPT_AMBIGUITIES}-{number}.json");
        if solstone_core_trash::kept(journal, item, &name)
            .map_err(|error| error.to_string())?
            .is_none()
        {
            return solstone_core_trash::keep(journal, item, &name, &bytes)
                .map_err(|error| error.to_string());
        }
    }
    Err(format!(
        "trash item {item}: too many ambiguity records kept"
    ))
}

/// Every ambiguity record the item kept.
fn kept_ambiguities(journal: &Path, item: &str) -> Result<Vec<Value>, String> {
    let mut all = Vec::new();
    for number in 0..KEPT_LIMIT {
        let name = format!("{KEPT_AMBIGUITIES}-{number}.json");
        let Some(bytes) =
            solstone_core_trash::kept(journal, item, &name).map_err(|error| error.to_string())?
        else {
            break;
        };
        let records: Vec<Value> = serde_json::from_slice(&bytes)
            .map_err(|error| format!("trash item {item}: {name} can't be read: {error}"))?;
        all.extend(records);
    }
    Ok(all)
}

#[cfg(test)]
#[path = "entity_trash_tests.rs"]
mod tests;
