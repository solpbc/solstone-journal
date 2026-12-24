// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An Evernote export brought in as notes.
//!
//! The private record of what already came in lives under
//! `config/evernote-imports/`. The path is a hash. The notebook name the owner
//! confirmed is stored inside the file.

mod parse;

pub mod copy;
pub use parse::{
    HeldBytes, MAX_EXPORT_BYTES, MAX_RESOURCE_BYTES, ParsedNote, ReadExport, looks_like_export,
    proposed_notebook, read_export,
};

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_format::markdown::entities_shown;
use solstone_core_format::obsidian::{
    NOTE_TRANSCRIPT_FILE, NoteEntry, render_edit_as_shown, render_transcript_document,
};
use solstone_core_format::stored_markdown::{Document, Message};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};

use crate::shared::{self, same_window};

const STREAM: &str = "import.evernote";
const PRIVATE_FILE_MODE: u32 = 0o600;
const PRIVATE_DIR_MODE: u32 = 0o700;

/// Whether these bytes are past the export ceiling.
#[must_use]
pub fn exceeds_export_ceiling(bytes: u64) -> bool {
    bytes > MAX_EXPORT_BYTES
}

/// Whether this file claims to be an Evernote export.
#[must_use]
pub fn claims_path(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut head = [0_u8; 8192];
    let Ok(read) = file.read(&mut head) else {
        return false;
    };
    looks_like_export(&head[..read])
}

/// What the page shows before anything is written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilePreview {
    pub notebook: String,
    pub lines: Vec<String>,
    pub ready: bool,
    pub refusal: Option<String>,
}

/// Read an export for the preview. Nothing is written.
pub fn preview_path(path: &Path) -> Result<FilePreview, String> {
    let notebook = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(proposed_notebook)
        .unwrap_or_default();
    let export = open_export(path)?;
    Ok(preview_export(&export, &notebook))
}

fn preview_export(export: &ReadExport, notebook: &str) -> FilePreview {
    let ReadExport::Export(parsed) = export else {
        return FilePreview {
            notebook: notebook.to_owned(),
            lines: vec![copy::NOT_AN_EXPORT.to_owned()],
            ready: false,
            refusal: Some(copy::NOT_AN_EXPORT.to_owned()),
        };
    };
    if parsed.notes.is_empty() {
        let line = if parsed.ended_early {
            copy::ended_early(0)
        } else {
            copy::EMPTY_EXPORT.to_owned()
        };
        return FilePreview {
            notebook: notebook.to_owned(),
            lines: vec![line.clone()],
            ready: false,
            refusal: Some(line),
        };
    }
    let mut years = Vec::new();
    let mut attachments = 0_usize;
    let mut encrypted = 0_usize;
    for note in &parsed.notes {
        attachments += note.attachment_count;
        if note.encrypted {
            encrypted += 1;
        }
        if let Some(time) = parse::memory_time(note) {
            years.push(time.strftime("%Y").to_string().parse::<i32>().unwrap_or(0));
        }
    }
    let mut lines = Vec::new();
    if let (Some(first), Some(last)) = (years.iter().min(), years.iter().max()) {
        lines.push(copy::preview_counts(
            parsed.notes.len(),
            *first,
            *last,
            attachments,
        ));
    } else {
        lines.push(copy::preview_counts_undated(
            parsed.notes.len(),
            attachments,
        ));
    }
    if encrypted > 0 {
        lines.push(copy::encrypted_count(encrypted));
    }
    lines.push(copy::NOTEBOOK_HINT.to_owned());
    FilePreview {
        notebook: notebook.to_owned(),
        lines,
        ready: true,
        refusal: None,
    }
}

/// One note the private record remembers.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredNote {
    pub notebook: String,
    pub identity_second: String,
    pub disambiguator: Option<String>,
    pub original_title: String,
    pub last_title: String,
    pub content_hash: String,
    pub rendered: String,
    pub time: String,
    pub day: String,
    pub segment: String,
}

/// A note file to write into `import.evernote`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedFile {
    pub day: String,
    pub segment: String,
    pub contents: String,
    pub units: u64,
    pub display_receipt: Option<Vec<u8>>,
}

/// Bytes that go through the image or document importer with the note's time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedBinary {
    pub file_name: String,
    /// What the owner sees it called, when its file name is not that.
    pub title: Option<String>,
    pub bytes: Vec<u8>,
    pub owner_timestamp: String,
}

