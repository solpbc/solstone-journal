// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure in-memory reader and read-only planner for Daylio diary exports.
//!
//! # Purpose and Boundary
//!
//! This module provides deterministic, read-only parsing, validation, and
//! preview planning for Daylio CSV exports. It does not write to the journal,
//! does not touch filesystem state, does not access ambient clocks or host timezones,
//! and does not register a system importer.
//!
//! # Ceilings and Refusal Classes
//!
//! Memory, compute, and journal density are protected by strict public limits:
//! - [`MAX_DETECT_BYTES`]: 16 KiB bounded probe cap for format detection.
//! - [`MAX_FILE_BYTES`]: 32 MiB file limit; returns [`FileError::Limit`]\([`Limit::File`]\).
//! - [`MAX_FIELD_BYTES`]: 256 KiB single-field limit; returns [`FileError::Limit`]\([`Limit::Field`]\).
//! - [`MAX_RECORD_BYTES`]: 1 MiB single-record limit; returns [`FileError::Limit`]\([`Limit::Record`]\).
//! - [`MAX_ROWS`]: 100,000 row ceiling; returns [`FileError::Limit`]\([`Limit::Rows`]\).
//! - [`MAX_PLAN_BYTES`]: 8 MiB rendered document ceiling; returns [`FileError::Limit`]\([`Limit::Plan`]\).
//! - [`REVIEW_PAGE_LEN`]: 10 items per review page.
//!
//! A ceiling breach refuses before any publishable plan or partial data can be formed.
//!
//! # Error Classes
//!
//! - [`FileError`]: Non-recoverable file-level failures including empty streams, unrecognized
//!   headers, duplicate or blank header cells, invalid UTF-8 records, broken CSV structure,
//!   and limit violations. Error messages never leak raw diary text.
//! - [`RowFailure`]: Recoverable record-level failures including ragged field counts, unparseable
//!   civil dates, unparseable civil times, and local daylight-saving gaps.
//! - [`ChoiceError`]: Unresolvable or contradictory user choices during planning, such as double
//!   consumption of a stored occurrence target.
//!
//! # Identity Rule
//!
//! Canonical identity is calculated as SHA-256 over:
//! - Source civil date (`YYYY-MM-DD`)
//! - Source civil minute (`HH:MM`)
//! - Mood, activities, note title, note body
//! - Extra non-standard columns sorted by name
//!
//! Source zone is excluded from identity so that re-interpreting an export under a different
//! timezone preserves content identity. Ordinals (`0..n-1`) are assigned among identical
//! content fingerprints in a file. File row order and CSV quoting differences do not affect identity.
//!
//! # Planner Inputs
//!
//! The planner is pure and deterministic. It requires:
//! - A parsed [`Diary`]
//! - A [`PlanRequest`] containing explicit resolved source and journal [`jiff::tz::TimeZone`]s,
//!   optional civil date ranges, record selection/omission sets, explicit fold choices, user choices,
//!   and prior in-memory [`Ledger`] state.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub mod plan;
pub mod read;

#[cfg(test)]
mod tests;

pub use plan::{note_imports, plan, render_placed};
pub use read::{detects, read_diary};

pub const STREAM: &str = "import.daylio";
pub const MAX_DETECT_BYTES: usize = 16 * 1024;
pub const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
pub const MAX_FIELD_BYTES: usize = 256 * 1024;
pub const MAX_RECORD_BYTES: usize = 1024 * 1024;
pub const MAX_ROWS: usize = 100_000;
pub const MAX_PLAN_BYTES: usize = 8 * 1024 * 1024;
pub const REVIEW_PAGE_LEN: usize = 10;

/// Refusal limits enforced during reading and planning.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Limit {
    File,
    Field,
    Record,
    Rows,
    Plan,
}

impl fmt::Display for Limit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File => write!(f, "file size limit exceeded ({MAX_FILE_BYTES} bytes)"),
            Self::Field => write!(f, "field size limit exceeded ({MAX_FIELD_BYTES} bytes)"),
            Self::Record => write!(f, "record size limit exceeded ({MAX_RECORD_BYTES} bytes)"),
            Self::Rows => write!(f, "row count limit exceeded ({MAX_ROWS} rows)"),
            Self::Plan => write!(f, "plan size limit exceeded ({MAX_PLAN_BYTES} bytes)"),
        }
    }
}

