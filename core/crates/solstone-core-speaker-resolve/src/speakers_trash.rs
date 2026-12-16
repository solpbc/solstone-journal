// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A speakers wipe in the trash: every voice file the journal keeps
//! ([`crate::artifact_wipe::wipe_paths`]), moved as one item.
//!
//! The trash (`solstone-core-trash`) moves the files; this is the wipe's side
//! of it.
//!
//! - **Hold:** the journal's whole-segment lease first, then the entity trust
//!   lock. The lease holds admission and the location lock, so a recording's
//!   trash and location uploads wait while a wipe moves, or comes back. Each
//!   file then takes its own lock as it moves, where its home is still there:
//!   a recording's segment lock, or the file's own lock beside it. Where the
//!   home is gone nothing is locked and nothing is created.
//! - **Recover** refuses while a home of its files waits in the trash (a
//!   recording, an import, a person), naming what to recover first. A home gone
//!   for good keeps its files with the item, and they go when it does; the
//!   recover records them erased.
//! - **References:** search is told what left and came back, and the discovery
//!   groups, a cache of pointers into the wiped embeddings, are cleared both
//!   ways so they're built again from what is there.
//!
//! People and recordings already in the trash keep their voice files: a wipe
//! reaches only what is in the journal.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_journal_io::{FileLock, LockOptions, hold_lock};
use solstone_core_removals::{Action, Surface, Unit};
use solstone_core_retention::door::SegmentHold;
use solstone_core_retention::notify::IndexNotify;
use solstone_core_retention::receipt::{RemovedPath, Target};
pub use solstone_core_trash::TrashError;
use solstone_core_trash::{Change, Hold, Item, Kind, State};

use crate::artifact_wipe::{WipeReport, report, wipe_paths};

/// A hold's refusal as the trash page reads it: a compact JSON object whose
/// `code` the page puts in its own words.
fn refusal(fields: Value) -> String {
    fields.to_string()
}

/// A lock, the journal's lease, or another removal is in the way; trying again
/// later works. The detail goes to the log, not the owner.
pub fn busy(detail: impl std::fmt::Display) -> String {
    log::info!("speakers wipe: held: {detail}");
    refusal(json!({"code": "busy"}))
}

/// The `code` of a hold's refusal, for a route that answers the owner itself.
pub fn refusal_code(reason: &str) -> Option<String> {
    serde_json::from_str::<Value>(reason)
        .ok()?
        .get("code")?
        .as_str()
        .map(str::to_owned)
}

/// The trash's kind for a speakers wipe.
pub struct Speakers<'a> {
    index: &'a dyn IndexNotify,
    single: bool,
}

/// What a committed wipe did.
#[derive(Debug)]
pub struct Wiped {
    /// What it took, by category.
    pub report: WipeReport,
    /// Its item in the trash: id, erase time, and the owner's day it is
    /// erased on. None when there was nothing to take.
    pub trash: Option<(String, String, Option<String>)>,
    /// Erased at once, as the owner asked.
    pub erased: bool,
    /// The owner asked it erased at once and the erase was refused; it waits
    /// in the trash.
    pub erase_failed: bool,
}

impl Wiped {
    /// The report's fields, with `trash` (`id`, `erase_at`, `erase_day`)
    /// while it waits in the trash, or `erased`.
    pub fn to_json(&self) -> Value {
        let mut value = serde_json::to_value(&self.report).unwrap_or_else(|_| json!({}));
        if let Some(object) = value.as_object_mut() {
            if self.erased {
                object.insert("erased".to_owned(), Value::Bool(true));
            } else if let Some((id, erase_at, erase_day)) = &self.trash {
                object.insert(
                    "trash".to_owned(),
                    json!({"id": id, "erase_at": erase_at, "erase_day": erase_day}),
                );
                if self.erase_failed {
                    object.insert("erased".to_owned(), Value::Bool(false));
                    object.insert("erase_failed".to_owned(), Value::Bool(true));
                }
            }
        }
        value
    }
}

/// Preview or move just one saved voice. Never interpret a missing or invalid
/// selection as a request to wipe the journal.
pub fn reset_voice(
    journal: &Path,
    surface: Surface,
    entity: &str,
    commit: bool,
) -> Result<Wiped, TrashError> {
    let index = solstone_core_indexer_store::RetentionIndex::new(journal);
    reset_with(journal, surface, entity, commit, &index)
}