/// What this export would change. Nothing is written until [`commit`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub refusal: Option<String>,
    pub summary: String,
    pub finish_display: Option<Vec<u8>>,
    pub files: Vec<PlannedFile>,
    pub images: Vec<PlannedBinary>,
    pub pdfs: Vec<PlannedBinary>,
    pub entries: u64,
    pub updates: Vec<StoredNote>,
    pub notebook: String,
}

/// Plan an export against the notes already stored for `notebook`.
pub fn plan(
    journal: &Path,
    export_path: &Path,
    notebook: &str,
    zone: &TimeZone,
    today: Date,
) -> Result<Plan, String> {
    let notebook = notebook.trim();
    if notebook.is_empty() {
        return Err("the notebook name is empty".to_owned());
    }
    let export = open_export(export_path)?;
    let ReadExport::Export(parsed) = export else {
        return Ok(refused(notebook, copy::NOT_AN_EXPORT));
    };
    if parsed.notes.is_empty() && !parsed.ended_early {
        return Ok(refused(notebook, copy::EMPTY_EXPORT));
    }
    let stored = load_state(journal, notebook)?;
    decide(
        journal,
        notebook,
        &parsed.notes,
        &stored,
        parsed.ended_early,
        zone,
        today,
    )
}

/// Write the private record after the segments exist.
pub fn commit(journal: &Path, notes: &[StoredNote]) -> Result<(), String> {
    for note in notes {
        let path = note_path(journal, note);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            tighten(parent, PRIVATE_DIR_MODE)?;
            if let Some(notebook_dir) = parent.parent() {
                tighten(notebook_dir, PRIVATE_DIR_MODE)?;
            }
        }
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

fn refused(notebook: &str, line: &str) -> Plan {
    Plan {
        refusal: Some(line.to_owned()),
        summary: line.to_owned(),
        finish_display: None,
        files: Vec::new(),
        images: Vec::new(),
        pdfs: Vec::new(),
        entries: 0,
        updates: Vec::new(),
        notebook: notebook.to_owned(),
    }
}

fn open_export(path: &Path) -> Result<ReadExport, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    Ok(read_export(BufReader::new(file)))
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
        memory: Timestamp,
        title: String,
    },
    New {
        index: usize,
        memory: Timestamp,
        title: String,
        body: Document,
        images: Vec<HeldBytes>,
        pdfs: Vec<HeldBytes>,
    },
}