/// Unrecoverable file-level failures that prevent reading or planning.
///
/// Error formatting and debug output never expose raw user diary content.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FileError {
    Empty,
    UnrecognizedHeader,
    BlankHeader { index: usize },
    DuplicateHeader { index: usize },
    InvalidUtf8 { record: u64 },
    BrokenStructure,
    Limit(Limit),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty diary export"),
            Self::UnrecognizedHeader => write!(f, "unrecognized Daylio CSV header layout"),
            Self::BlankHeader { index } => write!(f, "blank header column at index {index}"),
            Self::DuplicateHeader { index } => {
                write!(f, "duplicate header column at index {index}")
            }
            Self::InvalidUtf8 { record } => {
                write!(f, "invalid UTF-8 sequence in record {record}")
            }
            Self::BrokenStructure => write!(f, "malformed CSV syntax or structure"),
            Self::Limit(limit) => write!(f, "{limit}"),
        }
    }
}

impl std::error::Error for FileError {}

/// The column role associated with a date parsing failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Column {
    FullDate,
    Year,
    Date,
}

impl fmt::Display for Column {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FullDate => write!(f, "full_date"),
            Self::Year => write!(f, "year"),
            Self::Date => write!(f, "date"),
        }
    }
}

/// Recoverable row-level failures recorded during parsing or planning.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RowFailure {
    FieldCount {
        record: u64,
        expected: usize,
        actual: usize,
    },
    LocalDate {
        record: u64,
        column: Column,
    },
    LocalTime {
        record: u64,
    },
    Gap {
        record: u64,
    },
}

impl fmt::Display for RowFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FieldCount {
                record,
                expected,
                actual,
            } => write!(
                f,
                "record {record}: unexpected field count (expected {expected}, got {actual})"
            ),
            Self::LocalDate { record, column } => {
                write!(f, "record {record}: invalid local date in column {column}")
            }
            Self::LocalTime { record } => {
                write!(f, "record {record}: invalid local time")
            }
            Self::Gap { record } => {
                write!(
                    f,
                    "record {record}: civil time falls into a daylight saving gap"
                )
            }
        }
    }
}

/// Choices that conflict or cannot be legally applied to the ledger.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChoiceError {
    TargetConsumed { target: String },
}

impl fmt::Display for ChoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TargetConsumed { .. } => {
                write!(
                    f,
                    "target occurrence has already been consumed by another choice"
                )
            }
        }
    }
}

/// Layout format detected for the Daylio export.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layout {
    Modern,
    Legacy,
}

/// A parsed record from a Daylio CSV export.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiaryRow {
    pub record: u64,
    pub civil_date: String,
    pub civil_time: String,
    pub display_date: String,
    pub display_weekday: String,
    pub display_clock: String,
    pub mood: String,
    pub activities: String,
    pub title: String,
    pub body: String,
    pub extras: Vec<(String, String)>,
    pub sample_title: String,
    pub sample_mood: String,
    pub sample_activities: String,
    pub sample_body: String,
}

/// Parsed diary document holding valid rows and recoverable failures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diary {
    pub layout: Layout,
    pub rows: Vec<DiaryRow>,
    pub failures: Vec<RowFailure>,
    pub extra_columns: Vec<String>,
}

/// Chosen instant when local wall-clock time is ambiguous during a daylight saving fold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FoldSide {
    Earlier,
    Later,
}

/// A user choice resolving an edit candidate or re-windowing an exact match.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Choice {
    KeepExisting { incoming: u64, target: String },
    AddDistinct { incoming: u64 },
    RecordEdit { incoming: u64, target: String },
    Replace { occurrence: String },
}

/// Parameters for planning a diary against prior ledger state.
pub struct PlanRequest<'a> {
    pub source_zone: &'a jiff::tz::TimeZone,
    pub source_zone_name: &'a str,
    pub journal_zone: &'a jiff::tz::TimeZone,
    pub journal_zone_name: &'a str,
    pub date_range: Option<(jiff::civil::Date, jiff::civil::Date)>,
    pub records: Option<BTreeSet<u64>>,
    pub omit: BTreeSet<u64>,
    pub fold_choices: BTreeMap<String, FoldSide>,
    pub choices: Vec<Choice>,
    pub ledger: &'a Ledger,
}

