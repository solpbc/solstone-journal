// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An import in the trash: its record and everything it brought in, as one
//! thing.
//!
//! The trash (`solstone-core-trash`) moves the files; this is the import's side
//! of it. An import is:
//!
//! - its record, `imports/<id>/`, with any original it kept (an uploaded
//!   file, a pasted text, a downloaded recording, an archive's own records);
//! - every segment it lists that is still live, whole;
//! - in a segment it shares with another import that is still in the journal,
//!   only the files that are its own (a calendar file names its import on its
//!   first line). A shared segment otherwise stays with the import still here.
//!
//! An import's segments are listed in whichever of its records the importer
//! keeps: `imported.json` (every importer that publishes), `audio-import.json`
//! (audio, stopped runs included), `content_manifest.jsonl`, an archive's
//! `audio-archive.sqlite`, and a legacy `segments.json`.
//!
//! A body import (Strava, Apple Health, Oura) holds what it first wrote, not
//! what its records list: `body_trash` says what that is. A Strava workout is a
//! thing of its own, its tiles.
//!
//! Its references are a recording's: a tombstone where each whole segment
//! was, the search index told about every file that left or came back, and
//! each day's stream marker. What was made from it elsewhere is not reached.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;
use solstone_core_removals::{Action, Surface, Unit};
use solstone_core_retention::door::SegmentHold;
use solstone_core_retention::layout::{parse_segment_rel, segment_rel};
use solstone_core_retention::notify::IndexNotify;
use solstone_core_retention::receipt::{RemovedPath, Target};
use solstone_core_retention::recording_trash::{put_back_in_stream, queue_days, recording_left};
use solstone_core_trash::{Change, Hold, Item, Kind, TrashError};

use crate::daylio_entries::{DAYLIO_ENTRIES_REL, Entry, read_entries};
use crate::metadata::{AttemptHolder, attempt_holder};

/// Where every import's record lives.
const IMPORTS_DIR: &str = "imports";

/// Why an import can't move while its run goes on: the words a set's refusal
/// is keyed on.
pub const STILL_IMPORTING: &str = "this import is still running; try again when it's done";

/// Whether an import of `source` deletes as a whole here. A journal archive
/// merge isn't one thing (each thing it brought in is its own; `archive` is
/// its older name). Every other import, one whose kind went unrecorded
/// included, is its record and what it brought in.
pub fn deletes_here(source: &str) -> bool {
    !matches!(source, "journal_archive" | "archive")
}

/// What kind of failure a refused delete was, for the page: a removal
/// already in progress (`busy`), an import still running (`importing`), a
/// Daylio note that can't be written again (`note_unreadable`), or anything
/// else (`other`).
pub fn failure_key(error: &TrashError) -> &'static str {
    match error {
        TrashError::InFlight | TrashError::Unfinished(_) => "busy",
        TrashError::Held(reason) if reason == SOURCE_IMPORTING => "source_importing",
        TrashError::Held(reason) if reason == STILL_IMPORTING => "importing",
        TrashError::Held(reason) if reason == NOTE_UNREADABLE => "note_unreadable",
        TrashError::Held(reason) if solstone_core_retention::door::is_journal_busy(reason) => {
            "journal_busy"
        }
        TrashError::Held(reason)
            if reason == crate::body_trash::TRASH_MOVING
                || reason == crate::body_trash::TRASH_STUCK =>
        {
            "busy"
        }
        _ => "other",
    }
}

/// The name the owner knew the import by: the file they gave it, if any.
pub fn import_label(journal: &Path, id: &str) -> Option<String> {
    let metadata = read_json(&journal.join(IMPORTS_DIR).join(id).join("import.json"))?;
    let name = str_of(&metadata, "original_filename")?;
    Some(name.chars().take(200).collect())
}

/// How many original files the import kept: what it was given, kept in its
/// record, and the originals in its own segments.
pub fn kept_originals(journal: &Path, things: &ImportThings) -> usize {
    let in_segments: usize = things
        .segments
        .iter()
        .map(|segment| {
            let Ok(listing) = std::fs::read_dir(journal.join(segment)) else {
                return 0;
            };
            let mut has_photo_original = false;
            let mut other_originals = 0usize;
            for entry in listing.flatten() {
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if name.ends_with(".lock") {
                    continue;
                }
                if name.starts_with("original.")
                    || solstone_core_segment::photo_observation::is_retained_original_filename(
                        &name,
                    )
                {
                    has_photo_original = true;
                } else if name.starts_with("imported_audio.") {
                    other_originals += 1;
                }
            }
            usize::from(has_photo_original) + other_originals
        })
        .sum();
    kept_uploads(journal, things) + in_segments
}

/// How many files the import was given that it keeps in its own record: the
/// upload that goes with the import, and nothing its segments hold.
pub fn kept_uploads(journal: &Path, things: &ImportThings) -> usize {
    std::iter::once(&things.record)
        .chain(&things.companions)
        .map(|rel| {
            let dir = journal.join(rel);
            let staged = read_json(&dir.join("import.json"))
                .and_then(|meta| {
                    let path = journal.join(str_of(&meta, "file_path")?);
                    Some(path.starts_with(&dir) && path.is_file())
                })
                .unwrap_or(false);
            let mut retained = BTreeSet::new();
            for product in ["google_keep", "old_blogs"] {
                let Some(rows) = read_json(&dir.join(format!("takeout-media-{product}.json")))
                else {
                    continue;
                };
                for row in rows.as_array().into_iter().flatten() {
                    let Some(name) = str_of(row, "original") else {
                        continue;
                    };
                    if name.starts_with("originals/")
                        && let Ok(file) = solstone_core_journal_io::contained_path(&dir, name)
                        && file.is_file()
                    {
                        retained.insert(file);
                    }
                }
            }
            usize::from(staged) + retained.len()
        })
        .sum()
}

/// What one import holds, journal-relative: what its trash item moves.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ImportThings {
    /// For a Strava import: the workouts its tiles are.
    pub workouts: std::collections::BTreeSet<String>,
    /// For a body import: windows, or its listing, that couldn't be read.
    pub unreadable: usize,
    /// For an Apple Health or Oura import: the days on which something it
    /// brought in again stays with an earlier import still here.
    pub shared_days: usize,
    /// What kind of import it is: `document`, `audio`, `ics`, `strava`, …
    pub source: String,
    /// Its record: `imports/<id>`.
    pub record: String,
    /// Records that exist only for it: the hidden selection an archive uploaded
    /// from the Import page leaves beside its run.
    pub companions: Vec<String>,
    /// Its whole segments.
    pub segments: Vec<String>,
    /// Its own files in segments another import shares.
    pub files: Vec<String>,
    /// Segments it lists that another import still in the journal also
    /// lists, and that it keeps nothing of its own in: they stay.
    pub shared: Vec<String>,
    /// For a Daylio import: the shared notes with an entry that can't be read whole. Writing one
    /// again without this import would lose that entry's words.
    pub unreadable_notes: Vec<String>,
}

impl ImportThings {
    /// What it names but doesn't take: the segments it shares, and those it
    /// takes only its own files from.
    pub fn refs(&self) -> Vec<String> {
        let mut refs: BTreeSet<String> = self.shared.iter().cloned().collect();
        refs.extend(
            self.files
                .iter()
                .filter_map(|file| file.rsplit_once('/').map(|(parent, _)| parent.to_owned())),
        );
        refs.into_iter().collect()
    }
}

impl ImportThings {
    /// Every path the trash moves, record first.
    pub fn paths(&self) -> Vec<String> {
        let mut paths = vec![self.record.clone()];
        paths.extend(self.companions.iter().cloned());
        paths.extend(self.segments.iter().cloned());
        paths.extend(self.files.iter().cloned());
        paths
    }

    /// The days its segments fall on, first and last.
    pub fn days(&self) -> Option<(String, String)> {
        let days: BTreeSet<String> = self
            .segments
            .iter()
            .chain(&self.files)
            .filter_map(|path| path.split('/').nth(1).map(str::to_owned))
            .collect();
        Some((days.first()?.clone(), days.last()?.clone()))
    }
}

/// Whether the same file brought in again by the import whose manifest is at
/// `manifest` is let through although that import is still here: it places by
/// fixed keys (calendar, ChatGPT, Claude, Gemini, Evernote), so it rewrites the
/// same segments, and part of what it brought in is deleted, which it brings
/// back with no copies. An importer that takes the next free key would copy
/// every live segment, so its file stays "already imported".
pub fn reimport_brings_back(journal: &Path, manifest: &Path) -> bool {
    let Some(id) = manifest
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .filter(|id| is_import_id(id))
    else {
        return false;
    };
    let source = source_of(journal, id);
    if !matches!(
        source.as_str(),
        "ics"
            | "chatgpt"
            | "claude"
            | "gemini"
            | "evernote"
            | "apple_notes"
            | "apple_journal"
            | "old_blogs"
            | "facebook"
            | "instagram"
            | "linkedin"
            | "telegram"
            | "whatsapp"
            | "mem"
    ) {
        return false;
    }
    listed_segments(journal, id, &source)
        .iter()
        .any(|segment| !live_segment(journal, segment))
}

/// Whether `id` names an import the Import page lists: `YYYYMMDD_HHMMSS`.
pub fn is_import_id(id: &str) -> bool {
    id.len() == 15
        && id.bytes().enumerate().all(|(index, byte)| {
            if index == 8 {
                byte == b'_'
            } else {
                byte.is_ascii_digit()
            }
        })
}

/// The newest import that finished and still has something it brought in here.
/// A failed one, or one whose every segment was deleted since, isn't it.
pub fn newest_import_held(journal: &Path) -> Option<String> {
    let mut ids: Vec<String> = std::fs::read_dir(journal.join(IMPORTS_DIR))
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|id| is_import_id(id))
        .collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    ids.into_iter().find(|id| {
        let projection = crate::projection::project_import_result(journal, id);
        if projection.status != crate::projection::ProjectionStatus::Success {
            return false;
        }
        // Another journal merged into this one keeps its own streams, and its
        // record lists none of them.
        if let Some(merged) = &projection.merge_summary {
            return merged["segments_copied"].as_u64() > Some(0) && any_live_segment(journal);
        }
        listed_segments(journal, id, &source_of(journal, id))
            .iter()
            .any(|segment| live_segment(journal, segment))
    })
}

/// Whether a segment is here that something other than an agent's note made.
fn any_live_segment(journal: &Path) -> bool {
    let included =
        |stream: &std::ffi::OsStr| !stream.to_string_lossy().starts_with("agent-memory-");
    let live = |segment: &Path| {
        matches!(
            solstone_core_segment::owner_deletion_state(segment),
            Ok(solstone_core_segment::OwnerDeletionState::Live)
        )
    };
    solstone_core_segment::list_days(journal).is_ok_and(|days| {
        days.iter().any(|(day, _)| {
            solstone_core_journal_io::paths::any_day_segment(journal, day, included, live)
                .unwrap_or(false)
        })
    })
}

/// Which imports still here list each segment. A body import's windows are its
/// own stream's: no other import lists them.
type Listers = BTreeMap<String, BTreeSet<String>>;

fn listers(journal: &Path) -> Listers {
    let mut listers = Listers::new();
    let Ok(listing) = std::fs::read_dir(journal.join(IMPORTS_DIR)) else {
        return listers;
    };
    for entry in listing.flatten() {
        let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !is_import_id(&id) || !entry.path().is_dir() {
            continue;
        }
        let source = source_of(journal, &id);
        if crate::body_trash::is_body_source(&source) {
            continue;
        }
        for segment in listed_segments(journal, &id, &source) {
            listers.entry(segment).or_default().insert(id.clone());
        }
    }
    listers
}

/// Work out what import `id` holds now. `None` when it has no record.
pub fn import_things(journal: &Path, id: &str) -> Option<ImportThings> {
    things_after(journal, id, &BTreeSet::new(), &OnceCell::new())
}

/// The paths deleting imports `ids` takes, one after another as a set's delete
/// goes: a segment only they list stays as the first leaves and goes with the
/// last. One the delete refuses, as part of what it holds can't be read, takes
/// nothing. For telling what becomes of originals in the trash, so a body or
/// Daylio import is passed over: no original comes from what it writes, and
/// working out what is its own reads all of it.
pub fn paths_in_turn(journal: &Path, ids: &[String]) -> Vec<String> {
    let all = OnceCell::new();
    let mut gone = BTreeSet::new();
    let mut paths = Vec::new();
    for id in ids {
        let source = source_of(journal, id);
        if source == "daylio" || crate::body_trash::is_body_source(&source) {
            continue;
        }
        let Some(things) = things_after(journal, id, &gone, &all) else {
            continue;
        };
        if things.unreadable == 0 {
            paths.extend(things.paths());
            gone.insert(id.clone());
        }
    }
    paths
}

