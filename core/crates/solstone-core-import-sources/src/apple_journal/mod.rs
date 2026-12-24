// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An Apple Journal export (ZIP archive or unzipped `AppleJournalEntries/` folder).
//!
//! Private deduplication records live under `config/apple-journal-imports/entries/`.
//! Each record is addressed by a SHA-256 hash and tracks the entry's placed
//! `(day, segment)` and attached media hashes so repeat imports skip unchanged
//! entries, record edits cleanly, pick up newly converted photos on later runs,
//! and move companion records alongside segments on trash/restore.

mod parse;

use std::collections::{BTreeSet, HashMap, HashSet};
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
use crate::shared::{self, same_window};

pub use parse::{
    HeldAudio, HeldImage, MAX_AUDIO_BYTES, MAX_ENTRIES, MAX_ENTRY_HTML_BYTES, MAX_EXPORT_BYTES,
    MAX_IMAGE_BYTES, MAX_INDEX_HTML_BYTES, MAX_MEDIA_PER_ARCHIVE, MAX_SIDECAR_JSON_BYTES,
    MAX_TOTAL_EXPANDED_BYTES, ParsedEntry, ParsedExport, ReadExport, claims_path, read_export,
    read_export_with_options,
};

pub const STREAM: &str = "import.apple_journal";
pub const NOT_AN_EXPORT: &str = "this isn't an Apple Journal export.";
pub const EMPTY_EXPORT: &str = "this Apple Journal export has no entries.";

const PRIVATE_FILE_MODE: u32 = 0o600;
const PRIVATE_DIR_MODE: u32 = 0o700;

/// One entry remembered in `config/apple-journal-imports/entries/`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredEntry {
    pub record_key: String,
    pub entry_file: String,
    pub entry_date: String,
    pub original_title: String,
    pub last_title: String,
    pub content_hash: String,
    pub rendered: String,
    pub time: String,
    pub day: String,
    pub segment: String,
    #[serde(default)]
    pub asset_ids: Vec<String>,
    #[serde(default)]
    pub image_hashes: Vec<String>,
    #[serde(default)]
    pub audio_hashes: Vec<String>,
}

/// A rendered `note_transcript.md` segment file for `import.apple_journal`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedFile {
    pub day: String,
    pub segment: String,
    pub contents: String,
    pub units: u64,
    pub display_receipt: Option<Vec<u8>>,
}

/// An inline image routed through the journal's image importer with its timestamp.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedImage {
    pub file_name: String,
    pub title: String,
    pub bytes: Vec<u8>,
    pub owner_timestamp: String,
}

/// An embedded audio recording routed through the journal's audio importer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedAudio {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub owner_timestamp: String,
    pub source_instant: Timestamp,
    pub day: String,
    /// The [`StoredEntry`] this recording belongs to.
    pub record_key: String,
}

/// Read-only import plan. Nothing is written until the host executes and commits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub refusal: Option<String>,
    pub summary: String,
    pub finish_display: Option<Vec<u8>>,
    pub files: Vec<PlannedFile>,
    pub images: Vec<PlannedImage>,
    pub audio: Vec<PlannedAudio>,
    pub entries: u64,
    pub matched: u64,
    pub skipped: usize,
    pub heic_skipped: u64,
    pub updates: Vec<StoredEntry>,
    pub(crate) counts: Option<FinishCounts>,
}

impl Plan {
    /// Say what came in when some recordings didn't. An `unread` recording is
    /// forgotten, so the next import of its entry tries it again. A `silent`
    /// one has no audio track, so there is nothing to try.
    pub fn leave_out_audio(&mut self, unread: &[PlannedAudio], silent: usize) {
        for clip in unread {
            let hash = hex_sha256(&clip.bytes);
            for entry in &mut self.updates {
                if entry.record_key == clip.record_key {
                    entry.audio_hashes.retain(|kept| *kept != hash);
                }
            }
        }
        let left_out = unread.len() + silent;
        if left_out == 0 {
            return;
        }
        let locale = solstone_core_cli_copy::cli_locale();
        let mut lines = Vec::new();
        if let Some(counts) = &mut self.counts {
            counts.attachments = counts
                .attachments
                .saturating_sub(u64::try_from(left_out).unwrap_or(u64::MAX));
            lines.push(counts.render(locale));
        }
        lines.extend(heic_note(self.heic_skipped, locale));
        for (count, key) in [
            (
                silent,
                "journal.window.transcripts.state.failed.final.no.audio.stream.desc",
            ),
            (unread.len(), "journal.window.import.day.one.damaged"),
        ] {
            if count > 0 {
                let words = solstone_core_window_catalog::text(locale, key);
                lines.push(format!("{words} · {count}"));
            }
        }
        lines.retain(|line| !line.is_empty());
        self.summary = lines.join(" ");
        self.finish_display = None;
    }
}

