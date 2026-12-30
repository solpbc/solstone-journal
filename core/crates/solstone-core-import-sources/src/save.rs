// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Writing a rendered import into the journal.
//!
//! A source renders itself into segment files plus the rows an owner browses on
//! the Import page. This module writes both. Publication (stream binding and
//! indexing) and the attempt record are the caller's.

use std::fmt;
use std::path::{Path, PathBuf};

use jiff::tz::TimeZone;
use serde_json::Value;
use solstone_core_import::RegistrySource;
use solstone_core_import::text::TextCreated;
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
use solstone_core_segment::{AiChatSource, ImportSource, Kind, StreamHints};

/// Private mode for everything an import writes about the owner.
const PRIVATE_FILE_MODE: u32 = 0o600;

pub(crate) fn cardinal_count(locale: &str, id: &str, count: u64) -> String {
    let count_str = count.to_string();
    solstone_core_cli_copy::render_for(
        locale,
        id,
        &[
            (
                "quantity",
                solstone_core_cli_copy::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX)),
            ),
            ("count", solstone_core_cli_copy::Value::String(&count_str)),
        ],
    )
}

pub(crate) fn conversations_summary(messages: u64, conversations: usize, days: usize) -> String {
    let locale = solstone_core_cli_copy::cli_locale();
    let messages = cardinal_count(locale, "journal.cli.importer.count.message", messages);
    let conversations = cardinal_count(
        locale,
        "journal.cli.importer.count.conversation",
        conversations as u64,
    );
    let days = cardinal_count(locale, "journal.cli.importer.count.day", days as u64);
    solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.importer.summary.conversations",
        [
            ("messages", &messages),
            ("conversations", &conversations),
            ("days", &days),
        ],
    )
}

pub(crate) fn ics_summary(
    entry_count: u64,
    days: usize,
    counts: &crate::ics_notes::CalendarNoteCounts,
) -> String {
    ics_summary_for(
        solstone_core_cli_copy::cli_locale(),
        entry_count,
        days,
        counts,
    )
}

pub(crate) fn ics_summary_for(
    locale: &str,
    entry_count: u64,
    days: usize,
    counts: &crate::ics_notes::CalendarNoteCounts,
) -> String {
    let events = cardinal_count(
        locale,
        "journal.cli.importer.count.calendar.event",
        entry_count,
    );
    let days = cardinal_count(locale, "journal.cli.importer.count.day", days as u64);
    let mut summary = solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.importer.summary.ics.base",
        [("events", &events), ("days", &days)],
    );
    let skipped = counts.skipped();
    if skipped > 0 {
        let reasons: Vec<String> = [
            (
                counts.no_change_time,
                "journal.cli.importer.summary.ics.reason.no.change",
            ),
            (
                counts.unknown_zone,
                "journal.cli.importer.summary.ics.reason.unknown.zone",
            ),
            (
                counts.invalid,
                "journal.cli.importer.summary.ics.reason.invalid",
            ),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, id)| solstone_core_cli_copy::display_for(locale, id, [("count", &count)]))
        .collect();
        let joined = reasons.join(", ");
        summary.push_str(&solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.importer.summary.ics.skipped",
            [("skipped", &skipped), ("reasons", &joined)],
        ));
    }
    if counts.truncated_series > 0 {
        let count_str = counts.truncated_series.to_string();
        let limit = grouped(locale, crate::ics_notes::MAX_SERIES_OCCURRENCES as u64);
        summary.push_str(&solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.importer.summary.ics.truncated.series",
            &[
                (
                    "quantity",
                    solstone_core_cli_copy::Value::Cardinal(
                        i64::try_from(counts.truncated_series).unwrap_or(i64::MAX),
                    ),
                ),
                ("count", solstone_core_cli_copy::Value::String(&count_str)),
                ("limit", solstone_core_cli_copy::Value::String(&limit)),
            ],
        ));
    }
    if counts.unexpandable_series > 0 {
        let count_str = counts.unexpandable_series.to_string();
        summary.push_str(&solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.importer.summary.ics.unexpandable.series",
            &[
                (
                    "quantity",
                    solstone_core_cli_copy::Value::Cardinal(
                        i64::try_from(counts.unexpandable_series).unwrap_or(i64::MAX),
                    ),
                ),
                ("count", solstone_core_cli_copy::Value::String(&count_str)),
            ],
        ));
    }
    if counts.over_limit > 0 {
        let limit = grouped(locale, crate::ics_notes::MAX_IMPORT_LINES as u64);
        summary.push_str(&solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.importer.summary.ics.over.limit",
            [("count", &counts.over_limit), ("limit", &limit)],
        ));
    }
    summary
}