fn decide(
    journal: &Path,
    notebook: &str,
    notes: &[ParsedNote],
    stored: &[StoredNote],
    ended_early: bool,
    zone: &TimeZone,
    today: Date,
) -> Result<Plan, String> {
    let mut working = Vec::new();
    for note in stored {
        if segment_live(journal, &note.day, &note.segment)? {
            working.push(note.clone());
        }
    }
    // Re-import and recovery can leave both the plain key and its title key
    // for one note. Compare against the newest record, while keeping their
    // mutable state together. Hash-disambiguated notes remain distinct.
    let mut canonical = HashMap::<_, usize>::new();
    for (index, note) in working.iter().enumerate() {
        let prior = canonical.entry(comparison_identity(note)).or_insert(index);
        if (&note.time, note_id(note)) > (&working[*prior].time, note_id(&working[*prior])) {
            *prior = index;
        }
    }
    let aliases: Vec<_> = working
        .iter()
        .enumerate()
        .filter_map(|(index, note)| {
            let prior = canonical[&comparison_identity(note)];
            (index != prior).then_some((index, prior))
        })
        .collect();
    let alias_indexes: HashSet<_> = aliases.iter().map(|(index, _)| *index).collect();
    let already_here = working.len();
    let mut steps = Vec::with_capacity(notes.len());
    let mut undated = 0_u64;
    let mut future = 0_u64;
    let mut matched = 0_u64;

    for note in notes {
        let Some(identity) = parse::identity_time(note) else {
            undated += 1;
            steps.push(Step::Undated);
            continue;
        };
        let Some(memory) = parse::memory_time(note) else {
            undated += 1;
            steps.push(Step::Undated);
            continue;
        };
        let local_day = memory.to_zoned_datetime(zone.clone()).date();
        if local_day > today {
            future += 1;
            steps.push(Step::Future);
            continue;
        }
        let second = stamp(&identity);
        let title = heading_title(&note.title);
        let rendered = normalize(&note.rendered);
        let candidates: Vec<usize> = indexes_for(&working, &second)
            .into_iter()
            .filter(|index| !alias_indexes.contains(index))
            .collect();
        let content_hits: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|&index| working[index].content_hash == note.content_hash)
            .collect();
        let titled = |title: &str| -> Vec<usize> {
            candidates
                .iter()
                .copied()
                .filter(|&index| title_matches(&working[index], title))
                .collect()
        };
        let mut title_hits = titled(&title);
        // A note kept while its title lost its `&` and the like is this note.
        if title_hits.is_empty() && note.title_without_references != note.title {
            title_hits = titled(&heading_title(&note.title_without_references));
            title_hits.retain(|&index| index < already_here);
        }
        // A note recovered after it was imported again leaves two records with
        // its words, under its title with and without those characters.
        let matched_index = content_hits
            .iter()
            .copied()
            .max_by_key(|&index| {
                let kept = &working[index];
                (
                    title_hits.contains(&index),
                    kept.time.clone(),
                    note_id(kept),
                )
            })
            .or_else(|| (title_hits.len() == 1).then(|| title_hits[0]));
        if let Some(index) = matched_index {
            matched += 1;
            let stored_time = parse_stamp(&working[index].time).unwrap_or(memory);
            let differs = normalize(&working[index].rendered) != rendered;
            if !differs {
                if memory >= stored_time && working[index].last_title != title {
                    working[index].last_title = title.clone();
                }
                let time = (memory > stored_time).then_some(memory);
                steps.push(Step::Unchanged { index, time });
                continue;
            }
            if memory < stored_time {
                steps.push(Step::Older);
                continue;
            }
            let Some(body) =
                render_edit_as_shown(&working[index].rendered, &rendered, entities_shown)
            else {
                working[index].last_title.clone_from(&title);
                let time = (memory > stored_time).then_some(memory);
                steps.push(Step::Unchanged { index, time });
                continue;
            };
            steps.push(Step::Edit {
                index,
                body,
                memory,
                title,
            });
        } else {
            let disambiguator = if candidates.is_empty() {
                None
            } else if !title_taken(&working, &candidates, &title) {
                Some(title.clone())
            } else {
                Some(note.content_hash.clone())
            };
            let index = working.len();
            working.push(StoredNote {
                notebook: notebook.to_owned(),
                identity_second: second,
                disambiguator,
                original_title: title.clone(),
                last_title: title.clone(),
                content_hash: note.content_hash.clone(),
                rendered: rendered.clone(),
                time: stamp(&memory),
                day: String::new(),
                segment: String::new(),
            });
            steps.push(Step::New {
                index,
                memory,
                title,
                body: note.rendered_doc.clone(),
                images: note.images.clone(),
                pdfs: note.pdfs.clone(),
            });
        }
    }

    // New notes and edits that leave their old window share one placement, so
    // notes in the same few minutes land in one transcript, including a second
    // window that opens on the same wall-clock second.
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
    let mut pdfs = Vec::new();
    let mut new_count = 0_u64;
    let mut changed = 0_u64;
    for step in &steps {
        match step {
            Step::Unchanged {
                index,
                time: Some(time),
            } => {
                working[*index].time = stamp(time);
            }
            Step::Edit {
                index,
                body,
                memory,
                title,
            } => {
                let day = working[*index].day.clone();
                let segment = working[*index].segment.clone();
                working[*index].last_title = title.clone();
                working[*index].rendered = body.to_string();
                working[*index].time = stamp(memory);
                let mut status = Document::default();
                status.push_message(Message::NoteEdited);
                writes.push(Write {
                    day,
                    segment,
                    entry: NoteEntry {
                        path: format!("{}.md", parse::literal_words(title)),
                        status: Some(status),
                        body: body.clone(),
                    },
                });
                changed += 1;
            }
            Step::New {
                index,
                memory,
                title,
                body,
                images: note_images,
                pdfs: note_pdfs,
            } => {
                let day = working[*index].day.clone();
                let segment = working[*index].segment.clone();
                let owner_timestamp = memory
                    .to_zoned_datetime(zone.clone())
                    .strftime("%Y%m%d_%H%M%S")
                    .to_string();
                for image in note_images {
                    images.push(PlannedBinary {
                        file_name: image.file_name.clone(),
                        title: None,
                        bytes: image.bytes.clone(),
                        owner_timestamp: owner_timestamp.clone(),
                    });
                }
                for pdf in note_pdfs {
                    pdfs.push(PlannedBinary {
                        file_name: pdf.file_name.clone(),
                        title: None,
                        bytes: pdf.bytes.clone(),
                        owner_timestamp: owner_timestamp.clone(),
                    });
                }
                writes.push(Write {
                    day,
                    segment,
                    entry: NoteEntry {
                        path: format!("{}.md", parse::literal_words(title)),
                        status: None,
                        body: body.clone(),
                    },
                });
                new_count += 1;
            }
            Step::Undated | Step::Future | Step::Older | Step::Unchanged { time: None, .. } => {}
        }
    }

    // An edit stores the edit body, not the full note. Keep the full rendered
    // text on the private record so the next comparison sees the note.
    for (note, original) in notes.iter().zip(steps.iter()) {
        if let Step::Edit { index, .. } = original {
            working[*index].rendered = normalize(&note.rendered);
            working[*index].content_hash = note.content_hash.clone();
        }
    }

    for (alias, canonical) in aliases {
        let current = working[canonical].clone();
        let duplicate = &mut working[alias];
        duplicate.last_title = current.last_title;
        duplicate.content_hash = current.content_hash;
        duplicate.rendered = current.rendered;
        duplicate.time = current.time;
        duplicate.day = current.day;
        duplicate.segment = current.segment;
    }
    let files = compose(journal, &writes)?;
    let counts = copy::FinishCounts {
        new_count,
        changed,
        attachments: (images.len() + pdfs.len()) as u64,
        future,
        undated,
        ended_early,
        matched,
    };
    let summary = counts.render(solstone_core_window_catalog::ENGLISH);
    let finish_display = (!summary.is_empty())
        .then(|| serde_json::to_vec(&copy::FinishDisplay::new(counts, &summary)).ok())
        .flatten();
    let updates = changed_notes(stored, &working);
    Ok(Plan {
        refusal: None,
        summary,
        finish_display,
        files,
        images,
        pdfs,
        entries: new_count + changed,
        updates,
        notebook: notebook.to_owned(),
    })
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
                let transcript_path = journal
                    .join("chronicle")
                    .join(&key.0)
                    .join(STREAM)
                    .join(&key.1)
                    .join(NOTE_TRANSCRIPT_FILE);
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

