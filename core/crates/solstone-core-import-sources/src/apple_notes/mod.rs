// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An Apple Notes import archive sent from the macOS solstone app.
//!
//! Private deduplication records live under `config/apple-notes-imports/notes/`.
//! Each record is addressed by a SHA-256 hash and tracks the note's placed
//! `(day, segment)` so repeat runs skip unchanged notes, record edits cleanly,
//! and trash/restore moves companion records beside their segments.

mod parse;

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_format::obsidian::{
    NOTE_TRANSCRIPT_FILE, NoteEntry, render_edit_document, render_transcript_document,
};
use solstone_core_format::stored_markdown::{Document, Message};
use solstone_core_import::size::{ImportSize, Recording};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};

use crate::evernote::copy::{FinishCounts, FinishDisplay};
use crate::shared::{self, WINDOW_SECONDS};

pub use parse::{
    HeldImage, MANIFEST_ENTRY, MAX_EXPORT_BYTES, MAX_IMAGE_BYTES, MAX_IMAGES_PER_ARCHIVE,
    MAX_MANIFEST_BYTES, MAX_NOTE_BYTES, MAX_NOTES, ParsedExport, ParsedNote, ReadExport, SCHEMA_V1,
    claims_path, read_export, read_export_with_options,
};

pub const STREAM: &str = "import.apple_notes";
pub const NOT_AN_EXPORT: &str = "this file isn't an Apple Notes import.";
pub const EMPTY_EXPORT: &str = "this Apple Notes import has no notes.";

const PRIVATE_FILE_MODE: u32 = 0o600;
const PRIVATE_DIR_MODE: u32 = 0o700;

/// One note remembered in `config/apple-notes-imports/notes/`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredNote {
    pub record_key: String,
    pub source_id: String,
    pub identity_second: String,
    pub folder: Vec<String>,
    pub original_title: String,
    pub last_title: String,
    pub content_hash: String,
    pub rendered: String,
    pub time: String,
    pub day: String,
    pub segment: String,
    #[serde(default)]
    pub image_hashes: Vec<String>,
}

/// A rendered `note_transcript.md` segment file for `import.apple_notes`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedFile {
    pub day: String,
    pub segment: String,
    pub contents: String,
    pub units: u64,
    pub display_receipt: Option<Vec<u8>>,
}

/// An inline image routed through the journal's image importer with the note's timestamp.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedImage {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub owner_timestamp: String,
}

/// Read-only import plan. Nothing is written until the host executes and commits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub refusal: Option<String>,
    pub summary: String,
    pub finish_display: Option<Vec<u8>>,
    pub files: Vec<PlannedFile>,
    pub images: Vec<PlannedImage>,
    pub entries: u64,
    pub matched: u64,
    pub skipped: usize,
    pub updates: Vec<StoredNote>,
}

/// Produce a standard `solstone.import.size.v1` preview without writing anything or
/// loading inline image bytes into memory.
pub fn preview_size(
    export_path: &Path,
    journal: &Path,
    zone: &TimeZone,
) -> Result<ImportSize, String> {
    let today = Timestamp::now().to_zoned_datetime(zone.clone()).date();
    let planned = plan_with_options(journal, export_path, zone, today, false)?;
    if let Some(refusal) = planned.refusal {
        return Err(refusal);
    }
    let mut recordings = BTreeSet::new();
    for file in &planned.files {
        recordings.insert(Recording {
            day: file.day.clone(),
            stream: STREAM.to_owned(),
            segment: file.segment.clone(),
        });
    }
    // When every note in the archive is already live and body-unchanged (e.g. a full re-check,
    // cross-Mac dedup, or metadata-only move/rename), carry the checked note count in
    // `other_units` so start proceeds cleanly to commit metadata and finish without an empty-import fault.
    let other_units = (planned.entries == 0 && planned.matched > 0).then(|| {
        (
            "notes".to_owned(),
            usize::try_from(planned.matched).unwrap_or(usize::MAX),
        )
    });
    Ok(ImportSize {
        recordings,
        skipped: planned.skipped,
        other_units,
        listed_moves: None,
    })
}

/// Plan an Apple Notes archive against notes already live in the journal.
pub fn plan(
    journal: &Path,
    export_path: &Path,
    zone: &TimeZone,
    today: Date,
) -> Result<Plan, String> {
    plan_with_options(journal, export_path, zone, today, true)
}