/// The noun for a count: the singular for exactly one.
#[cfg(test)]
pub(crate) fn noun(count: u64, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 { one } else { many }
}

/// A count with locale-appropriate grouping separators, as an owner reads it.
fn grouped(locale: &str, value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    solstone_core_cli_copy::figure(locale, &out)
}

/// One file written into one segment of the import's stream.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentFile {
    pub day: String,
    pub segment: String,
    pub name: String,
    pub contents: String,
    pub units: u64,
    /// A calendar note file beside the segment's transcript. It is queued for
    /// search alone: it asks for no processing and marks no day as changed.
    pub calendar: bool,
    /// Optional verified display receipt JSON for segment Markdown transcripts.
    pub display_receipt: Option<Vec<u8>>,
}

/// An import rendered from its source and ready to write.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderedImport {
    pub skipped: usize,
    pub source: RegistrySource,
    pub files: Vec<SegmentFile>,
    /// Rows of `content_manifest.jsonl`: what the owner browses on the Import page.
    pub items: Vec<Value>,
    /// The source's own units: messages, events or notes.
    pub entries: u64,
    pub summary: String,
    /// Exact previous spellings by file and message index, for comparison
    /// during a repeat import only. Never written into the transcript.
    pub previous_text: std::collections::BTreeMap<usize, std::collections::BTreeMap<usize, String>>,
    /// What a calendar import left out of, or shortened in, the calendar
    /// listing.
    pub calendar_counts: crate::ics_notes::CalendarNoteCounts,
}

impl RenderedImport {
    #[must_use]
    pub fn stream(&self) -> String {
        format!("import.{}", self.source.name())
    }
}

/// A file the save could not write.
#[derive(Debug)]
pub struct SaveError {
    pub path: PathBuf,
    pub detail: String,
}

impl fmt::Display for SaveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "could not write {}: {}",
            self.path.display(),
            self.detail
        )
    }
}

impl std::error::Error for SaveError {}

/// What a save wrote, and the error that stopped it, if one did.
#[derive(Debug)]
pub struct WriteOutcome {
    pub created: Vec<TextCreated>,
    /// Calendar note files this save wrote or removed, for search alone.
    pub calendar_files: Vec<PathBuf>,
    pub error: Option<SaveError>,
    pub skipped_deleted: Vec<(String, String)>,
    pub entries: u64,
    pub summary: String,
}

/// Render a source for saving, placed on the owner's local days in `zone`.
/// A time the source states with its own zone keeps it; a floating time is
/// read in `zone`.
///
/// `None` means the source has no text save path here.
pub fn render(
    source: RegistrySource,
    path: &Path,
    import_id: &str,
    zone: &TimeZone,
    stamp: Option<&crate::ics_notes::ImportStamp>,
) -> Option<Result<RenderedImport, String>> {
    let conversations = |plan: Result<crate::ImportPlan, crate::SourceError>| {
        plan.map(|plan| crate::conversations::render(source, plan, import_id))
            .map_err(|error| error.to_string())
    };
    Some(match source {
        RegistrySource::Chatgpt => conversations(crate::chatgpt::plan(path, zone)),
        RegistrySource::Claude => conversations(crate::claude::plan(path, zone)),
        RegistrySource::Gemini => {
            let mut previous = std::collections::BTreeMap::new();
            crate::gemini::plan_with_previous(path, zone, &mut previous)
                .map(|plan| {
                    let mut rows = std::collections::BTreeMap::new();
                    for (file, segment) in plan.segments.iter().enumerate() {
                        let texts: std::collections::BTreeMap<_, _> = segment
                            .entries
                            .iter()
                            .enumerate()
                            .filter(|(_, entry)| entry.speaker == "Assistant")
                            .filter_map(|(i, entry)| {
                                previous.remove(&entry.thread).map(|text| (i, text))
                            })
                            .collect();
                        if !texts.is_empty() {
                            rows.insert(file, texts);
                        }
                    }
                    let mut rendered = crate::conversations::render(source, plan, import_id);
                    rendered.previous_text = rows;
                    rendered
                })
                .map_err(|error| error.to_string())
        }
        RegistrySource::Ics => {
            crate::ics::render_with_notes(path, zone, stamp).map_err(|error| error.to_string())
        }
        _ => return None,
    })
}