fn reset_with(
    journal: &Path,
    surface: Surface,
    entity: &str,
    commit: bool,
    index: &dyn IndexNotify,
) -> Result<Wiped, TrashError> {
    let (path, bytes) = voice_target(journal, entity).map_err(TrashError::Held)?;
    let Some(bytes) = bytes else {
        let mut empty = nothing();
        empty.report.dry_run = !commit;
        return Ok(empty);
    };
    if !commit {
        return Ok(Wiped {
            report: report(true, &[path], |_| bytes),
            ..nothing()
        });
    }
    let item = match solstone_core_trash::detach_labelled(
        journal,
        &Speakers {
            index,
            single: true,
        },
        Unit::Speakers,
        Action::SpeakersWipe,
        surface,
        vec![path.clone()],
        Some(entity.to_owned()),
    ) {
        Ok(item) => item,
        Err(TrashError::Missing(_)) => {
            let (current, bytes) = voice_target(journal, entity).map_err(TrashError::Held)?;
            if current == path && bytes.is_none() {
                return Ok(nothing());
            }
            return Err(TrashError::Held(refused("entity_changed")));
        }
        Err(TrashError::Unfinished(id)) => {
            solstone_core_trash::item(journal, &id)?.ok_or(TrashError::NotInTrash)?
        }
        Err(error) => return Err(error),
    };
    Ok(Wiped {
        report: held_report(journal, &item),
        trash: Some(waiting(journal, item)),
        erased: false,
        erase_failed: false,
    })
}

fn refused(code: &str) -> String {
    refusal(json!({"code":code}))
}

/// Re-resolve under the trust lock, including when the trash resumes a move.
/// The effective id alone cannot distinguish a collision or a different home.
fn voice_target(journal: &Path, id: &str) -> Result<(String, Option<u64>), String> {
    use crate::owner_admission::{OwnerAdmission, admitted_owner_id};
    use solstone_core_entity as entity;
    use solstone_core_journal_io::{
        ContainedChildFile, contained_path, inspect_contained_child_file,
    };
    if id.trim().is_empty()
        || id.trim() != id
        || id.contains(['/', '\\'])
        || id.chars().any(char::is_control)
        || matches!(id, "." | "..")
    {
        return Err(refused("invalid_entity_id"));
    }
    let OwnerAdmission::Admitted(owner) = admitted_owner_id(journal) else {
        return Err(refused("speaker_owner_identity_invalid"));
    };
    let groups = entity::read_identity_group_map(journal)
        .map_err(busy)?
        .groups;
    let Some([dir]) = groups.get(id).map(Vec::as_slice) else {
        return Err(refused("entity_not_unique_or_missing"));
    };
    let snapshot = entity::read_entity_identity(journal, dir)
        .map_err(busy)?
        .filter(|identity| identity.entity_id() == id)
        .ok_or_else(|| refused("entity_changed"))?;
    if id == owner
        || snapshot.had_stray_principal_flag()
        || snapshot.value()["is_principal"] == true
    {
        return Err(refused("principal_voice"));
    }
    let path = entity::entity_voiceprints_path(journal, dir).map_err(busy)?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| refused("invalid_voice"))?;
    let relative = format!("entities/{dir}/{name}");
    // Trash resolves the recorded parent and moves its leaf without following
    // it. The entity reader derives the archive from the resolved identity.
    // A linked identity must never make these two operations disagree.
    let entities = contained_path(journal, "entities").map_err(busy)?;
    if path != entities.join(dir).join(name) {
        return Err(refused("entity_changed"));
    }
    let size = match inspect_contained_child_file(&entities, dir, name) {
        ContainedChildFile::Present(file) => {
            let archive = entity::try_load_entity_voiceprints_in_dir(journal, dir)
                .map_err(|_| refused("invalid_voice"))?
                .ok_or_else(|| refused("entity_changed"))?;
            // Recovery may need to remove samples from deleted recordings.
            archive
                .ensure_editable()
                .map_err(|_| refused("invalid_voice"))?;
            for raw in &archive.metadata {
                let row = serde_json::from_str(raw).map_err(|_| refused("invalid_voice"))?;
                entity::voiceprint_key_from_metadata(&row).map_err(|_| refused("invalid_voice"))?;
            }
            Some(std::fs::metadata(file).map_err(busy)?.len())
        }
        ContainedChildFile::Absent => None,
        ContainedChildFile::Fallback => return Err(refused("invalid_voice")),
    };
    Ok((relative, size))
}