fn plan_with_options(
    journal: &Path,
    export_path: &Path,
    zone: &TimeZone,
    today: Date,
    read_images: bool,
) -> Result<Plan, String> {
    let export = read_export_with_options(export_path, read_images)?;
    let ReadExport::Export(parsed) = export else {
        return Ok(refused(NOT_AN_EXPORT));
    };
    if parsed.notes.is_empty() {
        return Ok(refused(EMPTY_EXPORT));
    }
    let stored = load_state(journal)?;
    decide(journal, parsed.notes, &stored, zone, today)
}

/// Persist updated note records after segments have been published.
pub fn commit(journal: &Path, notes: &[StoredNote]) -> Result<(), String> {
    if notes.is_empty() {
        return Ok(());
    }
    let store_dir = journal.join("config").join("apple-notes-imports");
    let notes_dir = store_dir.join("notes");
    fs::create_dir_all(&notes_dir).map_err(|error| error.to_string())?;
    tighten(&store_dir, PRIVATE_DIR_MODE)?;
    tighten(&notes_dir, PRIVATE_DIR_MODE)?;

    for note in notes {
        let path = note_path(journal, note);
        let bytes = serde_json::to_vec_pretty(note).map_err(|error| error.to_string())?;
        atomic_replace(
            &path,
            &bytes,
            AtomicWriteOptions {
                mode: Some(PRIVATE_FILE_MODE),
            },
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn refused(line: &str) -> Plan {
    Plan {
        refusal: Some(line.to_owned()),
        summary: line.to_owned(),
        finish_display: None,
        files: Vec::new(),
        images: Vec::new(),
        entries: 0,
        matched: 0,
        skipped: 0,
        updates: Vec::new(),
    }
}

enum Step {
    Undated,
    Future,
    Older,
    Unchanged {
        index: usize,
        time: Option<Timestamp>,
    },
    Edit {
        index: usize,
        body: Document,
        rendered_text: String,
        content_hash: String,
        memory: Timestamp,
        title: String,
        folder: Vec<String>,
        images: Vec<HeldImage>,
    },
    New {
        index: usize,
        memory: Timestamp,
        title: String,
        folder: Vec<String>,
        body: Document,
        images: Vec<HeldImage>,
    },
}

fn decide(
    journal: &Path,
    notes: Vec<ParsedNote>,
    stored: &[StoredNote],
    zone: &TimeZone,
    today: Date,
) -> Result<Plan, String> {
    let mut working = Vec::new();
    for note in stored {
        if segment_live(journal, &note.day, &note.segment)? {
            working.push(note.clone());
        }
    }

    let mut steps = Vec::with_capacity(notes.len());
    let mut undated = 0_u64;
    let mut future = 0_u64;
    let mut matched = 0_u64;
    let mut skipped = 0_usize;

    for note in notes {
        let Some(identity) = parse::identity_time(&note) else {
            undated += 1;
            skipped += 1;
            steps.push(Step::Undated);
            continue;
        };
        let Some(memory) = parse::memory_time(&note) else {
            undated += 1;
            skipped += 1;
            steps.push(Step::Undated);
            continue;
        };
        let local_day = memory.to_zoned_datetime(zone.clone()).date();
        if local_day > today {
            future += 1;
            skipped += 1;
            steps.push(Step::Future);
            continue;
        }
        let second = stamp(&identity);
        let title = heading_title(&note.title);
        let rendered = normalize(&note.rendered);

        let matched_index = find_matching_note(
            &working,
            &note.source_id,
            &second,
            &note.folder,
            &title,
            &note.content_hash,
        );

        if let Some(index) = matched_index {
            matched += 1;
            let stored_time = parse_stamp(&working[index].time).unwrap_or(memory);
            let differs = normalize(&working[index].rendered) != rendered;
            if !differs {
                if memory >= stored_time {
                    working[index].last_title.clone_from(&title);
                    working[index].folder.clone_from(&note.folder);
                }
                let time = (memory > stored_time).then_some(memory);
                skipped += 1;
                steps.push(Step::Unchanged { index, time });
                continue;
            }
            if memory < stored_time {
                skipped += 1;
                steps.push(Step::Older);
                continue;
            }
            let Some(body) = render_edit_document(&working[index].rendered, &rendered) else {
                let time = (memory > stored_time).then_some(memory);
                skipped += 1;
                steps.push(Step::Unchanged { index, time });
                continue;
            };
            steps.push(Step::Edit {
                index,
                body,
                rendered_text: rendered,
                content_hash: note.content_hash,
                memory,
                title,
                folder: note.folder,
                images: note.images,
            });
        } else {
            let record_key = make_record_key(&note.source_id, &second, &title, &note.content_hash);
            let index = working.len();
            working.push(StoredNote {
                record_key,
                source_id: note.source_id,
                identity_second: second,
                folder: note.folder.clone(),
                original_title: title.clone(),
                last_title: title.clone(),
                content_hash: note.content_hash,
                rendered,
                time: stamp(&memory),
                day: String::new(),
                segment: String::new(),
                image_hashes: Vec::new(),
            });
            steps.push(Step::New {
                index,
                memory,
                title,
                folder: note.folder,
                body: note.rendered_doc,
                images: note.images,
            });
        }
    }

    let mut placeable = Vec::new();
    for (step_index, step) in steps.iter().enumerate() {
        match step {
            Step::New { memory, .. } => placeable.push((*memory, step_index)),
            Step::Edit { index, memory, .. }
                if !same_window(
                    &working[*index].day,
                    &working[*index].segment,
                    *memory,
                    zone,
                ) =>
            {
                placeable.push((*memory, step_index));
            }
            _ => {}
        }
    }
    for window in shared::window(placeable, zone) {
        let day = window.day.clone();
        let segment = window.segment_key.clone();
        for (_time, step_index) in window.items {
            let index = match &steps[step_index] {
                Step::New { index, .. } | Step::Edit { index, .. } => *index,
                _ => continue,
            };
            working[index].day.clone_from(&day);
            working[index].segment.clone_from(&segment);
        }
    }

    let mut writes: Vec<Write> = Vec::new();
    let mut images = Vec::new();
    let mut new_count = 0_u64;
    let mut changed = 0_u64;

    for step in steps {
        match step {
            Step::Unchanged {
                index,
                time: Some(time),
            } => {
                working[index].time = stamp(&time);
            }
            Step::Edit {
                index,
                body,
                rendered_text,
                content_hash,
                memory,
                title,
                folder,
                images: note_images,
            } => {
                let day = working[index].day.clone();
                let segment = working[index].segment.clone();
                working[index].last_title.clone_from(&title);
                working[index].folder.clone_from(&folder);
                working[index].time = stamp(&memory);
                working[index].rendered = rendered_text;
                working[index].content_hash = content_hash;
                let owner_timestamp = memory
                    .to_zoned_datetime(zone.clone())
                    .strftime("%Y%m%d_%H%M%S")
                    .to_string();
                for image in note_images {
                    if working[index].image_hashes.contains(&image.sha256) {
                        continue;
                    }
                    working[index].image_hashes.push(image.sha256);
                    images.push(PlannedImage {
                        file_name: image.file_name,
                        bytes: image.bytes,
                        owner_timestamp: owner_timestamp.clone(),
                    });
                }
                let mut status = Document::default();
                status.push_message(Message::NoteEdited);
                writes.push(Write {
                    day,
                    segment,
                    entry: NoteEntry {
                        path: note_display_path(&folder, &title),
                        status: Some(status),
                        body,
                    },
                });
                changed += 1;
            }
            Step::New {
                index,
                memory,
                title,
                folder,
                body,
                images: note_images,
            } => {
                let day = working[index].day.clone();
                let segment = working[index].segment.clone();
                let owner_timestamp = memory
                    .to_zoned_datetime(zone.clone())
                    .strftime("%Y%m%d_%H%M%S")
                    .to_string();
                for image in note_images {
                    if !working[index].image_hashes.contains(&image.sha256) {
                        working[index].image_hashes.push(image.sha256);
                    }
                    images.push(PlannedImage {
                        file_name: image.file_name,
                        bytes: image.bytes,
                        owner_timestamp: owner_timestamp.clone(),
                    });
                }
                writes.push(Write {
                    day,
                    segment,
                    entry: NoteEntry {
                        path: note_display_path(&folder, &title),
                        status: None,
                        body,
                    },
                });
                new_count += 1;
            }
            Step::Undated | Step::Future | Step::Older | Step::Unchanged { time: None, .. } => {}
        }
    }

    let files = compose(journal, &writes)?;
    let counts = FinishCounts {
        new_count,
        changed,
        attachments: u64::try_from(images.len()).unwrap_or(0),
        future,
        undated,
        ended_early: false,
        matched,
    };
    let summary = counts.render(solstone_core_window_catalog::ENGLISH);
    let finish_display = (!summary.is_empty())
        .then(|| serde_json::to_vec(&FinishDisplay::new(counts, &summary)).ok())
        .flatten();
    let updates = changed_notes(stored, &working);

    Ok(Plan {
        refusal: None,
        summary,
        finish_display,
        files,
        images,
        entries: new_count + changed,
        matched,
        skipped,
        updates,
    })
}

/// Extract the Core Data store prefix (`x-coredata://<STORE>/`) when present.
fn coredata_store_prefix(source_id: &str) -> Option<&str> {
    let rest = source_id.strip_prefix("x-coredata://")?;
    let slash = rest.find('/')?;
    (slash > 0).then_some(&rest[..slash])
}

/// True when two distinct note IDs come from the same Mac's Apple Notes store.
fn same_coredata_store(a: &str, b: &str) -> bool {
    match (coredata_store_prefix(a), coredata_store_prefix(b)) {
        (Some(sa), Some(sb)) => sa == sb,
        _ => false,
    }
}

/// Match first by same-Mac Core Data `source_id`, then fall back to cross-Mac
/// `(identity_second, content_hash)` or `(identity_second, folder, title)` so
/// importing from a second Mac does not duplicate unchanged notes while two
/// distinct notes created in the same second on the same Mac never collide.
fn find_matching_note(
    working: &[StoredNote],
    source_id: &str,
    identity_second: &str,
    folder: &[String],
    title: &str,
    content_hash: &str,
) -> Option<usize> {
    if !source_id.is_empty()
        && let Some(idx) = working
            .iter()
            .position(|note| !note.source_id.is_empty() && note.source_id == source_id)
    {
        return Some(idx);
    }
    let same_second: Vec<usize> = working
        .iter()
        .enumerate()
        .filter(|(_, note)| {
            note.identity_second == identity_second
                && !same_coredata_store(source_id, &note.source_id)
        })
        .map(|(idx, _)| idx)
        .collect();
    let content_hits: Vec<usize> = same_second
        .iter()
        .copied()
        .filter(|&idx| working[idx].content_hash == content_hash)
        .collect();
    if content_hits.len() == 1 {
        return Some(content_hits[0]);
    }
    let title_hits: Vec<usize> = same_second
        .iter()
        .copied()
        .filter(|&idx| {
            working[idx].folder == folder
                && (working[idx].original_title == title || working[idx].last_title == title)
        })
        .collect();
    if content_hits.is_empty() && title_hits.len() == 1 {
        return Some(title_hits[0]);
    }
    None
}

struct Write {
    day: String,
    segment: String,
    entry: NoteEntry<Document>,
}

fn compose(journal: &Path, writes: &[Write]) -> Result<Vec<PlannedFile>, String> {
    let mut order = Vec::new();
    let mut groups: HashMap<(String, String), Vec<NoteEntry<Document>>> = HashMap::new();
    for write in writes {
        let key = (write.day.clone(), write.segment.clone());
        if !groups.contains_key(&key) {
            order.push(key.clone());
        }
        groups.entry(key).or_default().push(write.entry.clone());
    }
    let mut files = Vec::new();
    for key in order {
        let entries = groups.remove(&key).unwrap_or_default();
        let prior = if segment_live(journal, &key.0, &key.1)? {
            transcript_text(journal, &key.0, &key.1)
        } else {
            None
        };
        let doc = match prior {
            Some(body) if !body.is_empty() => {
                let transcript_path =
                    segment_dir(journal, &key.0, &key.1).join(NOTE_TRANSCRIPT_FILE);
                let mut doc = Document::resume_existing(journal, &transcript_path, body);
                for entry in &entries {
                    if !doc.ends_with('\n') {
                        doc.push_str("\n");
                    }
                    doc.push_str("\n");
                    let rendered = render_transcript_document(std::slice::from_ref(entry));
                    doc.push_document(&rendered);
                }
                doc
            }
            _ => render_transcript_document(&entries),
        };
        let display_receipt = doc.display_receipt_bytes().ok().flatten();
        files.push(PlannedFile {
            day: key.0,
            segment: key.1,
            contents: doc.into_text(),
            units: u64::try_from(entries.len()).unwrap_or(0),
            display_receipt,
        });
    }
    Ok(files)
}

fn note_display_path(folder: &[String], title: &str) -> String {
    let mut parts: Vec<String> = folder
        .iter()
        .map(|part| sanitize_segment(part))
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() == 1 && parts[0].eq_ignore_ascii_case("notes") {
        parts.clear();
    }
    parts.push(format!("{title}.md"));
    parts.join("/")
}

fn sanitize_segment(raw: &str) -> String {
    raw.trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | '\n' | '\r' => ' ',
            other => other,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn heading_title(title: &str) -> String {
    let cleaned = sanitize_segment(title);
    if cleaned.is_empty() {
        "Untitled".to_owned()
    } else {
        cleaned
    }
}

fn make_record_key(source_id: &str, second: &str, title: &str, content_hash: &str) -> String {
    if !source_id.is_empty() {
        hex_sha256(format!("id\n{source_id}").as_bytes())
    } else {
        hex_sha256(format!("ts\n{second}\n{title}\n{content_hash}").as_bytes())
    }
}

fn note_path(journal: &Path, note: &StoredNote) -> PathBuf {
    journal
        .join("config")
        .join("apple-notes-imports")
        .join("notes")
        .join(format!("{}.json", note.record_key))
}

fn load_state(journal: &Path) -> Result<Vec<StoredNote>, String> {
    let dir = journal
        .join("config")
        .join("apple-notes-imports")
        .join("notes");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut notes = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let bytes = fs::read(&path).map_err(|error| error.to_string())?;
        let note: StoredNote = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
        notes.push(note);
    }
    Ok(notes)
}

fn changed_notes(before: &[StoredNote], after: &[StoredNote]) -> Vec<StoredNote> {
    let mut prior = HashMap::new();
    for note in before {
        prior.insert(note.record_key.as_str(), note);
    }
    after
        .iter()
        .filter(|note| {
            prior
                .get(note.record_key.as_str())
                .is_none_or(|old| *old != *note)
        })
        .cloned()
        .collect()
}

fn same_window(day: &str, segment: &str, memory: Timestamp, zone: &TimeZone) -> bool {
    if day.is_empty() || shared::day_key(memory, zone) != day {
        return false;
    }
    let Some(start) = segment_start(segment) else {
        return false;
    };
    let local = memory.to_zoned_datetime(zone.clone());
    let seconds =
        i64::from(local.hour()) * 3600 + i64::from(local.minute()) * 60 + i64::from(local.second());
    seconds >= start && seconds - start < WINDOW_SECONDS
}

fn segment_start(segment: &str) -> Option<i64> {
    let hhmmss = segment.split('_').next()?;
    if hhmmss.len() != 6 {
        return None;
    }
    let hour: i64 = hhmmss[0..2].parse().ok()?;
    let minute: i64 = hhmmss[2..4].parse().ok()?;
    let second: i64 = hhmmss[4..6].parse().ok()?;
    Some(hour * 3600 + minute * 60 + second)
}

fn segment_live(journal: &Path, day: &str, segment: &str) -> Result<bool, String> {
    if day.is_empty() || segment.is_empty() {
        return Ok(true);
    }
    let dir = segment_dir(journal, day, segment);
    if !dir.is_dir() {
        return Ok(false);
    }
    match solstone_core_segment::owner_deletion_state(&dir) {
        Ok(solstone_core_segment::OwnerDeletionState::Live) => Ok(true),
        Ok(_) => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

fn segment_dir(journal: &Path, day: &str, segment: &str) -> PathBuf {
    journal
        .join("chronicle")
        .join(day)
        .join(STREAM)
        .join(segment)
}

fn transcript_text(journal: &Path, day: &str, segment: &str) -> Option<String> {
    let path = segment_dir(journal, day, segment).join(NOTE_TRANSCRIPT_FILE);
    fs::read_to_string(path).ok()
}

fn stamp(time: &Timestamp) -> String {
    time.strftime("%Y%m%dT%H%M%SZ").to_string()
}

fn parse_stamp(raw: &str) -> Option<Timestamp> {
    let wall = jiff::civil::DateTime::strptime("%Y%m%dT%H%M%SZ", raw).ok()?;
    jiff::tz::Offset::UTC.to_timestamp(wall).ok()
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn tighten(path: &Path, mode: u32) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode))
            .map_err(|error| error.to_string())?;
    }
    #[cfg(not(unix))]
    {
        let _ = (path, mode);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