/// What import `id` holds once the imports in `gone`, which share only
/// segments with it, have left. `all` is read when first needed.
fn things_after(
    journal: &Path,
    id: &str,
    gone: &BTreeSet<String>,
    all: &OnceCell<Listers>,
) -> Option<ImportThings> {
    if !is_import_id(id) {
        return None;
    }
    let record = format!("{IMPORTS_DIR}/{id}");
    if !journal.join(&record).is_dir() {
        return None;
    }
    let source = source_of(journal, id);
    if crate::body_trash::is_body_source(&source) {
        let body = crate::body_trash::body_things(journal, id, &source, &|path| {
            live_segment(journal, path)
        });
        return Some(ImportThings {
            source,
            record,
            companions: Vec::new(),
            segments: body.segments,
            files: body.files,
            shared: Vec::new(),
            workouts: body.workouts,
            unreadable: body.unreadable,
            shared_days: body.shared_days,
            unreadable_notes: Vec::new(),
        });
    }
    if source == "daylio" {
        return Some(daylio_things(journal, id, &record));
    }
    if source == "google_takeout" && journal.join(&record).join("selected-copies.jsonl").exists() {
        let mut things = ImportThings {
            source,
            record,
            ..ImportThings::default()
        };
        match photo_references(&journal.join(&things.record)) {
            Err(_) => things.unreadable = 1,
            Ok(coords) => things
                .shared
                .extend(coords.into_iter().filter(|p| live_segment(journal, p))),
        }
        return Some(things);
    }
    let mine = listed_segments(journal, id, &source);
    let companions = if source == "audio_archive" {
        archive_selections(journal, id)
    } else {
        Vec::new()
    };
    let mut things = ImportThings {
        source,
        record,
        companions,
        ..ImportThings::default()
    };
    for segment in mine {
        if !live_segment(journal, &segment) {
            continue;
        }
        if parse_segment_rel(&segment)
            .is_some_and(|(_, seg_stream, _)| seg_stream == solstone_core_segment::PHOTOS_SOURCE)
        {
            things.shared.push(segment);
            continue;
        }
        // Listed by another import still in the journal.
        let shared = all
            .get_or_init(|| listers(journal))
            .get(&segment)
            .is_some_and(|ids| ids.iter().any(|other| other != id && !gone.contains(other)));
        if !shared {
            things.segments.push(segment);
            continue;
        }
        let own = own_files(journal, &segment, id);
        if own.is_empty() {
            things.shared.push(segment);
        } else {
            things.files.extend(own);
        }
    }
    Some(things)
}

/// The Daylio notes to write again from the entries in the journal, once an import that has a part
/// in them moved.
pub struct Recompose<'a> {
    /// The notes' folders.
    pub segments: &'a [String],
    /// Those a recovered import has a place in, where a removal's marker gives way.
    pub returned: &'a [String],
    pub change: Change,
    /// What was in a note that one of these, back whole, took the place of.
    pub replaced: &'a dyn Fn(&str) -> Result<Option<String>, String>,
    /// On the trash's timer, with no one there: the entries must be there to list, and a delete stops
    /// before any note changes unless every one can be read. So does a recover that would write a
    /// note where there is none and an entry that can't be read may belong.
    pub timer: bool,
}

/// Writes them.
pub type DaylioRecomposeFn = fn(&Path, &Recompose<'_>) -> Result<(), String>;

static DAYLIO_RECOMPOSE: std::sync::RwLock<Option<DaylioRecomposeFn>> =
    std::sync::RwLock::new(None);

pub fn set_daylio_recomposer(f: DaylioRecomposeFn) {
    if let Ok(mut lock) = DAYLIO_RECOMPOSE.write() {
        *lock = Some(f);
    }
}

fn recompose_daylio(journal: &Path, notes: &Recompose<'_>) -> Result<(), String> {
    if notes.segments.is_empty() {
        return Ok(());
    }
    if let Ok(lock) = DAYLIO_RECOMPOSE.read()
        && let Some(hook) = *lock
    {
        hook(journal, notes)
    } else {
        Err("daylio recomposition hook is not registered".to_owned())
    }
}

/// The note of `segment` that recovering `item` set aside, if there was one.
fn replaced_note(journal: &Path, item: &Item, segment: &str) -> Result<Option<String>, String> {
    let note = format!("{segment}/note_transcript.md");
    let aside = solstone_core_trash::set_aside_file(journal, &item.id, &note)
        .map_err(|error| error.to_string())?;
    match aside.map(std::fs::read).transpose() {
        Ok(note) => Ok(note.map(|note| String::from_utf8_lossy(&note).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("the note {segment} replaced: {error}")),
    }
}

/// The segments recovered Daylio import `id` shares and has a place in again: those its item
/// names, where one of its own entries, back in the journal, says it belongs. The item's list
/// alone proves nothing.
fn daylio_places(journal: &Path, item: &Item, id: &str) -> Vec<Target> {
    let places: BTreeSet<String> = item
        .paths
        .iter()
        .filter(|path| Path::new(path).starts_with(DAYLIO_ENTRIES_REL))
        .filter_map(|path| {
            let bytes = std::fs::read(journal.join(path)).ok()?;
            let entry: Value = serde_json::from_slice(&bytes).ok()?;
            let (day, segment) = (str_of(&entry, "day")?, str_of(&entry, "segment")?);
            (str_of(&entry, "import_id") == Some(id))
                .then(|| format!("chronicle/{day}/import.daylio/{segment}"))
        })
        .filter(|place| item.refs.contains(place))
        .collect();
    places
        .iter()
        .filter_map(|place| target_of_path(place))
        .collect()
}

/// Give a returned note its place in Daylio's stream when its folder was emptied: search takes a
/// note without one for a note of no stream.
fn place_in_daylio_stream(journal: &Path, place: &Target) -> Result<(), String> {
    use crate::publish::{CreatedSegment, NativePublicationOperations, PublicationOperations};
    let segment = segment_rel(&place.day, &place.stream, &place.dir);
    let marker = journal.join(&segment).join("stream.json");
    if solstone_core_journal_io::paths::path_lexists(&marker).map_err(|error| error.to_string())? {
        return Ok(());
    }
    NativePublicationOperations
        .advance_stream(
            journal,
            &CreatedSegment {
                day: place.day.clone(),
                segment: place.dir.clone(),
                stream: place.stream.clone(),
                hints: solstone_core_segment::StreamHints::default(),
            },
        )
        .map(|_| ())
        .map_err(|error| format!("{segment} has no place in its stream: {error}"))
}

fn daylio_things(journal: &Path, id: &str, record: &str) -> ImportThings {
    let mut things = ImportThings {
        source: "daylio".to_owned(),
        record: record.to_owned(),
        ..ImportThings::default()
    };
    let entries = match read_entries(journal) {
        Ok(entries) => entries,
        Err(error) => {
            things.unreadable = usize::from(error.kind() != std::io::ErrorKind::NotFound);
            return things;
        }
    };

    let mut own = BTreeSet::new();
    let mut others = BTreeSet::new();
    let mut in_part = BTreeSet::new();
    for (name, entry) in entries {
        let (import_id, day, segment, whole) = match entry {
            Entry::Whole(entry) => (entry.import_id, entry.day, entry.segment, true),
            Entry::PlaceOnly(place, _) => (place.import_id, place.day, place.segment, false),
            Entry::Unreadable(_) => {
                things.unreadable += 1;
                continue;
            }
        };
        let note = format!("chronicle/{day}/import.daylio/{segment}");
        if !whole {
            in_part.insert(note.clone());
        }
        if import_id == id {
            things
                .companions
                .push(format!("{DAYLIO_ENTRIES_REL}/{name}"));
            own.insert(note);
        } else {
            others.insert(note);
        }
    }
    if things.unreadable > 0 {
        // What it holds can't be told.
        things.companions.clear();
        return things;
    }
    things.companions.sort();
    (things.shared, things.segments) = own
        .into_iter()
        .filter(|note| live_segment(journal, note))
        .partition(|note| others.contains(note));
    things.unreadable_notes = things
        .shared
        .iter()
        .filter(|note| in_part.contains(*note))
        .cloned()
        .collect();
    things
}
fn archive_selections(journal: &Path, id: &str) -> Vec<String> {
    let Ok(listing) = std::fs::read_dir(journal.join(IMPORTS_DIR)) else {
        return Vec::new();
    };
    let mut found: Vec<String> = listing
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_owned();
            if name == id || !is_import_id(&name) {
                return None;
            }
            let metadata = read_json(&entry.path().join("import.json"))?;
            if str_of(&metadata, "source_hint") != Some("audio_archive") {
                return None;
            }
            let digest = metadata
                .get("preview")?
                .get("size")?
                .get("archive_identity")?
                .as_str()?;
            let run = crate::audio_archive::read_matching_archive_run(journal, digest).ok()??;
            (run == id).then(|| format!("{IMPORTS_DIR}/{name}"))
        })
        .collect();
    found.sort();
    found
}