fn indexes_for(notes: &[StoredNote], second: &str) -> Vec<usize> {
    notes
        .iter()
        .enumerate()
        .filter(|(_, note)| note.identity_second == second)
        .map(|(index, _)| index)
        .collect()
}

fn comparison_identity(note: &StoredNote) -> (String, String, Option<String>) {
    (
        note.identity_second.clone(),
        note.original_title.clone(),
        note.disambiguator
            .clone()
            .filter(|key| key != &note.original_title),
    )
}

fn title_matches(note: &StoredNote, title: &str) -> bool {
    note.disambiguator.as_deref() == Some(title)
        || note.original_title == title
        || note.last_title == title
}

fn title_taken(notes: &[StoredNote], candidates: &[usize], title: &str) -> bool {
    candidates
        .iter()
        .any(|&index| title_matches(&notes[index], title))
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

fn changed_notes(before: &[StoredNote], after: &[StoredNote]) -> Vec<StoredNote> {
    let mut prior = HashMap::new();
    for note in before {
        prior.insert(note_id(note), note);
    }
    after
        .iter()
        .filter(|note| prior.get(&note_id(note)).is_none_or(|old| *old != *note))
        .cloned()
        .collect()
}

fn load_state(journal: &Path, notebook: &str) -> Result<Vec<StoredNote>, String> {
    let dir = journal
        .join("config")
        .join("evernote-imports")
        .join(notebook_id(notebook))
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
        if note.notebook == notebook {
            notes.push(note);
        }
    }
    Ok(notes)
}

fn note_path(journal: &Path, note: &StoredNote) -> PathBuf {
    journal
        .join("config")
        .join("evernote-imports")
        .join(notebook_id(&note.notebook))
        .join("notes")
        .join(format!("{}.json", note_id(note)))
}

fn notebook_id(name: &str) -> String {
    hex_sha256(name.as_bytes())
}

fn note_id(note: &StoredNote) -> String {
    let disambiguator = note.disambiguator.as_deref().unwrap_or("");
    hex_sha256(format!("{}\n{disambiguator}", note.identity_second).as_bytes())
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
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

fn heading_title(title: &str) -> String {
    let trimmed = title.trim();
    let title = if trimmed.is_empty() {
        "Untitled"
    } else {
        trimmed
    };
    title
        .chars()
        .map(|c| match c {
            '/' | '\\' | '\n' | '\r' => ' ',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests;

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

/// Identify the known preview-only refusal copy in an importer reply.
#[must_use]
pub fn preview_refusal_id(line: &str) -> Option<&'static str> {
    copy::preview_refusal_id(line)
}

/// Localize the producer's known preview copy. Unknown reply text survives.
#[must_use]
pub fn project_preview_line(locale: &str, line: &str) -> Option<String> {
    copy::project_preview_line(locale, line)
}