/// Whether this source's writer takes a key the owner removed.
///
/// Chat, calendar and notes saves place by a fixed key, and what arrives again
/// there is new data: a removed key's tombstone gives way and the file is
/// written. So does a Strava download, whose probe chose that key. Body writers
/// say for each run, through [`write_rendered_with`]: a re-import takes the key,
/// an ordinary Oura sync doesn't.
fn reclaims_removed_keys(source: RegistrySource) -> bool {
    matches!(
        source,
        RegistrySource::Chatgpt
            | RegistrySource::Claude
            | RegistrySource::Gemini
            | RegistrySource::Ics
            | RegistrySource::Evernote
            | RegistrySource::AppleNotes
            | RegistrySource::DayOne
            | RegistrySource::AppleJournal
            | RegistrySource::Strava
    )
}

/// Whether the writer skips this segment: a removal still in progress always,
/// and a removed key only for sources that do not reclaim it.
fn skips_segment(segment_dir: &Path, reclaims: bool) -> Result<bool, String> {
    let state = solstone_core_segment::owner_deletion_state(segment_dir)
        .map_err(|error| error.to_string())?;
    Ok(match state {
        solstone_core_segment::OwnerDeletionState::Live => false,
        solstone_core_segment::OwnerDeletionState::Deleted => !reclaims,
        solstone_core_segment::OwnerDeletionState::Staged
        | solstone_core_segment::OwnerDeletionState::Occupied => true,
    })
}

/// Count unique publishable recordings, applying the writer's owner-deletion rule.
pub fn preview_size(
    journal: &Path,
    rendered: &RenderedImport,
) -> Result<solstone_core_import::size::ImportSize, String> {
    let stream = rendered.stream();
    let mut size = solstone_core_import::size::ImportSize {
        skipped: rendered.skipped,
        ..Default::default()
    };
    let reclaims = reclaims_removed_keys(rendered.source);
    // A calendar note file shares its segment with the transcript beside it.
    for file in rendered.files.iter().filter(|file| !file.calendar) {
        let path = journal
            .join("chronicle")
            .join(&file.day)
            .join(&stream)
            .join(&file.segment);
        if skips_segment(&path, reclaims)? {
            size.skipped += 1;
        } else {
            size.recordings
                .insert(solstone_core_import::size::Recording {
                    day: file.day.clone(),
                    stream: stream.clone(),
                    segment: file.segment.clone(),
                });
        }
    }
    Ok(size)
}

/// Write every rendered segment file and, for an import with an id, its content manifest.
///
/// Segment keys are derived from the source's own timestamps, so saving the same source
/// again rewrites the same files rather than adding copies beside them.
#[must_use]
pub fn write_rendered(
    journal: &Path,
    import_id: Option<&str>,
    rendered: &RenderedImport,
) -> WriteOutcome {
    write_rendered_with(
        journal,
        import_id,
        rendered,
        reclaims_removed_keys(rendered.source),
    )
}