/// What kind of import `id` is, from its records.
/// The kind of import `id` is, as deleting reads it, and as the Import page
/// asks before offering a delete.
pub fn source_of(journal: &Path, id: &str) -> String {
    // A record that names its kind says so; the Import page reads the same.
    let dir = journal.join(IMPORTS_DIR).join(id);
    for name in ["manifest.json", "imported.json"] {
        if let Some(source) = read_json(&dir.join(name))
            .and_then(|record| str_of(&record, "source_type").map(str::to_owned))
        {
            return source;
        }
    }
    // A body card's upload that stopped before it wrote either record keeps the
    // card's own kind: its upload was saved as a generic one.
    if let Some(hint) = read_json(&dir.join("import.json"))
        .and_then(|record| str_of(&record, "source_hint").map(str::to_owned))
        .filter(|hint| matches!(hint.as_str(), "strava" | "apple_health" | "oura" | "garmin"))
    {
        return hint;
    }
    let projection = crate::projection::project_import_result(journal, id);
    let source = projection.source_type.trim();
    if source.is_empty() {
        "import".to_owned()
    } else {
        source.to_owned()
    }
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn photo_references(dir: &Path) -> Result<BTreeSet<String>, String> {
    crate::takeout_photos::references(dir)?
        .into_iter()
        .map(|c| {
            if !valid_part(&c.day) || !valid_part(&c.segment) {
                return Err("invalid photo reference".into());
            }
            Ok(segment_rel(&c.day, &c.stream, &c.segment))
        })
        .collect()
}

/// Every segment `id`'s records name, live or not, journal-relative.
pub(crate) fn listed_segments(journal: &Path, id: &str, source: &str) -> BTreeSet<String> {
    let dir = journal.join(IMPORTS_DIR).join(id);
    let mut found = if source == "google_takeout" {
        photo_references(&dir).unwrap_or_default()
    } else {
        BTreeSet::new()
    };
    let mut legacy = Vec::new();
    let mut add = |day: &str, stream: &str, key: &str| {
        if valid_part(day) && valid_part(stream) && valid_part(key) {
            found.insert(segment_rel(day, stream, key));
        }
    };
    let default_stream = format!("import.{source}");
    // Every importer that publishes.
    if let Some(record) = read_json(&dir.join("imported.json")) {
        for segment in array(&record, "segments") {
            if let (Some(day), Some(key), Some(stream)) = (
                str_of(segment, "day"),
                str_of(segment, "segment"),
                str_of(segment, "stream"),
            ) {
                add(day, stream, key);
            }
        }
    }
    // A record from before publication records: the files it created, as
    // `<day>/<stream>/<key>/<file>` or `<day>/<key>/<file>` below the
    // chronicle.
    if let Some(record) = read_json(&dir.join("imported.json")) {
        for file in array(&record, "all_created_files")
            .iter()
            .filter_map(Value::as_str)
        {
            if let Some(segment) = legacy_created_segment(journal, file) {
                legacy.push(segment);
            }
        }
    }
    // Audio: every segment a run made, a stopped run's and an earlier run's included.
    if let Some(record) = read_json(&dir.join("audio-import.json")) {
        for segment in ["created_segments", "earlier_segments"]
            .into_iter()
            .flat_map(|name| array(&record, name))
        {
            if let (Some(day), Some(key), Some(stream)) = (
                str_of(segment, "day"),
                str_of(segment, "key"),
                str_of(segment, "stream"),
            ) {
                add(day, stream, key);
            }
        }
    }
    // The Import page's content rows.
    if let Ok(text) = std::fs::read_to_string(dir.join("content_manifest.jsonl")) {
        for row in text
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        {
            for segment in array(&row, "segments") {
                if let (Some(day), Some(key)) = (str_of(segment, "day"), str_of(segment, "key")) {
                    let stream = str_of(segment, "stream").unwrap_or(&default_stream);
                    add(day, stream, key);
                }
            }
        }
    }
    // An interrupted reviewed import can already own some segment directories.
    // A possible future placement belongs to the import only after its private
    // stage was installed with this import's ownership marker.
    if let Some(intent) = read_json(&dir.join(".takeout-commit.json")) {
        for output in array(&intent, "outputs") {
            if let (Some(day), Some(stream), Some(key)) = (
                str_of(output, "day"),
                str_of(output, "stream"),
                str_of(output, "segment"),
            ) && valid_part(day)
                && valid_part(stream)
                && valid_part(key)
                && std::fs::read(
                    journal
                        .join(segment_rel(day, stream, key))
                        .join(".takeout-owner"),
                )
                .ok()
                .as_deref()
                    == Some(id.as_bytes())
            {
                add(day, stream, key);
            }
        }
    }
    // An audio archive's tiles.
    if dir
        .join(crate::audio_archive::AUDIO_ARCHIVE_RECORD_FILENAME)
        .is_file()
        && let Ok(Some(record)) = crate::audio_archive::read_audio_archive(journal, id)
    {
        for part in &record.parts {
            add(&part.day, &record.settings.stream, &part.segment_key);
        }
    }
    found.extend(legacy);
    // A legacy record: keys of one day, with no stream.
    if let Some(record) = read_json(&dir.join("segments.json"))
        && let Some(day) = str_of(&record, "day")
    {
        for key in array(&record, "segments").iter().filter_map(Value::as_str) {
            if let Some(path) = legacy_segment(journal, day, key) {
                found.insert(path);
            }
        }
    }
    found
}

/// Where a legacy record's segment is: the one import stream that holds it,
/// else the direct layout.
fn legacy_segment(journal: &Path, day: &str, key: &str) -> Option<String> {
    if !valid_part(day) || !valid_part(key) {
        return None;
    }
    let direct = segment_rel(day, solstone_core_journal_io::paths::DEFAULT_STREAM, key);
    let mut found = std::fs::read_dir(journal.join("chronicle").join(day))
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .filter(|stream| stream.starts_with("import."))
        .map(|stream| segment_rel(day, &stream, key))
        .filter(|path| journal.join(path).is_dir());
    match (found.next(), found.next()) {
        (Some(only), None) => Some(only),
        (Some(_), Some(_)) => None,
        (None, _) => journal.join(&direct).is_dir().then_some(direct),
    }
}

/// The segment a legacy record's created file sits in, if that segment is
/// there to name.
fn legacy_created_segment(journal: &Path, file: &str) -> Option<String> {
    let is_day = |part: &&str| part.len() == 8 && part.bytes().all(|byte| byte.is_ascii_digit());
    // The older importer wrote absolute paths: read from the chronicle, or
    // from the first part that is a day.
    let parts: Vec<&str> = file.split('/').filter(|part| !part.is_empty()).collect();
    let start = parts
        .iter()
        .rposition(|part| *part == "chronicle")
        .map(|chronicle| chronicle + 1)
        .or_else(|| parts.iter().position(&is_day))?;
    let rest = parts.get(start..)?;
    if !rest.first().is_some_and(is_day) {
        return None;
    }
    let is_key = |part: &str| {
        part.len() > 7
            && part.as_bytes().iter().take(6).all(u8::is_ascii_digit)
            && part.as_bytes().get(6) == Some(&b'_')
    };
    let segment = match rest {
        [day, key, _, ..] if is_key(key) && valid_part(key) => {
            segment_rel(day, solstone_core_journal_io::paths::DEFAULT_STREAM, key)
        }
        [day, stream, key, _, ..] if valid_part(stream) && valid_part(key) => {
            segment_rel(day, stream, key)
        }
        _ => return None,
    };
    journal.join(&segment).is_dir().then_some(segment)
}

fn array<'v>(value: &'v Value, key: &str) -> &'v [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn str_of<'v>(value: &'v Value, key: &str) -> Option<&'v str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// One path component a record may name: no separators, no dots alone.
fn valid_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && !part.starts_with('.')
        && !part.contains(['/', '\\'])
}

/// A segment that is there, and not only the tombstone a removal left or a
/// removal of it part-way through. Unreadable counts as there.
pub(crate) fn live_segment(journal: &Path, path: &str) -> bool {
    if parse_segment_rel(path).is_none() {
        return false;
    }
    let place = journal.join(path);
    place.is_dir()
        && !matches!(
            solstone_core_segment::owner_deletion_state(&place),
            Ok(state) if state != solstone_core_segment::OwnerDeletionState::Live
        )
}

/// The files in a shared segment that are `id`'s own: calendar files whose
/// first line names it.
fn own_files(journal: &Path, segment: &str, id: &str) -> Vec<String> {
    let Ok(listing) = std::fs::read_dir(journal.join(segment)) else {
        return Vec::new();
    };
    let mut own: Vec<String> = listing
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_owned();
            if !(name.starts_with("calendar_") && name.ends_with(".jsonl")) {
                return None;
            }
            let text = std::fs::read_to_string(entry.path()).ok()?;
            let first: Value = serde_json::from_str(text.lines().next()?).ok()?;
            (str_of(&first, "import") == Some(id)).then(|| format!("{segment}/{name}"))
        })
        .collect();
    own.sort();
    own
}

/// A file of this import came back into a segment whose other contents were
/// removed meanwhile, and no other item holds them: the removal's tombstone
/// gives way, so the import's own file is seen again.
fn reclaim_for_own_file(journal: &Path, segment: &str, item: &str) -> Result<(), String> {
    let tombstone = journal
        .join(segment)
        .join(solstone_core_retention::tombstone::TOMBSTONE_NAME);
    if !tombstone.is_file() {
        return Ok(());
    }
    let held =
        solstone_core_trash::holders(journal, segment, item).map_err(|error| error.to_string())?;
    if !held.is_empty() {
        return Ok(());
    }
    // System internal: a removal's marker giving way to what came back.
    std::fs::remove_file(&tombstone).map_err(|error| format!("{segment}: {error}"))
}

/// An archive still owed processing is owed it again once it's back: the
/// journal forgets a pending tile whose run has left.
fn restore_pending_tiles(journal: &Path, item: &Item) -> Result<(), String> {
    let Unit::Import { source, id } = &item.unit else {
        return Ok(());
    };
    if source != "audio_archive" {
        return Ok(());
    }
    // A record that can't be read owes nothing it can name.
    let tiles = match crate::audio_archive::ArchiveStore::open(journal, id, false)
        .and_then(|store| store.pending_tiles(u32::MAX))
    {
        Ok(tiles) => tiles,
        Err(error) => {
            log::warn!(
                "trash item {}: its pending work couldn't be read: {error}",
                item.id
            );
            return Ok(());
        }
    };
    tiles.iter().try_for_each(|(day, key)| {
        crate::audio_archive::claims::register_pending_tile(journal, id, day, key)
            .map_err(|error| format!("pending tiles weren't restored: {error}"))
    })
}

/// The trash's kind for imports.
pub struct Imports<'a> {
    index: &'a dyn IndexNotify,
    made: &'a dyn solstone_core_retention::made_from::MadeFrom,
    /// What `current_paths` just read, for the `refs` the engine asks next.
    read: std::cell::RefCell<Option<(String, ImportThings)>>,
    /// Run by the trash's timer, with no one there to see a note lose words.
    timer: bool,
}

impl<'a> Imports<'a> {
    pub fn new(
        index: &'a dyn IndexNotify,
        made: &'a dyn solstone_core_retention::made_from::MadeFrom,
    ) -> Self {
        Self {
            index,
            made,
            read: std::cell::RefCell::new(None),
            timer: false,
        }
    }

    /// The same, for the trash's timer.
    pub(crate) fn on_timer(self, timer: bool) -> Self {
        Self { timer, ..self }
    }

    /// Move import `id` to the trash, as the owner's `action` from `surface`.
    pub fn trash(
        &self,
        journal: &Path,
        id: &str,
        action: Action,
        surface: Surface,
    ) -> Result<Item, TrashError> {
        let things =
            import_things(journal, id).ok_or_else(|| TrashError::Missing("import".into()))?;
        if things.unreadable > 0 {
            return Err(TrashError::Held(PART_UNREADABLE.to_owned()));
        }
        let unit = Unit::Import {
            source: things.source.clone(),
            id: id.to_owned(),
        };
        solstone_core_trash::detach_labelled(
            journal,
            self,
            unit,
            action,
            surface,
            things.paths(),
            import_label(journal, id),
        )
    }
}

impl Imports<'_> {
    /// Move Strava workout `activity_id` to the trash: every tile it is, on
    /// every day, as the owner's `action` from `surface`.
    pub fn trash_workout(
        &self,
        journal: &Path,
        activity_id: &str,
        action: Action,
        surface: Surface,
    ) -> Result<Item, TrashError> {
        let (tiles, unreadable) =
            crate::body_trash::workout_tiles_checked(journal, activity_id, &|path| {
                live_segment(journal, path)
            });
        if unreadable > 0 {
            return Err(TrashError::Held(WORKOUT_UNREADABLE.to_owned()));
        }
        let day = crate::body_trash::workout_start(&tiles).map(|(day, _)| day);
        let unit = Unit::Workout {
            source: crate::body_trash::STRAVA.to_owned(),
            id: activity_id.to_owned(),
            day,
        };
        solstone_core_trash::detach(journal, self, unit, action, surface, tiles)
    }
}

/// The source whose import lock an item's move holds: a body import's, or a
/// workout's.
fn body_source_of(unit: &Unit) -> Option<&str> {
    match unit {
        Unit::Import { source, .. } | Unit::Workout { source, .. }
            if crate::body_trash::is_body_source(source) =>
        {
            Some(source.as_str())
        }
        _ => None,
    }
}

/// Why a body import can't move: part of it couldn't be read, so what it
/// holds can't be told.
pub const PART_UNREADABLE: &str =
    "part of this import couldn't be read, so nothing of it was deleted";

/// Why a Daylio import can't be deleted: a note it shares has an entry that can't be read, and
/// writing that note again without this import would lose the entry's words.
const NOTE_UNREADABLE: &str =
    "part of a note this import shares with another couldn't be read, so nothing of it was deleted";

/// Why a workout can't move: part of the journal's Strava workouts couldn't be
/// read, and a piece of it could be there.
pub const WORKOUT_UNREADABLE: &str =
    "part of your Strava workouts couldn't be read, so nothing of this workout was deleted";

/// Why a body import or a workout can't move: an import, or a delete, of its
/// source is running now.
pub use solstone_core_retention::recording_trash::SOURCE_IMPORTING;

/// The segment a path is, or that a file of it sits in.
fn target_of_path(path: &str) -> Option<Target> {
    parse_segment_rel(path)
        .or_else(|| {
            let (parent, _) = path.rsplit_once('/')?;
            parse_segment_rel(parent)
        })
        .map(|(day, stream, dir)| Target { day, stream, dir })
}

/// The segments an item touches: each whole one, and each a file of it sits in.
fn targets_of(item: &Item) -> Vec<Target> {
    let mut targets: Vec<Target> = item
        .paths
        .iter()
        .filter_map(|path| target_of_path(path))
        .collect();
    targets.sort_by(|a, b| (&a.day, &a.stream, &a.dir).cmp(&(&b.day, &b.stream, &b.dir)));
    targets.dedup();
    targets
}

/// Why an import can't come back yet: a segment it shares is in the trash with
/// another import.
pub const SHARED_IN_TRASH: &str =
    "part of this import is in the trash with another import; recover that one first";