fn check_reset(journal: &Path, item: &Item, id: &str) -> Result<(), String> {
    let (path, live) = voice_target(journal, id)?;
    if item.paths.as_slice() != [path.as_str()] {
        return Err(refused("entity_changed"));
    }
    if item.state == State::Detaching {
        return Ok(());
    }
    let held = solstone_core_trash::held_file(journal, &item.id, &path).map_err(busy)?;
    if live.is_some() {
        return Err(refused("voice_replaced"));
    }
    // A correction can withhold a sample and leave no new archive. Restoring
    // the old one would silently undo that choice.
    let since = item
        .trashed_at()
        .ok_or_else(|| refused("invalid_voice"))?
        .as_millisecond();
    let archive = solstone_core_entity::read_voiceprints_npz(&std::fs::read(held).map_err(busy)?)
        .map_err(busy)?;
    let mut lines = BTreeMap::<String, BTreeSet<i64>>::new();
    for raw in archive.metadata {
        let row = serde_json::from_str(&raw).map_err(busy)?;
        if let Some((segment, sentence)) = crate::voiceprint_evidence::row_segment(&row) {
            lines.entry(segment).or_default().insert(sentence);
        }
    }
    for (segment, ids) in lines {
        let dir =
            solstone_core_journal_io::contained_path(journal, &format!("chronicle/{segment}"))
                .map_err(busy)?;
        let corrections =
            solstone_core_speaker_id::corrections::read_corrections(&dir).map_err(busy)?;
        if corrections.iter().any(|row| {
            row["sentence_id"]
                .as_i64()
                .is_some_and(|id| ids.contains(&id))
                && row["timestamp"].as_i64().is_none_or(|at| at >= since)
        }) {
            return Err(refused("voice_corrected"));
        }
    }
    Ok(())
}