/// How many photos were in a format the journal can't read.
fn heic_note(skipped: u64, locale: &str) -> Option<String> {
    let count = skipped.to_string();
    (skipped > 0).then(|| {
        solstone_core_window_catalog::render(
            locale,
            "journal.window.import.response.apple.journal.heic.skipped",
            &[
                ("count", solstone_core_window_catalog::Value::String(&count)),
                (
                    "quantity",
                    solstone_core_window_catalog::Value::Cardinal(
                        i64::try_from(skipped).unwrap_or(i64::MAX),
                    ),
                ),
            ],
        )
    })
}

/// Produce a standard `solstone.import.size.v1` preview without writing anything or
/// loading image/audio bytes into memory.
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
    let other_units = (planned.entries == 0 && planned.matched > 0).then(|| {
        (
            "entries".to_owned(),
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

/// Plan an Apple Journal export against entries already live in the journal.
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
    read_media: bool,
) -> Result<Plan, String> {
    let export = read_export_with_options(export_path, zone, read_media)?;
    let ReadExport::Export(parsed) = export else {
        return Ok(refused(NOT_AN_EXPORT));
    };
    if parsed.entries.is_empty() {
        return Ok(refused(EMPTY_EXPORT));
    }
    let stored = load_state(journal)?;
    decide(
        journal,
        parsed.entries,
        parsed.heic_skipped,
        &stored,
        zone,
        today,
    )
}

/// Persist updated entry records after segments have been published.
pub fn commit(journal: &Path, entries: &[StoredEntry]) -> Result<(), String> {
    if entries.is_empty() {
        return Ok(());
    }
    let store_dir = journal.join("config").join("apple-journal-imports");
    let entries_dir = store_dir.join("entries");
    fs::create_dir_all(&entries_dir).map_err(|error| error.to_string())?;
    tighten(&store_dir, PRIVATE_DIR_MODE)?;
    tighten(&entries_dir, PRIVATE_DIR_MODE)?;

    for entry in entries {
        let path = entry_path(journal, entry);
        let bytes = serde_json::to_vec_pretty(entry).map_err(|error| error.to_string())?;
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
        audio: Vec::new(),
        entries: 0,
        matched: 0,
        skipped: 0,
        heic_skipped: 0,
        updates: Vec::new(),
        counts: None,
    }
}

enum Step {
    Undated,
    Future,
    Unchanged {
        index: usize,
        memory: Timestamp,
        photo_base_title: String,
        image_slot_count: usize,
        images: Vec<HeldImage>,
        audio: Vec<HeldAudio>,
    },
    Edit {
        index: usize,
        body: Document,
        rendered_text: String,
        content_hash: String,
        memory: Timestamp,
        title: String,
        photo_base_title: String,
        image_slot_count: usize,
        asset_ids: Vec<String>,
        images: Vec<HeldImage>,
        audio: Vec<HeldAudio>,
    },
    New {
        index: usize,
        memory: Timestamp,
        title: String,
        photo_base_title: String,
        image_slot_count: usize,
        body: Document,
        images: Vec<HeldImage>,
        audio: Vec<HeldAudio>,
    },
}

fn decide(
    journal: &Path,
    entries: Vec<ParsedEntry>,
    heic_skipped: u64,
    stored: &[StoredEntry],
    zone: &TimeZone,
    today: Date,
) -> Result<Plan, String> {
    let mut working = Vec::new();
    for entry in stored {
        if segment_live(journal, &entry.day, &entry.segment)? {
            working.push(entry.clone());
        }
    }
    let prior_len = working.len();
    let mut claimed: HashSet<usize> = HashSet::new();

    let mut steps = Vec::with_capacity(entries.len());
    let mut undated = 0_u64;
    let mut future = 0_u64;
    let mut matched = 0_u64;
    let mut skipped = 0_usize;

    for entry in entries {
        let Some(memory) = entry.memory_time else {
            undated += 1;
            skipped += 1;
            steps.push(Step::Undated);
            continue;
        };
        let local_day = entry
            .entry_date
            .unwrap_or_else(|| memory.to_zoned_datetime(zone.clone()).date());
        if local_day > today {
            future += 1;
            skipped += 1;
            steps.push(Step::Future);
            continue;
        }
        let date_str = format_iso_date(local_day);
        let title = heading_title(&entry.title);
        let photo_base_title = entry
            .explicit_title
            .as_deref()
            .and_then(crate::journal_photo_title::clean_explicit_title)
            .or_else(|| {
                crate::journal_photo_title::extract_prose_title(&entry.body_markdown, false)
            })
            .unwrap_or_else(|| {
                crate::journal_photo_title::untitled_photo_title(
                    crate::journal_photo_title::apple_journal_source_key(),
                    &date_str,
                )
            });
        let image_slot_count = entry.image_slot_count;
        let rendered = normalize(&entry.rendered);

        let matched_index = find_matching_entry(
            &working[..prior_len],
            &claimed,
            &date_str,
            &entry.entry_file,
            &title,
            &entry.content_hash,
            &entry.asset_ids,
        );

        if let Some(index) = matched_index {
            claimed.insert(index);
            matched += 1;
            let differs = normalize(&working[index].rendered) != rendered;
            if !differs {
                merge_asset_ids(&mut working[index].asset_ids, &entry.asset_ids);
                working[index].last_title.clone_from(&title);
                skipped += 1;
                steps.push(Step::Unchanged {
                    index,
                    memory,
                    photo_base_title,
                    image_slot_count,
                    images: entry.images,
                    audio: entry.audio,
                });
                continue;
            }
            let Some(body) = render_edit_document(&working[index].rendered, &rendered) else {
                merge_asset_ids(&mut working[index].asset_ids, &entry.asset_ids);
                skipped += 1;
                steps.push(Step::Unchanged {
                    index,
                    memory,
                    photo_base_title,
                    image_slot_count,
                    images: entry.images,
                    audio: entry.audio,
                });
                continue;
            };
            steps.push(Step::Edit {
                index,
                body,
                rendered_text: rendered,
                content_hash: entry.content_hash,
                memory,
                title,
                photo_base_title,
                image_slot_count,
                asset_ids: entry.asset_ids,
                images: entry.images,
                audio: entry.audio,
            });
        } else {
            let record_key =
                make_record_key(&date_str, &entry.entry_file, &title, &entry.content_hash);
            let index = working.len();
            working.push(StoredEntry {
                record_key,
                entry_file: entry.entry_file,
                entry_date: date_str,
                original_title: title.clone(),
                last_title: title.clone(),
                content_hash: entry.content_hash,
                rendered,
                time: stamp(&memory),
                day: String::new(),
                segment: String::new(),
                asset_ids: entry.asset_ids,
                image_hashes: Vec::new(),
                audio_hashes: Vec::new(),
            });
            steps.push(Step::New {
                index,
                memory,
                title,
                photo_base_title,
                image_slot_count,
                body: entry.rendered_doc,
                images: entry.images,
                audio: entry.audio,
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
    let mut audio = Vec::new();
    let mut new_count = 0_u64;
    let mut changed = 0_u64;

    for step in steps {
        match step {
            Step::Unchanged {
                index,
                memory,
                photo_base_title,
                image_slot_count,
                images: entry_images,
                audio: entry_audio,
            } => {
                collect_new_media(
                    &mut working[index],
                    memory,
                    zone,
                    &photo_base_title,
                    image_slot_count,
                    entry_images,
                    entry_audio,
                    &mut images,
                    &mut audio,
                );
            }
            Step::Edit {
                index,
                body,
                rendered_text,
                content_hash,
                memory,
                title,
                photo_base_title,
                image_slot_count,
                asset_ids,
                images: entry_images,
                audio: entry_audio,
            } => {
                let day = working[index].day.clone();
                let segment = working[index].segment.clone();
                working[index].last_title.clone_from(&title);
                working[index].time = stamp(&memory);
                working[index].rendered = rendered_text;
                working[index].content_hash = content_hash;
                merge_asset_ids(&mut working[index].asset_ids, &asset_ids);
                collect_new_media(
                    &mut working[index],
                    memory,
                    zone,
                    &photo_base_title,
                    image_slot_count,
                    entry_images,
                    entry_audio,
                    &mut images,
                    &mut audio,
                );
                let mut status = Document::default();
                status.push_message(Message::NoteEdited);
                writes.push(Write {
                    day,
                    segment,
                    entry: NoteEntry {
                        path: entry_display_path(&title),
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
                photo_base_title,
                image_slot_count,
                body,
                images: entry_images,
                audio: entry_audio,
            } => {
                let day = working[index].day.clone();
                let segment = working[index].segment.clone();
                collect_new_media(
                    &mut working[index],
                    memory,
                    zone,
                    &photo_base_title,
                    image_slot_count,
                    entry_images,
                    entry_audio,
                    &mut images,
                    &mut audio,
                );
                writes.push(Write {
                    day,
                    segment,
                    entry: NoteEntry {
                        path: entry_display_path(&title),
                        status: None,
                        body,
                    },
                });
                new_count += 1;
            }
            Step::Undated | Step::Future => {}
        }
    }

    let files = compose(journal, &writes)?;
    let attachment_count = u64::try_from(images.len().saturating_add(audio.len())).unwrap_or(0);
    let counts = FinishCounts {
        new_count,
        changed,
        attachments: attachment_count,
        future,
        undated,
        ended_early: false,
        matched,
    };
    let mut summary = counts.render(solstone_core_window_catalog::ENGLISH);
    let finish_display = if heic_skipped == 0 && !summary.is_empty() {
        serde_json::to_vec(&FinishDisplay::new(counts.clone(), &summary)).ok()
    } else {
        None
    };
    if let Some(note) = heic_note(heic_skipped, solstone_core_window_catalog::ENGLISH) {
        if summary.is_empty() {
            summary = note;
        } else {
            summary.push(' ');
            summary.push_str(&note);
        }
    }

    let updates = changed_entries(stored, &working);

    Ok(Plan {
        refusal: None,
        summary,
        finish_display,
        files,
        images,
        audio,
        entries: new_count + changed,
        matched,
        skipped,
        heic_skipped,
        updates,
        counts: Some(counts),
    })
}

#[allow(clippy::too_many_arguments)]
fn collect_new_media(
    stored: &mut StoredEntry,
    entry_memory: Timestamp,
    zone: &TimeZone,
    photo_base_title: &str,
    image_slot_count: usize,
    entry_images: Vec<HeldImage>,
    entry_audio: Vec<HeldAudio>,
    out_images: &mut Vec<PlannedImage>,
    out_audio: &mut Vec<PlannedAudio>,
) {
    for image in entry_images {
        if stored.image_hashes.contains(&image.sha256) {
            continue;
        }
        stored.image_hashes.push(image.sha256);
        let ts = image.recorded_at.unwrap_or(entry_memory);
        let owner_timestamp = ts
            .to_zoned_datetime(zone.clone())
            .strftime("%Y%m%d_%H%M%S")
            .to_string();
        let title = if image_slot_count > 1 {
            crate::journal_photo_title::numbered_photo_title(photo_base_title, image.entry_index)
        } else {
            photo_base_title.to_owned()
        };
        out_images.push(PlannedImage {
            file_name: image.file_name,
            title,
            bytes: image.bytes,
            owner_timestamp,
        });
    }
    for clip in entry_audio {
        if stored.audio_hashes.contains(&clip.sha256) {
            continue;
        }
        stored.audio_hashes.push(clip.sha256);
        let ts = clip.recorded_at.unwrap_or(entry_memory);
        let zoned = ts.to_zoned_datetime(zone.clone());
        let owner_timestamp = zoned.strftime("%Y%m%d_%H%M%S").to_string();
        let day = zoned.strftime("%Y%m%d").to_string();
        out_audio.push(PlannedAudio {
            file_name: clip.file_name,
            bytes: clip.bytes,
            owner_timestamp,
            source_instant: ts,
            day,
            record_key: stored.record_key.clone(),
        });
    }
}

fn merge_asset_ids(existing: &mut Vec<String>, incoming: &[String]) {
    for id in incoming {
        if !existing.contains(id) {
            existing.push(id.clone());
        }
    }
    existing.sort();
}

fn find_matching_entry(
    working: &[StoredEntry],
    claimed: &HashSet<usize>,
    entry_date: &str,
    entry_file: &str,
    title: &str,
    content_hash: &str,
    asset_ids: &[String],
) -> Option<usize> {
    let same_day: Vec<usize> = working
        .iter()
        .enumerate()
        .filter(|(idx, item)| !claimed.contains(idx) && item.entry_date == entry_date)
        .map(|(idx, _)| idx)
        .collect();
    if same_day.is_empty() {
        return None;
    }

    // 1. Exact content match on the same local day.
    let content_hits: Vec<usize> = same_day
        .iter()
        .copied()
        .filter(|&idx| working[idx].content_hash == content_hash)
        .collect();
    if content_hits.len() == 1 {
        return Some(content_hits[0]);
    }

    // 2. Shared Apple Journal asset UUID(s) on the same day.
    if !asset_ids.is_empty() {
        let asset_hits: Vec<usize> = same_day
            .iter()
            .copied()
            .filter(|&idx| {
                working[idx]
                    .asset_ids
                    .iter()
                    .any(|id| asset_ids.contains(id))
            })
            .collect();
        if asset_hits.len() == 1 {
            return Some(asset_hits[0]);
        }
    }

    // 3. Same export HTML filename on the same day.
    let file_hits: Vec<usize> = same_day
        .iter()
        .copied()
        .filter(|&idx| working[idx].entry_file.eq_ignore_ascii_case(entry_file))
        .collect();
    if file_hits.len() == 1 {
        return Some(file_hits[0]);
    }

    // 4. Same non-generic title on the same day.
    if title != "Journal Entry" && title != "Untitled" {
        let title_hits: Vec<usize> = same_day
            .iter()
            .copied()
            .filter(|&idx| working[idx].original_title == title || working[idx].last_title == title)
            .collect();
        if content_hits.is_empty() && title_hits.len() == 1 {
            return Some(title_hits[0]);
        }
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

fn entry_display_path(title: &str) -> String {
    format!("{title}.md")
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
        "Journal Entry".to_owned()
    } else {
        cleaned
    }
}

fn make_record_key(date: &str, entry_file: &str, title: &str, content_hash: &str) -> String {
    hex_sha256(format!("aj\n{date}\n{entry_file}\n{title}\n{content_hash}").as_bytes())
}

fn entry_path(journal: &Path, entry: &StoredEntry) -> PathBuf {
    journal
        .join("config")
        .join("apple-journal-imports")
        .join("entries")
        .join(format!("{}.json", entry.record_key))
}

fn load_state(journal: &Path) -> Result<Vec<StoredEntry>, String> {
    let dir = journal
        .join("config")
        .join("apple-journal-imports")
        .join("entries");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let bytes = fs::read(&path).map_err(|error| error.to_string())?;
        let record: StoredEntry =
            serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
        entries.push(record);
    }
    Ok(entries)
}

fn changed_entries(before: &[StoredEntry], after: &[StoredEntry]) -> Vec<StoredEntry> {
    let mut prior = HashMap::new();
    for entry in before {
        prior.insert(entry.record_key.as_str(), entry);
    }
    after
        .iter()
        .filter(|entry| {
            prior
                .get(entry.record_key.as_str())
                .is_none_or(|old| *old != *entry)
        })
        .cloned()
        .collect()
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

fn format_iso_date(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

fn stamp(time: &Timestamp) -> String {
    time.strftime("%Y%m%dT%H%M%SZ").to_string()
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