/// The import's segments held, its run not going on, and, when it comes back,
/// nothing it shares held by another item in the trash.
struct ImportHold {
    _entity: solstone_core_entity::EntityTrustLock,
    /// A body source's import lock, held for the whole move.
    _source: Option<solstone_core_journal_io::FileLock>,
    segments: SegmentHold,
    /// The one segment lock held now: the segment moving.
    moving: std::cell::RefCell<Option<solstone_core_journal_io::FileLock>>,
    journal: PathBuf,
    /// The import whose run holds it back; none for a workout.
    id: Option<String>,
    /// The item and what it shares, when it is coming back rather than going.
    returning: Option<(String, Vec<String>)>,
}

impl ImportHold {
    fn running(&self) -> bool {
        self.id
            .as_deref()
            .is_some_and(|id| attempt_holder(&self.journal, id) == AttemptHolder::Held)
    }
}

impl Hold for ImportHold {
    fn check(&self) -> Result<(), String> {
        if self.running() {
            return Err(STILL_IMPORTING.to_owned());
        }
        if let Some((item, refs)) = &self.returning {
            for path in refs {
                let held = solstone_core_trash::holders(&self.journal, path, item)
                    .map_err(|error| error.to_string())?;
                if !held.is_empty() {
                    return Err(SHARED_IN_TRASH.to_owned());
                }
            }
        }
        self.segments.check()
    }

    fn finish_moving(&self) {
        // Daylio writes a recovered segment's note again, under that segment's own lock.
        self.moving.borrow_mut().take();
    }

    fn moving(&self, path: &str) -> Result<(), String> {
        // Let go of the last segment before taking the next.
        self.moving.borrow_mut().take();
        if self.running() {
            return Err(STILL_IMPORTING.to_owned());
        }
        let target = target_of_path(path);
        self.segments.check_one(target.as_ref())?;
        if let Some(target) = target {
            *self.moving.borrow_mut() = Some(self.segments.lock_one(&target)?);
        }
        // Going, a body import's rows in a window it shares are split out now,
        // holding that window, so the file that moves holds exactly them.
        if self.returning.is_none() && crate::body_trash::split_of(path).is_some() {
            crate::body_trash::split_out(&self.journal, path)?;
        }
        Ok(())
    }
}

impl Kind for Imports<'_> {
    fn handles(&self, unit: &Unit) -> bool {
        // A merged ZIP is stored as an import's, but isn't the import: this kind
        // would take the whole of it.
        (matches!(unit, Unit::Import { .. }) && !crate::merged_zip_trash::is_merged_zip(unit))
            || matches!(unit, Unit::Workout { source, .. } if source == crate::body_trash::STRAVA)
    }

    /// An import's record is what its segments deleted earlier need.
    fn may_be_needed(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Import { .. })
    }

    fn companions(&self, journal: &Path, item: &Item) -> Result<Vec<String>, String> {
        // An Oura or Garmin sync run's rows join the sync's record of what it
        // fetched as they leave, so an ordinary sync leaves them out. The hold
        // already has the source's lock.
        if let Unit::Import { source, id } = &item.unit
            && (source == crate::body_trash::OURA || source == crate::body_trash::GARMIN)
        {
            let mut fetched = crate::oura_fetched::Fetched::load_for(journal, source)?;
            for (day, ids) in crate::body_trash::rows_taken(journal, &item.paths, id) {
                fetched.record(journal, &day, ids.iter().map(String::as_str))?;
            }
        }
        solstone_core_retention::recording_trash::record_companions(journal, &item.paths)
    }

    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        if item.state == solstone_core_trash::State::Detaching {
            self.made.before_delete(journal);
        }
        let id = match &item.unit {
            Unit::Import { id, .. } => Some(id.clone()),
            Unit::Workout { .. } => None,
            _ => return Err("this isn't an import".to_owned()),
        };
        // Before the segment holds: an import of the source takes its lock first.
        let source = if matches!(&item.unit, Unit::Import { source, .. } if source == "daylio") {
            Some(solstone_core_retention::recording_trash::hold_daylio_removal(journal, item)?)
        } else if let Unit::Import { source, .. } = &item.unit
            && matches!(source.as_str(), "codex" | "claude_code")
        {
            let lock = solstone_core_segment::hold_source_mutation(journal, source)
                .map_err(|_| SOURCE_IMPORTING.to_owned())?;
            // A batch can be on disk but awaiting its index or publication
            // receipt. Its membership must settle before moving the import.
            let path = journal
                .join("config/agent-sessions")
                .join(format!("{source}.sqlite3"));
            if path.try_exists().map_err(|_| PART_UNREADABLE.to_owned())? {
                let db = rusqlite::Connection::open_with_flags(
                    path,
                    rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                )
                .map_err(|_| PART_UNREADABLE.to_owned())?;
                let busy: bool = db
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM pending JOIN jobs USING(job) WHERE stamp=?1)",
                        [id.as_deref()],
                        |r| r.get(0),
                    )
                    .map_err(|_| PART_UNREADABLE.to_owned())?;
                if busy {
                    return Err(SOURCE_IMPORTING.to_owned());
                }
            }
            Some(lock)
        } else if let Some(source) = body_source_of(&item.unit) {
            crate::body_trash::hold_source_lock(journal, source)
                .map_err(|_| SOURCE_IMPORTING.to_owned())?
        } else if let Unit::Import { source, .. } = &item.unit
            && item.state == solstone_core_trash::State::Detaching
        {
            // Only a delete waits for the import. A recover goes ahead, as before.
            solstone_core_retention::recording_trash::hold_entry_import(journal, source)?
        } else {
            None
        };
        let returning = (item.state != solstone_core_trash::State::Detaching)
            .then(|| (item.id.clone(), item.refs.clone()));
        // One step of a body source at a time: another delete or recovery of it
        // part way would meet what this one moves.
        if let Some(source) = body_source_of(&item.unit)
            && let Some(words) = crate::body_trash::source_trash_held(journal, source, &item.id)
        {
            return Err(words.to_owned());
        }
        if matches!(&item.unit, Unit::Import { source, .. } if source == "daylio")
            // Only a delete is refused: a recover takes no words out of a note.
            && item.state == solstone_core_trash::State::Detaching
            && let Some(import_id) = id.as_deref()
            && let Some(things) = import_things(journal, import_id)
        {
            if things.unreadable > 0 {
                return Err(PART_UNREADABLE.to_owned());
            }
            if !things.unreadable_notes.is_empty() {
                return Err(NOTE_UNREADABLE.to_owned());
            }
        }
        let segments = SegmentHold::acquire_lease(journal, &targets_of(item))?;
        let entity = solstone_core_entity::faceprints::hold_source_removal(journal)?;
        Ok(Box::new(ImportHold {
            _entity: entity,
            _source: source,
            segments,
            moving: std::cell::RefCell::new(None),
            journal: journal.to_path_buf(),
            id,
            returning,
        }))
    }

    fn current_paths(
        &self,
        journal: &Path,
        unit: &Unit,
        _chosen: &[String],
    ) -> Option<Vec<String>> {
        match unit {
            // Gone from the journal: nothing of it to move now.
            // The refs asked next, under the same hold, come from this one reading.
            Unit::Import { id, .. } => {
                let things = import_things(journal, id);
                let paths = things.as_ref().map_or_else(Vec::new, ImportThings::paths);
                *self.read.borrow_mut() = things.map(|things| (id.clone(), things));
                Some(paths)
            }
            Unit::Workout { id, .. } => {
                Some(crate::body_trash::workout_tiles(journal, id, &|path| {
                    live_segment(journal, path)
                }))
            }
            _ => None,
        }
    }

    fn refs(&self, journal: &Path, unit: &Unit) -> Vec<String> {
        let Unit::Import { id, .. } = unit else {
            return Vec::new();
        };
        if let Some((read, things)) = self.read.borrow_mut().take()
            && read == *id
        {
            return things.refs();
        }
        import_things(journal, id).map_or_else(Vec::new, |things| things.refs())
    }

    fn present(&self, journal: &Path, path: &str) -> bool {
        // A body import's split file is there while it, or the rows it will
        // hold, are.
        if let Some((window, owner)) = crate::body_trash::split_of(path) {
            return journal.join(path).is_file()
                || (live_segment(journal, window)
                    && matches!(
                        crate::body_trash::share_of(journal, window, owner),
                        crate::body_trash::Share::Part | crate::body_trash::Share::Whole
                    ));
        }
        if parse_segment_rel(path).is_some() {
            return live_segment(journal, path);
        }
        let place = journal.join(path);
        if path.starts_with("imports/") {
            return place.is_dir();
        }
        place.is_file()
    }

    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        files: &[String],
    ) -> Result<(), String> {
        if change == Change::Detached {
            for path in &item.paths {
                let Some((day, stream, dir)) = parse_segment_rel(path) else {
                    continue;
                };
                let prefix = format!("{path}/");
                let own: Vec<String> = files
                    .iter()
                    .filter(|file| file.starts_with(&prefix))
                    .cloned()
                    .collect();
                recording_left(journal, &Target { day, stream, dir }, own, item)?;
            }
        }
        // The windows a body import's rows were split out of, or merged back
        // into: their records file changed, and search reads it again.
        let mut changed: Vec<String> = Vec::new();
        let mut targets = targets_of(item);
        match change {
            Change::Detached => {
                if let Unit::Import { source, id } = &item.unit {
                    crate::body_trash::remove_run_folder(journal, id, source)?;
                }
                if let Unit::Import { source, .. } = &item.unit
                    && source == "daylio"
                    && !item.refs.is_empty()
                {
                    recompose_daylio(
                        journal,
                        &Recompose {
                            segments: &item.refs,
                            returned: &[],
                            change,
                            replaced: &|_| Ok(None),
                            timer: self.timer,
                        },
                    )?;
                    for seg in &item.refs {
                        changed.push(format!("{seg}/note_transcript.md"));
                    }
                }
                // A workout's people and gear lines leave with it, kept with the
                // item so a recover puts them back. Kept once, before they go, so
                // a re-run after a stop keeps the first copy. The hold has
                // Strava's lock.
                let workouts = crate::body_trash::workouts_held(journal, &item.id, &item.paths);
                if !workouts.is_empty() {
                    keep_strava_names(journal, &item.id, &workouts)?;
                }
                changed.extend(
                    item.paths
                        .iter()
                        .filter_map(|path| crate::body_trash::split_of(path))
                        .map(|(window, _)| {
                            format!(
                                "{window}/{}",
                                solstone_core_format::content::body_records::BODY_RECORDS_FILE
                            )
                        }),
                );
                let removed: Vec<RemovedPath> =
                    files.iter().cloned().map(RemovedPath::confirmed).collect();
                self.index
                    .paths_removed(&removed)
                    .map(|_| ())
                    .and_then(|()| self.index.paths_returned(&changed))
            }
            Change::Attached => {
                // Before a note below is added to a stream that ends in one of these.
                for (day, stream, dir) in item.paths.iter().filter_map(|p| parse_segment_rel(p)) {
                    put_back_in_stream(journal, item, &Target { day, stream, dir })?;
                }
                for path in &item.paths {
                    if parse_segment_rel(path).is_none()
                        && let Some((parent, _)) = path.rsplit_once('/')
                    {
                        reclaim_for_own_file(journal, parent, &item.id)?;
                        if crate::body_trash::split_of(path).is_some()
                            && let Some(records) = crate::body_trash::merge_back(journal, path)?
                        {
                            changed.push(records);
                        }
                    }
                }
                restore_pending_tiles(journal, item)?;
                put_back_strava_names(journal, &item.id)?;
                if let Unit::Import { source, id } = &item.unit
                    && source == "daylio"
                {
                    let places = daylio_places(journal, item, id);
                    let returned: Vec<String> = places
                        .iter()
                        .map(|place| segment_rel(&place.day, &place.stream, &place.dir))
                        .collect();
                    let mut segs = item.refs.clone();
                    for path in &item.paths {
                        if parse_segment_rel(path).is_some() {
                            segs.push(path.clone());
                        }
                    }
                    if !segs.is_empty() {
                        recompose_daylio(
                            journal,
                            &Recompose {
                                segments: &segs,
                                returned: &returned,
                                change,
                                replaced: &|segment| replaced_note(journal, item, segment),
                                timer: self.timer,
                            },
                        )?;
                        for seg in &segs {
                            changed.push(format!("{seg}/note_transcript.md"));
                        }
                    }
                    for place in places {
                        // With no entry that can be read it got no note, and stays as it was.
                        let note = segment_rel(&place.day, &place.stream, &place.dir);
                        let note = journal.join(note).join("note_transcript.md");
                        if !solstone_core_journal_io::paths::path_lexists(&note)
                            .map_err(|error| error.to_string())?
                        {
                            continue;
                        }
                        place_in_daylio_stream(journal, &place)?;
                        // Every try: a stop can come after the place is written and before its
                        // day is queued.
                        targets.push(place);
                    }
                }
                let returned: Vec<String> = files
                    .iter()
                    .filter(|file| crate::body_trash::split_of(file).is_none())
                    .cloned()
                    .chain(changed)
                    .collect();
                self.index.paths_returned(&returned)
            }
        }
        .map_err(|error| format!("search was not updated: {}", error.reason))?;
        queue_days(journal, &targets)?;
        self.made
            .recordings_changed(journal, item, change, &targets)
    }

    fn check_claims(&self, journal: &Path, item: &Item, erase: bool) -> Result<(), String> {
        crate::made_from::check_photo_claims(journal, item, erase)
    }

    fn prepare_erase(&self, journal: &Path, item: &Item) -> Result<(), String> {
        crate::made_from::check_photo_claims(journal, item, true)?;
        self.made.forget_recordings(journal, item)?;
        for target in targets_of(item) {
            let rel = segment_rel(&target.day, &target.stream, &target.dir);
            let held = solstone_core_trash::held_file(journal, &item.id, &rel)
                .map_err(|e| e.to_string())?;
            let coord = solstone_core_segment::photo_receipt::PhotoSegmentCoordinate {
                day: target.day,
                stream: target.stream,
                segment: target.dir,
            };
            crate::made_from::suppress_segment_photo_receipts(journal, &coord, Some(&held))?;
        }
        solstone_core_retention::restore_intent::erase_set_aside(journal, item)
    }

    fn erasing(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let forgot = match &item.unit {
            Unit::Import { source, id } if source == "linkedin" => {
                forget_connections(journal, item, id)
            }
            _ => Ok(()),
        };
        let targets = targets_of(item);
        for target in &targets {
            solstone_core_retention::door::clear_beside_tombstone(journal, target, &item.id)?;
        }
        self.made
            .recordings_erased(journal, item, &targets)
            .and(forgot)
    }
}