/// A retry may find that the original archive or its person has moved on.
/// Only a confirmed absence or changed binding lets us skip pruning. A read
/// failure must keep the recovery pending for another sweep.
fn prune_returned_voice(journal: &Path, item: &Item, id: &str) -> Result<(), String> {
    let [path] = item.paths.as_slice() else {
        return Err(refused("invalid_voice"));
    };
    match std::fs::symlink_metadata(journal.join(path)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(busy(error)),
        Ok(_) => {}
    }
    let dir = path
        .strip_prefix("entities/")
        .and_then(|rest| rest.split_once('/'))
        .map(|(dir, _)| dir)
        .ok_or_else(|| refused("invalid_voice"))?;
    let identity = solstone_core_entity::read_entity_identity(journal, dir)
        .map_err(busy)?
        .ok_or_else(|| refused("entity_changed"))?;
    if identity.entity_id() != id {
        return Ok(());
    }
    let (bound, _) = voice_target(journal, id)?;
    if bound != *path {
        return Err(refused("entity_changed"));
    }
    solstone_core_entity::prune_removed_recording_voiceprints(journal, Some(id))
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Move every voice file to the trash, telling the journal's own search, and
/// erase it at once when the owner asks.
pub fn wipe(journal: &Path, surface: Surface, erase: bool) -> Result<Wiped, TrashError> {
    wipe_with(journal, surface, erase, false)
}

/// [`wipe`], with the owner's choice, for an erase now, to also remove it from
/// their backups.
pub fn wipe_with(
    journal: &Path,
    surface: Surface,
    erase: bool,
    backups: bool,
) -> Result<Wiped, TrashError> {
    let index = solstone_core_indexer_store::RetentionIndex::new(journal);
    Speakers::new(&index).wipe_with(journal, surface, erase, backups)
}

impl<'a> Speakers<'a> {
    pub fn new(index: &'a dyn IndexNotify) -> Self {
        Self {
            index,
            single: false,
        }
    }

    /// Move every voice file to the trash as one item, as the owner's wipe
    /// from `surface`, then erase it at once when `erase`.
    pub fn wipe(&self, journal: &Path, surface: Surface, erase: bool) -> Result<Wiped, TrashError> {
        self.wipe_with(journal, surface, erase, false)
    }

    /// [`Self::wipe`], with the owner's choice to also remove it from their backups.
    pub fn wipe_with(
        &self,
        journal: &Path,
        surface: Surface,
        erase: bool,
        backups: bool,
    ) -> Result<Wiped, TrashError> {
        let paths = wipe_paths(journal).map_err(|error| TrashError::Io(error.to_string()))?;
        if paths.is_empty() {
            return Ok(nothing());
        }
        let item = match solstone_core_trash::detach(
            journal,
            self,
            Unit::Speakers,
            Action::SpeakersWipe,
            surface,
            paths,
        ) {
            Ok(item) => item,
            // Worked out again under the hold: nothing there now, or a file
            // went between the two looks.
            Err(TrashError::Missing(_)) => {
                let again =
                    wipe_paths(journal).map_err(|error| TrashError::Io(error.to_string()))?;
                if again.is_empty() {
                    return Ok(nothing());
                }
                return Err(TrashError::Held(busy(
                    "the voice files changed under the wipe",
                )));
            }
            // It left the journal and is in the trash; a step after the move
            // failed, and the trash's sweep finishes it. Not erased now.
            Err(TrashError::Unfinished(id)) => {
                let item =
                    solstone_core_trash::item(journal, &id)?.ok_or(TrashError::NotInTrash)?;
                return Ok(Wiped {
                    report: held_report(journal, &item),
                    trash: Some(waiting(journal, item)),
                    erased: false,
                    erase_failed: erase,
                });
            }
            Err(error) => return Err(error),
        };
        let report = held_report(journal, &item);
        let erased = erase
            && match solstone_core_trash::erase_with(
                journal,
                &[self],
                &item.id,
                Action::SpeakersWipe,
                surface,
                None,
                backups,
            ) {
                Ok(()) => true,
                Err(error) => {
                    log::warn!("trash item {}: erase now was refused: {error}", item.id);
                    false
                }
            };
        Ok(Wiped {
            report,
            trash: Some(waiting(journal, item)),
            erased,
            erase_failed: erase && !erased,
        })
    }
}

/// An item's id, erase time and the owner's day it is erased on.
fn waiting(journal: &Path, item: solstone_core_trash::Item) -> (String, String, Option<String>) {
    let day = item
        .erase_at()
        .map(|at| solstone_core_journal_config::owner_day(journal, at));
    (item.id, item.erase_at, day)
}

fn nothing() -> Wiped {
    Wiped {
        report: report(false, &[], |_| 0),
        trash: None,
        erased: false,
        erase_failed: false,
    }
}

/// What an item holds, sized from its own copies.
fn held_report(journal: &Path, item: &Item) -> WipeReport {
    report(false, &item.paths, |path| {
        solstone_core_trash::held_file(journal, &item.id, path)
            .ok()
            .and_then(|held| std::fs::symlink_metadata(held).ok())
            .map_or(0, |metadata| metadata.len())
    })
}

/// A recording that is there, and not only the marker a removal left or a
/// removal of it part-way through. Unreadable counts as there.
pub(crate) fn live_segment(journal: &Path, segment: &str) -> bool {
    let place = journal.join(segment);
    place.is_dir()
        && !matches!(
            solstone_core_segment::owner_deletion_state(&place),
            Ok(state) if state != solstone_core_segment::OwnerDeletionState::Live
        )
}

/// The recording folder a held file sits in: its parent, or for a label or
/// correction, the folder above `agents/` or `talents/`.
fn segment_of(path: &str) -> Option<String> {
    if !path.starts_with("chronicle/") {
        return None;
    }
    let (parent, _) = path.rsplit_once('/')?;
    match parent.rsplit_once('/') {
        Some((segment, "agents" | "talents")) => Some(segment.to_owned()),
        _ => Some(parent.to_owned()),
    }
}

/// The entity folder a held file sits in.
fn entity_of(path: &str) -> Option<String> {
    let rest = path.strip_prefix("entities/")?;
    let (dir, _) = rest.split_once('/')?;
    Some(format!("entities/{dir}"))
}

/// The folder each held file needs to come back into.
fn homes(paths: &[String]) -> BTreeSet<String> {
    paths
        .iter()
        .filter_map(|path| segment_of(path).or_else(|| entity_of(path)))
        .collect()
}

/// A recording's place, for the lease and its lock. A folder literally named
/// `_default` under a day has none; it moves under the lease alone.
fn target_of(segment: &str) -> Option<Target> {
    solstone_core_retention::layout::parse_segment_rel(segment).map(|(day, stream, dir)| Target {
        day,
        stream,
        dir,
    })
}

fn targets_of(paths: &[String]) -> Vec<Target> {
    let segments: BTreeSet<String> = paths.iter().filter_map(|path| segment_of(path)).collect();
    segments
        .iter()
        .filter_map(|segment| target_of(segment))
        .collect()
}

/// The lease, the entity trust lock, one file's lock at a time, and, when the
/// wipe is coming back, what it needs to be out of the trash.
struct SpeakersHold {
    /// The one lock held now, and what it is for: a recording folder, or one
    /// file. Dropped first.
    moving: RefCell<Option<(String, FileLock)>>,
    _trust: solstone_core_entity::EntityTrustLock,
    segments: SegmentHold,
    journal: PathBuf,
    /// The item and the homes of its files, when it is coming back.
    returning: Option<(String, BTreeSet<String>)>,
}

impl Hold for SpeakersHold {
    fn check(&self) -> Result<(), String> {
        if let Some((id, homes)) = &self.returning {
            let waiting = waiting_homes(&self.journal, id, homes).map_err(busy)?;
            if !waiting.is_empty() {
                return Err(waits_wipe(&waiting));
            }
        }
        self.segments.check().map_err(busy)
    }

    fn finish_moving(&self) {
        self.moving.borrow_mut().take();
    }

    fn moving(&self, path: &str) -> Result<(), String> {
        let segment = segment_of(path);
        let key = segment.clone().unwrap_or_else(|| path.to_owned());
        // The files of one recording move together under its one lock.
        if self
            .moving
            .borrow()
            .as_ref()
            .is_some_and(|(held, _)| *held == key)
        {
            return self
                .segments
                .check_one(segment.as_deref().and_then(target_of).as_ref())
                .map_err(busy);
        }
        // Let go of the last lock before taking the next.
        self.moving.borrow_mut().take();
        match segment {
            Some(segment) => {
                let target = target_of(&segment);
                self.segments.check_one(target.as_ref()).map_err(busy)?;
                // A recording folder that's gone has no home: no lock, and
                // nothing made where it was.
                if let Some(target) = target
                    && self.journal.join(&segment).is_dir()
                {
                    let lock = self.segments.lock_one(&target).map_err(busy)?;
                    *self.moving.borrow_mut() = Some((key, lock));
                }
            }
            None => {
                self.segments.check_one(None).map_err(busy)?;
                // The file's own lock, which its writers take, while its folder
                // is there: a person erased or merged away gets no folder back.
                let place = self.journal.join(path);
                if place.parent().is_some_and(Path::is_dir) {
                    let lock = hold_lock(&place, LockOptions::default()).map_err(busy)?;
                    *self.moving.borrow_mut() = Some((key, lock));
                }
            }
        }
        Ok(())
    }
}

/// The items other than `id`, in any state but erasing, that hold one of
/// `homes` or a folder above one: what has to come back first. Read once, not
/// once per home, since a wipe can have a home for every recording.
fn waiting_homes(journal: &Path, id: &str, homes: &BTreeSet<String>) -> Result<Vec<Item>, String> {
    let mut items = solstone_core_trash::moving(journal).map_err(|error| error.to_string())?;
    items.extend(solstone_core_trash::list(journal).map_err(|error| error.to_string())?);
    let mut found: Vec<Item> = Vec::new();
    for item in items {
        if item.id == id || found.iter().any(|seen| seen.id == item.id) {
            continue;
        }
        let holds = item.paths.iter().any(|held| {
            let below = format!("{held}/");
            homes.contains(held)
                || homes
                    .range(below.clone()..)
                    .next()
                    .is_some_and(|home| home.starts_with(&below))
        });
        if holds {
            found.push(item);
        }
    }
    found.sort_by(|left, right| left.trashed_at.cmp(&right.trashed_at));
    Ok(found)
}

/// What has to come back before the wipe can, counted by kind: recordings,
/// imports and people, named by the first person's own name.
fn waits_wipe(waiting: &[Item]) -> String {
    let (mut segments, mut imports, mut people) = (0_usize, 0_usize, 0_usize);
    let mut name = None;
    for item in waiting {
        match &item.unit {
            Unit::Import { .. } | Unit::Workout { .. } => imports += 1,
            Unit::Entity => {
                people += 1;
                if name.is_none() {
                    name = item.label.clone();
                }
            }
            _ => segments += 1,
        }
    }
    let mut fields = json!({
        "code": "waits_wipe",
        "segments": segments,
        "imports": imports,
        "people": people,
    });
    if people > 0
        && let Some(object) = fields.as_object_mut()
    {
        object.insert("name".to_owned(), name.map_or(Value::Null, Value::String));
    }
    refusal(fields)
}

impl Kind for Speakers<'_> {
    fn handles(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Speakers)
    }

    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        // Admission outermost, then the entity trust lock, as other
        // whole-journal work takes them.
        let segments =
            SegmentHold::acquire_lease(journal, &targets_of(&item.paths)).map_err(busy)?;
        let trust = solstone_core_entity::hold_entity_trust_lock(journal)
            .map_err(|error| busy(format!("{error:?}")))?;
        // A single voice checks its home at the move itself. A missing home
        // must leave the voice in the trash, even on an interrupted recovery.
        let returning = (item.state != State::Detaching && item.label.is_none())
            .then(|| (item.id.clone(), homes(&item.paths)));
        Ok(Box::new(SpeakersHold {
            moving: RefCell::new(None),
            _trust: trust,
            segments,
            journal: journal.to_path_buf(),
            returning,
        }))
    }

    fn check_move(&self, journal: &Path, item: &Item) -> Result<(), String> {
        if let Some(id) = &item.label {
            check_reset(journal, item, id)?;
        }
        Ok(())
    }

    fn current_paths(
        &self,
        journal: &Path,
        _unit: &Unit,
        _chosen: &[String],
    ) -> Option<Vec<String>> {
        if self.single {
            return None;
        }
        // Under the hold, so a voice file written since the first look moves
        // too. A walk that fails keeps the first look's paths.
        match wipe_paths(journal) {
            Ok(paths) => Some(paths),
            Err(error) => {
                log::warn!("speakers wipe: the voice files couldn't be listed again: {error}");
                None
            }
        }
    }

    fn present(&self, journal: &Path, path: &str) -> bool {
        std::fs::symlink_metadata(journal.join(path)).is_ok_and(|metadata| metadata.is_file())
    }

    fn returns(&self, journal: &Path, _item: &Item, path: &str) -> bool {
        if let Some(segment) = segment_of(path) {
            // A recording erased since leaves its marker folder behind.
            return live_segment(journal, &segment);
        }
        if let Some(entity) = entity_of(path) {
            let dir = entity.strip_prefix("entities/").unwrap_or(&entity);
            return solstone_core_entity::entity_identity_path(journal, dir)
                .is_ok_and(|identity| identity.is_file());
        }
        true
    }

    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        files: &[String],
    ) -> Result<(), String> {
        // Remove samples from deleted recordings before any notification
        // can fail. A retry after the rename must not follow a reassigned id.
        if change == Change::Attached {
            match item.label.as_deref() {
                Some(id) => prune_returned_voice(journal, item, id)?,
                None => {
                    if let Err(error) =
                        solstone_core_entity::prune_removed_recording_voiceprints(journal, None)
                    {
                        log::warn!("trash: voices weren't checked for removed recordings: {error}");
                    }
                }
            }
        }
        crate::discovery_scan::clear_discovery_cache(journal, &|| Ok(()))
            .map_err(|error| format!("the voice groups weren't cleared: {error}"))?;
        match change {
            Change::Detached => {
                let removed: Vec<RemovedPath> =
                    files.iter().cloned().map(RemovedPath::confirmed).collect();
                self.index.paths_removed(&removed).map(|_| ())
            }
            Change::Attached => self.index.paths_returned(files),
        }
        .map_err(|error| format!("search was not updated: {}", error.reason))?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test code"
)]
#[path = "speakers_trash_tests.rs"]
mod tests;