/// A tracked historical diary occurrence stored in the in-memory ledger.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Occurrence {
    pub id: String,
    pub fingerprint: String,
    pub ordinal: usize,
    pub source_civil_date: String,
    pub source_civil_minute: String,
    pub display_date: String,
    pub display_weekday: String,
    pub display_clock: String,
    pub source_zone_name: String,
    pub fold_side: Option<String>,
    pub journal_zone_name: String,
    pub journal_day: String,
    pub segment_key: String,
    pub window_start_epoch: i64,
    pub mood: String,
    pub activities: String,
    pub title: String,
    pub body: String,
    pub extras: Vec<(String, String)>,
    pub edit_lineage: Vec<String>,
}

/// The in-memory ledger version 1 tracking past imported occurrences.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ledger {
    pub version: u32,
    pub occurrences: Vec<Occurrence>,
}

/// A synthesized transcript document ready for placement into the journal chronicle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedFile {
    pub day: String,
    pub segment: String,
    pub contents: String,
    pub units: usize,
    pub display_receipt: Option<Vec<u8>>,
}

/// Results of a planning operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub confirmation: [u8; 32],
    pub new_entries: usize,
    pub unchanged_entries: usize,
    pub changed_placements: usize,
    pub files: Vec<PlannedFile>,
    pub size: Option<solstone_core_import::size::ImportSize>,
    pub next_ledger: Ledger,
    pub blockers: Vec<String>,
}

/// Classification of a record on a paged review screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewKind {
    Ready,
    OutsideRange,
    Omitted,
    Failure,
    Gap,
    UnplacedFold,
    Conflict,
    Matched,
    New,
    Edit,
    Replace,
}

/// Sample text associated with a record under review, cut on UTF-8 char boundaries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewSample {
    pub title: String,
    pub mood: String,
    pub activities: String,
    pub body: String,
}

/// A potential action target for a review row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewTarget {
    /// What the caller is allowed to pass back.
    /// Conflict or re-place: the stored occurrence id.
    /// Unplaced fold: `{civil_date}T{civil_minute}#earlier` or `#later`.
    pub id: String,
    /// Bounded prior note for a stored occurrence, so two candidates can be told apart.
    /// None for a fold side. Each text field is cut on a char boundary at 240 bytes
    /// with the existing `truncate_sample`. Title, mood, activities, body only.
    pub prior: Option<ReviewSample>,
}

/// A single item on a paged review screen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewRow {
    pub record: u64,
    pub kind: ReviewKind,
    pub sample: Option<ReviewSample>,
    pub targets: Vec<ReviewTarget>,
}

/// A 10-row page of review items.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewPage {
    pub page_index: u32,
    pub page_count: u32,
    pub total_rows: u32,
    pub rows: Vec<ReviewRow>,
}

/// Generate a paged review of the diary records under the given request.
pub fn review_page(diary: &Diary, request: &PlanRequest<'_>, page_index: u32) -> ReviewPage {
    plan::review_page(diary, request, page_index)
}

/// A stored occurrence record in `config/daylio-imports/entries/<fingerprint>_<ordinal>.json`.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct StoredOccurrence {
    pub day: String,
    pub segment: String,
    pub import_id: String,
    #[serde(flatten)]
    pub occurrence: Occurrence,
}

/// Compute the filename stem for a Daylio occurrence ID.
///
/// Replaces the colon with an underscore to form a cross-platform safe file name.
pub fn occurrence_file_stem(id: &str) -> Result<String, String> {
    let parts: Vec<&str> = id.split(':').collect();
    if parts.len() != 2 {
        return Err(format!("invalid occurrence id format: '{id}'"));
    }
    let fingerprint = parts[0];
    let ordinal = parts[1];
    if fingerprint.is_empty()
        || !fingerprint.chars().all(|c| c.is_ascii_hexdigit())
        || ordinal.is_empty()
        || !ordinal.chars().all(|c| c.is_ascii_digit())
    {
        return Err(format!("invalid occurrence id shape: '{id}'"));
    }
    Ok(format!("{fingerprint}_{ordinal}"))
}

/// The stored entries, passing over what can't be read; with `every`, that is
/// an error instead.
fn stored_entries(dir: &std::path::Path, every: bool) -> Result<Vec<StoredOccurrence>, String> {
    let failed = |path: &std::path::Path, error: &dyn std::fmt::Display| {
        format!("{}: {error}", path.display())
    };
    let listing = match std::fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(error) if every => return Err(failed(dir, &error)),
        Err(_) => return Ok(Vec::new()),
    };
    let mut entries = Vec::new();
    for entry in listing {
        let read = entry
            .map_err(|error| failed(dir, &error))
            .and_then(|entry| {
                let path = entry.path();
                // `operation.json` is an import's own marker, not an entry.
                if path.extension().is_none_or(|ext| ext != "json")
                    || path.file_stem().is_some_and(|stem| stem == "operation")
                {
                    return Ok(None);
                }
                let bytes = std::fs::read(&path).map_err(|error| failed(&path, &error))?;
                serde_json::from_slice(&bytes)
                    .map(Some)
                    .map_err(|error| failed(&path, &error))
            });
        match read {
            Ok(entry) => entries.extend(entry),
            Err(error) if every => return Err(error),
            Err(_) => {}
        }
    }
    Ok(entries)
}