/// Let go of every "not them" about a connection this LinkedIn import brought
/// in, unless another import, here or in the trash, still holds the connection.
fn forget_connections(journal: &Path, item: &Item, id: &str) -> Result<(), String> {
    let gone = connections_held(&held_receipt(journal, &item.id, id)?)
        .map_err(|error| error.to_string())?;
    if gone.is_empty() {
        return Ok(());
    }
    // When what the others hold can't be told, no answer is let go. An answer
    // names no one, and losing one could show the wrong person.
    let Some(held) = held_by_others(journal, item) else {
        return Ok(());
    };
    solstone_core_entity::linkedin::forget_connections(journal, &gone, &held)
        .map_err(|error| error.to_string())
}

/// What every other LinkedIn import holds: here, in the trash, or stopped part
/// way between. `None` when any of it can't be read.
fn held_by_others(
    journal: &Path,
    item: &Item,
) -> Option<Vec<solstone_core_entity::linkedin::Marks>> {
    let mut receipts: Vec<PathBuf> =
        solstone_core_journal_io::list_dir_entries(&journal.join("imports"))
            .ok()?
            .into_iter()
            .map(|entry| entry.path.join(LINKEDIN_RECEIPT))
            .collect();
    let trashed = solstone_core_trash::list(journal).ok()?;
    for other in trashed
        .into_iter()
        .chain(solstone_core_trash::moving(journal).ok()?)
    {
        if let Unit::Import { source, id } = &other.unit
            && source == "linkedin"
            && other.id != item.id
        {
            receipts.push(held_receipt(journal, &other.id, id).ok()?);
        }
    }
    let mut held = Vec::new();
    for receipt in receipts {
        held.extend(connections_held(&receipt).ok()?);
    }
    Some(held)
}

const LINKEDIN_RECEIPT: &str = "takeout-linkedin.json";

fn held_receipt(journal: &Path, item: &str, id: &str) -> Result<PathBuf, String> {
    solstone_core_trash::held_file(journal, item, &format!("imports/{id}/{LINKEDIN_RECEIPT}"))
        .map_err(|error| error.to_string())
}

fn connections_held(receipt: &Path) -> std::io::Result<Vec<solstone_core_entity::linkedin::Marks>> {
    #[derive(serde::Deserialize)]
    struct Row {
        marks: Option<solstone_core_entity::linkedin::Marks>,
    }
    let rows: Vec<Row> = match std::fs::read(receipt) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(Vec::new());
        }
        Err(error) => return Err(error),
    };
    Ok(rows.into_iter().filter_map(|row| row.marks).collect())
}

/// What the trash keeps of a Strava item's people and gear lines.
const KEPT_STRAVA_NAMES: &str = "strava-names.json";