/// [`write_rendered`], saying whether a key the owner removed is taken
/// (`reclaims`): a re-import's writer brings it back, a sync's leaves it.
#[must_use]
pub fn write_rendered_with(
    journal: &Path,
    import_id: Option<&str>,
    rendered: &RenderedImport,
    reclaims: bool,
) -> WriteOutcome {
    let stream = rendered.stream();
    let mut created = Vec::with_capacity(rendered.files.len());
    let mut calendar_files = Vec::new();
    let mut skipped_deleted = Vec::new();
    let mut written_files = Vec::with_capacity(rendered.files.len());
    let mut written_segments = std::collections::BTreeSet::new();

    for (index, file) in rendered.files.iter().enumerate() {
        if !solstone_core_import::work_continues() {
            let path = journal
                .join("chronicle")
                .join(&file.day)
                .join(&stream)
                .join(&file.segment)
                .join(&file.name);
            return WriteOutcome {
                created,
                calendar_files,
                error: Some(SaveError {
                    path,
                    detail: "import stopped".to_owned(),
                }),
                skipped_deleted,
                entries: 0,
                summary: String::new(),
            };
        }
        let segment_dir = journal
            .join("chronicle")
            .join(&file.day)
            .join(&stream)
            .join(&file.segment);

        let skip = if reclaims {
            // A removed key's tombstone gives way to what arrives again; only a
            // removal still in progress is skipped.
            solstone_core_segment::reclaim_beside_late_log(&segment_dir)
                .map(|arrival| arrival == solstone_core_segment::Arrival::Removing)
        } else {
            solstone_core_segment::owner_deleted(&segment_dir)
        };
        match skip {
            Ok(true) => {
                skipped_deleted.push((file.day.clone(), file.segment.clone()));
                continue;
            }
            Ok(false) => {}
            Err(error) => {
                let path = segment_dir.join(&file.name);
                return WriteOutcome {
                    created,
                    calendar_files,
                    error: Some(SaveError {
                        path,
                        detail: error.to_string(),
                    }),
                    skipped_deleted,
                    entries: 0,
                    summary: String::new(),
                };
            }
        }

        let path = segment_dir.join(&file.name);
        let mut contents = std::borrow::Cow::Borrowed(file.contents.as_str());
        let mut present = Ok(None);
        if matches!(
            rendered.source,
            RegistrySource::Chatgpt | RegistrySource::Claude | RegistrySource::Gemini
        ) && file.name == crate::conversations::TRANSCRIPT_FILE
        {
            present = match std::fs::read_to_string(&path) {
                Ok(present) => Ok(Some(present)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(SaveError {
                    path: path.clone(),
                    detail: error.to_string(),
                }),
            };
        }
        let saved = present.and_then(|present| {
            if let Some(present) = present {
                contents = crate::conversations::with_messages_already_there(
                    &present,
                    &file.contents,
                    rendered.previous_text.get(&index),
                )
                .into();
            }
            write_segment_private(&path, contents.as_bytes(), file.display_receipt.as_deref())
        });
        if let Err(error) = saved {
            return WriteOutcome {
                created,
                calendar_files,
                error: Some(error),
                skipped_deleted,
                entries: 0,
                summary: String::new(),
            };
        }
        written_segments.insert(segment_dir);
        if file.calendar {
            calendar_files.push(path);
            continue;
        }
        created.push(TextCreated {
            day: file.day.clone(),
            segment: file.segment.clone(),
            stream: stream.clone(),
            hints: hints(rendered.source),
            path,
        });
        written_files.push(file);
    }

    // Re-saving an import replaces only its own calendar files: the new ones
    // are written above, then every other file of this import in those
    // segments goes, including one an interrupted save left behind. Files of
    // other imports that share a segment stay.
    if let Some(import_id) = import_id {
        let written = calendar_files.clone();
        for segment_dir in &written_segments {
            match prune_calendar_files(segment_dir, import_id, &written) {
                Ok(pruned) => calendar_files.extend(pruned),
                Err(error) => {
                    return WriteOutcome {
                        created,
                        calendar_files,
                        error: Some(error),
                        skipped_deleted,
                        entries: 0,
                        summary: String::new(),
                    };
                }
            }
        }
    }

    let filtered_items: Vec<&Value> = rendered
        .items
        .iter()
        .filter(|item| {
            if skipped_deleted.is_empty() {
                return true;
            }
            let Some(segments) = item.get("segments").and_then(Value::as_array) else {
                return false;
            };
            if segments.is_empty() {
                return false;
            }
            let mut valid_any = false;
            for seg in segments {
                let day = seg.get("day").and_then(Value::as_str);
                let key = seg.get("key").and_then(Value::as_str);
                match (day, key) {
                    (Some(d), Some(k)) => {
                        valid_any = true;
                        if skipped_deleted.iter().any(|(sd, sk)| sd == d && sk == k) {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
            valid_any
        })
        .collect();

    let (entries, summary) = if skipped_deleted.is_empty() {
        (rendered.entries, rendered.summary.clone())
    } else {
        let entries: u64 = written_files.iter().map(|f| f.units).sum();
        let distinct_days: std::collections::BTreeSet<&str> =
            written_files.iter().map(|f| f.day.as_str()).collect();
        let days_count = distinct_days.len();

        let summary = match rendered.source {
            RegistrySource::Chatgpt | RegistrySource::Claude | RegistrySource::Gemini => {
                let mut conversations_count = 0;
                for item in &rendered.items {
                    if let Some(segments) = item.get("segments").and_then(Value::as_array) {
                        let has_written_segment = segments.iter().any(|seg| {
                            let day = seg.get("day").and_then(Value::as_str);
                            let key = seg.get("key").and_then(Value::as_str);
                            if let (Some(d), Some(k)) = (day, key) {
                                written_files
                                    .iter()
                                    .any(|wf| wf.day == d && wf.segment == k)
                            } else {
                                false
                            }
                        });
                        if has_written_segment {
                            conversations_count += 1;
                        }
                    }
                }
                conversations_summary(entries, conversations_count, days_count)
            }
            RegistrySource::Ics => ics_summary(entries, days_count, &rendered.calendar_counts),
            _ => String::new(),
        };
        (entries, summary)
    };

    let error = import_id.and_then(|import_id| {
        let path = journal
            .join("imports")
            .join(import_id)
            .join("content_manifest.jsonl");
        let mut rows = String::new();
        for item in &filtered_items {
            rows.push_str(&item.to_string());
            rows.push('\n');
        }
        write_private(&path, rows.as_bytes()).err()
    });
    WriteOutcome {
        created,
        calendar_files,
        error,
        skipped_deleted,
        entries,
        summary,
    }
}

/// Remove this import's calendar note files in a segment that this save did
/// not just write, returning the paths removed.
fn prune_calendar_files(
    segment_dir: &Path,
    import_id: &str,
    written: &[PathBuf],
) -> Result<Vec<PathBuf>, SaveError> {
    let map_error = |path: &Path, error: std::io::Error| SaveError {
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
    let entries = match std::fs::read_dir(segment_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(map_error(segment_dir, error)),
    };
    let mut pruned = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| map_error(segment_dir, error))?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !solstone_core_format::calendar::is_calendar_file_name(name) || written.contains(&path) {
            continue;
        }
        let file = std::fs::File::open(&path).map_err(|error| map_error(&path, error))?;
        let mut first = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(file), &mut first)
            .map_err(|error| map_error(&path, error))?;
        let owner = serde_json::from_str::<Value>(&first).ok().and_then(|line| {
            line.get("import")
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
        if owner.as_deref() == Some(import_id) {
            std::fs::remove_file(&path).map_err(|error| map_error(&path, error))?;
            pruned.push(path);
        }
    }
    pruned.sort();
    Ok(pruned)
}

pub fn write_segment_private(
    path: &Path,
    contents: &[u8],
    display_receipt: Option<&[u8]>,
) -> Result<(), SaveError> {
    let directory = path.parent().expect("rendered segment output has a parent");
    let map_error = |error: std::io::Error| SaveError {
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
    solstone_core_segment::output_attempt::prepare_segment(directory).map_err(map_error)?;
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        [path.with_extension("jsonl")],
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(map_error)?;
    let _commit = claims.commit(directory).map_err(map_error)?;
    if solstone_core_format::stored_markdown::has_named_receipt(path) {
        let _ = solstone_core_format::stored_markdown::remove_display_receipt(path);
    }
    write_private(path, contents)?;
    if let Some(receipt) = display_receipt {
        let receipt_path = solstone_core_format::stored_markdown::display_receipt_path(path);
        if receipt_path.parent().is_none_or(|parent| {
            solstone_core_journal_io::create_directory_with_mode(parent, 0o700).is_ok()
        }) {
            let _ = write_private(&receipt_path, receipt);
        }
    }
    Ok(())
}

fn write_private(path: &Path, contents: &[u8]) -> Result<(), SaveError> {
    atomic_replace(
        path,
        contents,
        AtomicWriteOptions {
            mode: Some(PRIVATE_FILE_MODE),
        },
    )
    .map_err(|error| SaveError {
        path: path.to_owned(),
        detail: error.to_string(),
    })
}

/// Stream hints for an imported source stream.
pub fn stream_hints(source: RegistrySource) -> StreamHints {
    hints(source)
}

/// Stream hints for a named import source that is not a file-registry importer
/// (such as a sync-only body source).
#[must_use]
pub fn named_stream_hints(source: &str) -> StreamHints {
    StreamHints {
        kind: Some(Kind::Imported(ImportSource::Named(source.to_owned()))),
        host: None,
        platform: None,
    }
}

/// Write a single body window's `body.jsonl` file with tombstone / reclaim
/// enforcement, for any body source (file-registry or sync-only).
pub fn write_body_window_file(
    journal: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    name: &str,
    contents: &str,
    reclaims: bool,
) -> Result<(), SaveError> {
    if !solstone_core_import::work_continues() {
        return Err(SaveError {
            path: journal
                .join("chronicle")
                .join(day)
                .join(stream)
                .join(segment)
                .join(name),
            detail: "stopped".to_owned(),
        });
    }
    let segment_dir = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join(segment);
    let path = segment_dir.join(name);
    let skip = if reclaims {
        solstone_core_segment::reclaim_for_arrival(&segment_dir)
            .map(|arrival| arrival == solstone_core_segment::Arrival::Removing)
    } else {
        solstone_core_segment::owner_deleted(&segment_dir)
    };
    match skip {
        Ok(true) => Ok(()),
        Ok(false) => write_segment_private(&path, contents.as_bytes(), None),
        Err(error) => Err(SaveError {
            path,
            detail: error.to_string(),
        }),
    }
}

fn hints(source: RegistrySource) -> StreamHints {
    let source = match source {
        RegistrySource::Chatgpt => ImportSource::AiChat(AiChatSource::ChatGpt),
        RegistrySource::Claude => ImportSource::AiChat(AiChatSource::Claude),
        RegistrySource::Gemini => ImportSource::AiChat(AiChatSource::Gemini),
        other => ImportSource::Named(other.name().to_owned()),
    };
    StreamHints {
        kind: Some(Kind::Imported(source)),
        host: None,
        platform: None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_are_grouped_for_the_readers_locale() {
        assert_eq!(super::grouped("en-US", 0), "0");
        assert_eq!(super::grouped("en-US", 999), "999");
        assert_eq!(super::grouped("en-US", 5_000), "5,000");
        assert_eq!(super::grouped("en-US", 200_000), "200,000");
        assert_eq!(super::grouped("en-US", 1_234_567), "1,234,567");
        for locale in ["hi", "mr", "te"] {
            assert_eq!(super::grouped(locale, 200_000), "2,00,000", "{locale}");
            assert_eq!(super::grouped(locale, 1_234_567), "12,34,567", "{locale}");
        }
        assert_eq!(super::grouped("de", 200_000), "200.000");
        assert_eq!(super::grouped("fr", 200_000), "200\u{202f}000");
        assert_eq!(super::grouped("my", 200_000), "200,000");
    }

    #[test]
    fn ics_summary_formats_limits_for_the_readers_locale() {
        let counts = crate::ics_notes::CalendarNoteCounts {
            truncated_series: 1,
            over_limit: 1,
            ..Default::default()
        };
        for (locale, series_limit, line_limit) in [
            ("en-US", "5,000", "200,000"),
            ("hi", "5,000", "2,00,000"),
            ("mr", "5,000", "2,00,000"),
            ("te", "5,000", "2,00,000"),
            ("de", "5.000", "200.000"),
            ("fr", "5\u{202f}000", "200\u{202f}000"),
            ("my", "5,000", "200,000"),
        ] {
            let summary = super::ics_summary_for(locale, 4, 1, &counts);
            assert!(
                summary.contains(series_limit) && summary.contains(line_limit),
                "{locale}: expected {series_limit} and {line_limit} in {summary:?}"
            );
        }
    }

    #[test]
    fn direct_rendered_file_publication_preserves_owner_deleted_segments() {
        let root = tempfile::tempdir().unwrap();
        let segment = root
            .path()
            .join("chronicle")
            .join("20260101")
            .join("import.ics")
            .join("120000_0");
        let output = segment.join("calendar.md");
        super::write_segment_private(&output, b"first", None).unwrap();
        super::write_segment_private(&output, b"second", None).unwrap();
        std::fs::write(segment.join("tombstone.json"), b"{}").unwrap();
        assert!(super::write_segment_private(&output, b"refused", None).is_err());
        assert_eq!(std::fs::read(output).unwrap(), b"second");
    }
    use super::*;
    use serde_json::json;
    use std::fs;
    use tempfile::tempdir;

    fn dir_listing(dir: &Path) -> Vec<String> {
        if !dir.exists() {
            return vec![];
        }
        let mut entries: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        entries.sort();
        entries
    }

    #[test]
    fn write_rendered_takes_a_removed_key_skips_a_removal_in_progress_and_filters_manifest() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();

        let stream_dir = root.join("chronicle/20260804/import.ics");
        fs::create_dir_all(&stream_dir).unwrap();

        // A holds only tombstone.json
        let a_dir = stream_dir.join("seg_a");
        fs::create_dir_all(&a_dir).unwrap();
        fs::write(a_dir.join("tombstone.json"), b"{\"tombstone\":true}").unwrap();

        // B is absent and parent holds .removing_seg_b
        let b_dir = stream_dir.join("seg_b");
        let removing_b = stream_dir.join(".removing_seg_b");
        fs::create_dir_all(&removing_b).unwrap();
        fs::write(removing_b.join("tombstone.json"), b"{\"staged\":true}").unwrap();
        let removing_b_listing = dir_listing(&removing_b);

        // C is free
        let c_dir = stream_dir.join("seg_c");

        let rendered = RenderedImport {
            previous_text: Default::default(),
            calendar_counts: Default::default(),
            skipped: 0,
            source: RegistrySource::Ics,
            files: vec![
                SegmentFile {
                    day: "20260804".to_owned(),
                    segment: "seg_a".to_owned(),
                    name: "calendar.ics".to_owned(),
                    calendar: false,
                    contents: "event a\n".to_owned(),
                    units: 1,
                    display_receipt: None,
                },
                SegmentFile {
                    day: "20260804".to_owned(),
                    segment: "seg_b".to_owned(),
                    name: "calendar.ics".to_owned(),
                    calendar: false,
                    contents: "event b\n".to_owned(),
                    units: 2,
                    display_receipt: None,
                },
                SegmentFile {
                    day: "20260804".to_owned(),
                    segment: "seg_c".to_owned(),
                    name: "calendar.ics".to_owned(),
                    calendar: false,
                    contents: "event c\n".to_owned(),
                    units: 3,
                    display_receipt: None,
                },
            ],
            items: vec![
                json!({
                    "id": "item-a",
                    "title": "Item A",
                    "segments": [{ "day": "20260804", "key": "seg_a" }],
                }),
                json!({
                    "id": "item-c",
                    "title": "Item C",
                    "segments": [{ "day": "20260804", "key": "seg_c" }],
                }),
                json!({
                    "id": "item-no-segments",
                    "title": "No Segments",
                }),
            ],
            entries: 999,
            summary: "sentinel_summary_value".to_owned(),
        };

        // Execution: the removed key comes back, the removal in progress is skipped
        let outcome = write_rendered(root, Some("imp-1"), &rendered);
        assert_eq!(outcome.error.as_ref().map(|e| e.to_string()), None);
        assert!(!a_dir.join("tombstone.json").exists());
        assert_eq!(fs::read(a_dir.join("calendar.ics")).unwrap(), b"event a\n");
        assert!(!b_dir.exists());
        assert_eq!(dir_listing(&removing_b), removing_b_listing);
        assert!(c_dir.join("calendar.ics").exists());
        assert_eq!(
            outcome.skipped_deleted,
            vec![("20260804".to_owned(), "seg_b".to_owned())]
        );
        let created: Vec<&str> = outcome.created.iter().map(|c| c.segment.as_str()).collect();
        assert_eq!(created, ["seg_a", "seg_c"]);
        assert_eq!(outcome.entries, 4);
        assert_eq!(outcome.summary, "imported 4 calendar events across 1 day");

        // item-a and item-c stay; item-no-segments is dropped when anything was skipped
        let manifest_path = root.join("imports/imp-1/content_manifest.jsonl");
        let manifest_content = fs::read_to_string(&manifest_path).unwrap();
        assert!(manifest_content.contains("item-a"));
        assert!(!manifest_content.contains("item-no-segments"));
        assert!(manifest_content.contains("item-c"));

        // A Strava save takes a removed key its probe chose: the workout comes back.
        let temp_strava = tempdir().unwrap();
        let strava_root = temp_strava.path();
        let strava_removed = strava_root.join("chronicle/20260804/import.strava/seg_a");
        fs::create_dir_all(&strava_removed).unwrap();
        fs::write(strava_removed.join("tombstone.json"), b"{}").unwrap();
        let strava = RenderedImport {
            source: RegistrySource::Strava,
            files: rendered.files[..1].to_vec(),
            items: Vec::new(),
            ..rendered.clone()
        };
        let strava_outcome = write_rendered(strava_root, None, &strava);
        assert!(strava_outcome.error.is_none());
        assert!(strava_outcome.skipped_deleted.is_empty());
        assert!(!strava_removed.join("tombstone.json").exists());

        // A body writer says for each run: a sync leaves a removed key, a
        // re-import takes it.
        let temp_body = tempdir().unwrap();
        let body_root = temp_body.path();
        let body_removed = body_root.join("chronicle/20260804/import.apple_health/seg_a");
        fs::create_dir_all(&body_removed).unwrap();
        fs::write(body_removed.join("tombstone.json"), b"{}").unwrap();
        let body = RenderedImport {
            source: RegistrySource::AppleHealth,
            ..strava.clone()
        };
        let kept = write_rendered_with(body_root, None, &body, false);
        assert_eq!(
            kept.skipped_deleted,
            vec![("20260804".to_owned(), "seg_a".to_owned())]
        );
        assert_eq!(dir_listing(&body_removed), ["tombstone.json"]);
        let back = write_rendered_with(body_root, None, &body, true);
        assert!(back.skipped_deleted.is_empty());
        assert!(!body_removed.join("tombstone.json").exists());

        // Control: nothing deleted
        let temp_control = tempdir().unwrap();
        let control_root = temp_control.path();
        let control_outcome = write_rendered(control_root, Some("imp-ctrl"), &rendered);
        assert!(control_outcome.skipped_deleted.is_empty());
        assert_eq!(control_outcome.created.len(), 3);
        assert_eq!(control_outcome.entries, 999);
        assert_eq!(control_outcome.summary, "sentinel_summary_value");

        let ctrl_manifest =
            fs::read_to_string(control_root.join("imports/imp-ctrl/content_manifest.jsonl"))
                .unwrap();
        assert!(ctrl_manifest.contains("item-a"));
        assert!(ctrl_manifest.contains("item-c"));
        assert!(ctrl_manifest.contains("item-no-segments"));
    }

    #[cfg(unix)]
    #[test]
    fn write_rendered_fail_closed_on_os_path_error() {
        // A lowercase name "a".repeat(250) is a legal directory component, and
        // .removing_ plus that name exceeds NAME_MAX (255 bytes), so the staged probe
        // returns an error other than not-found.
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        let stream_dir = root.join("chronicle/20260804/import.ics");
        fs::create_dir_all(&stream_dir).unwrap();
        let long_name = "a".repeat(250);
        let segment_dir = stream_dir.join(&long_name);

        assert!(solstone_core_segment::owner_deleted(&segment_dir).is_err());

        let rendered = RenderedImport {
            previous_text: Default::default(),
            calendar_counts: Default::default(),
            skipped: 0,
            source: RegistrySource::Ics,
            files: vec![SegmentFile {
                day: "20260804".to_owned(),
                segment: long_name.clone(),
                name: "calendar.ics".to_owned(),
                calendar: false,
                contents: "events\n".to_owned(),
                units: 1,
                display_receipt: None,
            }],
            items: vec![],
            entries: 1,
            summary: "summary".to_owned(),
        };

        let outcome = write_rendered(root, Some("imp-fail"), &rendered);
        assert!(outcome.error.is_some());
        assert!(!segment_dir.exists());

        // Control layout writes successfully with normal name
        let control_rendered = RenderedImport {
            previous_text: Default::default(),
            calendar_counts: Default::default(),
            skipped: 0,
            source: RegistrySource::Ics,
            files: vec![SegmentFile {
                day: "20260804".to_owned(),
                segment: "normal_seg".to_owned(),
                name: "calendar.ics".to_owned(),
                calendar: false,
                contents: "events\n".to_owned(),
                units: 1,
                display_receipt: None,
            }],
            items: vec![],
            entries: 1,
            summary: "summary".to_owned(),
        };
        let control_outcome = write_rendered(root, Some("imp-pass"), &control_rendered);
        assert!(control_outcome.error.is_none());
        assert!(
            root.join("chronicle/20260804/import.ics/normal_seg/calendar.ics")
                .exists()
        );
    }
}