/// Say in a note's own folder that it is a note.
pub fn write_note_kind(segment: &std::path::Path) -> Result<(), String> {
    let bytes = serde_json::to_vec(&serde_json::json!({
        "kind": "notes",
        "ruleset_version": solstone_core_import::triage::RULESET_VERSION,
        "reasons": ["note_default"]
    }))
    .map_err(|error| error.to_string())?;
    solstone_core_journal_io::atomic_replace(
        segment.join(solstone_core_format::content::IMPORT_KIND_FILENAME),
        &bytes,
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|error| error.to_string())
}

/// Recompose journal chronicle files for Daylio segments from remaining occurrence files.
/// With `every`, an entry that can't be read stops it before any note changes. `returned` are the
/// segments a recovered import has a place in again: the marker of a removal gives way there to a
/// note.
pub fn recompose_daylio_segments(
    journal: &std::path::Path,
    segments: &[String],
    returned: &[String],
    every: bool,
) -> Result<(), String> {
    use std::fs;
    let entries_dir = journal.join("config/daylio-imports/entries");
    let mut occs_by_seg: BTreeMap<(String, String), Vec<Occurrence>> = BTreeMap::new();
    for stored in stored_entries(&entries_dir, every)? {
        occs_by_seg
            .entry((stored.day, stored.segment))
            .or_default()
            .push(stored.occurrence);
    }

    for segment in returned {
        // With no entry that can be read there is no note to put back, and a marker stays.
        let has_entry = segment
            .strip_prefix("chronicle/")
            .and_then(|place| place.split_once(&format!("/{STREAM}/")))
            .is_some_and(|(day, key)| occs_by_seg.contains_key(&(day.into(), key.into())));
        if !has_entry {
            continue;
        }
        // Free and live places are written as they are. One still being removed, or with
        // something beside its marker, stops this before any note changes.
        let arrival = solstone_core_segment::reclaim_beside_late_log(&journal.join(segment))
            .map_err(|error| error.to_string())?;
        if arrival == solstone_core_segment::Arrival::Removing {
            return Err(format!("{segment} is still being removed"));
        }
    }

    for segment_path in segments {
        let parts: Vec<&str> = segment_path.split('/').collect();
        let (day, stream, seg_key) = if parts.len() == 4 && parts[0] == "chronicle" {
            (parts[1], parts[2], parts[3])
        } else {
            continue;
        };
        if stream != STREAM {
            continue;
        }
        let seg_dir = journal
            .join("chronicle")
            .join(day)
            .join(STREAM)
            .join(seg_key);
        let occurrences = occs_by_seg.get(&(day.to_owned(), seg_key.to_owned()));
        match occurrences {
            Some(list) if !list.is_empty() => {
                let files = render_placed(list);
                for file in files {
                    let note_path = seg_dir.join("note_transcript.md");
                    crate::save::write_segment_private(
                        &note_path,
                        file.contents.as_bytes(),
                        file.display_receipt.as_deref(),
                    )
                    .map_err(|e| e.detail)?;
                }
                // A folder that was emptied lost its kind too.
                let kind = seg_dir.join(solstone_core_format::content::IMPORT_KIND_FILENAME);
                if returned.contains(segment_path)
                    && !solstone_core_journal_io::paths::path_lexists(&kind)
                        .map_err(|error| error.to_string())?
                {
                    write_note_kind(&seg_dir)?;
                }
            }
            _ => {
                let note_path = seg_dir.join("note_transcript.md");
                let display_path = seg_dir.join("note_transcript.md.display");
                let _ = fs::remove_file(note_path);
                let _ = fs::remove_file(display_path);
            }
        }
    }
    Ok(())
}

/// Register the Daylio recomposition hook with the import trash engine.
pub fn ensure_daylio_recomposer_registered() {
    solstone_core_import::import_trash::set_daylio_recomposer(recompose_daylio_segments);
}