/// Keep the lines of `workouts` with item `id` (once), then take them out.
fn keep_strava_names(journal: &Path, id: &str, workouts: &BTreeSet<String>) -> Result<(), String> {
    if solstone_core_trash::kept(journal, id, KEPT_STRAVA_NAMES)
        .map_err(|error| error.to_string())?
        .is_none()
    {
        let lines =
            crate::strava_names::read_strava_names(journal).map_err(|error| error.to_string())?;
        let kept: Vec<_> = workouts
            .iter()
            .filter_map(|workout| lines.get(workout).cloned())
            .collect();
        let bytes = serde_json::to_vec(&kept).map_err(|error| error.to_string())?;
        solstone_core_trash::keep(journal, id, KEPT_STRAVA_NAMES, &bytes)
            .map_err(|error| format!("its people and gear weren't kept: {error}"))?;
    }
    crate::strava_names::take_strava_names_held(journal, workouts)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Put back the lines kept with item `id`, if any.
fn put_back_strava_names(journal: &Path, id: &str) -> Result<(), String> {
    let Some(bytes) = solstone_core_trash::kept(journal, id, KEPT_STRAVA_NAMES)
        .map_err(|error| error.to_string())?
    else {
        return Ok(());
    };
    let kept: Vec<crate::strava_names::StravaNamesLine> = serde_json::from_slice(&bytes)
        .map_err(|error| format!("its kept people and gear are unreadable: {error}"))?;
    crate::strava_names::put_back_strava_names_held(journal, &kept)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;
    use solstone_core_removals::Page;
    use solstone_core_retention::NoIndex;
    use std::fs;
    use tempfile::TempDir;

    const ID: &str = "20260801_090000";
    const OTHER: &str = "20260801_100000";

    fn write(root: &Path, rel: &str, bytes: &[u8]) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn published(root: &Path, id: &str, segments: &[(&str, &str, &str)]) {
        let segments: Vec<Value> = segments
            .iter()
            .map(|(day, stream, key)| {
                serde_json::json!({"day": day, "segment": key, "stream": stream,
                    "outcome": {"status": "bound", "prev_day": null, "prev_segment": null, "seq": 1}})
            })
            .collect();
        write(
            root,
            &format!("imports/{id}/imported.json"),
            serde_json::json!({"schema": "solstone.import.publication.v2", "status": "success",
                "segments": segments, "indexing": {"queued": [], "declined": [], "errored": []},
                "day_markers": []})
            .to_string()
            .as_bytes(),
        );
        write(
            root,
            &format!("imports/{id}/import.json"),
            serde_json::json!({"import_id": id, "original_filename": "notes.ics"})
                .to_string()
                .as_bytes(),
        );
        write(
            root,
            &format!("imports/{id}/manifest.json"),
            br#"{"source_type": "ics"}"#,
        );
    }

    /// A journal with two calendar imports: each has a segment of its own, and
    /// they share one, where each keeps its own calendar file.
    fn journal() -> TempDir {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        published(
            root.path(),
            ID,
            &[
                ("20260801", "import.ics", "090000_300"),
                ("20260802", "import.ics", "090000_300"),
            ],
        );
        published(
            root.path(),
            OTHER,
            &[
                ("20260802", "import.ics", "090000_300"),
                ("20260803", "import.ics", "090000_300"),
            ],
        );
        for (day, owner) in [("20260801", ID), ("20260803", OTHER)] {
            write(
                root.path(),
                &format!("chronicle/{day}/import.ics/090000_300/event_transcript.md"),
                owner.as_bytes(),
            );
        }
        let shared = "chronicle/20260802/import.ics/090000_300";
        write(
            root.path(),
            &format!("{shared}/event_transcript.md"),
            b"last writer",
        );
        for id in [ID, OTHER] {
            write(
                root.path(),
                &format!("{shared}/calendar_{id}.jsonl"),
                format!("{{\"import\":\"{id}\"}}\n").as_bytes(),
            );
        }
        root
    }

    fn surface() -> Surface {
        Surface::Web { page: Page::Import }
    }

    fn trash(root: &Path) -> Item {
        Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, ID, Action::ImportDelete, surface())
            .unwrap()
    }

    #[test]
    fn dynamic_import_movement_and_segment_deletion_fence_refuse_instead_of_locking_each_other() {
        let temp = journal();
        let root = temp.path();
        let mut item = trash(root);
        let kind = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade);
        solstone_core_trash::attach(root, &[&kind], &item.id, Action::Recover, surface()).unwrap();
        item.state = solstone_core_trash::State::Detaching;
        let other_root = root.to_path_buf();
        let (ready, acquired) = std::sync::mpsc::channel();
        let (attempt, proceed) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            // The direct removal door holds this exact segment lock before
            // attempting its entity-trust fence. Omit its admission layer so
            // the test reaches this inversion rather than an earlier refusal.
            let segment = solstone_core_journal_io::hold_lock(
                other_root.join("chronicle/20260801/import.ics/090000_300"),
                solstone_core_journal_io::LockOptions::default(),
            )
            .unwrap();
            ready.send(()).unwrap();
            proceed.recv().unwrap();
            let refused =
                solstone_core_entity::faceprints::hold_source_removal(&other_root).is_err();
            drop(segment);
            refused
        });
        acquired.recv().unwrap();
        let held = kind.hold(root, &item).unwrap();
        attempt.send(()).unwrap();
        held.moving("chronicle/20260801/import.ics/090000_300")
            .unwrap();
        drop(held);
        assert!(worker.join().unwrap());
        assert!(
            root.join("chronicle/20260801/import.ics/090000_300/event_transcript.md")
                .is_file()
        );
    }

    #[test]
    fn the_newest_import_held_finished_and_is_still_here() {
        let root = journal();
        let held = || newest_import_held(root.path());
        assert_eq!(held().as_deref(), Some(OTHER));

        // A later one that failed, or brought nothing in, isn't it.
        published(root.path(), "20260801_110000", &[]);
        write(
            root.path(),
            "imports/20260801_120000/imported.json",
            serde_json::json!({"schema": "solstone.import.publication.v2", "status": "failure",
                "segments": [{"day": "20260803", "segment": "090000_300", "stream": "import.ics",
                    "outcome": {"status": "bound", "prev_day": null, "prev_segment": null, "seq": 1}}],
                "indexing": {"queued": [], "declined": [], "errored": []}, "day_markers": []})
            .to_string()
            .as_bytes(),
        );
        assert_eq!(held().as_deref(), Some(OTHER));

        // A deleted segment leaves its folder behind, and holds nothing.
        let delete = |day: &str| {
            let place = format!("chronicle/{day}/import.ics/090000_300");
            fs::remove_dir_all(root.path().join(&place)).unwrap();
            write(root.path(), &format!("{place}/tombstone.json"), b"{}");
        };
        delete("20260803");
        delete("20260802");
        assert_eq!(held().as_deref(), Some(ID));
        delete("20260801");
        assert_eq!(held(), None);

        // What a merged journal brought in is wherever that journal kept it.
        write(
            root.path(),
            "imports/20260801_130000/import.json",
            br#"{"import_id": "20260801_130000", "processing_completed": true, "merge_summary": {"segments_copied": 1}}"#,
        );
        assert_eq!(held(), None);
        // An agent's note is nothing it brought in.
        write(
            root.path(),
            "chronicle/20260101/agent-memory-notes/090000_300/note.md",
            b"A note.\n",
        );
        assert_eq!(held(), None);
        write(
            root.path(),
            "chronicle/20260101/phone.audio/090000_300/audio.jsonl",
            b"{}\n",
        );
        assert_eq!(held().as_deref(), Some("20260801_130000"));
        // One that copied nothing brought nothing in.
        write(
            root.path(),
            "imports/20260801_140000/import.json",
            br#"{"import_id": "20260801_140000", "processing_completed": true, "merge_summary": {"segments_copied": 0}}"#,
        );
        assert_eq!(held().as_deref(), Some("20260801_130000"));

        // A recording whose transcript came after its import stopped waiting
        // finished then, though its record was written before.
        let audio = "20260801_150000";
        write(
            root.path(),
            &format!("imports/{audio}/import.json"),
            serde_json::json!({"original_filename": "memo.m4a", "source": "audio",
                "attempt": {"attempt_id": format!("{audio}:1"), "generation": 1, "state": "unconfirmed",
                    "started_at_ms": 1_785_600_000_000_u64, "finished_at_ms": 1_785_600_030_000_u64,
                    "duration_ms": 30_000}})
            .to_string()
            .as_bytes(),
        );
        write(
            root.path(),
            &format!("imports/{audio}/imported.json"),
            serde_json::json!({"schema": "solstone.import.publication.v1", "status": "success",
                "segments": [{"day": "20260804", "segment": "120000_300", "stream": "import.audio",
                    "outcome": {"status": "bound", "prev_day": null, "prev_segment": null, "seq": 1}}],
                "indexing": {"published": [], "declined": [], "errored": []}, "day_markers": []})
            .to_string()
            .as_bytes(),
        );
        let segment = "chronicle/20260804/import.audio/120000_300";
        write(
            root.path(),
            &format!("{segment}/imported_audio.m4a"),
            b"audio",
        );
        write(
            root.path(),
            &format!("{segment}/imported_audio.jsonl"),
            br#"{"_solstone_processing": {"schema": "solstone.processing.v1", "state": "analyzed", "handler": "transcribe", "input_size": 5}}
"#,
        );
        assert_eq!(held().as_deref(), Some(audio));
    }

    #[test]
    fn an_import_lists_its_own_segments_and_only_its_files_in_a_shared_one() {
        let root = journal();
        let things = import_things(root.path(), ID).unwrap();
        assert_eq!(things.source, "ics");
        assert_eq!(things.record, format!("imports/{ID}"));
        assert_eq!(
            things.segments,
            vec!["chronicle/20260801/import.ics/090000_300".to_owned()]
        );
        assert_eq!(
            things.files,
            vec![format!(
                "chronicle/20260802/import.ics/090000_300/calendar_{ID}.jsonl"
            )]
        );
    }

    #[test]
    fn trash_moves_the_import_whole_and_leaves_the_other_import_as_it_was() {
        let root = journal();
        let item = trash(root.path());
        assert_eq!(item.label.as_deref(), Some("notes.ics"));
        assert!(!root.path().join("imports").join(ID).exists());
        // Its own segment holds only the tombstone now.
        let own = root.path().join("chronicle/20260801/import.ics/090000_300");
        let names: Vec<_> = fs::read_dir(&own)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(names, vec!["tombstone.json".to_owned()]);
        // The shared segment keeps the other import's file and the transcript.
        let shared = root.path().join("chronicle/20260802/import.ics/090000_300");
        assert!(shared.join(format!("calendar_{OTHER}.jsonl")).is_file());
        assert!(shared.join("event_transcript.md").is_file());
        assert!(!shared.join(format!("calendar_{ID}.jsonl")).exists());
        // The other import is untouched.
        assert!(root.path().join("imports").join(OTHER).is_dir());
        assert!(
            root.path()
                .join("chronicle/20260803/import.ics/090000_300/event_transcript.md")
                .is_file()
        );
        assert!(import_things(root.path(), ID).is_none());
    }

    #[test]
    fn recover_puts_every_part_back_exactly() {
        let root = journal();
        let before = import_things(root.path(), ID).unwrap();
        let item = trash(root.path());
        crate::trash_kinds::with_kinds(root.path(), |kinds| {
            solstone_core_trash::attach(root.path(), kinds, &item.id, Action::Recover, surface())
        })
        .unwrap();
        assert_eq!(import_things(root.path(), ID).unwrap(), before);
        assert_eq!(
            fs::read(
                root.path()
                    .join("chronicle/20260801/import.ics/090000_300/event_transcript.md")
            )
            .unwrap(),
            ID.as_bytes()
        );
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
    }

    #[test]
    fn erase_unlinks_the_import_and_nothing_else() {
        let root = journal();
        let item = trash(root.path());
        crate::trash_kinds::with_kinds(root.path(), |kinds| {
            solstone_core_trash::erase(root.path(), kinds, &item.id, Action::Erase, surface())
        })
        .unwrap();
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
        assert!(!root.path().join("imports").join(ID).exists());
        assert!(root.path().join("imports").join(OTHER).is_dir());
        assert!(
            root.path()
                .join(format!(
                    "chronicle/20260802/import.ics/090000_300/calendar_{OTHER}.jsonl"
                ))
                .is_file()
        );
    }

    #[test]
    fn a_set_of_imports_moves_each_as_its_own_item() {
        let root = journal();
        let chosen: Vec<solstone_core_trash::Chosen> = [ID, OTHER]
            .iter()
            .map(|id| {
                let things = import_things(root.path(), id).unwrap();
                solstone_core_trash::Chosen {
                    unit: Unit::Import {
                        source: things.source.clone(),
                        id: (*id).to_owned(),
                    },
                    paths: things.paths(),
                    label: None,
                }
            })
            .collect();
        let results = crate::trash_kinds::with_kinds(root.path(), |kinds| {
            solstone_core_trash::detach_set(
                root.path(),
                kinds,
                chosen,
                Action::ImportDelete,
                surface(),
                false,
            )
        })
        .unwrap();
        assert!(
            results
                .iter()
                .all(|result| matches!(result, solstone_core_trash::SetResult::Moved { .. }))
        );
        assert_eq!(solstone_core_trash::list(root.path()).unwrap().len(), 2);
        assert!(!root.path().join("imports").join(OTHER).exists());
        // The segment both shared went with the last of them: nothing of
        // either is left to read.
        let shared = "chronicle/20260802/import.ics/090000_300";
        assert!(!live_segment(root.path(), shared));
        assert_eq!(
            solstone_core_trash::holders(root.path(), shared, "")
                .unwrap()
                .len(),
            1
        );
    }

    fn recover(root: &Path, id: &str) -> Result<Item, TrashError> {
        crate::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::attach(root, kinds, id, Action::Recover, surface())
        })
    }

    fn trash_other(root: &Path) -> Item {
        Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, OTHER, Action::ImportDelete, surface())
            .unwrap()
    }

    #[test]
    fn an_import_whose_shared_segment_went_with_another_waits_for_it() {
        let root = journal();
        let first = trash(root.path());
        let second = trash_other(root.path());
        // The first one's own file sits in a segment the second one took.
        let error = recover(root.path(), &first.id).unwrap_err();
        assert!(matches!(&error, TrashError::Held(reason) if reason == SHARED_IN_TRASH));
        recover(root.path(), &second.id).unwrap();
        recover(root.path(), &first.id).unwrap();
        let shared = root.path().join("chronicle/20260802/import.ics/090000_300");
        for file in [
            format!("calendar_{ID}.jsonl"),
            format!("calendar_{OTHER}.jsonl"),
            "event_transcript.md".to_owned(),
        ] {
            assert!(shared.join(&file).is_file(), "{file}");
        }
        assert!(live_segment(
            root.path(),
            "chronicle/20260802/import.ics/090000_300"
        ));
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
    }

    #[test]
    fn an_import_comes_back_into_a_shared_segment_another_erased() {
        let root = journal();
        let first = trash(root.path());
        let second = trash_other(root.path());
        crate::trash_kinds::with_kinds(root.path(), |kinds| {
            solstone_core_trash::erase(root.path(), kinds, &second.id, Action::Erase, surface())
        })
        .unwrap();
        recover(root.path(), &first.id).unwrap();
        // Its own file is back and seen; what only the other held is gone.
        let shared = "chronicle/20260802/import.ics/090000_300";
        assert!(live_segment(root.path(), shared));
        assert!(
            root.path()
                .join(shared)
                .join(format!("calendar_{ID}.jsonl"))
                .is_file()
        );
        assert!(
            !root
                .path()
                .join(shared)
                .join(format!("calendar_{OTHER}.jsonl"))
                .exists()
        );
    }

    #[test]
    fn a_running_import_is_held() {
        let root = journal();
        let now = 1_700_000_000_000;
        crate::admit_running_attempt(root.path(), ID, now, None).unwrap();
        let error = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root.path(), ID, Action::ImportDelete, surface())
            .unwrap_err();
        assert_eq!(failure_key(&error), "importing");
        assert!(root.path().join("imports").join(ID).is_dir());
        crate::metadata::release_attempt(root.path(), ID);
    }

    #[test]
    fn a_legacy_record_names_its_segments_through_the_files_it_created() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            &format!("imports/{ID}/imported.json"),
            serde_json::json!({"all_created_files": [
                "20260805/import.ics/090000_300/event_transcript.md",
                "20260805/import.ics/093000_300/event_transcript.md"
            ], "segments": ["090000_300", "093000_300"], "source_type": "ics"})
            .to_string()
            .as_bytes(),
        );
        for key in ["090000_300", "093000_300"] {
            write(
                root.path(),
                &format!("chronicle/20260805/import.ics/{key}/event_transcript.md"),
                b"event",
            );
        }
        let things = import_things(root.path(), ID).unwrap();
        assert_eq!(
            things.segments,
            vec![
                "chronicle/20260805/import.ics/090000_300".to_owned(),
                "chronicle/20260805/import.ics/093000_300".to_owned(),
            ]
        );
    }

    #[test]
    fn a_legacy_record_with_absolute_paths_names_its_segments_and_what_it_shares() {
        let root = journal();
        let shared = "chronicle/20260802/import.ics/090000_300";
        write(
            root.path(),
            "imports/20260801_120000/imported.json",
            serde_json::json!({"all_created_files": [
                format!("/home/owner/journal/{shared}/event_transcript.md")
            ], "source_type": "ics"})
            .to_string()
            .as_bytes(),
        );
        // `OTHER` goes; the older record still names the segment, so `ID` can't
        // take it whole.
        trash_other(root.path());
        let things = import_things(root.path(), ID).unwrap();
        assert!(!things.segments.contains(&shared.to_owned()));
        assert_eq!(things.files, vec![format!("{shared}/calendar_{ID}.jsonl")]);
    }

    #[test]
    fn an_erased_archive_leaves_nothing_in_the_claims_database() {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("imports").join(ID)).unwrap();
        let conn =
            rusqlite::Connection::open(crate::audio_archive::claims::claim_db_path(root.path()))
                .unwrap();
        conn.execute_batch(
            "CREATE TABLE audio_archive_run (archive_identity TEXT PRIMARY KEY, import_id TEXT);
             INSERT INTO audio_archive_run VALUES ('live','20260801_090000'),
                ('trashed','20260801_100000'),('erased','20260801_110000');",
        )
        .unwrap();
        drop(conn);
        let held = |id: &str| id == OTHER;
        let forgotten = crate::audio_archive::claims::forget_gone_runs(root.path(), &held).unwrap();
        assert_eq!(forgotten, 1);
        let conn =
            rusqlite::Connection::open(crate::audio_archive::claims::claim_db_path(root.path()))
                .unwrap();
        let left: Vec<String> = conn
            .prepare("SELECT archive_identity FROM audio_archive_run ORDER BY 1")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(left, vec!["live".to_owned(), "trashed".to_owned()]);
    }

    #[test]
    fn a_body_cards_upload_that_stopped_early_deletes_as_its_cards_kind() {
        // Saved as a generic upload, stopped before it wrote a manifest or a
        // publication record: the card's hint says what it is, and it deletes.
        let journal = tempfile::tempdir().unwrap();
        let dir = journal.path().join(IMPORTS_DIR).join("20261109_225511");
        std::fs::create_dir_all(&dir).unwrap();
        for (hint, kind) in [
            ("strava", "strava"),
            ("apple_health", "apple_health"),
            ("oura", "oura"),
            ("", "text"),
        ] {
            let mut record = serde_json::json!({"source": "text"});
            if !hint.is_empty() {
                record["source_hint"] = serde_json::json!(hint);
            }
            std::fs::write(dir.join("import.json"), record.to_string()).unwrap();
            let source = source_of(journal.path(), "20261109_225511");
            assert!(source == kind || hint.is_empty(), "{hint:?}: {source}");
            assert!(deletes_here(&source), "{hint:?}");
            let things = import_things(journal.path(), "20261109_225511").unwrap();
            assert_eq!(things.paths(), vec!["imports/20261109_225511".to_owned()]);
        }
    }

    #[test]
    fn deletes_here_leaves_only_merges_alone() {
        for source in ["journal_archive", "archive"] {
            assert!(!deletes_here(source), "{source}");
        }
        for source in [
            "strava",
            "apple_health",
            "oura",
            "document",
            "image",
            "text",
            "audio",
            "audio_archive",
            "ics",
            "chatgpt",
            // A kind that went unrecorded is still its record and segments.
            "import",
        ] {
            assert!(deletes_here(source), "{source}");
        }
    }

    const APPLE_A: &str = "20261001_090000";
    const APPLE_B: &str = "20261020_090000";

    fn body_row(id: &str, run: &str) -> String {
        serde_json::json!({"id": id, "kind": "reading", "at": "2026-10-01T06:10:00+00:00",
            "by": "Watch", "type": "heart_rate", "value": "60", "unit": "count/min",
            "label": "heart rate", "v": 1, "source": "apple_health", "run": run})
        .to_string()
    }

    fn window(root: &Path, key: &str, rows: &[(&str, &str)]) -> String {
        let rel = format!("chronicle/20261001/import.apple_health/{key}");
        let text: Vec<String> = rows.iter().map(|(id, run)| body_row(id, run)).collect();
        write(
            root,
            &format!("{rel}/body.jsonl"),
            text.join("\n").as_bytes(),
        );
        rel
    }

    fn apple_import(root: &Path, id: &str, keys: &[&str]) {
        write(
            root,
            &format!("imports/{id}/manifest.json"),
            br#"{"source_type": "apple_health"}"#,
        );
        write(
            root,
            &format!("imports/{id}/import.json"),
            serde_json::json!({"import_id": id, "original_filename": "export.zip"})
                .to_string()
                .as_bytes(),
        );
        let windows: Vec<Value> = keys
            .iter()
            .map(|key| serde_json::json!([key, 1, 0, 0]))
            .collect();
        write(
            root,
            &format!("imports/{id}/body-touched.jsonl"),
            format!(
                "{}\n",
                serde_json::json!({"day": "20261001", "windows": windows})
            )
            .as_bytes(),
        );
    }

    fn ids_in(root: &Path, rel: &str) -> Vec<String> {
        let text = fs::read_to_string(root.join(rel)).unwrap_or_default();
        solstone_core_format::content::body_records::decode_rows(&text)
            .unwrap()
            .into_iter()
            .map(|row| row.id)
            .collect()
    }

    #[test]
    fn a_body_import_takes_every_row_it_wrote_and_nothing_else() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        let only_a = window(root, "060000_3600", &[("a1", APPLE_A)]);
        let both = window(root, "070000_3600", &[("a2", APPLE_A), ("b1", APPLE_B)]);
        let only_b = window(root, "080000_3600", &[("b2", APPLE_B)]);
        // A row of A's that B refiled into a sibling only B lists.
        let refiled = window(root, "060000_3602", &[("a3", APPLE_A)]);
        // B carried on A: it lists A's window too, where it changed nothing.
        apple_import(root, APPLE_A, &["060000_3600", "070000_3600"]);
        apple_import(
            root,
            APPLE_B,
            &["060000_3602", "070000_3600", "080000_3600"],
        );
        // A's run stopped and left its folder, its staging A's scratch.
        write(
            root,
            "imports/.apple_health-run/state.json",
            serde_json::json!({"import_id": APPLE_A})
                .to_string()
                .as_bytes(),
        );

        let a = import_things(root, APPLE_A).unwrap();
        assert_eq!(a.segments, vec![only_a.clone(), refiled.clone()], "{a:?}");
        assert_eq!(a.files, vec![format!("{both}/body.{APPLE_A}.jsonl")]);
        assert_eq!(a.refs(), vec![both.clone()]);

        let a_item = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, APPLE_A, Action::ImportDelete, surface())
            .unwrap();
        assert!(root.join(&only_a).join("tombstone.json").is_file());
        assert!(root.join(&refiled).join("tombstone.json").is_file());
        assert_eq!(
            ids_in(root, &format!("{both}/body.jsonl")),
            vec!["b1"],
            "B's row stays"
        );
        assert!(!root.join(format!("{both}/body.{APPLE_A}.jsonl")).exists());
        assert!(
            !root.join("imports/.apple_health-run").exists(),
            "its run's scratch goes"
        );

        // B now holds the hour alone and takes it whole, with only its rows.
        let b = import_things(root, APPLE_B).unwrap();
        assert_eq!(b.segments, vec![both.clone(), only_b.clone()], "{b:?}");
        let b_item = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, APPLE_B, Action::ImportDelete, surface())
            .unwrap();
        // A can't come back while B holds the hour they shared.
        let kinds: [&dyn Kind; 1] = [&Imports::new(
            &NoIndex,
            &solstone_core_retention::made_from::NothingMade,
        )];
        let refused =
            solstone_core_trash::attach(root, &kinds, &a_item.id, Action::Recover, surface());
        assert!(
            matches!(&refused, Err(TrashError::Held(reason)) if reason == SHARED_IN_TRASH),
            "{refused:?}"
        );
        // B erased: A comes back, its row into the hour it shared, nothing of B's.
        crate::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::erase(root, kinds, &b_item.id, Action::Erase, surface())
        })
        .unwrap();
        solstone_core_trash::attach(root, &kinds, &a_item.id, Action::Recover, surface()).unwrap();
        assert_eq!(ids_in(root, &format!("{only_a}/body.jsonl")), vec!["a1"]);
        assert_eq!(ids_in(root, &format!("{both}/body.jsonl")), vec!["a2"]);
        assert!(!root.join(&both).join("tombstone.json").exists());
        assert!(!root.join(format!("{both}/body.{APPLE_A}.jsonl")).exists());
    }

    #[test]
    fn a_split_stopped_part_way_is_finished_and_takes_nothing_twice() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        let both = window(root, "070000_3600", &[("a2", APPLE_A), ("b1", APPLE_B)]);
        apple_import(root, APPLE_A, &["070000_3600"]);
        apple_import(root, APPLE_B, &["070000_3600"]);
        let split = format!("{both}/body.{APPLE_A}.jsonl");
        // Stopped after the split file was written, before the window was.
        write(root, &split, body_row("a2", APPLE_A).as_bytes());
        crate::body_trash::split_out(root, &split).unwrap();
        assert_eq!(ids_in(root, &format!("{both}/body.jsonl")), vec!["b1"]);
        assert_eq!(ids_in(root, &split), vec!["a2"]);
        // Again, with nothing left of A's in the window: unchanged.
        crate::body_trash::split_out(root, &split).unwrap();
        assert_eq!(ids_in(root, &split), vec!["a2"]);
        assert!(solstone_core_segment::is_body_only_dir(
            "import.apple_health",
            &root.join(&both)
        ));
        let item = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, APPLE_A, Action::ImportDelete, surface())
            .unwrap();
        assert_eq!(
            item.paths,
            vec![format!("imports/{APPLE_A}"), split.clone()]
        );
        assert_eq!(ids_in(root, &format!("{both}/body.jsonl")), vec!["b1"]);
    }

    #[test]
    fn a_strava_import_takes_its_tiles_and_a_workout_takes_every_day_of_itself() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        write(
            root,
            "imports/20261001_090000/manifest.json",
            br#"{"source_type": "strava"}"#,
        );
        write(
            root,
            "imports/20261002_090000/manifest.json",
            br#"{"source_type": "strava"}"#,
        );
        let tile = |day: &str, key: &str, import: &str, activity: u64| {
            let rel = format!("chronicle/{day}/import.strava/{key}");
            write(
                root,
                &format!("{rel}/workout.json"),
                serde_json::json!({"import_id": import, "activity_id": activity})
                    .to_string()
                    .as_bytes(),
            );
            rel
        };
        // Workout 7 runs past midnight; workout 8 came with the later import.
        let first = tile("20261001", "233000_1800", "20261001_090000", 7);
        let second = tile("20261002", "000000_1800", "20261001_090000", 7);
        let later = tile("20261002", "090000_300", "20261002_090000", 8);
        write(
            root,
            "imports/.strava-owner-words.jsonl",
            b"{\"activity_id\":\"7\",\"day\":\"20261001\",\"entities\":[{\"name\":\"Ann\",\"type\":\"Person\"}]}\n{\"activity_id\":\"8\",\"day\":\"20261002\",\"entities\":[]}\n",
        );

        let things = import_things(root, "20261001_090000").unwrap();
        assert_eq!(things.segments, vec![first.clone(), second.clone()]);
        assert_eq!(things.workouts.len(), 1);

        let item = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash_workout(
                root,
                "7",
                Action::WorkoutDelete,
                Surface::Web { page: Page::Body },
            )
            .unwrap();
        assert_eq!(item.paths, vec![first.clone(), second.clone()]);
        assert!(matches!(&item.unit, Unit::Workout { day: Some(day), .. } if day == "20261001"));
        assert!(root.join(&later).join("workout.json").is_file());
        // Its people and gear leave with it, and come back with it.
        let names = |root: &Path| {
            crate::strava_names::read_strava_names(root)
                .unwrap()
                .into_keys()
                .collect::<Vec<_>>()
        };
        assert_eq!(names(root), vec!["8".to_owned()]);
        let imports = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade);
        solstone_core_trash::attach(root, &[&imports], &item.id, Action::Recover, surface())
            .unwrap();
        assert_eq!(names(root), vec!["7".to_owned(), "8".to_owned()]);
        assert_eq!(
            crate::strava_names::read_strava_names(root).unwrap()["7"].entities[0].name,
            "Ann"
        );
        imports
            .trash_workout(
                root,
                "7",
                Action::WorkoutDelete,
                Surface::Web { page: Page::Body },
            )
            .unwrap();
        assert_eq!(names(root), vec!["8".to_owned()]);
    }

    // Waits out the source lock's two seconds, so it runs in the full gate.
    #[cfg(feature = "full-tests")]
    #[test]
    fn a_running_strava_import_holds_its_workouts() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        write(
            root,
            "imports/20261002_090000/manifest.json",
            br#"{"source_type": "strava"}"#,
        );
        let tile = "chronicle/20261002/import.strava/090000_300/workout.json";
        write(
            root,
            tile,
            br#"{"import_id": "20261002_090000", "activity_id": 8}"#,
        );
        let held = crate::body_trash::hold_source_lock(root, "strava").unwrap();
        let refused = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash_workout(
                root,
                "8",
                Action::WorkoutDelete,
                Surface::Web { page: Page::Body },
            );
        drop(held);
        assert!(
            matches!(&refused, Err(TrashError::Held(reason)) if reason == SOURCE_IMPORTING),
            "{refused:?}"
        );
        assert!(root.join(tile).is_file());
    }

    /// An item of `source` stopped part way, as a stop leaves one.
    fn stopped_item(root: &Path, source: &str) {
        let id = "20261110T000000000Z-0000abcd";
        write(
            root,
            &format!(".trash/{id}/item.json"),
            serde_json::json!({"schema": 1, "id": id, "state": "detaching",
                "unit": {"kind": "import", "source": source, "id": "20261001_080000"},
                "action": "import_delete", "surface": "web", "page": "import",
                "trashed_at": "2026-11-10T00:00:00.000Z", "erase_at": "2026-11-17T00:00:00.000Z",
                "paths": ["imports/20261001_080000"], "bytes": 0})
            .to_string()
            .as_bytes(),
        );
    }

    #[test]
    fn one_step_of_a_body_source_at_a_time_and_others_go_through() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        window(root, "060000_3600", &[("a1", APPLE_A)]);
        apple_import(root, APPLE_A, &["060000_3600"]);
        stopped_item(root, "apple_health");
        assert!(crate::body_trash::source_trash_moving(root, "apple_health"));
        assert!(!crate::body_trash::source_trash_moving(root, "oura"));
        let refused = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, APPLE_A, Action::ImportDelete, surface());
        assert!(
            matches!(&refused, Err(error) if failure_key(error) == "busy"),
            "{refused:?}"
        );
        assert!(
            root.join("chronicle/20261001/import.apple_health/060000_3600/body.jsonl")
                .is_file()
        );
        // Another source isn't held up.
        trash(journal().path());
    }

    #[test]
    fn a_trash_record_that_cant_be_read_holds_every_body_source() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            ".trash/20261110T000000000Z-0000abcd/item.json",
            b"{not json",
        );
        for source in ["strava", "apple_health", "oura"] {
            assert!(
                crate::body_trash::source_trash_moving(root, source),
                "{source}"
            );
        }
    }

    #[test]
    fn a_workout_with_a_piece_that_cant_be_read_moves_nothing() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        let tile = "chronicle/20261001/import.strava/233000_1800";
        write(
            root,
            &format!("{tile}/workout.json"),
            br#"{"import_id": "20261001_090000", "activity_id": 7}"#,
        );
        write(
            root,
            "chronicle/20261002/import.strava/000000_1800/workout.json",
            b"{cut sh",
        );
        let refused = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash_workout(
                root,
                "7",
                Action::WorkoutDelete,
                Surface::Web { page: Page::Body },
            );
        assert!(
            matches!(&refused, Err(TrashError::Held(reason)) if reason == WORKOUT_UNREADABLE),
            "{refused:?}"
        );
        assert!(root.join(tile).join("workout.json").is_file());
    }

    #[test]
    fn a_run_state_that_cant_be_read_refuses_the_delete() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        window(root, "060000_3600", &[("a1", APPLE_A)]);
        apple_import(root, APPLE_A, &["060000_3600"]);
        write(root, "imports/.apple_health-run/state.json", b"{cut");
        let refused = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, APPLE_A, Action::ImportDelete, surface());
        assert!(
            matches!(&refused, Err(TrashError::Held(reason)) if reason == PART_UNREADABLE),
            "{refused:?}"
        );
        assert!(
            root.join("imports/.apple_health-run/state.json").is_file(),
            "left as it was"
        );
    }

    #[test]
    fn an_oura_imports_delete_adds_what_it_takes_to_the_syncs_record() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        write(
            root,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        let oura = |id: &str, run: &str| {
            serde_json::json!({"id": id, "kind": "dated", "date": "2026-10-01", "by": "Oura",
                "type": "daily_readiness", "label": "readiness", "v": 1, "source": "oura", "run": run})
            .to_string()
        };
        let day = "chronicle/20261001/import.oura/000000_86400";
        write(
            root,
            &format!("{day}/body.jsonl"),
            format!("{}\n{}", oura("r1", APPLE_A), oura("r2", APPLE_B)).as_bytes(),
        );
        for id in [APPLE_A, APPLE_B] {
            write(
                root,
                &format!("imports/{id}/manifest.json"),
                br#"{"source_type": "oura"}"#,
            );
            write(
                root,
                &format!("imports/{id}/body-touched.jsonl"),
                b"{\"day\":\"20261001\",\"windows\":[[\"000000_86400\",1,0,0]]}\n",
            );
        }
        // No record yet: the delete starts it from what's here, then adds its own.
        Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
            .trash(root, APPLE_A, Action::ImportDelete, surface())
            .unwrap();
        let fetched = crate::oura_fetched::Fetched::load(root).unwrap();
        assert!(fetched.contains("r1"), "the row it took");
        assert!(
            fetched.contains("r2"),
            "the row that stays was already fetched"
        );
        assert_eq!(ids_in(root, &format!("{day}/body.jsonl")), vec!["r2"]);
    }

    #[test]
    fn a_step_part_way_past_two_sweeps_says_it_couldnt_finish() {
        let root = TempDir::new().unwrap();
        let root = root.path();
        // Stopped long ago.
        stopped_item(root, "oura");
        assert_eq!(
            crate::body_trash::source_trash_held(root, "oura", ""),
            Some(crate::body_trash::TRASH_STUCK)
        );
        // Stopped just now: it's still finishing.
        let id = "20261110T000000000Z-0000abcd";
        let path = root.join(format!(".trash/{id}/item.json"));
        let mut item: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        item["trashed_at"] = Value::String(solstone_core_time::utc_rfc3339(jiff::Timestamp::now()));
        fs::write(&path, item.to_string()).unwrap();
        assert_eq!(
            crate::body_trash::source_trash_held(root, "oura", ""),
            Some(crate::body_trash::TRASH_MOVING)
        );
        assert_eq!(crate::body_trash::source_trash_held(root, "oura", id), None);
    }

    #[test]
    fn a_fixed_key_import_with_part_deleted_takes_its_file_again() {
        let root = journal();
        let manifest = root.path().join(format!("imports/{ID}/manifest.json"));
        assert!(
            !reimport_brings_back(root.path(), &manifest),
            "all of it is here"
        );
        // One of its segments deleted on its own.
        let gone = root.path().join("chronicle/20260801/import.ics/090000_300");
        fs::remove_dir_all(&gone).unwrap();
        fs::create_dir_all(&gone).unwrap();
        fs::write(gone.join("tombstone.json"), b"{}").unwrap();
        assert!(reimport_brings_back(root.path(), &manifest));
        // A next-free-key kind would copy what's live: its file stays imported.
        fs::write(&manifest, br#"{"source_type": "document"}"#).unwrap();
        assert!(!reimport_brings_back(root.path(), &manifest));
    }

    #[test]
    fn test_moved_daylio_neighbor() {
        let temp = journal();
        let root = temp.path();
        let id_del = "20260407_100000";
        let id_neigh = "20260407_120000";

        // Setup deleted import folder
        write(
            root,
            &format!("imports/{id_del}/import.json"),
            br#"{"source_hint":"daylio","original_filename":"daylio.csv"}"#,
        );
        write(
            root,
            &format!("imports/{id_del}/manifest.json"),
            br#"{"source_type":"daylio","files_created":["chronicle/20260407/import.daylio/091500_300/note_transcript.md"]}"#,
        );

        // Setup neighbor import folder
        write(
            root,
            &format!("imports/{id_neigh}/import.json"),
            br#"{"source_hint":"daylio","original_filename":"daylio.csv"}"#,
        );
        write(
            root,
            &format!("imports/{id_neigh}/manifest.json"),
            br#"{"source_type":"daylio","files_created":["chronicle/20260407/import.daylio/091500_300/note_transcript.md"]}"#,
        );

        // Setup entries
        let occ_del = serde_json::json!({
            "import_id": id_del,
            "day": "20260407",
            "segment": "101500_300",
            "occurrence": {"id": "occ_del"}
        });
        write(
            root,
            "config/daylio-imports/entries/occ_del.json",
            occ_del.to_string().as_bytes(),
        );

        let occ_neigh = serde_json::json!({
            "import_id": id_neigh,
            "day": "20260407",
            "segment": "091500_300",
            "occurrence": {"id": "occ_neigh"}
        });
        write(
            root,
            "config/daylio-imports/entries/occ_neigh.json",
            occ_neigh.to_string().as_bytes(),
        );

        // Setup chronicle directories and notes
        let seg_neigh_rel = "chronicle/20260407/import.daylio/091500_300";
        let seg_del_rel = "chronicle/20260407/import.daylio/101500_300";
        let neigh_note_bytes = b"## Neighbor Note\n\nneighbor text\n";
        let del_note_bytes = b"## Deleted Note\n\ndeleted text\n";

        write(
            root,
            &format!("{seg_neigh_rel}/note_transcript.md"),
            neigh_note_bytes,
        );
        write(
            root,
            &format!("{seg_del_rel}/note_transcript.md"),
            del_note_bytes,
        );

        let imports = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade);
        let _trash_item = imports
            .trash(root, id_del, Action::ImportDelete, surface())
            .unwrap();

        // Neighbor note bytes in 091500_300 are unchanged and that directory is still live
        let current_neigh_note =
            std::fs::read(root.join(format!("{seg_neigh_rel}/note_transcript.md"))).unwrap();
        assert_eq!(current_neigh_note, neigh_note_bytes);
        assert!(root.join(seg_neigh_rel).is_dir());

        // 101500_300 has left the journal
        assert!(!live_segment(root, seg_del_rel));
        assert!(!root.join(seg_del_rel).join("note_transcript.md").exists());
        assert!(root.join(seg_del_rel).join("tombstone.json").is_file());

        // Neighbor occurrence file is still under config/daylio-imports/entries/
        assert!(
            root.join("config/daylio-imports/entries/occ_neigh.json")
                .is_file()
        );

        // Moved import's occurrence file has left with the import
        assert!(
            !root
                .join("config/daylio-imports/entries/occ_del.json")
                .exists()
        );
    }

    #[test]
    fn test_unreadable_daylio_neighbor() {
        let temp = journal();
        let root = temp.path();
        let id_del = "20260407_100000";
        let id_neigh = "20260407_120000";

        // Setup deleted import folder
        write(
            root,
            &format!("imports/{id_del}/import.json"),
            br#"{"source_hint":"daylio","original_filename":"daylio.csv"}"#,
        );
        write(
            root,
            &format!("imports/{id_del}/manifest.json"),
            br#"{"source_type":"daylio","files_created":["chronicle/20260407/import.daylio/091500_300/note_transcript.md"]}"#,
        );

        // Setup neighbor import folder
        write(
            root,
            &format!("imports/{id_neigh}/import.json"),
            br#"{"source_hint":"daylio","original_filename":"daylio.csv"}"#,
        );
        write(
            root,
            &format!("imports/{id_neigh}/manifest.json"),
            br#"{"source_type":"daylio","files_created":["chronicle/20260407/import.daylio/091500_300/note_transcript.md"]}"#,
        );

        // Setup entries
        let occ_del = serde_json::json!({
            "import_id": id_del,
            "day": "20260407",
            "segment": "101500_300",
            "occurrence": {"id": "occ_del"}
        });
        write(
            root,
            "config/daylio-imports/entries/occ_del.json",
            occ_del.to_string().as_bytes(),
        );

        let occ_neigh = serde_json::json!({
            "import_id": id_neigh,
            "day": "20260407",
            "segment": "091500_300",
            "occurrence": {"id": "occ_neigh"}
        });
        write(
            root,
            "config/daylio-imports/entries/occ_neigh.json",
            occ_neigh.to_string().as_bytes(),
        );

        // One other json occurrence file is the bytes `{`
        write(root, "config/daylio-imports/entries/bad.json", b"{");

        // Setup chronicle directories and notes
        let seg_neigh_rel = "chronicle/20260407/import.daylio/091500_300";
        let seg_del_rel = "chronicle/20260407/import.daylio/101500_300";
        let neigh_note_bytes = b"## Neighbor Note\n\nneighbor text\n";
        let del_note_bytes = b"## Deleted Note\n\ndeleted text\n";

        write(
            root,
            &format!("{seg_neigh_rel}/note_transcript.md"),
            neigh_note_bytes,
        );
        write(
            root,
            &format!("{seg_del_rel}/note_transcript.md"),
            del_note_bytes,
        );

        let things = import_things(root, id_del).unwrap();
        assert!(things.unreadable > 0);

        let imports = Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade);
        let trash_res = imports.trash(root, id_del, Action::ImportDelete, surface());
        assert!(matches!(trash_res, Err(TrashError::Held(reason)) if reason == PART_UNREADABLE));

        let item = Item {
            schema: 1,
            id: format!("imports/{id_del}"),
            state: solstone_core_trash::State::Detaching,
            unit: Unit::Import {
                source: "daylio".to_owned(),
                id: id_del.to_owned(),
            },
            action: Action::ImportDelete,
            surface: surface(),
            trashed_at: "2026-04-07T12:00:00Z".to_owned(),
            settled_at: None,
            erase_at: "2026-05-07T12:00:00Z".to_owned(),
            paths: Vec::new(),
            bytes: 0,
            pending: None,
            label: None,
            refs: Vec::new(),
            needs: Vec::new(),
            operation: None,
            linked: false,
            stretch: None,
        };
        let hold_res = imports.hold(root, &item);
        assert!(matches!(hold_res, Err(reason) if reason == PART_UNREADABLE));

        // No segment directory and no occurrence file moves, and trash gains no item
        assert!(root.join(seg_neigh_rel).is_dir());
        assert!(root.join(seg_del_rel).is_dir());
        assert!(
            root.join("config/daylio-imports/entries/occ_del.json")
                .is_file()
        );
        assert!(
            root.join("config/daylio-imports/entries/occ_neigh.json")
                .is_file()
        );
        assert!(
            root.join("config/daylio-imports/entries/bad.json")
                .is_file()
        );
        assert!(
            !root.join(".trash").exists()
                || std::fs::read_dir(root.join(".trash"))
                    .unwrap()
                    .next()
                    .is_none()
        );
    }
}
