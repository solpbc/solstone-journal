// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_time::day_key;
use solstone_core_window_catalog::{ENGLISH, Value as CatalogValue, list, render, strings, text};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use jiff::Timestamp;
use jiff::civil::{Date, Weekday};
use serde_json::{Value, json};
use solstone_core_format::content::activity_reference;
use solstone_core_format::content::week_left_out::{LeftOut, read_left_out};
use solstone_core_format::stored_markdown::week::{month_name, weekday_name};
use solstone_core_journal_io::file_stamp::FileStamp;
use solstone_core_journal_io::observation::FlatDirectoryEntry;
use solstone_core_journal_io::read_relative_file_bounded;
use solstone_core_journal_io::{JournalEntryKind, JournalRoot, path_lexists};

use crate::context::HomeContext;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeekJudgment {
    Page(TrustedWeek),
    CantShow,
    Untrusted,
    CouldntCheck,
    Absent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedWeek {
    pub start_day: String,
    pub end_day: String,
    pub days: Vec<TrustedDay>,
    /// Dates covered only by pages we could not use. Missing dates have no entry.
    pub unavailable_days: BTreeSet<String>,
    pub memories: Vec<TrustedMemory>,
    pub said: Said,
    /// When the page was built, as the page records it; `None` when absent
    /// or not a readable time.
    pub generated_at_ms: Option<i64>,
    // Match a clearance to the version selected before checking pending work.
    page_stamps: std::collections::BTreeMap<String, Option<FileStamp>>,
}

/// Voice-backed quotes the page may show. A malformed list is unreadable and
/// does not change the week's judgment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Entries(Vec<TrustedSaid>),
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedSaid {
    pub evidence: SaidEvidence,
    pub id: String,
    pub key: String,
    pub day: String,
    pub quote: String,
    pub uri: String,
}

/// A stored coordinate is compared with live, admitted speech. Never open
/// a path supplied by this field. Older weeks carry only the activity URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaidEvidence {
    Legacy,
    Sentence { file: String, sentence_id: i64 },
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedDay {
    pub page_start: String,
    pub day: String,
    pub state: String,
    pub memory_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedMemory {
    pub id: String,
    pub key: String,
    pub day: String,
    pub text: String,
    pub source: TrustedSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedSource {
    pub kind: String,
    pub uri: String,
    pub briefing_day: Option<String>,
    pub refs: Vec<String>,
}

pub fn week_day(segment: &str) -> Option<Date> {
    if segment.len() != 8 || !segment.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    solstone_core_time::parse_day(segment)
}

const MAX_WEEK_ENTRIES: usize = 10_000;
const MAX_WEEK_FILE_BYTES: usize = 1_048_576; // 1 MiB

#[derive(Debug)]
pub(crate) enum WeeklyDirResult {
    Absent,
    Unreadable,
    Entries(Vec<FlatDirectoryEntry>),
}

pub(crate) fn weekly_dir_entries(journal: &Path) -> WeeklyDirResult {
    let Ok(root) = JournalRoot::open(journal) else {
        // A broken link, or a folder that can't be looked in, isn't "no journal".
        return if matches!(path_lexists(journal), Ok(false)) {
            WeeklyDirResult::Absent
        } else {
            WeeklyDirResult::Unreadable
        };
    };

    #[cfg(unix)]
    {
        use solstone_core_journal_io::FlatDirectory;
        use solstone_core_journal_io::FlatDirectoryError;
        use solstone_core_journal_io::list_flat_directory;
        use std::io;

        let flat = match FlatDirectory::open(&root, Path::new("reflections/weekly")) {
            Ok(dir) => dir,
            Err(FlatDirectoryError::Io { source, .. })
                if source.kind() == io::ErrorKind::NotFound =>
            {
                return WeeklyDirResult::Absent;
            }
            Err(_) => return WeeklyDirResult::Unreadable,
        };
        match list_flat_directory(&flat, MAX_WEEK_ENTRIES) {
            Ok(Some(entries)) => WeeklyDirResult::Entries(entries),
            _ => WeeklyDirResult::Unreadable,
        }
    }

    #[cfg(windows)]
    {
        use solstone_core_journal_io::list_windows_flat_directory;
        use solstone_core_journal_io::open_windows_flat_directory_bound;
        use std::ffi::OsStr;

        let reflections = match open_windows_flat_directory_bound(
            &root,
            OsStr::new("reflections"),
            root.canonical_path(),
        ) {
            Ok(Some(dir)) => dir,
            Ok(None) => return WeeklyDirResult::Absent,
            Err(_) => return WeeklyDirResult::Unreadable,
        };
        let reflections_diagnostic = root.canonical_path().join("reflections");
        let weekly = match open_windows_flat_directory_bound(
            &reflections,
            OsStr::new("weekly"),
            &reflections_diagnostic,
        ) {
            Ok(Some(dir)) => dir,
            Ok(None) => return WeeklyDirResult::Absent,
            Err(_) => return WeeklyDirResult::Unreadable,
        };
        match list_windows_flat_directory(&weekly, MAX_WEEK_ENTRIES) {
            Ok(Some(entries)) => WeeklyDirResult::Entries(entries),
            _ => WeeklyDirResult::Unreadable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeeklyDirectoryCandidate {
    Absent,
    Unreadable,
    Empty,
    Candidate {
        stem: String,
        kind: JournalEntryKind,
    },
}

pub fn newest_week_candidate(journal: &Path) -> WeeklyDirectoryCandidate {
    let entries = match weekly_dir_entries(journal) {
        WeeklyDirResult::Absent => return WeeklyDirectoryCandidate::Absent,
        WeeklyDirResult::Unreadable => return WeeklyDirectoryCandidate::Unreadable,
        WeeklyDirResult::Entries(entries) => entries,
    };
    let mut candidates = Vec::new();
    for entry in entries {
        let Some(name_str) = entry.name.to_str() else {
            continue;
        };
        let Some(stem) = name_str.strip_suffix(".json") else {
            continue;
        };
        if week_day(stem).is_some() {
            candidates.push((stem.to_string(), entry.kind));
        }
    }
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    match candidates.pop() {
        Some((stem, kind)) => WeeklyDirectoryCandidate::Candidate { stem, kind },
        None => WeeklyDirectoryCandidate::Empty,
    }
}

pub fn judge(journal: &Path, day: &str) -> WeekJudgment {
    read_and_judge(journal, day).unwrap_or(WeekJudgment::CouldntCheck)
}

/// The week's page could not be read from disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekPageUnreadable;

/// [`judge`], telling a page that could not be read apart from one whose
/// content could not be checked: the error is a read failure, and
/// `Ok(CouldntCheck)` is malformed content.
pub fn judge_page(journal: &Path, day: &str) -> Result<WeekJudgment, WeekPageUnreadable> {
    read_and_judge(journal, day).map_err(|()| WeekPageUnreadable)
}

fn read_and_judge(journal: &Path, day: &str) -> Result<WeekJudgment, ()> {
    let Some(start_date) = week_day(day) else {
        return Ok(WeekJudgment::CouldntCheck);
    };

    let entries = match weekly_dir_entries(journal) {
        WeeklyDirResult::Absent => return Ok(WeekJudgment::Absent),
        WeeklyDirResult::Unreadable => return Err(()),
        WeeklyDirResult::Entries(entries) => entries,
    };

    judge_entry(journal, &entries, day, start_date)
}

fn judge_entry(
    journal: &Path,
    entries: &[FlatDirectoryEntry],
    day: &str,
    start_date: Date,
) -> Result<WeekJudgment, ()> {
    let json_filename = format!("{day}.json");
    let md_filename = format!("{day}.md");

    let json_entry = entries.iter().find(|e| e.name == json_filename.as_str());
    let md_entry = entries.iter().find(|e| e.name == md_filename.as_str());

    match json_entry {
        Some(entry) => {
            if entry.kind != JournalEntryKind::RegularFile {
                return Err(());
            }
            let Ok(root) = JournalRoot::open(journal) else {
                return Err(());
            };
            read_week_json(&root, day, start_date, None)
        }
        None => Ok(match md_entry {
            Some(entry) if entry.kind == JournalEntryKind::RegularFile => WeekJudgment::CantShow,
            Some(entry) if entry.kind == JournalEntryKind::Directory => WeekJudgment::Absent,
            Some(_) => WeekJudgment::CouldntCheck,
            None => WeekJudgment::Absent,
        }),
    }
}

/// Choose saved days for an already aligned calendar week. Resolve overlaps
/// before any caller checks omissions, live sources or permissions. A missing
/// day has no saved state, even when other days in the week have one.
pub fn calendar_week(journal: &Path, start: Date) -> WeekJudgment {
    select_week(journal, start, true)
}

/// For a writer resuming a verified incomplete publication. Never read the
/// destination as an input while reconstructing its unfinished selection.
pub fn calendar_week_without_exact(journal: &Path, start: Date) -> WeekJudgment {
    select_week(journal, start, false)
}

fn select_week(journal: &Path, start: Date, include_exact: bool) -> WeekJudgment {
    use solstone_core_time::covering_week_starts;

    let entries = match weekly_dir_entries(journal) {
        WeeklyDirResult::Absent => return WeekJudgment::Absent,
        WeeklyDirResult::Unreadable => return WeekJudgment::CouldntCheck,
        WeeklyDirResult::Entries(entries) => entries,
    };
    let Ok(end) = start.checked_add(jiff::Span::new().days(6)) else {
        return WeekJudgment::CouldntCheck;
    };
    let start_day = day_key(start);
    let mut pages = std::collections::BTreeMap::new();
    let mut selected = TrustedWeek::empty(start, end);
    let mut failure = if !include_exact {
        WeekJudgment::Absent
    } else {
        match judge_entry(journal, &entries, &start_day, start)
            .unwrap_or(WeekJudgment::CouldntCheck)
        {
            exact @ WeekJudgment::Page(_) => return exact,
            other => other,
        }
    };
    let exact_unavailable = failure != WeekJudgment::Absent;
    for date in week_dates(start) {
        let day = day_key(date);
        let mut unavailable = exact_unavailable;
        for candidate in covering_week_starts(date).filter(|d| *d != start) {
            let result = pages.entry(candidate).or_insert_with(|| {
                judge_entry(journal, &entries, &day_key(candidate), candidate)
                    .unwrap_or(WeekJudgment::CouldntCheck)
            });
            match result {
                WeekJudgment::Absent => continue,
                WeekJudgment::Page(page) => {
                    selected.take_day(page, &day);
                    unavailable = false;
                    break;
                }
                other => {
                    if failure == WeekJudgment::Absent {
                        failure = other.clone();
                    }
                    unavailable = true;
                }
            }
        }
        if unavailable {
            selected.unavailable_days.insert(day);
        }
    }
    if selected.days.is_empty() {
        failure
    } else {
        WeekJudgment::Page(selected)
    }
}

impl TrustedWeek {
    fn empty(start: Date, end: Date) -> Self {
        Self {
            start_day: day_key(start),
            end_day: day_key(end),
            days: Vec::new(),
            unavailable_days: BTreeSet::new(),
            memories: Vec::new(),
            said: Said::Entries(Vec::new()),
            generated_at_ms: None,
            page_stamps: Default::default(),
        }
    }

    fn take_day(&mut self, page: &Self, day: &str) {
        let mut cell = page
            .days
            .iter()
            .find(|d| d.day == day)
            .expect("validated covering week")
            .clone();
        // IDs are local to a page. Keys are shared across originals.
        if cell.state == "memory"
            && let Some(memory) = page
                .memories
                .iter()
                .find(|m| Some(&m.id) == cell.memory_id.as_ref())
        {
            let mut memory = memory.clone();
            memory.id = format!("{day}/{}", memory.id);
            cell.memory_id = Some(memory.id.clone());
            self.memories.push(memory);
        }
        self.page_stamps.extend(page.page_stamps.clone());
        self.days.push(cell);
        match (&mut self.said, &page.said) {
            (Said::Entries(entries), Said::Entries(source)) => {
                for entry in source.iter().filter(|q| q.day == day) {
                    let mut quote = entry.clone();
                    quote.id = format!("{day}/{}", quote.id);
                    entries.push(quote);
                }
            }
            (_, Said::Unreadable) => self.said = Said::Unreadable,
            _ => {}
        }
    }
}

/// Apply trash visibility after selecting saved days. Keep covered dates so
/// another original or a live highlight cannot fill a withheld slot.
/// Returns whether any part of this selection was withheld.
pub fn hide_pending_pages(journal: &Path, week: &mut TrustedWeek) -> bool {
    if week.days.is_empty() {
        return false;
    }
    let Ok(pending) = solstone_core_journal_io::trash_asks::trash_pending(journal) else {
        return hide_pages(week, |_| true);
    };
    // A repair can replace the selected bytes and clear its ask between
    // the two reads. Only the replacement can use that clearance.
    let mut withheld = pending.weeks;
    for (start, stamp) in &week.page_stamps {
        let path = journal
            .join("reflections/weekly")
            .join(format!("{start}.json"));
        if stamp.is_none() || FileStamp::at(&path).ok().flatten() != *stamp {
            withheld.insert(start.clone());
        }
    }
    hide_pages(week, |start| withheld.contains(start))
}

fn hide_pages(week: &mut TrustedWeek, hide: impl Fn(&str) -> bool) -> bool {
    let mut hidden = BTreeSet::new();
    for day in &mut week.days {
        if hide(&day.page_start) {
            day.state = "unreadable".into();
            day.memory_id = None;
            hidden.insert(day.day.clone());
        }
    }
    week.memories.retain(|m| !hidden.contains(&m.day));
    if let Said::Entries(entries) = &mut week.said {
        entries.retain(|q| !hidden.contains(&q.day));
    }
    !hidden.is_empty()
}

fn read_week_json(
    root: &JournalRoot,
    day: &str,
    start_date: Date,
    as_of: Option<Timestamp>,
) -> Result<WeekJudgment, ()> {
    let rel = Path::new("reflections/weekly").join(format!("{day}.json"));
    let stamp = FileStamp::at(&root.canonical_path().join(&rel))
        .ok()
        .flatten();
    match read_relative_file_bounded(root, &rel, MAX_WEEK_FILE_BYTES) {
        Ok(Some(observation)) => {
            let mut result = judge_contents(day, start_date, &observation.bytes, as_of);
            if let WeekJudgment::Page(week) = &mut result {
                week.page_stamps.insert(day.to_owned(), stamp);
            }
            Ok(result)
        }
        _ => Err(()),
    }
}

fn judge_contents(
    day: &str,
    start_date: Date,
    content_bytes: &[u8],
    as_of: Option<Timestamp>,
) -> WeekJudgment {
    let value: Value = match serde_json::from_slice(content_bytes) {
        Ok(Value::Object(map)) => Value::Object(map),
        _ => return WeekJudgment::CouldntCheck,
    };

    let generated_at = value
        .get("generated_at")
        .and_then(Value::as_str)
        .and_then(|at| solstone_core_time::parse_rfc3339(at).ok())
        .map(|at| at.timestamp());
    if as_of.is_some_and(|cutoff| generated_at.is_none_or(|at| at > cutoff)) {
        return WeekJudgment::Absent;
    }

    let Some(version_val) = value.get("version") else {
        return WeekJudgment::CouldntCheck;
    };

    if version_val.as_i64() != Some(1) {
        return WeekJudgment::Untrusted;
    }

    let mut trusted_memories = Vec::new();
    let mut memory_ids = BTreeSet::new();

    if let Some(mem_val) = value.get("memories") {
        let Some(mem_arr) = mem_val.as_array() else {
            return WeekJudgment::CouldntCheck;
        };
        trusted_memories.reserve(mem_arr.len());
        for m in mem_arr {
            let (Some(id), Some(key), Some(mem_day), Some(text), Some(source_obj)) = (
                m.get("id").and_then(Value::as_str),
                m.get("key").and_then(Value::as_str),
                m.get("day").and_then(Value::as_str),
                m.get("text").and_then(Value::as_str),
                m.get("source").and_then(Value::as_object),
            ) else {
                return WeekJudgment::CouldntCheck;
            };

            if id.is_empty() || key.is_empty() || mem_day.is_empty() || text.is_empty() {
                return WeekJudgment::CouldntCheck;
            }

            if week_day(mem_day).is_none() {
                return WeekJudgment::CouldntCheck;
            }

            let (Some(kind), Some(uri)) = (
                source_obj.get("kind").and_then(Value::as_str),
                source_obj.get("uri").and_then(Value::as_str),
            ) else {
                return WeekJudgment::CouldntCheck;
            };

            if kind != "briefing" {
                return WeekJudgment::Untrusted;
            }

            if !memory_ids.insert(id.to_string()) {
                return WeekJudgment::CouldntCheck;
            }

            let briefing_day = source_obj
                .get("briefing_day")
                .and_then(Value::as_str)
                .map(String::from);

            let mut refs = Vec::new();
            if let Some(refs_arr) = source_obj.get("refs").and_then(Value::as_array) {
                for r in refs_arr {
                    if let Some(r_str) = r.as_str() {
                        refs.push(r_str.to_string());
                    }
                }
            }

            trusted_memories.push(TrustedMemory {
                id: id.to_string(),
                key: key.to_string(),
                day: mem_day.to_string(),
                text: text.to_string(),
                source: TrustedSource {
                    kind: kind.to_string(),
                    uri: uri.to_string(),
                    briefing_day,
                    refs,
                },
            });
        }
    }

    let Some(days_arr) = value.get("days").and_then(Value::as_array) else {
        return WeekJudgment::CouldntCheck;
    };

    if days_arr.len() != 7 {
        return WeekJudgment::CouldntCheck;
    }

    let memory_day_by_id: std::collections::BTreeMap<&str, &str> = trusted_memories
        .iter()
        .map(|m| (m.id.as_str(), m.day.as_str()))
        .collect();

    let mut referenced_memory_ids = BTreeSet::new();
    let mut trusted_days = Vec::with_capacity(7);

    for (i, d) in days_arr.iter().enumerate() {
        let Ok(expected_date) = start_date.checked_add(jiff::Span::new().days(i as i64)) else {
            return WeekJudgment::CouldntCheck;
        };
        let expected_day_str = solstone_core_time::day_key(expected_date);

        let (Some(day_str), Some(state)) = (
            d.get("day").and_then(Value::as_str),
            d.get("state").and_then(Value::as_str),
        ) else {
            return WeekJudgment::CouldntCheck;
        };

        if day_str != expected_day_str {
            return WeekJudgment::CouldntCheck;
        }

        let memory_id = d.get("memory_id").and_then(Value::as_str);

        match state {
            "memory" => {
                let Some(mem_id) = memory_id else {
                    return WeekJudgment::CouldntCheck;
                };
                let Some(mem_day) = memory_day_by_id.get(mem_id) else {
                    return WeekJudgment::CouldntCheck;
                };
                if *mem_day != day_str {
                    return WeekJudgment::CouldntCheck;
                }
                if !referenced_memory_ids.insert(mem_id) {
                    return WeekJudgment::CouldntCheck;
                }
            }
            "nothing_shared" | "unreadable" | "not_ready" | "not_on_page" => {}
            _ => return WeekJudgment::CouldntCheck,
        }

        trusted_days.push(TrustedDay {
            page_start: day.to_owned(),
            day: day_str.to_string(),
            state: state.to_string(),
            memory_id: memory_id.map(String::from),
        });
    }

    let end_day = trusted_days[6].day.clone();
    if let Some(bounds) = value.get("week")
        && (!bounds.is_object()
            || bounds.get("start").is_some_and(|v| v != day)
            || bounds.get("end").is_some_and(|v| v != &end_day))
    {
        return WeekJudgment::CouldntCheck;
    }

    let said = read_said(&value, &trusted_days, &trusted_memories);
    // Only a memory selected by a matching day can authorize a leave-out.
    trusted_memories.retain(|memory| referenced_memory_ids.contains(memory.id.as_str()));

    WeekJudgment::Page(TrustedWeek {
        start_day: day.to_owned(),
        end_day,
        days: trusted_days,
        unavailable_days: BTreeSet::new(),
        memories: trusted_memories,
        said,
        generated_at_ms: generated_at.map(|at| at.as_millisecond()),
        page_stamps: Default::default(),
    })
}

fn non_empty_str(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

fn read_said(value: &Value, days: &[TrustedDay], memories: &[TrustedMemory]) -> Said {
    let Some(said_value) = value.get("said") else {
        return Said::Entries(Vec::new());
    };
    let Some(items) = said_value.as_array() else {
        return Said::Unreadable;
    };

    let mut entries = Vec::new();
    let mut seen_ids = BTreeSet::new();
    let mut seen_keys = BTreeSet::new();
    for item in items {
        if let Some(kind) = item
            .get("source")
            .and_then(Value::as_object)
            .and_then(|source| source.get("kind"))
            .and_then(Value::as_str)
            && kind != "activity"
        {
            continue;
        }
        let Some(entry) = activity_said(item, days, memories, &mut seen_ids, &mut seen_keys) else {
            return Said::Unreadable;
        };
        entries.push(entry);
    }
    Said::Entries(entries)
}

fn activity_said(
    item: &Value,
    days: &[TrustedDay],
    memories: &[TrustedMemory],
    seen_ids: &mut BTreeSet<String>,
    seen_keys: &mut BTreeSet<String>,
) -> Option<TrustedSaid> {
    let obj = item.as_object()?;
    let id = non_empty_str(obj.get("id"))?;
    let key = non_empty_str(obj.get("key"))?;
    let day = non_empty_str(obj.get("day"))?;
    let quote = non_empty_str(obj.get("quote"))?;
    let source = obj.get("source").and_then(Value::as_object)?;
    let kind = source.get("kind").and_then(Value::as_str)?;
    if kind != "activity" {
        return None;
    }
    let uri = source.get("uri").and_then(Value::as_str)?;
    if !days.iter().any(|trusted| trusted.day == day) {
        return None;
    }
    if !seen_ids.insert(id.to_string()) || !seen_keys.insert(key.to_string()) {
        return None;
    }
    if memories.iter().any(|memory| memory.key == key) {
        return None;
    }
    if !activity_said_uri(uri, day) {
        return None;
    }
    let evidence = match (source.get("speech_file"), source.get("sentence_id")) {
        (None, None) => SaidEvidence::Legacy,
        (Some(Value::String(file)), Some(id)) if !file.is_empty() && id.as_i64().is_some() => {
            SaidEvidence::Sentence {
                file: file.clone(),
                sentence_id: id.as_i64()?,
            }
        }
        _ => SaidEvidence::Unreadable,
    };
    Some(TrustedSaid {
        evidence,
        id: id.to_string(),
        key: key.to_string(),
        day: day.to_string(),
        quote: quote.to_string(),
        uri: uri.to_string(),
    })
}

fn is_plain_name(component: &str) -> bool {
    !component.is_empty()
        && component != "."
        && component != ".."
        && component.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'_' || byte == b'-'
        })
}

fn activity_said_uri(uri: &str, day: &str) -> bool {
    let Some(rest) = uri.strip_prefix("sol://facets/") else {
        return false;
    };
    let Some((facet, after_facet)) = rest.split_once('/') else {
        return false;
    };
    if !is_plain_name(facet) || facet.contains('.') {
        return false;
    }
    let Some(after_activities) = after_facet.strip_prefix("activities/") else {
        return false;
    };
    let Some((uri_day, id)) = after_activities.split_once('#') else {
        return false;
    };
    uri_day == day && is_plain_name(id)
}

pub fn has_page(journal: &Path, day: &str) -> bool {
    if week_day(day).is_none() {
        return false;
    }
    matches!(judge(journal, day), WeekJudgment::Page(_))
}

pub fn format_week_intro(shown_memories: usize, shown_quotes: usize) -> Option<String> {
    format_week_intro_in(shown_memories, shown_quotes, ENGLISH)
}

fn format_week_intro_in(
    shown_memories: usize,
    shown_quotes: usize,
    locale: &str,
) -> Option<String> {
    if shown_memories == 0 && shown_quotes == 0 {
        Some(text(locale, "journal.window.home.week.intro.empty"))
    } else if shown_memories == 0 {
        None
    } else {
        Some(crate::formatting::render_count(
            locale,
            "journal.window.home.week.intro.memories",
            shown_memories as i64,
        ))
    }
}

pub fn resolve_day_cell_state<'a>(
    stored_state: &'a str,
    memory_key: Option<&str>,
    left_out_keys: &BTreeSet<String>,
) -> &'a str {
    if stored_state == "memory" {
        if let Some(key) = memory_key
            && left_out_keys.contains(key)
        {
            return "not_on_page";
        }
        "memory"
    } else {
        stored_state
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekNavigation {
    pub previous: Option<String>,
    pub next: Option<String>,
    pub failed: bool,
}

pub fn trusted_neighbors(journal: &Path, day: &str) -> WeekNavigation {
    neighbors(journal, day, false, None)
}

/// Neighbor projection for a caller that must distinguish absence from failed reads.
pub fn checked_neighbors(journal: &Path, day: &str) -> WeekNavigation {
    neighbors(journal, day, true, None)
}

/// Nearest calendar weeks with a saved date, including dates spilling
/// across a new boundary. Used by readers that skip gaps in saved history.
pub fn checked_calendar_neighbors(journal: &Path, start: Date) -> WeekNavigation {
    neighbors(
        journal,
        &solstone_core_time::day_key(start),
        true,
        Some(start.weekday()),
    )
}

fn neighbors(
    journal: &Path,
    day: &str,
    require_readable_candidates: bool,
    first: Option<Weekday>,
) -> WeekNavigation {
    let entries = match weekly_dir_entries(journal) {
        WeeklyDirResult::Absent | WeeklyDirResult::Unreadable => {
            return WeekNavigation {
                previous: None,
                next: None,
                failed: true,
            };
        }
        WeeklyDirResult::Entries(entries) => entries,
    };

    let mut valid_stems = Vec::new();
    let root = JournalRoot::open(journal).ok();
    for entry in entries {
        let Some(name_str) = entry.name.to_str() else {
            continue;
        };
        let Some(stem) = name_str.strip_suffix(".json") else {
            continue;
        };
        let Some(date) = week_day(stem) else {
            continue;
        };
        let result = match &root {
            Some(root) if entry.kind == JournalEntryKind::RegularFile => {
                read_week_json(root, stem, date, None)
            }
            _ => Err(()),
        };
        match result {
            Ok(WeekJudgment::Page(_)) => {
                if let Some(first) = first {
                    for edge in [date, date.saturating_add(jiff::Span::new().days(6))] {
                        valid_stems.push(solstone_core_time::day_key(
                            solstone_core_time::week_start(edge, first),
                        ));
                    }
                } else {
                    valid_stems.push(stem.to_string());
                }
            }
            Err(()) | Ok(WeekJudgment::Absent | WeekJudgment::CantShow)
                if require_readable_candidates =>
            {
                return WeekNavigation {
                    previous: None,
                    next: None,
                    failed: true,
                };
            }
            _ => {}
        }
    }
    valid_stems.sort();
    valid_stems.dedup();

    let previous = valid_stems.iter().rfind(|s| s.as_str() < day).cloned();
    let next = valid_stems.iter().find(|s| s.as_str() > day).cloned();

    WeekNavigation {
        previous,
        next,
        failed: false,
    }
}

// Private lowercase date formatting helpers
fn short_weekday(date: Date, locale: &str) -> String {
    text(
        locale,
        match date.weekday() {
            Weekday::Monday => "journal.window.home.week.day.short.mon",
            Weekday::Tuesday => "journal.window.home.week.day.short.tue",
            Weekday::Wednesday => "journal.window.home.week.day.short.wed",
            Weekday::Thursday => "journal.window.home.week.day.short.thu",
            Weekday::Friday => "journal.window.home.week.day.short.fri",
            Weekday::Saturday => "journal.window.home.week.day.short.sat",
            Weekday::Sunday => "journal.window.home.week.day.short.sun",
        },
    )
}

fn format_week_title(date: Date, current_year: i32, locale: &str) -> String {
    let month = month_name(date.month(), locale);
    let day = date.day().to_string();
    if i32::from(date.year()) == current_year {
        strings(
            locale,
            "journal.window.home.week.title.current",
            [("month", &month), ("day", &day)],
        )
    } else {
        strings(
            locale,
            "journal.window.home.week.title.with.year",
            [
                ("month", &month),
                ("day", &day),
                ("year", &date.year().to_string()),
            ],
        )
    }
}

fn format_unreadable_line(date: Date, current_year: i32, locale: &str) -> String {
    let month = month_name(date.month(), locale);
    let day = date.day().to_string();
    if i32::from(date.year()) == current_year {
        strings(
            locale,
            "journal.window.home.week.unreadable.current",
            [("month", &month), ("day", &day)],
        )
    } else {
        strings(
            locale,
            "journal.window.home.week.unreadable.with.year",
            [
                ("month", &month),
                ("day", &day),
                ("year", &date.year().to_string()),
            ],
        )
    }
}

fn format_days_conjunction(days: &[impl AsRef<str>], locale: &str) -> String {
    match days {
        [] => String::new(),
        [only] => only.as_ref().to_owned(),
        [rest @ .., last] => {
            let leading = list(locale, rest);
            strings(
                locale,
                "journal.window.shared.list.and",
                [("leading", &leading), ("last", last.as_ref())],
            )
        }
    }
}

fn short_day_label(date: Date, locale: &str) -> String {
    strings(
        locale,
        "journal.window.home.week.day.short.with.number",
        [
            ("weekday", &short_weekday(date, locale)),
            ("day", &date.day().to_string()),
        ],
    )
}

fn encode_uri_ref(uri: &str) -> String {
    let mut encoded = String::with_capacity(uri.len() * 3);
    for byte in uri.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}

/// The day, stream (when named) and segment a segment reference
/// (`sol://{day}/{segment}` or `sol://{day}/{stream}/{segment}`) names.
fn segment_reference(uri: &str) -> Option<(String, Option<String>, String)> {
    let rest = uri.trim().strip_prefix("sol://")?;
    if rest.contains('#') {
        return None;
    }
    let parts = rest.split('/').collect::<Vec<_>>();
    let (day, stream, segment) = match parts.as_slice() {
        [day, segment] => (*day, None, *segment),
        [day, stream, segment] if *stream != "talents" => (*day, Some(*stream), *segment),
        _ => return None,
    };
    let is_segment = solstone_core_journal_io::is_segment_key(segment);
    (week_day(day).is_some() && is_segment && stream.is_none_or(|s| !s.is_empty())).then(|| {
        (
            day.to_owned(),
            stream.map(str::to_owned),
            segment.to_owned(),
        )
    })
}

/// The activities page opened on one activity; `correct` opens its
/// corrections too.
fn activity_href(facet: &str, day: &str, id: &str, correct: bool) -> String {
    let facet = encode_uri_ref(facet);
    let id = encode_uri_ref(id);
    let correct = if correct { "&correct=1" } else { "" };
    format!("/app/activities/{day}?facet={facet}{correct}#{facet}/{id}")
}

/// Words too common to say what a sentence is about.
const COMMON_WORDS: &[&str] = &[
    "the", "and", "for", "you", "your", "yours", "with", "that", "this", "from", "into", "onto",
    "about", "was", "were", "are", "has", "had", "have", "his", "her", "hers", "their", "them",
    "they", "she", "him", "its", "our", "not", "but", "all", "any", "out", "off", "then", "than",
    "who", "what", "when", "where", "which", "while", "will", "would", "could", "should", "can",
    "did", "does", "done", "also", "after", "before", "over", "some", "more", "most", "just",
    "how", "why", "there", "here", "been", "being", "one", "two", "via", "per", "each", "other",
];

/// The words that say what a text is about: lowercased, three letters or
/// more, not a common word, with a link's address left out.
pub fn content_words(text: &str) -> BTreeSet<String> {
    let mut words = BTreeSet::new();
    let mut rest = text;
    // A link's address says where it points, not what happened.
    let mut plain = String::with_capacity(text.len());
    while let Some(at) = rest.find("](") {
        plain.push_str(&rest[..at]);
        rest = rest[at + 2..]
            .split_once(')')
            .map_or("", |(_, after)| after);
    }
    plain.push_str(rest);
    for word in plain
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
    {
        if word.chars().count() >= 3 && !COMMON_WORDS.contains(&word.as_str()) {
            words.insert(word);
        }
    }
    words
}

/// The one of `texts` that clearly shares the most words with `words`: at
/// least two, and more than any other text not in its group. Texts in one
/// group say the same thing (copies of one stretch), so a tie inside a group
/// is no doubt.
pub fn clearest_match<'a, T>(
    words: &BTreeSet<String>,
    texts: &'a [(T, BTreeSet<String>)],
    same_group: impl Fn(&T, &T) -> bool,
) -> Option<&'a T> {
    let scored = texts
        .iter()
        .map(|(item, other)| (item, words.intersection(other).count()))
        .collect::<Vec<_>>();
    let (at, &(best, score)) = scored
        .iter()
        .enumerate()
        .max_by_key(|(_, (_, score))| *score)?;
    (score >= 2
        && scored
            .iter()
            .enumerate()
            .all(|(i, (item, other))| i == at || *other < score || same_group(best, item)))
    .then_some(best)
}

/// An activity a week memory is about.
struct MemoryActivity {
    facet: String,
    day: String,
    id: String,
    /// The memory cites this activity, or a moment inside it.
    cited: bool,
}

fn record_string(record: &serde_json::Map<String, Value>, key: &str) -> String {
    record
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn record_segments(record: &serde_json::Map<String, Value>) -> BTreeSet<&str> {
    record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Which activity a week memory is about: the one it cites; else the one
/// holding the moment it cites; else, on its day, the one whose words it
/// clearly shares. Most memories come from the briefing and cite nothing, so
/// the last is what lets the owner correct one where they see it.
fn memory_activity(journal: &Path, memory: &TrustedMemory) -> Option<MemoryActivity> {
    if let Some((facet, day, id)) = memory
        .source
        .refs
        .iter()
        .find_map(|r| activity_reference(r))
    {
        return Some(MemoryActivity {
            facet,
            day,
            id,
            cited: true,
        });
    }
    let moment = memory.source.refs.iter().find_map(|r| segment_reference(r));
    let day = moment
        .as_ref()
        .map_or_else(|| memory.day.clone(), |(day, _, _)| day.clone());
    let facets = solstone_core_facets::list_declared_facet_names(journal).ok()?;
    let mut records = Vec::new();
    for facet in facets {
        let Ok(rows) = solstone_core_facets::load_activity_records(journal, &facet, &day, false)
        else {
            continue;
        };
        records.extend(rows.into_iter().map(|row| (facet.clone(), row)));
    }
    if let Some((_, stream, segment)) = moment
        && let Some((facet, row)) = records.iter().find(|(_, row)| {
            record_segments(row).contains(segment.as_str())
                && stream
                    .as_deref()
                    .is_none_or(|stream| row.get("stream").and_then(Value::as_str) == Some(stream))
        })
    {
        return Some(MemoryActivity {
            facet: facet.clone(),
            day,
            id: record_string(row, "id"),
            cited: true,
        });
    }
    let texts = records
        .iter()
        .map(|(facet, row)| {
            let story = row
                .get("story")
                .and_then(|story| story.get("body"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            let words = content_words(&format!(
                "{} {} {} {story}",
                record_string(row, "title"),
                record_string(row, "description"),
                record_string(row, "details"),
            ));
            ((facet, row), words)
        })
        .collect::<Vec<_>>();
    let ((facet, row), _) = clearest_match(&content_words(&memory.text), &texts, |a, b| {
        a.1.get("stream") == b.1.get("stream")
            && !record_segments(a.1).is_disjoint(&record_segments(b.1))
    })
    .map(|item| (*item, ()))?;
    Some(MemoryActivity {
        facet: (*facet).clone(),
        day,
        id: record_string(row, "id"),
        cited: false,
    })
}

impl TrustedSaid {
    /// Proof shared by the local week page and the scoped agent projection.
    pub fn supported_by(&self, lines: &[solstone_core_transcripts::OwnerVoiceSentence]) -> bool {
        let matching = lines.iter().filter(|line| match &self.evidence {
            SaidEvidence::Legacy => true,
            SaidEvidence::Sentence { file, sentence_id } => {
                line.file == *file && line.sentence_id == *sentence_id
            }
            SaidEvidence::Unreadable => false,
        });
        if matches!(self.evidence, SaidEvidence::Sentence { .. })
            && matching.clone().take(2).count() != 1
        {
            return false;
        }
        solstone_core_transcripts::unique_owner_span(
            &self.quote,
            matching.map(|line| line.text.as_str()),
        )
        .is_some()
    }
}

/// Only inspect activities cited by the displayed week. Never open a filename
/// supplied by the saved quotation. Several quotes can cite the same recording.
fn recheck_said(journal: &Path, said: &mut Said) {
    let Said::Entries(entries) = said else {
        return;
    };
    if entries.is_empty() {
        return;
    }
    use solstone_core_speaker_resolve::owner_admission::{OwnerAdmission, admitted_owner_id};
    let OwnerAdmission::Admitted(principal) = admitted_owner_id(journal) else {
        entries.clear();
        return;
    };
    let owner_voice_confirmed =
        solstone_core_speaker_resolve::owner_centroid::owner_voice_confirmed(journal, &principal);
    let voices = solstone_core_transcripts::VoiceNames {
        principal,
        owner_voice_confirmed,
        ..Default::default()
    };
    let mut by_activity = std::collections::BTreeMap::new();
    entries.retain(|entry| {
        let Some((facet, day, id)) = activity_reference(&entry.uri) else {
            return false;
        };
        let lines = by_activity.entry(entry.uri.clone()).or_insert_with(|| {
            let mut lines = Vec::new();
            let Ok(Some(activity)) =
                solstone_core_facets::get_activity_record(journal, &facet, &day, &id)
            else {
                return lines;
            };
            // The page was written before the owner hid it, and unhiding brings it back.
            if solstone_core_format::content::is_hidden_activity(&activity)
                || solstone_core_format::content::is_body_record(&activity)
                || solstone_core_format::content::is_strava_reading(&activity)
            {
                return lines;
            }
            for key in activity
                .get("segments")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<BTreeSet<_>>()
            {
                // A record that names no stream reads its recordings wherever
                // the day holds them, as its story was written from.
                use solstone_core_segment::activity::{
                    ActivitySegment, activity_segment_dir, named_stream_recordings,
                };
                let mut dirs = match activity_segment_dir(journal, &day, &activity, key) {
                    ActivitySegment::Folders(dirs) => dirs,
                    ActivitySegment::NoEvidence | ActivitySegment::Unreadable => Vec::new(),
                };
                if activity
                    .get("stream")
                    .and_then(Value::as_str)
                    .is_none_or(str::is_empty)
                {
                    dirs.extend(named_stream_recordings(journal, &day, key));
                    dirs.sort();
                    dirs.dedup();
                }
                for dir in dirs {
                    if !matches!(
                        solstone_core_segment::owner_deletion_state(&dir),
                        Ok(solstone_core_segment::OwnerDeletionState::Live)
                    ) {
                        continue;
                    }
                    if let Some(mut matched) =
                        solstone_core_transcripts::bounded_owner_voice_sentences(
                            journal,
                            &dir,
                            &voices,
                            4 * 1024 * 1024,
                        )
                    {
                        lines.append(&mut matched);
                    }
                }
            }
            lines
        });
        entry.supported_by(lines)
    });
}

fn shown_quote_count(said: &Said, left_out_keys: &BTreeSet<String>) -> usize {
    match said {
        Said::Unreadable => 0,
        Said::Entries(entries) => entries
            .iter()
            .filter(|entry| !left_out_keys.contains(&entry.key))
            .count(),
    }
}

fn said_model(
    said: &Said,
    left_out_keys: &BTreeSet<String>,
    start_date: Date,
    locale: &str,
) -> Value {
    match said {
        Said::Entries(entries) if entries.is_empty() => Value::Null,
        Said::Unreadable => {
            json!({ "unreadable": text(locale, "journal.window.home.week.said.unreadable") })
        }
        Said::Entries(entries) => {
            let mut groups: Vec<(&str, Vec<Value>)> = Vec::new();
            for entry in entries {
                let row = if left_out_keys.contains(&entry.key) {
                    json!({
                        "left_out": true,
                        "key": entry.key,
                    })
                } else {
                    json!({
                        "key": entry.key,
                        "quote": entry.quote,
                        "href": format!("/source?ref={}", encode_uri_ref(&entry.uri)),
                        "link_label": text(locale, "journal.window.home.week.said.open"),
                        "left_out": false,
                    })
                };
                if let Some(group) = groups.iter_mut().find(|(day, _)| *day == entry.day) {
                    group.1.push(row);
                } else {
                    groups.push((entry.day.as_str(), vec![row]));
                }
            }
            let days = groups
                .into_iter()
                .map(|(day, rows)| {
                    let date = week_day(day).unwrap_or(start_date);
                    json!({
                        "day_label": short_day_label(date, locale),
                        "rows": rows,
                    })
                })
                .collect::<Vec<_>>();
            json!({
                "heading": text(locale, "journal.window.home.week.said.heading"),
                "leave_out_hint": text(locale, "journal.window.home.week.said.leave.out.scope"),
                "days": days,
            })
        }
    }
}

#[allow(
    clippy::result_large_err,
    reason = "The refusal is the judged page itself, returned once per page read."
)]
pub fn page_model(
    journal: &Path,
    day: &str,
    current_year: i32,
    is_moment: &dyn Fn(&str) -> bool,
) -> Result<Value, WeekJudgment> {
    let today = jiff::civil::date(i16::try_from(current_year).unwrap_or(i16::MAX), 12, 31);
    page_model_in(journal, day, today, is_moment, ENGLISH)
}

#[allow(
    clippy::result_large_err,
    reason = "The refusal is the judged page itself, returned once per page read."
)]
pub fn page_model_in(
    journal: &Path,
    day: &str,
    today: Date,
    is_moment: &dyn Fn(&str) -> bool,
    locale: &str,
) -> Result<Value, WeekJudgment> {
    let date = week_day(day).ok_or(WeekJudgment::CouldntCheck)?;
    WeekView::Saved(date).model(journal, today, is_moment, locale)
}

#[derive(Clone, Copy)]
pub enum WeekView {
    Saved(Date),
    Calendar(Date),
}

impl WeekView {
    pub fn start(self) -> Date {
        match self {
            Self::Saved(date) | Self::Calendar(date) => date,
        }
    }

    pub fn read(self, journal: &Path) -> WeekJudgment {
        match self {
            Self::Saved(date) => judge(journal, &day_key(date)),
            Self::Calendar(start) => calendar_week(journal, start),
        }
    }

    #[allow(clippy::result_large_err)]
    pub fn model(
        self,
        journal: &Path,
        today: Date,
        is_moment: &dyn Fn(&str) -> bool,
        locale: &str,
    ) -> Result<Value, WeekJudgment> {
        let start_date = self.start();
        let day = day_key(start_date);
        let calendar = matches!(self, Self::Calendar(_));
        let trusted = match self.read(journal) {
            WeekJudgment::Page(t) => t,
            WeekJudgment::Absent if calendar => TrustedWeek::empty(
                start_date,
                start_date.saturating_add(jiff::Span::new().days(6)),
            ),
            WeekJudgment::Absent => return factual_page_model_in(journal, &day, today, locale),
            other => return Err(other),
        };
        Ok(render_week(
            journal, self, trusted, today, is_moment, locale,
        ))
    }
}

fn render_week(
    journal: &Path,
    view: WeekView,
    mut trusted: TrustedWeek,
    today: Date,
    is_moment: &dyn Fn(&str) -> bool,
    locale: &str,
) -> Value {
    let start_date = view.start();
    let day = day_key(start_date);
    let calendar = matches!(view, WeekView::Calendar(_));
    // A saved week that is also a week on the owner's calendar reads as it.
    let calendar_week_too = calendar
        || solstone_core_time::week_start(
            start_date,
            solstone_core_journal_config::owner_week_start(journal),
        ) == start_date;
    let current_year = i32::from(today.year());
    let mut links = Vec::new();
    if calendar {
        let cutoff = day_key(today);
        trusted.days.retain(|d| d.day <= cutoff);
        if let Said::Entries(entries) = &mut trusted.said {
            entries.retain(|e| e.day <= cutoff);
        }
        // A saved page for these same seven days is this page.
        for original in trusted
            .days
            .iter()
            .map(|d| &d.page_start)
            .filter(|original| **original != day)
            .collect::<BTreeSet<_>>()
        {
            if let Some(date) = week_day(original) {
                links.push(json!({
                    "href": format!("/app/home/week/{original}"),
                    "label": strings(locale, "journal.window.home.week.navigation.saved", [("week", &format_week_title(date, current_year, locale))]),
                }));
            }
        }
    } else if !calendar_week_too {
        // The middle day picks the calendar week with the largest overlap.
        let anchor = start_date
            .saturating_add(jiff::Span::new().days(3))
            .min(today);
        links.push(json!({
            "href": format!("/app/home/weeks/{}", day_key(anchor)),
            "label": text(locale, "journal.window.home.week.navigation.calendar"),
        }));
    }
    let title = format_week_title(start_date, current_year, locale);

    let left_out = read_left_out(journal);
    let left_out_notice = match &left_out {
        LeftOut::Unreadable if !trusted.days.is_empty() => {
            hide_pages(&mut trusted, |_| true);
            Some(text(locale, "journal.window.home.week.left.out.unreadable"))
        }
        _ if hide_pending_pages(journal, &mut trusted) => {
            Some(text(locale, "journal.window.home.week.trash.pending"))
        }
        _ => None,
    };
    recheck_said(journal, &mut trusted.said);
    let empty_set = BTreeSet::new();
    let left_out_keys = left_out.known_keys().unwrap_or(&empty_set);

    let mut walk = walk_week_activities(
        journal,
        start_date,
        locale,
        calendar,
        if calendar { today } else { Date::MAX },
    );
    if calendar {
        let covered = |day: &str| {
            trusted.days.iter().any(|d| d.day == day) || trusted.unavailable_days.contains(day)
        };
        walk.rows
            .retain(|row| row["day"].as_str().is_some_and(|day| !covered(day)));
    }
    let days_with_experiences = &walk.displayable_experience_days;

    let mut rows = Vec::new();
    let mut memory_by_id = std::collections::BTreeMap::new();
    for m in &trusted.memories {
        memory_by_id.insert(m.id.as_str(), m);
    }

    for d in &trusted.days {
        if days_with_experiences.contains(&d.day) {
            continue;
        }
        if d.state != "memory" {
            continue;
        }
        if let Some(mem) = d
            .memory_id
            .as_deref()
            .and_then(|id| memory_by_id.get(id).copied())
        {
            let mem_date = week_day(&mem.day).unwrap_or(start_date);
            let day_label = short_day_label(mem_date, locale);
            if left_out_keys.contains(&mem.key) {
                rows.push(json!({
                    "day": d.day,
                    "day_label": day_label,
                    "left_out": true,
                    "key": mem.key,
                }));
            } else {
                let moment = mem.source.refs.iter().find(|r| is_moment(r.as_str()));
                let (peek_ref, peek_label) = moment.map_or_else(
                    || {
                        (
                            mem.source.uri.as_str(),
                            text(locale, "journal.window.home.week.peek.open.briefing"),
                        )
                    },
                    |r| {
                        (
                            r.as_str(),
                            text(locale, "journal.window.home.week.peek.moment"),
                        )
                    },
                );

                let about = memory_activity(journal, mem);
                // A moment opens on its activity, where "that's not right" is.
                let peek_href = match &about {
                    Some(about) if about.cited && peek_ref != mem.source.uri => {
                        activity_href(&about.facet, &about.day, &about.id, false)
                    }
                    _ => format!("/source?ref={}", encode_uri_ref(peek_ref)),
                };
                let source_href = format!("/source?ref={}", encode_uri_ref(&mem.source.uri));
                // "this isn't right" opens the activity the memory is about,
                // with its corrections open; when none is clear, that day's
                // activities, where each one can be corrected.
                let menu_href = match &about {
                    Some(about) => activity_href(&about.facet, &about.day, &about.id, true),
                    None => format!("/app/activities/{}", mem.day),
                };

                let briefing_date = mem
                    .source
                    .briefing_day
                    .as_deref()
                    .and_then(week_day)
                    .unwrap_or(mem_date);
                // Dated by the day the briefing covers, as home dates it. A link
                // that opens the briefing of the card's own day needs no caption:
                // the heading shows the day, and the link's name says it.
                let briefing_label = short_day_label(briefing_date, locale);
                let dated = |message| strings(locale, message, [("day", &briefing_label)]);
                let (peek_caption, peek_name) = if moment.is_none() && briefing_date == mem_date {
                    (
                        Value::Null,
                        Value::String(dated(
                            "journal.window.home.week.peek.open.briefing.accessible.name",
                        )),
                    )
                } else {
                    (
                        Value::String(dated("journal.window.home.week.peek.briefing")),
                        Value::Null,
                    )
                };

                rows.push(json!({
                    "day": d.day,
                    "key": mem.key,
                    "text": mem.text,
                    "day_label": day_label,
                    "source_href": source_href,
                    "peek_href": peek_href,
                    "peek_label": peek_label,
                    "peek_caption": peek_caption,
                    "peek_name": peek_name,
                    "menu_href": menu_href,
                    "left_out": false,
                }));
            }
        }
    }

    let empty_calendar = calendar && trusted.days.is_empty() && walk.shown.is_empty();
    if calendar {
        for date in week_dates(start_date).take_while(|date| *date <= today) {
            let key = day_key(date);
            if trusted.days.iter().any(|d| d.day == key) {
                continue;
            }
            let state = if trusted.unavailable_days.contains(&key) {
                "unreadable"
            } else if walk.shown.contains(&date) {
                "memory"
            } else {
                "uncovered"
            };
            trusted.days.push(TrustedDay {
                day: key,
                state: state.into(),
                memory_id: None,
                page_start: String::new(),
            });
        }
        trusted.days.sort_by(|a, b| a.day.cmp(&b.day));
        rows.extend(walk.rows);
        rows.sort_by(|a, b| a["day"].as_str().cmp(&b["day"].as_str()));
    }
    let shown_quotes = shown_quote_count(&trusted.said, left_out_keys);
    let said_model = said_model(&trusted.said, left_out_keys, start_date, locale);

    let mut cells = Vec::with_capacity(7);
    let mut shown_days = 0_usize;
    let mut left_out_day_names = Vec::new();
    let mut nothing_shared_day_names = Vec::new();
    let mut unreadable_day_names = Vec::new();
    let mut not_ready_day_names = Vec::new();

    for d in &trusted.days {
        let date = week_day(&d.day).unwrap_or(start_date);
        let weekday = weekday_name(date, locale);
        let day_num = date.day();

        let memory_key = d
            .memory_id
            .as_deref()
            .and_then(|id| memory_by_id.get(id))
            .map(|m| m.key.as_str());
        let cell_state = if days_with_experiences.contains(&d.day) && d.state != "unreadable" {
            "memory"
        } else {
            resolve_day_cell_state(d.state.as_str(), memory_key, left_out_keys)
        };

        let accessible_status = match cell_state {
            "memory" => {
                shown_days += 1;
                "memory"
            }
            "not_on_page" => {
                left_out_day_names.push(weekday.clone());
                "left.out"
            }
            "nothing_shared" => {
                nothing_shared_day_names.push(weekday.clone());
                "nothing.shared"
            }
            "unreadable" => {
                unreadable_day_names.push(weekday.clone());
                "unreadable"
            }
            "not_ready" => {
                not_ready_day_names.push(weekday.clone());
                "not.ready"
            }
            _ => "unknown",
        };
        let name = if cell_state == "uncovered" {
            "journal.window.home.week.day.short.with.number".to_owned()
        } else {
            format!("journal.window.home.week.cell.accessible.{accessible_status}")
        };
        cells.push(json!({
            "day": d.day,
            "state": cell_state,
            "day_number": day_num.to_string(),
            "weekday": short_weekday(date, locale),
            "accessible_name": strings(locale, &name, [("weekday", &weekday), ("day", &day_num.to_string())]),
        }));
    }

    let intro = if empty_calendar {
        Value::String(text(locale, "journal.window.home.week.calendar.empty"))
    } else {
        format_week_intro_in(shown_days, shown_quotes, locale)
            .map(Value::String)
            .unwrap_or(Value::Null)
    };

    // Only the days without a memory are named: the dots and the rows below
    // already show the others. An empty week says so in its intro, so there
    // only a day with something wrong is worth naming.
    let mut missing_parts = Vec::new();
    if shown_days > 0 || shown_quotes > 0 {
        for (id, names) in [
            (
                "journal.window.home.week.days.no.memory",
                &left_out_day_names,
            ),
            (
                "journal.window.home.week.days.nothing.shared",
                &nothing_shared_day_names,
            ),
        ] {
            if !names.is_empty() {
                missing_parts.push(strings(
                    locale,
                    id,
                    [("days", &format_days_conjunction(names, locale))],
                ));
            }
        }
    }
    if !unreadable_day_names.is_empty() {
        missing_parts.push(strings(
            locale,
            "journal.window.home.week.days.unreadable",
            [(
                "days",
                &format_days_conjunction(&unreadable_day_names, locale),
            )],
        ));
    }
    if !not_ready_day_names.is_empty() {
        let count = not_ready_day_names.len() as i64;
        missing_parts.push(render(
            locale,
            "journal.window.home.week.days.unready",
            &[
                (
                    "days",
                    CatalogValue::String(&format_days_conjunction(&not_ready_day_names, locale)),
                ),
                ("quantity", crate::formatting::cardinal_quantity(count)),
            ],
        ));
    }

    let missing_line = if missing_parts.is_empty() {
        Value::Null
    } else {
        Value::String(missing_parts.join(" "))
    };

    let (nav, route) = if calendar_week_too {
        let step = |days| {
            start_date
                .checked_add(jiff::Span::new().days(days))
                .ok()
                .filter(|date| date.year() >= 0 && *date <= today)
                .map(day_key)
        };
        (
            WeekNavigation {
                previous: step(-7),
                next: step(7),
                failed: false,
            },
            "weeks",
        )
    } else {
        (trusted_neighbors(journal, &day), "week")
    };
    let (prev_label, prev_href) = if !nav.failed
        && let Some(p_stem) = nav.previous.as_deref()
        && let Some(p_date) = week_day(p_stem)
    {
        (
            Value::String(strings(
                locale,
                "journal.window.home.week.navigation.previous",
                [("week", &format_week_title(p_date, current_year, locale))],
            )),
            Value::String(format!("/app/home/{route}/{p_stem}")),
        )
    } else {
        (Value::Null, Value::Null)
    };
    let (next_label, next_href) = if !nav.failed
        && let Some(n_stem) = nav.next.as_deref()
        && let Some(n_date) = week_day(n_stem)
    {
        (
            Value::String(strings(
                locale,
                "journal.window.home.week.navigation.next",
                [("week", &format_week_title(n_date, current_year, locale))],
            )),
            Value::String(format!("/app/home/{route}/{n_stem}")),
        )
    } else {
        (Value::Null, Value::Null)
    };

    json!({
        "title": title,
        "day": day,
        "intro": intro,
        "links": links,
        "cells": cells,
        "missing_line": missing_line,
        "rows": rows,
        "week_days": walk.week_days,
        "said": said_model,
        "left_out_notice": left_out_notice,
        "prev_label": prev_label,
        "prev_href": prev_href,
        "next_label": next_label,
        "next_href": next_href,
        "end_line": text(locale, "journal.window.home.week.end"),
    })
}

fn week_dates(start_date: Date) -> impl Iterator<Item = Date> {
    (0..7_i64).filter_map(move |offset| start_date.checked_add(jiff::Span::new().days(offset)).ok())
}

struct WeekInputs<'a> {
    journal: &'a Path,
    enabled_facets: Vec<String>,
    hidden_body: solstone_core_format::content::body_hidden_days::HiddenDays,
}

impl<'a> WeekInputs<'a> {
    fn load(journal: &'a Path) -> Option<Self> {
        if !journal.is_dir() {
            return None;
        }
        let enabled_facets = match solstone_core_facets::observe_declared_facet_inventory(journal) {
            Ok(inv) => inv.enabled,
            Err(error) => {
                log::warn!("week inputs facet inventory failed: {error}");
                return None;
            }
        };
        if enabled_facets.is_empty() {
            return None;
        }
        Some(Self {
            journal,
            enabled_facets,
            hidden_body: solstone_core_format::content::body_hidden_days::read_hidden_days(journal),
        })
    }

    fn days(&self, start_date: Date) -> impl Iterator<Item = (Date, String, bool)> + '_ {
        week_dates(start_date).map(|date| {
            let day = solstone_core_time::day_key(date);
            let body_hidden = self.hidden_body.hides(&day) != Some(false);
            (date, day, body_hidden)
        })
    }

    fn experiences(
        &self,
        facet: &str,
        day: &str,
    ) -> impl Iterator<Item = solstone_core_facets::ExperienceRecord> {
        let rows = match solstone_core_facets::load_experiences(self.journal, facet, day, false) {
            Ok(rows) => rows,
            Err(error) => {
                log::warn!("week inputs experience read failed for {facet}/{day}: {error}");
                Vec::new()
            }
        };
        rows.into_iter().filter(|exp| !exp.hidden)
    }

    fn activities<'b>(
        &'b self,
        facet: &str,
        day: &'b str,
        body_hidden: bool,
    ) -> impl Iterator<Item = serde_json::Map<String, Value>> + 'b {
        solstone_core_facets::load_activity_records_readable(self.journal, facet, day, false)
            .unwrap_or_default()
            .into_iter()
            .filter(move |row| {
                !(body_hidden && solstone_core_format::content::is_strava_reading(row))
                    && factual_activity_has_live_source(self.journal, day, row)
            })
    }
}

fn has_probe_text(title: &str, desc: &str) -> bool {
    !desc.trim().is_empty() || !title.trim().is_empty()
}

fn facet_display_meta<'a>(
    cache: &'a mut std::collections::BTreeMap<String, (String, String)>,
    journal: &Path,
    facet: &str,
) -> &'a (String, String) {
    cache.entry(facet.to_owned()).or_insert_with(|| {
        let decl = solstone_core_facets::observe_facet_declaration(journal, facet)
            .ok()
            .flatten();
        let title = decl
            .as_ref()
            .map(|d| d.title.trim())
            .filter(|t| !t.is_empty())
            .unwrap_or(facet)
            .to_owned();
        (title, decl.map(|d| d.color).unwrap_or_default())
    })
}

#[derive(Default)]
struct FactualWeekWalk {
    admitted: bool,
    rows: Vec<Value>,
    shown: BTreeSet<Date>,
    displayable_experience_days: BTreeSet<String>,
    week_days: Vec<Value>,
}

fn walk_week_activities(
    journal: &Path,
    start_date: Date,
    locale: &str,
    include_highlights: bool,
    through: Date,
) -> FactualWeekWalk {
    let Some(inputs) = WeekInputs::load(journal) else {
        return FactualWeekWalk::default();
    };
    let peek_label =
        include_highlights.then(|| text(locale, "journal.window.home.week.peek.moment"));
    let mut facet_meta = std::collections::BTreeMap::new();
    let mut walk = FactualWeekWalk::default();

    for (date, d, body_hidden) in inputs
        .days(start_date)
        .take_while(|(date, _, _)| *date <= through)
    {
        let mut day_experiences = Vec::new();
        let mut day_has_displayable_experience = false;
        let mut day_activities = Vec::new();
        let mut seen_ids = BTreeSet::new();
        let mut seen_stretches = BTreeSet::new();
        let mut best_highlight: Option<(usize, String, String, String)> = None;

        for facet in &inputs.enabled_facets {
            for exp in inputs.experiences(facet, &d) {
                if !solstone_core_facets::is_displayable_experience(&exp) {
                    continue;
                }
                walk.admitted = true;
                day_has_displayable_experience = true;
                let (facet_title, facet_color) =
                    facet_display_meta(&mut facet_meta, journal, facet);
                day_experiences.push((
                    exp.started_at.clone(),
                    exp.id.clone(),
                    json!({
                        "id": exp.id,
                        "primary_facet": exp.primary_facet,
                        "facet_title": facet_title,
                        "facet_color": facet_color,
                        "anchor_day": exp.anchor_day,
                        "title": exp.title,
                        "summary": exp.summary,
                        "started_at": exp.started_at,
                        "ended_at": exp.ended_at,
                        "activity_count": exp.activities.len(),
                        "moment_count": exp.moments.len(),
                        "href": format!("/app/experiences/{}#{}/{}", exp.anchor_day, exp.primary_facet, exp.id),
                    }),
                ));
            }

            for row in inputs.activities(facet, &d, body_hidden) {
                let id = record_string(&row, "id");
                let title = record_string(&row, "title");
                let desc = record_string(&row, "description");
                let segs = row.get("segments").and_then(Value::as_array);
                if include_highlights {
                    walk.admitted |= has_probe_text(&title, &desc);
                    let first_seg = segs
                        .and_then(|arr| arr.first())
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let dedup_key = if first_seg.is_empty() {
                        format!("{facet}:{id}")
                    } else {
                        format!("{}:{first_seg}", record_string(&row, "stream"))
                    };
                    if seen_stretches.insert(dedup_key) {
                        let seg_len = segs.map_or(0, Vec::len);
                        if best_highlight
                            .as_ref()
                            .is_none_or(|(best_len, best_id, _, _)| {
                                seg_len > *best_len || (seg_len == *best_len && id < *best_id)
                            })
                        {
                            let summary = if !desc.trim().is_empty() {
                                desc.clone()
                            } else {
                                title.clone()
                            };
                            best_highlight = Some((seg_len, id.clone(), facet.clone(), summary));
                        }
                    }
                }
                if id.is_empty() || !seen_ids.insert((facet.as_str(), id.clone())) {
                    continue;
                }
                let display_title = if !title.trim().is_empty() {
                    title
                } else if !desc.trim().is_empty() {
                    desc
                } else {
                    record_string(&row, "activity")
                };
                if display_title.trim().is_empty() {
                    continue;
                }
                let start_seg = segs
                    .and_then(|arr| arr.iter().filter_map(Value::as_str).min())
                    .unwrap_or_default()
                    .to_owned();
                let time_hm = if start_seg.len() >= 4
                    && start_seg.as_bytes()[..4].iter().all(|b| b.is_ascii_digit())
                {
                    format!("{}:{}", &start_seg[..2], &start_seg[2..4])
                } else {
                    String::new()
                };
                let (facet_title, facet_color) =
                    facet_display_meta(&mut facet_meta, journal, facet);
                day_activities.push((
                    start_seg,
                    id.clone(),
                    json!({
                        "id": id,
                        "facet": facet,
                        "facet_title": facet_title,
                        "facet_color": facet_color,
                        "title": display_title,
                        "time": time_hm,
                        "href": activity_href(facet, &d, &id, false),
                    }),
                ));
            }
        }

        if day_has_displayable_experience {
            walk.displayable_experience_days.insert(d.clone());
            walk.shown.insert(date);
        } else if let (Some((_, id, facet, summary_text)), Some(peek_label)) = (
            best_highlight.filter(|(_, _, _, text)| !text.trim().is_empty()),
            peek_label.as_deref(),
        ) {
            walk.shown.insert(date);
            let peek_href = activity_href(&facet, &d, &id, false);
            walk.rows.push(json!({
                "day": d,
                "key": Value::Null,
                "text": summary_text,
                "day_label": short_day_label(date, locale),
                "source_href": peek_href,
                "peek_href": peek_href,
                "peek_label": peek_label,
                "peek_caption": Value::Null,
                "peek_name": Value::Null,
                "menu_href": activity_href(&facet, &d, &id, true),
                "left_out": false,
            }));
        }

        day_experiences.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        day_activities.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        if !day_experiences.is_empty() || !day_activities.is_empty() {
            walk.week_days.push(json!({
                "day": d,
                "day_label": short_day_label(date, locale),
                "activities_href": format!("/app/activities/{d}"),
                "experiences": day_experiences.into_iter().map(|(_, _, v)| v).collect::<Vec<_>>(),
                "activities": day_activities.into_iter().map(|(_, _, v)| v).collect::<Vec<_>>(),
            }));
        }
    }

    walk
}

/// Whether the seven days starting at `start` (`YYYYMMDD`) hold
/// any renderable factual journal activities when `reflections/weekly/{start}.json`
/// is absent.
pub fn has_factual_week_data(journal: &Path, start: &str) -> bool {
    let Some(start_date) = week_day(start) else {
        return false;
    };
    let Some(inputs) = WeekInputs::load(journal) else {
        return false;
    };
    for (_, d, body_hidden) in inputs.days(start_date) {
        for facet in &inputs.enabled_facets {
            if inputs
                .experiences(facet, &d)
                .any(|exp| solstone_core_facets::is_displayable_experience(&exp))
                || inputs.activities(facet, &d, body_hidden).any(|row| {
                    has_probe_text(
                        &record_string(&row, "title"),
                        &record_string(&row, "description"),
                    )
                })
            {
                return true;
            }
        }
    }
    false
}

fn is_single_normal_component(s: &str) -> bool {
    let mut comps = Path::new(s).components();
    matches!(comps.next(), Some(std::path::Component::Normal(_))) && comps.next().is_none()
}

fn factual_activity_has_live_source(
    journal: &Path,
    day: &str,
    row: &serde_json::Map<String, Value>,
) -> bool {
    if !is_single_normal_component(day) {
        return false;
    }
    let segs: Vec<&str> = row
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if segs.is_empty() {
        return true;
    }
    let stream = row.get("stream").and_then(Value::as_str);
    if let Some(st) = stream
        && !st.is_empty()
        && st != "_default"
        && (!is_single_normal_component(st) || !solstone_core_segment::is_safe_stream_component(st))
    {
        return false;
    }
    segs.into_iter().any(|seg| {
        if !is_single_normal_component(seg) {
            return false;
        }
        let seg_path = match stream {
            Some(st) if !st.is_empty() && st != "_default" => {
                journal.join("chronicle").join(day).join(st).join(seg)
            }
            _ => journal.join("chronicle").join(day).join(seg),
        };
        matches!(
            solstone_core_segment::owner_deletion_state(&seg_path),
            Ok(solstone_core_segment::OwnerDeletionState::Live)
        )
    })
}

#[allow(clippy::result_large_err)]
fn factual_page_model_in(
    journal: &Path,
    day: &str,
    today: Date,
    locale: &str,
) -> Result<Value, WeekJudgment> {
    let start_date = week_day(day).ok_or(WeekJudgment::CouldntCheck)?;
    let walk = walk_week_activities(journal, start_date, locale, true, Date::MAX);
    if !walk.admitted || (walk.rows.is_empty() && walk.week_days.is_empty()) {
        return Err(WeekJudgment::Absent);
    }

    let title = format_week_title(start_date, i32::from(today.year()), locale);
    let intro = format_week_intro_in(walk.shown.len(), 0, locale)
        .map(Value::String)
        .unwrap_or(Value::Null);
    // A week still under way has days that haven't come yet, not missing ones.
    let missing_day_names = week_dates(start_date)
        .filter(|date| *date < today && !walk.shown.contains(date))
        .map(|date| weekday_name(date, locale))
        .collect::<Vec<_>>();
    let missing_line = if walk.shown.is_empty() || missing_day_names.is_empty() {
        Value::Null
    } else {
        Value::String(strings(
            locale,
            "journal.window.home.week.days.no.memory",
            [("days", &format_days_conjunction(&missing_day_names, locale))],
        ))
    };

    Ok(json!({
        "title": title,
        "day": day,
        "intro": intro,
        "cells": [],
        "missing_line": missing_line,
        "rows": walk.rows,
        "week_days": walk.week_days,
        "said": Value::Null,
        "left_out_notice": Value::Null,
        "prev_label": Value::Null,
        "prev_href": Value::Null,
        "next_label": Value::Null,
        "next_href": Value::Null,
        "end_line": text(locale, "journal.window.home.week.end"),
    }))
}

pub fn card(context: &HomeContext) -> Value {
    let weekly_dir = context.journal_root().join("reflections/weekly");
    let entries = match fs::read_dir(&weekly_dir) {
        Ok(e) => e,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return first_card(context);
        }
        Err(_) => {
            return unchecked_card(context.locale());
        }
    };

    let mut candidate_json_stems = Vec::new();
    let mut candidate_md_stems = Vec::new();

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => return unchecked_card(context.locale()),
        };
        let path = entry.path();
        let metadata = match fs::metadata(&path) {
            Ok(m) => m,
            Err(err) if err.kind() == ErrorKind::NotFound => continue,
            Err(_) => return unchecked_card(context.locale()),
        };
        if !metadata.is_file() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
            continue;
        };
        let Some(stem) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|stem| week_day(stem).is_some())
        else {
            continue;
        };
        if ext == "json" {
            candidate_json_stems.push(stem.to_string());
        } else if ext == "md" {
            candidate_md_stems.push(stem.to_string());
        }
    }

    if !candidate_json_stems.is_empty() {
        candidate_json_stems.sort();
        let newest = candidate_json_stems.pop().unwrap();

        let current_year = i32::from(context.local_date().year());
        let stem_date = week_day(&newest).unwrap();

        match judge(context.journal_root(), &newest) {
            WeekJudgment::Page(trusted) => week_card(context, stem_date, trusted, None),
            WeekJudgment::CantShow | WeekJudgment::Untrusted | WeekJudgment::CouldntCheck => {
                let line = format_unreadable_line(stem_date, current_year, context.locale());
                json!({
                    "state": "unreadable",
                    "title": Value::Null,
                    "url": Value::Null,
                    "memory": Value::Null,
                    "empty": Value::Null,
                    "line": line,
                })
            }
            WeekJudgment::Absent => {
                if !candidate_md_stems.is_empty() {
                    next_week_card(context)
                } else {
                    first_card(context)
                }
            }
        }
    } else if !candidate_md_stems.is_empty() {
        next_week_card(context)
    } else {
        first_card(context)
    }
}

/// Pick a stored reflection whose generation time proves it was available.
pub(crate) fn card_at(context: &HomeContext) -> Value {
    let journal = context.journal_root();
    let entries = match weekly_dir_entries(journal) {
        WeeklyDirResult::Absent => return first_card(context),
        WeeklyDirResult::Unreadable => return unchecked_card(context.locale()),
        WeeklyDirResult::Entries(entries) => entries,
    };
    let Ok(root) = JournalRoot::open(journal) else {
        return unchecked_card(context.locale());
    };
    let today = context.local_date();
    let mut weeks = entries
        .iter()
        .filter(|entry| entry.kind == JournalEntryKind::RegularFile)
        .filter_map(|entry| {
            let stem = entry.name.to_str()?.strip_suffix(".json")?;
            let date = week_day(stem)?;
            (date <= today).then_some((date, stem))
        })
        .collect::<Vec<_>>();
    weeks.sort_unstable();
    for (date, stem) in weeks.into_iter().rev() {
        if let Ok(WeekJudgment::Page(week)) =
            read_week_json(&root, stem, date, Some(context.now_utc))
        {
            return week_card(context, date, week, Some(context.now_utc));
        }
    }
    first_card(context)
}

fn experience_duration_secs(exp: &solstone_core_facets::ExperienceRecord) -> i64 {
    let parse = |s: &str| {
        solstone_core_time::parse_rfc3339(s)
            .ok()
            .map(|z| z.timestamp().as_second())
            .or_else(|| {
                s.parse::<jiff::civil::DateTime>()
                    .ok()
                    .and_then(|dt| jiff::tz::Offset::UTC.to_timestamp(dt).ok())
                    .map(|ts| ts.as_second())
            })
    };
    match (parse(&exp.started_at), parse(&exp.ended_at)) {
        (Some(start), Some(end)) => (end - start).max(0),
        _ => 0,
    }
}

fn escape_markdown_inline_title(title: &str) -> String {
    let collapsed = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::with_capacity(collapsed.len());
    for ch in collapsed.chars() {
        if matches!(ch, '\\' | '*' | '_' | '[' | ']' | '`') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn format_experience_card_text(exp: &solstone_core_facets::ExperienceRecord) -> String {
    let title = escape_markdown_inline_title(&exp.title);
    let summary = exp.summary.trim();
    match (title.is_empty(), summary.is_empty()) {
        (false, false) => format!("**{title}**\n\n{summary}"),
        (false, true) => format!("**{title}**"),
        (true, false) => summary.to_owned(),
        (true, true) => String::new(),
    }
}

fn leading_week_experience(
    journal: &Path,
    start: &str,
    as_of: Option<Timestamp>,
) -> Option<solstone_core_facets::ExperienceRecord> {
    let experiences = match solstone_core_facets::load_live_experiences_in_week(journal, start) {
        Ok(rows) => rows,
        Err(error) => {
            log::warn!("week card experience lookup failed for {start}: {error}");
            return None;
        }
    };
    experiences
        .into_iter()
        .filter(solstone_core_facets::is_displayable_experience)
        .filter(|exp| {
            let Some(cutoff) = as_of else {
                return true;
            };
            !exp.created_at
                .as_deref()
                .and_then(|s| solstone_core_time::parse_rfc3339(s).ok())
                .is_some_and(|at| at.timestamp() > cutoff)
        })
        .min_by(|a, b| {
            let rich_a = a.activities.len() + a.moments.len();
            let rich_b = b.activities.len() + b.moments.len();
            rich_b
                .cmp(&rich_a)
                .then_with(|| experience_duration_secs(b).cmp(&experience_duration_secs(a)))
                .then_with(|| a.started_at.cmp(&b.started_at))
                .then_with(|| a.id.cmp(&b.id))
        })
}

fn week_card(
    context: &HomeContext,
    stem_date: Date,
    mut trusted: TrustedWeek,
    as_of: Option<Timestamp>,
) -> Value {
    let locale = context.locale();
    let title = format_week_title(stem_date, i32::from(context.local_date().year()), locale);
    let day = solstone_core_time::day_key(stem_date);
    let url = format!("/app/home/week/{day}");

    if let Some(exp) = leading_week_experience(context.journal_root(), &day, as_of) {
        let exp_day =
            solstone_core_time::parse_day(&exp.anchor_day).map(|d| short_day_label(d, locale));
        return json!({
            "state": "week",
            "title": title,
            "url": url,
            "memory": Value::String(format_experience_card_text(&exp)),
            "memory_day": json!(exp_day),
            "empty": Value::Null,
            "line": Value::Null,
        });
    }

    let pending = hide_pending_pages(context.journal_root(), &mut trusted);
    recheck_said(context.journal_root(), &mut trusted.said);

    let left_out = read_left_out(context.journal_root());
    let empty_set = BTreeSet::new();
    let left_out_keys = left_out.known_keys().unwrap_or(&empty_set);
    let memory_by_id: std::collections::BTreeMap<&str, &TrustedMemory> = trusted
        .memories
        .iter()
        .map(|m| (m.id.as_str(), m))
        .collect();
    let mut first_shown = None;
    for d in &trusted.days {
        if d.state == "memory"
            && let Some(mem_id) = &d.memory_id
            && let Some(mem) = memory_by_id.get(mem_id.as_str())
            && !left_out_keys.contains(&mem.key)
        {
            let day =
                solstone_core_time::parse_day(&mem.day).map(|date| short_day_label(date, locale));
            first_shown = Some((mem.text.clone(), day));
            break;
        }
    }
    let quote_showing = shown_quote_count(&trusted.said, left_out_keys) > 0;
    let (memory, memory_day, empty) = match left_out {
        LeftOut::Unreadable => (
            Value::Null,
            Value::Null,
            Value::String(text(locale, "journal.window.home.week.left.out.unreadable")),
        ),
        _ if pending => (
            Value::Null,
            Value::Null,
            Value::String(text(locale, "journal.window.home.week.trash.pending")),
        ),
        _ => match first_shown {
            Some((text, day)) => (Value::String(text), json!(day), Value::Null),
            None if quote_showing => (Value::Null, Value::Null, Value::Null),
            None => (
                Value::Null,
                Value::Null,
                Value::String(text(locale, "journal.window.home.week.card.empty")),
            ),
        },
    };

    json!({
        "state": "week",
        "title": title,
        "url": url,
        "memory": memory,
        "memory_day": memory_day,
        "empty": empty,
        "line": Value::Null,
    })
}

fn next_week_card(context: &HomeContext) -> Value {
    let locale = context.locale();
    let line = if solstone_core_journal_config::no_thinking_engine_chosen(context.journal_root()) {
        text(locale, "journal.window.home.week.card.next.choose")
    } else {
        let weekday =
            solstone_core_system::schedule::configured_weekly_day_name(context.journal_root());
        text(
            locale,
            &format!("journal.window.home.week.card.next.due.{weekday}"),
        )
    };

    json!({
        "state": "first",
        "title": Value::Null,
        "url": Value::Null,
        "memory": Value::Null,
        "empty": Value::Null,
        "line": line,
    })
}

fn unchecked_card(locale: &str) -> Value {
    json!({
        "state": "unchecked",
        "title": Value::Null,
        "url": Value::Null,
        "memory": Value::Null,
        "empty": Value::Null,
        "line": text(locale, "journal.window.home.week.card.unchecked"),
    })
}

fn first_card(context: &HomeContext) -> Value {
    let locale = context.locale();
    let line = if solstone_core_journal_config::no_thinking_engine_chosen(context.journal_root()) {
        text(locale, "journal.window.home.week.card.first.choose")
    } else {
        let weekday =
            solstone_core_system::schedule::configured_weekly_day_name(context.journal_root());
        text(
            locale,
            &format!("journal.window.home.week.card.first.due.{weekday}"),
        )
    };

    json!({
        "state": "first",
        "title": Value::Null,
        "url": Value::Null,
        "memory": Value::Null,
        "empty": Value::Null,
        "line": line,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    use solstone_core_format::content::week_left_out::left_out_bytes;
    use tempfile::TempDir;

    use super::*;

    fn activity_correction_href(uri: &str) -> Option<String> {
        let (facet, day, id) = activity_reference(uri)?;
        Some(activity_href(&facet, &day, &id, true))
    }

    #[test]
    fn an_activity_reference_opens_that_activity_with_its_corrections() {
        assert_eq!(
            activity_correction_href("sol://facets/work/activities/20260309#act1").as_deref(),
            Some("/app/activities/20260309?facet=work&correct=1#work/act1")
        );
        assert_eq!(
            activity_correction_href("sol://facets/my work/activities/20260309#a b").as_deref(),
            Some("/app/activities/20260309?facet=my%20work&correct=1#my%20work/a%20b")
        );
        for other in [
            "sol://20260308/100000_300",
            "sol://chronicle/20260310/talents/morning_briefing",
            "sol://facets/work/news/20260326",
            "sol://facets/work/activities/20260309",
            "sol://facets/work/activities/2026030#act1",
            "sol://facets//activities/20260309#act1",
        ] {
            assert_eq!(activity_correction_href(other), None, "{other}");
        }
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn valid_week_json(sunday: &str) -> String {
        let date = solstone_core_time::parse_day(sunday).unwrap();
        let days_json = (0..7)
            .map(|i| {
                let d = solstone_core_time::day_key(date + jiff::Span::new().days(i));
                if i == 0 {
                    format!(r#"{{"day":"{d}","state":"memory","memory_id":"m0"}}"#)
                } else {
                    format!(r#"{{"day":"{d}","state":"nothing_shared"}}"#)
                }
            })
            .collect::<Vec<_>>()
            .join(",");

        format!(
            r#"{{
                "version": 1,
                "week": {{"start":"{sunday}","end":"{end}"}},
                "days": [{days_json}],
                "memories": [
                    {{
                        "id": "m0",
                        "key": "k0",
                        "day": "{sunday}",
                        "text": "Memory for sunday.",
                        "source": {{
                            "kind": "briefing",
                            "uri": "sol://chronicle/{sunday}/talents/morning_briefing",
                            "briefing_day": "{sunday}",
                            "refs": []
                        }}
                    }}
                ]
            }}"#,
            end = solstone_core_time::day_key(date + jiff::Span::new().days(6))
        )
    }

    #[test]
    fn a_repair_clearing_its_ask_cannot_release_the_old_selection() {
        let root = TempDir::new().unwrap();
        let path = "reflections/weekly/20260308.json";
        let asks = "health/owner-asks.json";
        let saved = valid_week_json("20260308");
        write(root.path(), path, &saved);
        write(
            root.path(),
            asks,
            r#"{"version":1,"asks":{"a":{"day":"20260309","cause":"trash:op","week":{}}}}"#,
        );
        let view = WeekView::Calendar(jiff::civil::date(2026, 3, 7));
        let WeekJudgment::Page(mut old) = view.read(root.path()) else {
            panic!("stored selection")
        };
        write(
            root.path(),
            path,
            &saved.replace("Memory for sunday.", "Repaired."),
        );
        write(root.path(), asks, r#"{"version":1,"asks":{}}"#);
        assert!(hide_pending_pages(root.path(), &mut old));
        assert!(old.memories.is_empty());
        let WeekJudgment::Page(mut new) = view.read(root.path()) else {
            panic!("replacement")
        };
        assert!(!hide_pending_pages(root.path(), &mut new));
        assert_eq!(new.memories[0].text, "Repaired.");
    }

    #[test]
    fn pending_trash_or_an_unreadable_store_withholds_saved_text_until_a_successful_read() {
        let root = TempDir::new().unwrap();
        let saved = valid_week_json("20260308");
        write(root.path(), "reflections/weekly/20260308.json", &saved);
        let mut older: Value = serde_json::from_str(&valid_week_json("20260306")).unwrap();
        older["days"][0] = json!({"day":"20260306","state":"nothing_shared"});
        older["days"][2] = json!({"day":"20260308","state":"memory","memory_id":"m0"});
        older["memories"][0]["day"] = json!("20260308");
        older["memories"][0]["text"] = json!("Earlier copy.");
        write(
            root.path(),
            "reflections/weekly/20260306.json",
            &older.to_string(),
        );
        let now = crate::test_time::utc_at(2026, 3, 16, 12, 0, 0);
        let ctx = HomeContext::with_zone(root.path(), now, jiff::tz::TimeZone::UTC);
        let asks = "health/owner-asks.json";
        let omissions = "health/week-left-out.json";
        for (path, content, hidden) in [
            (
                asks,
                r#"{"version":1,"asks":{"a":{"day":"20260309","cause":"trash:op","week":{}}}}"#,
                true,
            ),
            (asks, "{", true),
            (asks, r#"{"version":1,"asks":{}}"#, false),
            (omissions, "{", true),
            (omissions, r#"{"version":1,"keys":[]}"#, false),
        ] {
            write(root.path(), path, content);
            let preview = card(&ctx);
            assert_eq!(preview["memory"].is_null(), hidden);
            assert_eq!(preview["empty"].is_string(), hidden);
            for view in [
                WeekView::Saved(jiff::civil::date(2026, 3, 8)),
                WeekView::Calendar(jiff::civil::date(2026, 3, 7)),
            ] {
                let model = view
                    .model(
                        root.path(),
                        jiff::civil::date(2026, 3, 16),
                        &|_| false,
                        ENGLISH,
                    )
                    .unwrap();
                assert_eq!(model["left_out_notice"].is_string(), hidden);
                assert_eq!(model["rows"].as_array().unwrap().is_empty(), hidden);
                assert_eq!(model.to_string().contains("Memory for sunday."), !hidden);
                assert!(!model.to_string().contains("Earlier copy."));
            }
            assert!(matches!(
                judge_page(root.path(), "20260308"),
                Ok(WeekJudgment::Page(_))
            ));
        }
        assert_eq!(
            fs::read_to_string(root.path().join("reflections/weekly/20260308.json")).unwrap(),
            saved
        );
    }

    #[test]
    fn page_from_temp_copy_of_fixture() {
        let root = TempDir::new().unwrap();
        let fixture_json =
            include_str!("../../../../tests/fixtures/journal/reflections/weekly/20260308.json");
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            fixture_json,
        );

        let model = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model["title"], "week of march 8");
        assert_eq!(model["intro"], "your week, a memory from each of 3 days.");
        assert_eq!(model["cells"].as_array().unwrap().len(), 7);
        assert_eq!(
            model["cells"][0]["accessible_name"],
            "sunday 8, a memory from this day"
        );
        assert_eq!(
            model["cells"][3]["accessible_name"],
            "wednesday 11, nothing in your journal"
        );

        assert_eq!(
            model["missing_line"],
            "nothing in your journal from wednesday, thursday, friday and saturday."
        );
        assert_eq!(model["rows"].as_array().unwrap().len(), 3);
    }

    /// The saved pages in these tests start on Sunday. Here the owner's weeks
    /// start on Monday, so none of them is also a calendar week.
    fn weeks_start_monday(root: &Path) {
        write(
            root,
            "config/journal.json",
            r#"{"identity":{"region":"ES"}}"#,
        );
    }

    #[test]
    fn a_saved_week_that_is_also_a_calendar_week_is_one_page() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &valid_week_json("20260308"),
        );
        let today = jiff::civil::date(2026, 3, 18);
        let start = jiff::civil::date(2026, 3, 8);
        let read = |view: WeekView| view.model(root.path(), today, &|_| false, ENGLISH).unwrap();
        write(
            root.path(),
            "config/journal.json",
            r#"{"identity":{"region":"US"}}"#,
        );
        let saved = read(WeekView::Saved(start));
        assert_eq!(saved["links"], json!([]));
        assert_eq!(saved["prev_href"], "/app/home/weeks/20260301");
        assert_eq!(saved["next_href"], "/app/home/weeks/20260315");
        assert_eq!(saved, read(WeekView::Calendar(start)));

        weeks_start_monday(root.path());
        let saved = read(WeekView::Saved(start));
        assert_eq!(saved["links"][0]["href"], "/app/home/weeks/20260311");
        assert!(saved["prev_href"].is_null() && saved["next_href"].is_null());
        let calendar = read(WeekView::Calendar(jiff::civil::date(2026, 3, 9)));
        assert_eq!(calendar["links"][0]["href"], "/app/home/week/20260308");
    }

    #[test]
    fn nav_skips_missing_and_md_only_and_respects_years() {
        let root = TempDir::new().unwrap();
        weeks_start_monday(root.path());
        let fixture_json =
            include_str!("../../../../tests/fixtures/journal/reflections/weekly/20260308.json");
        // Week A (20250914 Sunday), Week B (20260301 md only Sunday), Week C (20260308 json Sunday)
        write(
            root.path(),
            "reflections/weekly/20250914.json",
            &valid_week_json("20250914"),
        );
        write(root.path(), "reflections/weekly/20260301.md", "# Not json");
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            fixture_json,
        );

        let model_c = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model_c["prev_label"], "← week of september 14, 2025");
        assert_eq!(model_c["prev_href"], "/app/home/week/20250914");
        assert!(model_c["next_label"].is_null());

        let model_a = page_model(root.path(), "20250914", 2026, &|_| false).unwrap();
        assert_eq!(model_a["next_label"], "week of march 8 →");
        assert_eq!(model_a["next_href"], "/app/home/week/20260308");
        assert!(model_a["prev_label"].is_null());
    }

    #[test]
    fn missing_line_conjunctions() {
        assert_eq!(format_days_conjunction(&["sunday"], ENGLISH), "sunday");
        assert_eq!(
            format_days_conjunction(&["sunday", "monday"], ENGLISH),
            "sunday and monday"
        );
        assert_eq!(
            format_days_conjunction(&["sunday", "monday", "thursday", "saturday"], ENGLISH),
            "sunday, monday, thursday and saturday"
        );
    }

    #[test]
    fn missing_line_variants_and_all_nothing_shared() {
        let root = TempDir::new().unwrap();

        // 1 unreadable
        let mut days = (0..7)
            .map(|i| {
                let d = format!("202603{:02}", 8 + i);
                let state = if i == 1 {
                    "unreadable"
                } else {
                    "nothing_shared"
                };
                format!(r#"{{"day":"{d}","state":"{state}"}}"#)
            })
            .collect::<Vec<_>>()
            .join(",");
        let json1 = format!(
            r#"{{"version":1,"week":{{"start":"20260308","end":"20260314"}},"days":[{days}],"memories":[]}}"#
        );
        write(root.path(), "reflections/weekly/20260308.json", &json1);
        let m1 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(
            m1["missing_line"],
            "something from monday couldn't be read."
        );

        // 2 unreadable
        days = (0..7)
            .map(|i| {
                let d = format!("202603{:02}", 8 + i);
                let state = if i == 1 || i == 2 {
                    "unreadable"
                } else {
                    "nothing_shared"
                };
                format!(r#"{{"day":"{d}","state":"{state}"}}"#)
            })
            .collect::<Vec<_>>()
            .join(",");
        let json2 = format!(
            r#"{{"version":1,"week":{{"start":"20260308","end":"20260314"}},"days":[{days}],"memories":[]}}"#
        );
        write(root.path(), "reflections/weekly/20260308.json", &json2);
        let m2 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(
            m2["missing_line"],
            "something from monday and tuesday couldn't be read."
        );

        // 1 not ready ("wasn't")
        days = (0..7)
            .map(|i| {
                let d = format!("202603{:02}", 8 + i);
                let state = if i == 0 {
                    "not_ready"
                } else {
                    "nothing_shared"
                };
                format!(r#"{{"day":"{d}","state":"{state}"}}"#)
            })
            .collect::<Vec<_>>()
            .join(",");
        let json3 = format!(
            r#"{{"version":1,"week":{{"start":"20260308","end":"20260314"}},"days":[{days}],"memories":[]}}"#
        );
        write(root.path(), "reflections/weekly/20260308.json", &json3);
        let m3 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(m3["missing_line"], "sunday wasn't ready in time.");

        // 2 not ready ("weren't")
        days = (0..7)
            .map(|i| {
                let d = format!("202603{:02}", 8 + i);
                let state = if i == 0 || i == 1 {
                    "not_ready"
                } else {
                    "nothing_shared"
                };
                format!(r#"{{"day":"{d}","state":"{state}"}}"#)
            })
            .collect::<Vec<_>>()
            .join(",");
        let json4 = format!(
            r#"{{"version":1,"week":{{"start":"20260308","end":"20260314"}},"days":[{days}],"memories":[]}}"#
        );
        write(root.path(), "reflections/weekly/20260308.json", &json4);
        let m4 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(
            m4["missing_line"],
            "sunday and monday weren't ready in time."
        );

        // All nothing_shared -> missing_line is null
        days = (0..7)
            .map(|i| {
                let d = format!("202603{:02}", 8 + i);
                format!(r#"{{"day":"{d}","state":"nothing_shared"}}"#)
            })
            .collect::<Vec<_>>()
            .join(",");
        let json5 = format!(
            r#"{{"version":1,"week":{{"start":"20260308","end":"20260314"}},"days":[{days}],"memories":[]}}"#
        );
        write(root.path(), "reflections/weekly/20260308.json", &json5);
        let m5 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert!(m5["missing_line"].is_null());
        assert_eq!(m5["intro"], "nothing from this week is on this page.");
    }

    #[test]
    fn a_memory_from_every_day_names_no_days() {
        let root = TempDir::new().unwrap();
        let mut week: Value = serde_json::from_str(&valid_week_json("20260308")).unwrap();
        let memory = week["memories"][0].clone();
        week["memories"] = (0..7)
            .map(|i| {
                let day = format!("202603{:02}", 8 + i);
                let mut memory = memory.clone();
                memory["id"] = json!(format!("m{i}"));
                memory["key"] = json!(format!("k{i}"));
                memory["day"] = json!(day);
                memory["source"]["briefing_day"] = json!(day);
                memory["source"]["uri"] =
                    json!(format!("sol://chronicle/{day}/talents/morning_briefing"));
                memory
            })
            .collect();
        week["days"] = (0..7)
            .map(|i| json!({"day": format!("202603{:02}", 8 + i), "state": "memory", "memory_id": format!("m{i}")}))
            .collect();
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &week.to_string(),
        );

        let model = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model["intro"], "your week, a memory from each of 7 days.");
        assert!(model["missing_line"].is_null());
        for cell in model["cells"].as_array().unwrap() {
            let name = cell["accessible_name"].as_str().unwrap();
            assert!(name.ends_with(", a memory from this day"), "{name}");
        }
    }

    #[test]
    fn a_week_without_a_reflection_names_only_days_that_have_passed() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "facets/work/facet.json",
            r#"{"name":"work","title":"Work"}"#,
        );
        write(
            root.path(),
            "facets/work/activities/20260309.jsonl",
            r#"{"id":"a1","title":"Repair proposal","description":"Rowan proposed a repair.","source":"user"}"#,
        );
        let missing = |today: Date| {
            page_model_in(root.path(), "20260308", today, &|_| false, ENGLISH).unwrap()
                ["missing_line"]
                .clone()
        };
        assert_eq!(
            missing(jiff::civil::date(2026, 3, 11)),
            "no memory here from sunday and tuesday."
        );
        assert_eq!(
            missing(jiff::civil::date(2026, 4, 1)),
            "no memory here from sunday, tuesday, wednesday, thursday, friday and saturday."
        );
    }

    #[test]
    fn leave_out_overlay_and_undo_and_unreadable_behavior() {
        let root = TempDir::new().unwrap();
        let fixture_json =
            include_str!("../../../../tests/fixtures/journal/reflections/weekly/20260308.json");
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            fixture_json,
        );

        // Hide 1 memory key
        let mut keys = BTreeSet::new();
        keys.insert("b359922341f75193".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&keys)).unwrap(),
        );

        let model = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model["intro"], "your week, a memory from each of 2 days.");
        assert_eq!(model["rows"][0]["left_out"], true);
        assert!(model["rows"][0].get("text").is_none());
        assert_eq!(model["cells"][0]["state"], "not_on_page");
        assert_eq!(
            model["cells"][0]["accessible_name"],
            "sunday 8, in your journal, no memory on this page"
        );
        assert_eq!(
            model["missing_line"],
            "no memory here from sunday. nothing in your journal from wednesday, thursday, friday and saturday."
        );

        // All memories left out (N=0)
        keys.insert("83bb27460e2148f3".to_string());
        keys.insert("f85648d077c433ce".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&keys)).unwrap(),
        );
        let model_all_out = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(
            model_all_out["intro"],
            "nothing from this week is on this page."
        );

        // Leave only 1 memory shown (N=1)
        keys.remove("83bb27460e2148f3");
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&keys)).unwrap(),
        );
        let model_n1 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model_n1["intro"], "your week, a memory from one day.");

        // Unreadable left-out file
        write(root.path(), "health/week-left-out.json", "garbage bytes");
        let model_unreadable = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(
            model_unreadable["left_out_notice"],
            "your journal can't check what you left out. saved memories and quotes are hidden for now."
        );
        assert!(model_unreadable["rows"].as_array().unwrap().is_empty());
        assert!(model_unreadable["said"].is_null());

        // A later version's store: the key this version reads stays left out.
        write(
            root.path(),
            "health/week-left-out.json",
            r#"{"keys":["b359922341f75193",{"week":"20260315"}],"more":1}"#,
        );
        let model_later = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model_later["rows"][0]["left_out"], true);
        assert!(model_later["rows"][0].get("text").is_none());
        assert!(model_later["left_out_notice"].is_null());
        assert_eq!(model_later["cells"][0]["state"], "not_on_page");

        // Key-based matching: same key with new memory ID vs changed key
        let mut key_set = BTreeSet::new();
        key_set.insert("k_shared".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&key_set)).unwrap(),
        );

        // 1. Memory has k_shared with initial id m_initial -> left out
        let json_mem_1 = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m_initial"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m_initial",
                    "key": "k_shared",
                    "day": "20260308",
                    "text": "First generation.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
                }
            ]
        }"#;
        write(root.path(), "reflections/weekly/20260308.json", json_mem_1);
        let model_k1 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model_k1["rows"][0]["left_out"], true);

        // 2. Same key k_shared with new memory ID m_reprocessed -> still left out
        let json_mem_2 = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m_reprocessed"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m_reprocessed",
                    "key": "k_shared",
                    "day": "20260308",
                    "text": "Second generation.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
                }
            ]
        }"#;
        write(root.path(), "reflections/weekly/20260308.json", json_mem_2);
        let model_k2 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model_k2["rows"][0]["left_out"], true);

        // 3. Changed key k_different with same or new ID -> not left out
        let json_mem_3 = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m_reprocessed"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m_reprocessed",
                    "key": "k_different",
                    "day": "20260308",
                    "text": "Different memory.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
                }
            ]
        }"#;
        write(root.path(), "reflections/weekly/20260308.json", json_mem_3);
        let model_k3 = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model_k3["rows"][0]["left_out"], false);
    }

    #[test]
    fn card_states_and_schedule_day_and_engine_setting() {
        let root = TempDir::new().unwrap();
        let now = crate::test_time::utc_at(2026, 8, 14, 12, 0, 0);
        let ctx = HomeContext::with_zone(root.path(), now, jiff::tz::TimeZone::UTC);

        // 1. empty directory and no engine
        assert_eq!(card(&ctx)["state"], "first");
        assert_eq!(
            card(&ctx)["line"],
            "your first week comes once you choose where the thinking happens."
        );

        // 2. config engine set, schedule weekly_day = Mon
        write(
            root.path(),
            "config/journal.json",
            r#"{"providers":{"active":{"provider":"local"}}}"#,
        );
        write(
            root.path(),
            "config/schedules.json",
            r#"{"weekly_day":"Mon"}"#,
        );
        assert_eq!(card(&ctx)["state"], "first");
        assert_eq!(card(&ctx)["line"], "your first week comes on monday.");

        // 3. invalid week file (version 2)
        write(
            root.path(),
            "reflections/weekly/20260809.json",
            r#"{"version":2,"days":[],"memories":[]}"#,
        );
        assert_eq!(card(&ctx)["state"], "unreadable");
        assert_eq!(card(&ctx)["line"], "the week of august 9 couldn't be read.");

        // 4. good week file (Sunday 20260809)
        write(
            root.path(),
            "reflections/weekly/20260809.json",
            &valid_week_json("20260809"),
        );
        assert_eq!(card(&ctx)["state"], "week");
        assert_eq!(card(&ctx)["url"], "/app/home/week/20260809");
        assert_eq!(card(&ctx)["title"], "week of august 9");
        assert_eq!(card(&ctx)["memory"], "Memory for sunday.");
        assert_eq!(card(&ctx)["memory_day"], "sun 9");

        // 5. all memories left out
        let mut keys = BTreeSet::new();
        keys.insert("k0".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&keys)).unwrap(),
        );
        let card_all_out = card(&ctx);
        assert_eq!(card_all_out["state"], "week");
        assert!(card_all_out["memory"].is_null());
        assert_eq!(card_all_out["empty"], "nothing from this week is showing.");

        // 6. Pre-format .md only with engine set -> next week card
        let root2 = TempDir::new().unwrap();
        let ctx2 = HomeContext::with_zone(root2.path(), now, jiff::tz::TimeZone::UTC);
        write(
            root2.path(),
            "config/journal.json",
            r#"{"providers":{"active":{"provider":"local"}}}"#,
        );
        write(
            root2.path(),
            "config/schedules.json",
            r#"{"weekly_day":"Mon"}"#,
        );
        write(
            root2.path(),
            "reflections/weekly/20260810.md",
            "# pre-format",
        );
        let card_md = card(&ctx2);
        assert_eq!(card_md["state"], "first");
        assert_eq!(card_md["line"], "your next week comes on monday.");

        // 7. Pre-format .md only with no engine set -> next week engine line
        let root3 = TempDir::new().unwrap();
        let ctx3 = HomeContext::with_zone(root3.path(), now, jiff::tz::TimeZone::UTC);
        write(
            root3.path(),
            "reflections/weekly/20260810.md",
            "# pre-format",
        );
        let card_md_no_engine = card(&ctx3);
        assert_eq!(card_md_no_engine["state"], "first");
        assert_eq!(
            card_md_no_engine["line"],
            "your next week comes once you choose where the thinking happens."
        );

        // 8. Newer .md does not hide older trusted .json
        write(
            root3.path(),
            "reflections/weekly/20260809.json",
            &valid_week_json("20260809"),
        );
        write(
            root3.path(),
            "reflections/weekly/20260816.md",
            "# newer pre-format",
        );
        let card_older_json = card(&ctx3);
        assert_eq!(card_older_json["state"], "week");
        assert_eq!(card_older_json["url"], "/app/home/week/20260809");

        // 9. Card walks days order, not memories order
        let root4 = TempDir::new().unwrap();
        let ctx4 = HomeContext::with_zone(root4.path(), now, jiff::tz::TimeZone::UTC);
        let days_order_json = r#"{
            "version": 1,
            "week": {"start":"20260308","end":"20260314"},
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m_first_day"},
                {"day":"20260309","state":"memory","memory_id":"m_second_day"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m_second_day",
                    "key": "k_second",
                    "day": "20260309",
                    "text": "Second day memory text.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260309/talents/morning_briefing"}
                },
                {
                    "id": "m_first_day",
                    "key": "k_first",
                    "day": "20260308",
                    "text": "First day memory text.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
                }
            ]
        }"#;
        write(
            root4.path(),
            "reflections/weekly/20260308.json",
            days_order_json,
        );
        assert_eq!(card(&ctx4)["memory"], "First day memory text.");
    }

    #[test]
    fn stem_validation_protects_has_page_and_judge() {
        let root = TempDir::new().unwrap();
        for invalid in [
            "99999999",
            "..",
            "20260231",
            "not_a_day",
            "2026",
            "202608101",
        ] {
            assert!(!has_page(root.path(), invalid));
            assert_eq!(judge(root.path(), invalid), WeekJudgment::CouldntCheck);
        }
    }

    #[test]
    fn saved_bounds_follow_the_key_and_seven_dates() {
        let root = TempDir::new().unwrap();
        for (start, end) in [
            ("20261227", "20270102"),
            ("20261228", "20270103"),
            ("20270101", "20270107"),
            ("20270102", "20270108"),
        ] {
            let file = format!("reflections/weekly/{start}.json");
            let mut page: Value = serde_json::from_str(&valid_week_json(start)).unwrap();
            page.as_object_mut().unwrap().remove("week");
            write(root.path(), &file, &page.to_string());
            let WeekJudgment::Page(saved) = judge_page(root.path(), start).unwrap() else {
                panic!("missing page {start}");
            };
            assert_eq!(saved.start_day, start);
            assert_eq!(saved.end_day, end);
            for wrong in [json!({"start":end}), json!({"end":start})] {
                page["week"] = wrong;
                write(root.path(), &file, &page.to_string());
                assert_eq!(judge(root.path(), start), WeekJudgment::CouldntCheck);
            }
        }
    }

    #[test]
    fn calendar_keeps_one_selection_per_date_and_distinguishes_gaps() {
        let root = TempDir::new().unwrap();
        let view = |stem| calendar_week(root.path(), week_day(stem).unwrap());
        let save = |stem: &str, text: &str| {
            write(
                root.path(),
                &format!("reflections/weekly/{stem}.json"),
                text,
            )
        };
        let start = "20261228";
        assert_eq!(view(start), WeekJudgment::Absent);
        save("20261227", &valid_week_json("20261227"));
        let WeekJudgment::Page(part) = view(start) else {
            panic!()
        };
        assert_eq!(part.days.len(), 6);
        assert_eq!(part.days[0].state, "nothing_shared");
        assert!(part.memories.is_empty());
        assert!(part.unavailable_days.is_empty());

        let nav = checked_calendar_neighbors(root.path(), week_day(start).unwrap());
        assert_eq!(nav.previous.as_deref(), Some("20261221"));
        assert_eq!(nav.next, None);
        let interrupted = "reflections/weekly/20261228.md";
        write(root.path(), interrupted, "incomplete");
        assert_eq!(
            calendar_week_without_exact(root.path(), week_day(start).unwrap()),
            WeekJudgment::Page(part)
        );
        assert_eq!(judge(root.path(), start), WeekJudgment::CantShow);
        fs::remove_file(root.path().join(interrupted)).unwrap();

        save("20270103", "{");
        let WeekJudgment::Page(part) = view(start) else {
            panic!()
        };
        assert_eq!(part.days.len(), 6);
        assert_eq!(
            part.unavailable_days,
            BTreeSet::from(["20270103".to_owned()])
        );

        for key in ["20270101", "20270102"] {
            save(key, &valid_week_json(key).replace("k0", key));
        }
        let WeekJudgment::Page(week) = view(start) else {
            panic!()
        };
        assert_eq!(
            week.days.iter().map(|d| d.day.as_str()).collect::<Vec<_>>(),
            [
                "20261228", "20261229", "20261230", "20261231", "20270101", "20270102", "20270103"
            ]
        );
        assert_eq!(week.days[6].page_start, "20270102");
        assert!(week.unavailable_days.is_empty());
        assert_eq!(week.memories.len(), 2);
        assert_ne!(week.memories[0].id, week.memories[1].id);
        assert_eq!(week.memories[1].key, "20270102");
        assert_eq!(week.days[5].memory_id.as_ref(), Some(&week.memories[1].id));

        save(start, &valid_week_json(start));
        assert_eq!(view(start), judge(root.path(), start));
        assert_eq!(view("20261227"), judge(root.path(), "20261227"));
    }

    #[test]
    fn trust_cases_comprehensive() {
        let root = TempDir::new().unwrap();
        let sun = "20260308";
        // Missing non-Sunday stem is Absent when neither json nor md exists
        assert_eq!(judge(root.path(), "20260309"), WeekJudgment::Absent);

        // Saved starts are independent of the current calendar.
        write(
            root.path(),
            "reflections/weekly/20260309.json",
            &valid_week_json("20260309"),
        );
        assert!(has_page(root.path(), "20260309"));
        fs::remove_file(root.path().join("reflections/weekly/20260309.json")).unwrap();

        // Both json and md missing -> Absent
        assert_eq!(judge(root.path(), sun), WeekJudgment::Absent);

        // md only regular file -> CantShow
        write(
            root.path(),
            "reflections/weekly/20260308.md",
            "# Pre-format",
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CantShow);
        fs::remove_file(root.path().join("reflections/weekly/20260308.md")).unwrap();

        // md directory -> Absent
        fs::create_dir_all(root.path().join("reflections/weekly/20260308.md")).unwrap();
        assert_eq!(judge(root.path(), sun), WeekJudgment::Absent);
        fs::remove_dir(root.path().join("reflections/weekly/20260308.md")).unwrap();

        // md self-symlink (ELOOP) -> CouldntCheck
        #[cfg(unix)]
        {
            symlink(
                root.path().join("reflections/weekly/20260308.md"),
                root.path().join("reflections/weekly/20260308.md"),
            )
            .unwrap();
            assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);
            fs::remove_file(root.path().join("reflections/weekly/20260308.md")).unwrap();
        }

        // Bad JSON syntax -> CouldntCheck
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            "not json {",
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);

        // Missing version -> CouldntCheck
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            r#"{"days":[]}"#,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);

        // Version string "1" -> Untrusted
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            r#"{"version":"1","days":[]}"#,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::Untrusted);

        // Version integer 2 -> Untrusted
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            r#"{"version":2,"days":[]}"#,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::Untrusted);

        // Non-briefing source kind -> Untrusted
        let non_briefing_json = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m0"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m0",
                    "key": "k0",
                    "day": "20260308",
                    "text": "Text.",
                    "source": {"kind":"external","uri":"sol://other"}
                }
            ]
        }"#;
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            non_briefing_json,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::Untrusted);

        // 6 days -> CouldntCheck
        let six_days_json = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"nothing_shared"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"}
            ],
            "memories": []
        }"#;
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            six_days_json,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);

        // Unknown state -> CouldntCheck
        let unknown_state_json = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"unknown_state"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": []
        }"#;
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            unknown_state_json,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);

        // Shuffled days -> CouldntCheck
        let shuffled_days_json = r#"{
            "version": 1,
            "days": [
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260308","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": []
        }"#;
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            shuffled_days_json,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);

        // Memory day mismatch -> CouldntCheck
        let mismatch_day_json = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m0"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m0",
                    "key": "k0",
                    "day": "20260309",
                    "text": "Text.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260309/talents/morning_briefing"}
                }
            ]
        }"#;
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            mismatch_day_json,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);

        // Dangling memory ID -> CouldntCheck
        let dangling_id_json = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m_dangling"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": []
        }"#;
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            dangling_id_json,
        );
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);

        // Duplicate memory ID in memories array -> CouldntCheck
        let dup_id_json = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m0"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m0",
                    "key": "k0",
                    "day": "20260308",
                    "text": "Text.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
                },
                {
                    "id": "m0",
                    "key": "k1",
                    "day": "20260308",
                    "text": "Text 2.",
                    "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
                }
            ]
        }"#;
        write(root.path(), "reflections/weekly/20260308.json", dup_id_json);
        assert_eq!(judge(root.path(), sun), WeekJudgment::CouldntCheck);
    }

    fn activity_said(id: &str, key: &str, day: &str, quote: &str, uri: &str) -> String {
        format!(
            r#"{{"id":"{id}","key":"{key}","day":"{day}","quote":"{quote}","source":{{"kind":"activity","uri":"{uri}"}}}}"#
        )
    }

    fn week_with_said(said: &str) -> String {
        format!(
            r#"{{
                "version": 1,
                "days": [
                    {{"day":"20260308","state":"memory","memory_id":"m0"}},
                    {{"day":"20260309","state":"nothing_shared"}},
                    {{"day":"20260310","state":"nothing_shared"}},
                    {{"day":"20260311","state":"nothing_shared"}},
                    {{"day":"20260312","state":"nothing_shared"}},
                    {{"day":"20260313","state":"nothing_shared"}},
                    {{"day":"20260314","state":"nothing_shared"}}
                ],
                "memories": [{{
                    "id": "m0",
                    "key": "memory-key",
                    "day": "20260308",
                    "text": "A memory.",
                    "source": {{"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}}
                }}],
                "said": {said}
            }}"#
        )
    }

    #[test]
    fn page_reader_tells_a_read_failure_from_malformed_content_and_reads_build_time() {
        let root = TempDir::new().unwrap();
        let page = "reflections/weekly/20260308.json";
        assert_eq!(
            judge_page(root.path(), "20260308"),
            Ok(WeekJudgment::Absent)
        );
        write(root.path(), page, "{");
        assert_eq!(
            judge_page(root.path(), "20260308"),
            Ok(WeekJudgment::CouldntCheck)
        );
        fs::remove_file(root.path().join(page)).unwrap();
        fs::create_dir_all(root.path().join(page)).unwrap();
        assert_eq!(judge_page(root.path(), "20260308"), Err(WeekPageUnreadable));
        assert_eq!(judge(root.path(), "20260308"), WeekJudgment::CouldntCheck);
        fs::remove_dir(root.path().join(page)).unwrap();
        let undated = week_with_said("[]");
        assert_eq!(judged_page(root.path(), &undated).generated_at_ms, None);
        let dated = undated.replacen(
            "\"version\": 1,",
            "\"version\": 1, \"generated_at\": \"2026-03-15T11:00:00.250-07:00\",",
            1,
        );
        assert_eq!(
            judged_page(root.path(), &dated).generated_at_ms,
            Some(
                "2026-03-15T18:00:00.250Z"
                    .parse::<jiff::Timestamp>()
                    .unwrap()
                    .as_millisecond()
            )
        );
    }

    fn judged_page(root: &Path, body: &str) -> TrustedWeek {
        write(root, "reflections/weekly/20260308.json", body);
        match judge(root, "20260308") {
            WeekJudgment::Page(week) => week,
            other => panic!("expected a page, got {other:?}"),
        }
    }

    #[test]
    fn not_on_page_keeps_the_week_and_its_neighbors() {
        let root = TempDir::new().unwrap();
        let body = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"not_on_page","memory_id":"m-not-checked"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": []
        }"#;
        let week = judged_page(root.path(), body);
        assert_eq!(week.days[0].state, "not_on_page");
        assert_eq!(week.days[0].memory_id.as_deref(), Some("m-not-checked"));
        assert_eq!(week.said, Said::Entries(Vec::new()));
        assert!(has_page(root.path(), "20260308"));

        write(
            root.path(),
            "reflections/weekly/20260315.json",
            &valid_week_json("20260315"),
        );
        weeks_start_monday(root.path());
        let later = page_model(root.path(), "20260315", 2026, &|_| false).unwrap();
        assert_eq!(later["prev_href"], "/app/home/week/20260308");
        let model = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert!(model["said"].is_null());
    }

    #[test]
    fn said_shapes_stay_on_the_page() {
        let root = TempDir::new().unwrap();
        let valid = activity_said(
            "s-20260309-0",
            "said-key",
            "20260309",
            "I'll get you the deck",
            "sol://facets/work/activities/20260309#meeting_1",
        );
        let second = activity_said(
            "s-20260310-0",
            "said-key-2",
            "20260310",
            "let's go with blue then",
            "sol://facets/work/activities/20260310#meeting_1",
        );

        let missing = r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"nothing_shared"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": []
        }"#;
        assert_eq!(
            judged_page(root.path(), missing).said,
            Said::Entries(Vec::new())
        );

        let empty = judged_page(root.path(), &week_with_said("[]"));
        assert_eq!(empty.said, Said::Entries(Vec::new()));

        let skipped = format!(r#"[{{"source":{{"kind":"note"}},"id":1,"quote":""}},{valid}]"#);
        match judged_page(root.path(), &week_with_said(&skipped)).said {
            Said::Entries(entries) => {
                assert_eq!(entries.len(), 1);
                assert_eq!(entries[0].id, "s-20260309-0");
                assert_eq!(entries[0].key, "said-key");
                assert_eq!(entries[0].quote, "I'll get you the deck");
                assert_eq!(
                    entries[0].uri,
                    "sol://facets/work/activities/20260309#meeting_1"
                );
            }
            Said::Unreadable => panic!("unknown kind refused the list"),
        }

        for (additional, expected) in [
            ("", SaidEvidence::Legacy),
            (
                r#""speech_file":"20260309/mic/090000_300/audio.jsonl","sentence_id":1,"#,
                SaidEvidence::Sentence {
                    file: "20260309/mic/090000_300/audio.jsonl".into(),
                    sentence_id: 1,
                },
            ),
            (r#""speech_file":null,"#, SaidEvidence::Unreadable),
            (r#""sentence_id":"unknown","#, SaidEvidence::Unreadable),
        ] {
            let item = valid.replace(r#""source":{"#, &format!(r#""source":{{{additional}"#));
            let Said::Entries(entries) =
                judged_page(root.path(), &week_with_said(&format!("[{item}]"))).said
            else {
                panic!("supported week")
            };
            assert_eq!(entries[0].evidence, expected);
        }
        let same_id_as_skipped = format!(
            r#"[{{"id":"s-20260309-0","key":"said-key","source":{{"kind":"note"}}}},{valid}]"#
        );
        match judged_page(root.path(), &week_with_said(&same_id_as_skipped)).said {
            Said::Entries(entries) => assert_eq!(entries.len(), 1),
            Said::Unreadable => panic!("skipped kind counted as a duplicate"),
        }

        let no_hash = activity_said(
            "s-20260309-0",
            "said-key",
            "20260309",
            "I'll get you the deck",
            "sol://facets/work/activities/20260309",
        );
        assert_eq!(
            judged_page(root.path(), &week_with_said(&format!("[{no_hash}]"))).said,
            Said::Unreadable
        );

        let empty_id = activity_said(
            "",
            "said-key",
            "20260309",
            "I'll get you the deck",
            "sol://facets/work/activities/20260309#meeting_1",
        );
        assert_eq!(
            judged_page(root.path(), &week_with_said(&format!("[{empty_id}]"))).said,
            Said::Unreadable
        );

        let repeated_key = activity_said(
            "s-20260309-1",
            "said-key",
            "20260309",
            "a second quote",
            "sol://facets/work/activities/20260309#meeting_2",
        );
        assert_eq!(
            judged_page(
                root.path(),
                &week_with_said(&format!("[{valid},{repeated_key}]"))
            )
            .said,
            Said::Unreadable
        );

        let memory_key = activity_said(
            "s-20260309-0",
            "memory-key",
            "20260309",
            "I'll get you the deck",
            "sol://facets/work/activities/20260309#meeting_1",
        );
        assert_eq!(
            judged_page(root.path(), &week_with_said(&format!("[{memory_key}]"))).said,
            Said::Unreadable
        );

        assert_eq!(
            judged_page(root.path(), &week_with_said("null")).said,
            Said::Unreadable
        );
        let spaced = activity_said(
            "s-20260309-0",
            "said-key",
            "20260309",
            "  ",
            "sol://facets/work/activities/20260309#meeting_1",
        );
        match judged_page(root.path(), &week_with_said(&format!("[{spaced}]"))).said {
            Said::Entries(entries) => assert_eq!(entries[0].quote, "  "),
            Said::Unreadable => panic!("quote was trimmed"),
        }

        match judged_page(root.path(), &week_with_said(&format!("[{valid},{second}]"))).said {
            Said::Entries(entries) => {
                assert_eq!(entries[0].day, "20260309");
                assert_eq!(entries[1].day, "20260310");
            }
            Said::Unreadable => panic!("two valid quotes refused the week"),
        }
    }

    #[test]
    fn a_quote_from_an_activity_naming_no_stream_is_checked_in_the_stream_that_holds_it() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "entities/owner/entity.json",
            r#"{"id":"owner","type":"Person","name":"Ari","is_principal":true}"#,
        );
        // Two devices recorded the window; the line is in the named stream.
        for (dir, text) in [
            ("chronicle/20260309/090000_300", "Something else"),
            ("chronicle/20260309/mic/090000_300", "I'll get you the deck"),
        ] {
            write(
                root.path(),
                &format!("{dir}/audio.jsonl"),
                &json!({"start":"00:00:01","sentence_id":1,"speaker":1,"text":text}).to_string(),
            );
            write(
                root.path(),
                &format!("{dir}/talents/speaker_labels.json"),
                r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]}"#,
            );
        }
        write(
            root.path(),
            "facets/work/activities/20260309.jsonl",
            &json!({"id":"meeting_1","activity":"meeting","segments":["090000_300"]}).to_string(),
        );
        let said = format!(
            "[{}]",
            activity_said(
                "s-20260309-0",
                "said-key",
                "20260309",
                "I'll get you the deck",
                "sol://facets/work/activities/20260309#meeting_1"
            )
        );
        let days: Vec<_> = (8..15)
            .map(|d| json!({"day": format!("202603{d:02}"), "state": "nothing_shared"}))
            .collect();
        let body = format!(
            r#"{{"version":1,"days":{},"memories":[],"said":{said}}}"#,
            Value::from(days)
        );
        write(root.path(), "reflections/weekly/20260308.json", &body);
        let model = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(model["said"]["days"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn a_hidden_activity_takes_its_quote_off_the_page_and_the_card_until_it_is_shown() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "entities/owner/entity.json",
            r#"{"id":"owner","type":"Person","name":"Ari","is_principal":true}"#,
        );
        let dir = "chronicle/20260309/mic/090000_300";
        let quote = "I'll get you the deck";
        write(
            root.path(),
            &format!("{dir}/audio.jsonl"),
            &json!({"start":"00:00:01","sentence_id":1,"speaker":1,"text":quote}).to_string(),
        );
        write(
            root.path(),
            &format!("{dir}/talents/speaker_labels.json"),
            r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]}"#,
        );
        let days: Vec<_> = (8..15)
            .map(|d| json!({"day": format!("202603{d:02}"), "state": "nothing_shared"}))
            .collect();
        let said = activity_said(
            "s-20260309-0",
            "said-key",
            "20260309",
            quote,
            "sol://facets/work/activities/20260309#meeting_1",
        );
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &format!(
                r#"{{"version":1,"days":{},"memories":[],"said":[{said}]}}"#,
                Value::from(days)
            ),
        );
        let now = crate::test_time::utc_at(2026, 3, 16, 12, 0, 0);
        let ctx = HomeContext::with_zone(root.path(), now, jiff::tz::TimeZone::UTC);
        for hidden in [false, true, false] {
            write(
                root.path(),
                "facets/work/activities/20260309.jsonl",
                &json!({"id":"meeting_1","stream":"mic","segments":["090000_300"],
                    "hidden":hidden})
                .to_string(),
            );
            let page = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
            assert_eq!(page["said"].is_null(), hidden);
            let calendar = WeekView::Calendar(week_day("20260309").unwrap())
                .model(root.path(), ctx.local_date(), &|_| false, ENGLISH)
                .unwrap();
            assert_eq!(calendar["said"].is_null(), hidden);
            // The card says so when the week has nothing left to show.
            assert_eq!(card(&ctx)["empty"].is_null(), !hidden);
        }
        for store in ["health/owner-asks.json", "health/week-left-out.json"] {
            write(root.path(), store, "{");
            let calendar = WeekView::Calendar(week_day("20260309").unwrap())
                .model(root.path(), ctx.local_date(), &|_| false, ENGLISH)
                .unwrap();
            assert!(calendar["said"].is_null());
            assert!(!calendar.to_string().contains(quote));
            fs::remove_file(root.path().join(store)).unwrap();
            assert!(
                page_model(root.path(), "20260308", 2026, &|_| false).unwrap()["said"].is_object()
            );
        }
    }

    #[test]
    fn said_section_order_intro_and_card() {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "entities/owner/entity.json",
            r#"{"id":"owner","type":"Person","name":"Ari","is_principal":true}"#,
        );
        for (day, records) in [
            ("20260308", vec![("meeting_1", "090000_300", "q-sun")]),
            (
                "20260309",
                vec![("meeting_1", "090000_300", "I'll get you the deck")],
            ),
            (
                "20260310",
                vec![
                    ("meeting_1", "090000_300", "q-tue-a"),
                    ("meeting_2", "100000_300", "q-tue-b"),
                ],
            ),
            ("20260311", vec![("meeting_1", "090000_300", "q-wed")]),
        ] {
            let mut activities = Vec::new();
            for (id, segment, quote) in records {
                activities.push(json!({"id":id,"stream":"mic","segments":[segment]}).to_string());
                let dir = format!("chronicle/{day}/mic/{segment}");
                write(
                    root.path(),
                    &format!("{dir}/audio.jsonl"),
                    &json!({"start":"00:00:01","sentence_id":1,"speaker":1,"text":quote})
                        .to_string(),
                );
                write(
                    root.path(),
                    &format!("{dir}/talents/speaker_labels.json"),
                    r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]}"#,
                );
            }
            write(
                root.path(),
                &format!("facets/work/activities/{day}.jsonl"),
                &activities.join("\n"),
            );
        }
        let said = format!(
            "[{},{},{},{}]",
            activity_said(
                "s-20260310-0",
                "ka",
                "20260310",
                "q-tue-a",
                "sol://facets/work/activities/20260310#meeting_1"
            ),
            activity_said(
                "s-20260308-0",
                "kb",
                "20260308",
                "q-sun",
                "sol://facets/work/activities/20260308#meeting_1"
            ),
            activity_said(
                "s-20260310-1",
                "kc",
                "20260310",
                "q-tue-b",
                "sol://facets/work/activities/20260310#meeting_2"
            ),
            activity_said(
                "s-20260311-0",
                "kd",
                "20260311",
                "q-wed",
                "sol://facets/work/activities/20260311#meeting_1"
            ),
        );
        let days = r#"[
            {"day":"20260308","state":"nothing_shared"},
            {"day":"20260309","state":"nothing_shared"},
            {"day":"20260310","state":"nothing_shared"},
            {"day":"20260311","state":"nothing_shared"},
            {"day":"20260312","state":"nothing_shared"},
            {"day":"20260313","state":"nothing_shared"},
            {"day":"20260314","state":"nothing_shared"}
        ]"#;
        let body = format!(r#"{{"version":1,"days":{days},"memories":[],"said":{said}}}"#);
        write(root.path(), "reflections/weekly/20260308.json", &body);
        let open = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert!(open["said"].is_object());
        assert!(open["intro"].is_null());
        assert!(open["rows"].as_array().unwrap().is_empty());
        let groups = open["said"]["days"].as_array().unwrap();
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0]["day_label"], "tue 10");
        assert_eq!(groups[0]["rows"][0]["quote"], "q-tue-a");
        assert_eq!(groups[0]["rows"][0]["left_out"], false);
        assert!(
            groups[0]["rows"][0]["href"]
                .as_str()
                .unwrap()
                .starts_with("/source?ref=")
        );
        assert_eq!(groups[0]["rows"][1]["quote"], "q-tue-b");
        assert_eq!(groups[1]["day_label"], "sun 8");
        assert_eq!(groups[1]["rows"][0]["quote"], "q-sun");
        assert_eq!(groups[2]["rows"][0]["quote"], "q-wed");

        let mut keys = BTreeSet::new();
        keys.insert("kc".to_string());
        keys.insert("kd".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&keys)).unwrap(),
        );
        let partial = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert!(partial["intro"].is_null());
        let left_out_row = &partial["said"]["days"][0]["rows"][1];
        assert_eq!(left_out_row["left_out"], true);
        assert_eq!(left_out_row["key"], "kc");
        assert!(left_out_row.get("quote").is_none());
        assert_eq!(partial["said"]["days"][2]["rows"][0]["left_out"], true);
        assert_eq!(partial["said"]["days"][2]["rows"][0]["key"], "kd");
        assert!(partial["said"]["days"][2]["rows"][0].get("quote").is_none());

        keys.insert("ka".to_string());
        keys.insert("kb".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&keys)).unwrap(),
        );
        let none_showing = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(
            none_showing["intro"],
            "nothing from this week is on this page."
        );
        assert_eq!(none_showing["said"]["days"].as_array().unwrap().len(), 3);

        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &format!(r#"{{"version":1,"days":{days},"memories":[],"said":null}}"#),
        );
        fs::remove_file(root.path().join("health/week-left-out.json")).unwrap();
        let unreadable = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert_eq!(
            unreadable["intro"],
            "nothing from this week is on this page."
        );
        assert!(unreadable["said"].get("days").is_none());
        assert!(unreadable["said"].get("heading").is_none());
        assert!(unreadable["said"]["unreadable"].as_str().unwrap().len() > 1);

        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &format!(r#"{{"version":1,"days":{days},"memories":[]}}"#),
        );
        let absent = page_model(root.path(), "20260308", 2026, &|_| false).unwrap();
        assert!(absent["said"].is_null());

        let now = crate::test_time::utc_at(2026, 3, 16, 12, 0, 0);
        let quotes_only = format!(
            r#"{{"version":1,"days":{days},"memories":[],"said":[{}]}}"#,
            activity_said(
                "s-20260309-0",
                "said-key",
                "20260309",
                "I'll get you the deck",
                "sol://facets/work/activities/20260309#meeting_1"
            )
        );
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &quotes_only,
        );
        let ctx = HomeContext::with_zone(root.path(), now, jiff::tz::TimeZone::UTC);
        let card_quotes = card(&ctx);
        assert_eq!(card_quotes["state"], "week");
        assert!(card_quotes["memory"].is_null());
        assert!(card_quotes["empty"].is_null());

        let day_labels = "chronicle/20260309/mic/090000_300/talents/speaker_labels.json";
        write(
            root.path(),
            day_labels,
            r#"{"labels":[{"sentence_id":1,"candidate":"owner","confidence":"medium","method":"owner_centroid"}]}"#,
        );
        assert_eq!(card(&ctx)["empty"], "nothing from this week is showing.");
        assert!(page_model(root.path(), "20260308", 2026, &|_| false).unwrap()["said"].is_null());
        write(
            root.path(),
            day_labels,
            r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]}"#,
        );
        let mut hidden = BTreeSet::new();
        hidden.insert("said-key".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&hidden)).unwrap(),
        );
        let card_hidden = card(&ctx);
        assert!(card_hidden["memory"].is_null());
        assert_eq!(card_hidden["empty"], "nothing from this week is showing.");

        write(root.path(), "health/week-left-out.json", "garbage bytes");
        let card_unreadable = card(&ctx);
        assert!(card_unreadable["memory"].is_null());
        assert!(card_unreadable["empty"].is_string());
    }

    #[test]
    #[cfg(unix)]
    fn a_journal_that_cant_be_reached_is_not_one_without_weeks() {
        let place = TempDir::new().unwrap();
        let gone = place.path().join("not-here");
        assert!(matches!(weekly_dir_entries(&gone), WeeklyDirResult::Absent));
        let dangling = place.path().join("dangling");
        symlink(&gone, &dangling).unwrap();
        let read = weekly_dir_entries(&dangling);
        assert!(matches!(read, WeeklyDirResult::Unreadable), "{read:?}");
        assert!(matches!(
            newest_week_candidate(&dangling),
            WeeklyDirectoryCandidate::Unreadable
        ));
    }

    #[test]
    #[cfg(unix)]
    fn unix_symlink_escapes_refused() {
        let outside = TempDir::new().unwrap();
        let sentinel_file = outside.path().join("sentinel.json");
        let sentinel = "SENTINEL_WEEK_CONTENT_12345";
        fs::write(&sentinel_file, format!(r#"{{"sentinel":"{sentinel}"}}"#)).unwrap();

        let root = TempDir::new().unwrap();
        let weekly_dir = root.path().join("reflections/weekly");
        fs::create_dir_all(&weekly_dir).unwrap();

        // 1. A YYYYMMDD.json symlink to an outside file: CouldntCheck, and judgment does not contain outside sentinel
        let target_symlink = weekly_dir.join("20260308.json");
        symlink(&sentinel_file, &target_symlink).unwrap();
        let res = judge(root.path(), "20260308");
        assert_eq!(res, WeekJudgment::CouldntCheck);
        fs::remove_file(&target_symlink).unwrap();

        // 2. Leave-out path symlinked outside: LeftOut::Unreadable, sentinel not observed as keys
        let health_dir = root.path().join("health");
        fs::create_dir_all(&health_dir).unwrap();
        let outside_left_out = outside.path().join("outside_left_out.json");
        fs::write(
            &outside_left_out,
            r#"{"keys":["SENTINEL_LEFT_OUT_KEY_98765"]}"#,
        )
        .unwrap();
        symlink(&outside_left_out, health_dir.join("week-left-out.json")).unwrap();
        let left_out = read_left_out(root.path());
        assert_eq!(left_out, LeftOut::Unreadable);

        // 3. reflections or reflections/weekly symlinked outside: directory helper is Unreadable, not a list of outside week names
        let root_outside_reflections = TempDir::new().unwrap();
        let outside_reflections = outside.path().join("reflections_dir");
        fs::create_dir_all(outside_reflections.join("weekly")).unwrap();
        write(
            outside_reflections.as_path(),
            "weekly/20260308.json",
            &valid_week_json("20260308"),
        );
        symlink(
            &outside_reflections,
            root_outside_reflections.path().join("reflections"),
        )
        .unwrap();
        match weekly_dir_entries(root_outside_reflections.path()) {
            WeeklyDirResult::Unreadable => {}
            other => panic!("expected Unreadable for symlinked reflections, got {other:?}"),
        }

        let root_outside_weekly = TempDir::new().unwrap();
        fs::create_dir_all(root_outside_weekly.path().join("reflections")).unwrap();
        symlink(
            outside_reflections.join("weekly"),
            root_outside_weekly.path().join("reflections/weekly"),
        )
        .unwrap();
        match weekly_dir_entries(root_outside_weekly.path()) {
            WeeklyDirResult::Unreadable => {}
            other => panic!("expected Unreadable for symlinked weekly, got {other:?}"),
        }
    }

    #[test]
    fn navigation_skips_malformed_and_untrusted_and_handles_failures() {
        let root = TempDir::new().unwrap();
        let sun1 = "20260308";
        let sun2 = "20260315";
        let sun3 = "20260322";

        write(
            root.path(),
            &format!("reflections/weekly/{sun1}.json"),
            &valid_week_json(sun1),
        );
        write(
            root.path(),
            &format!("reflections/weekly/{sun2}.json"),
            &valid_week_json(sun2),
        );
        write(
            root.path(),
            &format!("reflections/weekly/{sun3}.json"),
            &valid_week_json(sun3),
        );

        // Malformed name (not 8 digits, not date)
        write(root.path(), "reflections/weekly/notadate.json", "{}");
        write(root.path(), "reflections/weekly/20260399.json", "{}");
        // Non-Sunday date
        write(
            root.path(),
            "reflections/weekly/20260310.json",
            &valid_week_json("20260310"),
        );
        // Untrusted week (version 2)
        write(
            root.path(),
            "reflections/weekly/20260329.json",
            r#"{"version":2,"days":[]}"#,
        );

        let nav = trusted_neighbors(root.path(), sun2);
        assert!(!nav.failed);
        assert_eq!(nav.previous.as_deref(), Some("20260310"));
        assert_eq!(nav.next.as_deref(), Some(sun3));

        // Missing weekly dir -> failed: true, neighbors None
        let empty_root = TempDir::new().unwrap();
        let nav_missing = trusted_neighbors(empty_root.path(), sun2);
        assert!(nav_missing.failed);
        assert_eq!(nav_missing.previous, None);
        assert_eq!(nav_missing.next, None);

        weeks_start_monday(root.path());
        // The nearest original starts on Tuesday.
        let model = page_model(root.path(), sun1, 2026, &|_| false).unwrap();
        assert!(model["prev_href"].is_null());
        assert_eq!(model["next_href"], "/app/home/week/20260310");
    }

    #[test]
    #[cfg(unix)]
    fn page_model_navigation_failure_leaves_links_null() {
        let sun = "20260308";
        let outside = TempDir::new().unwrap();
        let outside_reflections = outside.path().join("reflections");
        fs::create_dir_all(outside_reflections.join("weekly")).unwrap();
        write(
            outside.path(),
            &format!("reflections/weekly/{sun}.json"),
            &valid_week_json(sun),
        );

        let sym_root = TempDir::new().unwrap();
        symlink(&outside_reflections, sym_root.path().join("reflections")).unwrap();
        let nav_err = trusted_neighbors(sym_root.path(), sun);
        assert!(nav_err.failed);
        assert_eq!(nav_err.previous, None);
        assert_eq!(nav_err.next, None);
        assert!(
            matches!(
                page_model(sym_root.path(), sun, 2026, &|_| false),
                Err(WeekJudgment::CouldntCheck)
            ),
            "an outside weekly directory is not a page"
        );
    }

    fn exp_line(
        id: &str,
        facet: &str,
        day: &str,
        started_at: &str,
        title: &str,
        hidden: bool,
    ) -> String {
        json!({
            "id": id,
            "primary_facet": facet,
            "anchor_day": day,
            "started_at": started_at,
            "ended_at": started_at,
            "title": title,
            "summary": format!("Summary for {title}."),
            "hidden": hidden,
        })
        .to_string()
    }

    #[test]
    fn factual_week_probe_and_page_admission_matrix() {
        let today = jiff::civil::date(2026, 3, 20);
        let sun = "20260308";

        let empty = TempDir::new().unwrap();
        assert!(!has_factual_week_data(empty.path(), sun));
        assert_eq!(
            page_model_in(empty.path(), sun, today, &|_| false, ENGLISH),
            Err(WeekJudgment::Absent)
        );
        let non_dir = empty.path().join("not_a_dir");
        fs::write(&non_dir, "plain").unwrap();
        assert!(!has_factual_week_data(&non_dir, sun));

        // Malformed facet declarations leave enabled facets empty.
        let bad_decl = TempDir::new().unwrap();
        write(bad_decl.path(), "facets/work/facet.json", "{not json");
        write(
            bad_decl.path(),
            "facets/work/activities/20260309.jsonl",
            r#"{"id":"a1","title":"Unreachable"}"#,
        );
        assert!(!has_factual_week_data(bad_decl.path(), sun));
        assert_eq!(
            page_model_in(bad_decl.path(), sun, today, &|_| false, ENGLISH),
            Err(WeekJudgment::Absent)
        );

        // Inventory error defaults enabled facets to empty.
        #[cfg(unix)]
        {
            let outside = TempDir::new().unwrap();
            write(outside.path(), "work/facet.json", r#"{"title":"Work"}"#);
            write(
                outside.path(),
                "work/activities/20260309.jsonl",
                r#"{"id":"a1","title":"Escaped"}"#,
            );
            let bad_inv = TempDir::new().unwrap();
            std::os::unix::fs::symlink(outside.path(), bad_inv.path().join("facets")).unwrap();
            assert!(
                solstone_core_facets::observe_declared_facet_inventory(bad_inv.path()).is_err()
            );
            assert!(!has_factual_week_data(bad_inv.path(), sun));
            assert_eq!(
                page_model_in(bad_inv.path(), sun, today, &|_| false, ENGLISH),
                Err(WeekJudgment::Absent)
            );
        }

        // Experience-only qualifies; hidden-experience-only does not.
        for (hidden, expect_ok) in [(false, true), (true, false)] {
            let root = TempDir::new().unwrap();
            write(
                root.path(),
                "facets/work/facet.json",
                r##"{"title":"Studio","color":"#336699"}"##,
            );
            write(
                root.path(),
                "facets/work/experiences/20260309.jsonl",
                &exp_line(
                    "e1",
                    "work",
                    "20260309",
                    "2026-03-09T10:00:00",
                    "Walk",
                    hidden,
                ),
            );
            assert_eq!(has_factual_week_data(root.path(), sun), expect_ok);
            let res = page_model_in(root.path(), sun, today, &|_| false, ENGLISH);
            if expect_ok {
                let model = res.unwrap();
                assert!(model["rows"].as_array().unwrap().is_empty());
                assert_eq!(model["intro"], "your week, a memory from one day.");
                assert!(model["missing_line"].is_string());
                assert_eq!(
                    model["week_days"][0]["experiences"][0]["facet_title"],
                    "Studio"
                );
                assert_eq!(
                    model["week_days"][0]["experiences"][0]["facet_color"],
                    "#336699"
                );
            } else {
                assert_eq!(res, Err(WeekJudgment::Absent));
            }
        }

        // Normalized activity-only, ID-only, and no-ID rows vs blank-normalized rows.
        for (raw, expected_row, expected_day_id) in [
            (
                r#"{"id":"a1","activity":"morning_walk"}"#,
                Some("Morning Walk"),
                Some("a1"),
            ),
            (r#"{"id":"solo_id"}"#, Some("Solo Id"), Some("solo_id")),
            (
                r#"{"title":"Morning sketch"}"#,
                Some("Morning sketch"),
                None,
            ),
            (r#"{}"#, Some("untitled activity"), None),
            (r#"{"id":"a1","activity":"___"}"#, None, None),
            (r#"{"id":"___"}"#, None, None),
        ] {
            let root = TempDir::new().unwrap();
            write(root.path(), "facets/work/facet.json", r#"{"title":"Work"}"#);
            write(root.path(), "facets/work/activities/20260309.jsonl", raw);
            assert_eq!(
                has_factual_week_data(root.path(), sun),
                expected_row.is_some(),
                "{raw}"
            );
            let res = page_model_in(root.path(), sun, today, &|_| false, ENGLISH);
            if let Some(expected_text) = expected_row {
                let model = res.unwrap();
                assert_eq!(model["rows"][0]["text"], expected_text, "{raw}");
                let days = model["week_days"].as_array().unwrap();
                if let Some(id) = expected_day_id {
                    assert_eq!(days[0]["activities"][0]["id"], id, "{raw}");
                    assert_eq!(days[0]["activities"][0]["title"], expected_text, "{raw}");
                } else {
                    assert!(days.is_empty(), "{raw}");
                }
            } else {
                assert_eq!(res, Err(WeekJudgment::Absent), "{raw}");
            }
        }

        // Stored weeks skip probe admission: activity "___" falls back in week_days, id "___" drops.
        let stored = TempDir::new().unwrap();
        write(
            stored.path(),
            "reflections/weekly/20260308.json",
            &valid_week_json(sun),
        );
        write(
            stored.path(),
            "facets/work/facet.json",
            r#"{"title":"Work"}"#,
        );
        write(
            stored.path(),
            "facets/work/activities/20260309.jsonl",
            "{\"id\":\"a1\",\"activity\":\"___\"}\n{\"id\":\"___\"}\n",
        );
        let acts =
            page_model_in(stored.path(), sun, today, &|_| false, ENGLISH).unwrap()["week_days"][0]
                ["activities"]
                .clone();
        assert_eq!(acts.as_array().unwrap().len(), 1);
        assert_eq!(acts[0]["id"], "a1");
        assert_eq!(acts[0]["title"], "___");
    }

    #[test]
    fn factual_week_highlight_dedup_ranking_ties_and_blank_winner() {
        let today = jiff::civil::date(2026, 3, 20);
        let sun = "20260308";
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "facets/alpha/facet.json",
            r#"{"title":"Alpha"}"#,
        );
        write(root.path(), "facets/beta/facet.json", r#"{"title":"Beta"}"#);

        // Sun: same-facet & cross-facet later longer duplicates keep first per (stream, first_seg);
        // unsorted segments use first() for highlight dedup and min() for week_days time/order;
        // description wins in rows while title wins in week_days; reversed IDs lock id tie-break.
        write(
            root.path(),
            "facets/alpha/activities/20260308.jsonl",
            &[
                r#"{"id":"a_first","stream":"mic","title":"Short title","description":"Short desc","segments":["140000_0","090000_0"]}"#,
                r#"{"id":"z_dup","stream":"mic","title":"Same dup","description":"Same dup desc","segments":["140000_0","140500_0","141000_0"]}"#,
            ]
            .join("\n"),
        );
        write(
            root.path(),
            "facets/beta/activities/20260308.jsonl",
            r#"{"id":"a_dup","stream":"mic","title":"Cross dup","description":"Cross dup desc","segments":["140000_0","140500_0","141000_0","141500_0"]}"#,
        );
        // Mon: segmentless vs empty-first-segment same ID across facets stay distinct (beta wins
        // only when dedup_key includes facet); only-empty segments `["","",""]` stay excluded
        // despite longer segment count.
        write(
            root.path(),
            "facets/alpha/activities/20260309.jsonl",
            &[
                r#"{"id":"tie_id","title":"Alpha tie"}"#,
                r#"{"id":"empty_only","title":"Only empty seg","segments":["","",""]}"#,
            ]
            .join("\n"),
        );
        write(
            root.path(),
            "facets/beta/activities/20260309.jsonl",
            r#"{"id":"tie_id","title":"Beta tie","segments":["","090000_0"]}"#,
        );
        // Tue: equal segment count breaks by ID asc. Wed: full tie keeps earlier facet.
        write(
            root.path(),
            "facets/alpha/activities/20260310.jsonl",
            r#"{"id":"z_id","stream":"s1","title":"Alpha Z","segments":["080000_0"]}"#,
        );
        write(
            root.path(),
            "facets/beta/activities/20260310.jsonl",
            r#"{"id":"a_id","stream":"s2","title":"Beta A","segments":["090000_0"]}"#,
        );
        write(
            root.path(),
            "facets/alpha/activities/20260311.jsonl",
            r#"{"id":"same","title":"Alpha first"}"#,
        );
        write(
            root.path(),
            "facets/beta/activities/20260311.jsonl",
            r#"{"id":"same","title":"Beta second"}"#,
        );
        // Thu: blank longest ("___") beats shorter titled row and suppresses highlight.
        write(
            root.path(),
            "facets/alpha/activities/20260312.jsonl",
            "{\"id\":\"thu_short\",\"stream\":\"s1\",\"title\":\"Short Thu\",\"segments\":[\"080000_0\"]}\n{\"id\":\"thu_blank\",\"stream\":\"s2\",\"activity\":\"___\",\"segments\":[\"100000_0\",\"100500_0\"]}\n",
        );
        // Fri: blank row holds first (stream, first_seg) slot ahead of later titled duplicate.
        write(
            root.path(),
            "facets/alpha/activities/20260313.jsonl",
            "{\"id\":\"fri_blank\",\"stream\":\"mic\",\"activity\":\"___\",\"segments\":[\"110000_0\"]}\n{\"id\":\"fri_dup\",\"stream\":\"mic\",\"title\":\"Later dup\",\"segments\":[\"110000_0\",\"110500_0\"]}\n",
        );

        let model = page_model_in(root.path(), sun, today, &|_| false, ENGLISH).unwrap();
        let row_texts: Vec<&str> = model["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["text"].as_str().unwrap())
            .collect();
        assert_eq!(
            row_texts,
            vec!["Short desc", "Beta tie", "Beta A", "Alpha first"]
        );
        assert_eq!(model["intro"], format_week_intro_in(4, 0, ENGLISH).unwrap());
        assert_eq!(
            model["missing_line"],
            strings(
                ENGLISH,
                "journal.window.home.week.days.no.memory",
                [(
                    "days",
                    &format_days_conjunction(&["thursday", "friday", "saturday"], ENGLISH),
                )],
            )
        );

        let sun_acts = model["week_days"][0]["activities"].as_array().unwrap();
        assert_eq!(sun_acts.len(), 3);
        assert_eq!(
            (
                &sun_acts[0]["id"],
                &sun_acts[0]["title"],
                &sun_acts[0]["time"]
            ),
            (&json!("a_first"), &json!("Short title"), &json!("09:00"))
        );
        assert_eq!(
            (
                &sun_acts[1]["id"],
                &sun_acts[1]["facet"],
                &sun_acts[1]["time"]
            ),
            (&json!("a_dup"), &json!("beta"), &json!("14:00"))
        );
        assert_eq!(
            (
                &sun_acts[2]["id"],
                &sun_acts[2]["facet"],
                &sun_acts[2]["time"]
            ),
            (&json!("z_dup"), &json!("alpha"), &json!("14:00"))
        );
        let mon_acts = model["week_days"][1]["activities"].as_array().unwrap();
        assert_eq!(mon_acts.len(), 2);
        assert_eq!(
            (&mon_acts[0]["id"], &mon_acts[0]["facet"]),
            (&json!("tie_id"), &json!("alpha"))
        );
        assert_eq!(
            (&mon_acts[1]["id"], &mon_acts[1]["facet"]),
            (&json!("tie_id"), &json!("beta"))
        );
        assert_eq!(model["week_days"][4]["activities"][1]["title"], "___");
        assert_eq!(
            model["week_days"][5]["activities"]
                .as_array()
                .unwrap()
                .len(),
            2
        );

        // No-ID blank longest beating no-ID titled row passes probe but yields Absent.
        let no_id_blank = TempDir::new().unwrap();
        write(
            no_id_blank.path(),
            "facets/work/facet.json",
            r#"{"title":"Work"}"#,
        );
        write(
            no_id_blank.path(),
            "facets/work/activities/20260309.jsonl",
            "{\"stream\":\"s1\",\"title\":\"Short\",\"segments\":[\"090000_0\"]}\n{\"stream\":\"s2\",\"activity\":\"___\",\"segments\":[\"100000_0\",\"100500_0\"]}\n",
        );
        assert!(has_factual_week_data(no_id_blank.path(), sun));
        assert_eq!(
            page_model_in(no_id_blank.path(), sun, today, &|_| false, ENGLISH),
            Err(WeekJudgment::Absent)
        );
    }

    #[test]
    fn factual_week_day_list_hiding_damage_isolation_and_stored_week() {
        let today = jiff::civil::date(2026, 3, 20);
        let sun = "20260308";

        // Two facets (titled + blank-title slug fallback), (facet, id) dedup, earliest-seg ordering,
        // Strava hidden/open + non-Strava on hidden day, damaged JSONL salvage, same-(day, facet)
        // unreadable experience/activity isolation, vanished vs tombstoned vs traversal segments.
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "facets/alpha/facet.json",
            r##"{"title":"Studio","color":"#112233"}"##,
        );
        write(root.path(), "facets/beta/facet.json", r#"{"title":"   "}"#);
        write(
            root.path(),
            "facets/alpha/activities/20260308.jsonl",
            r#"{"id":"strava_open","stream":"import.strava","title":"Open run"}"#,
        );
        write(
            root.path(),
            "facets/alpha/activities/20260309.jsonl",
            &[
                "{damaged",
                r#"{"id":"strava_hid","stream":"import.strava","title":"Hidden run"}"#,
                r#"{"id":"dup","stream":"mic","title":"First","segments":["100000_0"]}"#,
                r#"{"id":"dup","stream":"mic","title":"Second","segments":["080000_0"]}"#,
                r#"{"id":"non_digit","title":"Bad time","segments":["abcd00_0"]}"#,
                r#"{"id":"no_seg","title":"Segmentless"}"#,
                r#"{"id":"tomb","stream":"mic","title":"Deleted","segments":["120000_0"]}"#,
                r#"{"id":"trav","stream":"../escape","title":"Bad stream","segments":["130000_0"]}"#,
            ]
            .join("\n"),
        );
        write(
            root.path(),
            "facets/beta/activities/20260309.jsonl",
            r#"{"id":"dup","stream":"mic","title":"Beta dup","segments":["100000_0"]}"#,
        );
        write(
            root.path(),
            "chronicle/20260309/mic/120000_0/tombstone.json",
            r#"{"deleted_at":1700000000000,"manifest":["audio.jsonl"]}"#,
        );
        // Same-(day, facet) isolation: unreadable experiences dir on 20260309 keeps activities;
        // unreadable activities dir on 20260310 keeps visible experiences (ordered across facets).
        fs::create_dir_all(root.path().join("facets/alpha/experiences/20260309.jsonl")).unwrap();
        fs::create_dir_all(root.path().join("facets/alpha/activities/20260310.jsonl")).unwrap();
        write(
            root.path(),
            "facets/alpha/experiences/20260310.jsonl",
            &exp_line(
                "e_late",
                "alpha",
                "20260310",
                "2026-03-10T15:00:00",
                "Late",
                false,
            ),
        );
        write(
            root.path(),
            "facets/beta/experiences/20260310.jsonl",
            &exp_line(
                "e_early",
                "beta",
                "20260310",
                "2026-03-10T09:00:00",
                "Early",
                false,
            ),
        );
        write(
            root.path(),
            "solstone/apps/body/hidden-days.json",
            r#"{"days":["20260309"]}"#,
        );

        let model = page_model_in(root.path(), sun, today, &|_| false, ENGLISH).unwrap();
        assert_eq!(model["rows"][0]["text"], "Open run");
        assert_eq!(model["rows"][1]["text"], "First");
        let mon_acts = model["week_days"][1]["activities"].as_array().unwrap();
        let mon_ids: Vec<(&str, &str, &str)> = mon_acts
            .iter()
            .map(|a| {
                (
                    a["facet"].as_str().unwrap(),
                    a["id"].as_str().unwrap(),
                    a["time"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            mon_ids,
            vec![
                ("alpha", "no_seg", ""),
                ("alpha", "dup", "10:00"),
                ("beta", "dup", "10:00"),
                ("alpha", "non_digit", ""),
            ]
        );
        assert_eq!(mon_acts[1]["facet_title"], "Studio");
        assert_eq!(mon_acts[1]["facet_color"], "#112233");
        assert_eq!(mon_acts[2]["facet_title"], "beta");
        assert_eq!(mon_acts[2]["facet_color"], "");
        let tue_exps = model["week_days"][2]["experiences"].as_array().unwrap();
        assert_eq!(
            (&tue_exps[0]["id"], &tue_exps[1]["id"]),
            (&json!("e_early"), &json!("e_late"))
        );

        // Partly (unknown day) and Unreadable hidden-days stores omit Strava.
        for store in [r#"{"days":["20260312"],"more":1}"#, "not json"] {
            let s = TempDir::new().unwrap();
            write(s.path(), "facets/work/facet.json", r#"{"title":"Work"}"#);
            write(
                s.path(),
                "facets/work/activities/20260308.jsonl",
                r#"{"id":"s1","stream":"import.strava","title":"Run"}"#,
            );
            write(s.path(), "solstone/apps/body/hidden-days.json", store);
            assert!(!has_factual_week_data(s.path(), sun), "{store}");
            assert_eq!(
                page_model_in(s.path(), sun, today, &|_| false, ENGLISH),
                Err(WeekJudgment::Absent)
            );
        }

        // Stored week preserves navigation, live quote proof, and leave-outs alongside week_days.
        let stored = TempDir::new().unwrap();
        write(
            stored.path(),
            "entities/owner/entity.json",
            r#"{"id":"owner","type":"Person","name":"Ari","is_principal":true}"#,
        );
        write(
            stored.path(),
            "facets/work/facet.json",
            r##"{"title":"Work","color":"#224466"}"##,
        );
        write(
            stored.path(),
            "chronicle/20260309/mic/090000_300/audio.jsonl",
            r#"{"start":"00:00:01","sentence_id":1,"speaker":1,"text":"I'll send the notes"}"#,
        );
        write(
            stored.path(),
            "chronicle/20260309/mic/090000_300/talents/speaker_labels.json",
            r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]}"#,
        );
        write(
            stored.path(),
            "facets/work/activities/20260309.jsonl",
            r#"{"id":"meeting_1","stream":"mic","title":"Design sync","segments":["090000_300"]}"#,
        );
        write(
            stored.path(),
            "facets/work/experiences/20260309.jsonl",
            &exp_line(
                "exp_1",
                "work",
                "20260309",
                "2026-03-09T09:00:00",
                "Sync",
                false,
            ),
        );
        write(
            stored.path(),
            "reflections/weekly/20260301.json",
            &valid_week_json("20260301"),
        );
        write(
            stored.path(),
            "reflections/weekly/20260315.json",
            &valid_week_json("20260315"),
        );
        let said = format!(
            "[{}]",
            activity_said(
                "s-1",
                "said-k",
                "20260309",
                "I'll send the notes",
                "sol://facets/work/activities/20260309#meeting_1"
            )
        );
        write(
            stored.path(),
            "reflections/weekly/20260308.json",
            &week_with_said(&said),
        );
        let mut hidden = BTreeSet::new();
        hidden.insert("memory-key".to_string());
        write(
            stored.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&hidden)).unwrap(),
        );

        weeks_start_monday(stored.path());
        let m = page_model(stored.path(), sun, 2026, &|_| false).unwrap();
        assert_eq!(
            (&m["prev_href"], &m["next_href"]),
            (
                &json!("/app/home/week/20260301"),
                &json!("/app/home/week/20260315")
            )
        );
        assert_eq!(m["rows"][0]["left_out"], true);
        assert_eq!(
            m["said"]["days"][0]["rows"][0]["quote"],
            "I'll send the notes"
        );
        assert_eq!(m["week_days"][0]["experiences"][0]["id"], "exp_1");
        assert_eq!(m["week_days"][0]["activities"][0]["id"], "meeting_1");
    }

    #[test]
    fn week_card_leads_with_richest_displayable_live_experience_and_respects_as_of_and_left_out() {
        let root = TempDir::new().unwrap();
        let sunday = "20260308";
        write(
            root.path(),
            "facets/personal/facet.json",
            r#"{"title":"Personal"}"#,
        );
        write(
            root.path(),
            "facets/muted/facet.json",
            r#"{"title":"Muted","muted":true}"#,
        );
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &json!({
                "version": 1,
                "week": {"start": sunday, "end": "20260314"},
                "generated_at": "2026-03-15T10:00:00Z",
                "days": (0..7).map(|i| {
                    let d = format!("202603{:02}", 8 + i);
                    if i == 0 {
                        json!({"day": d, "state": "memory", "memory_id": "m0"})
                    } else {
                        json!({"day": d, "state": "nothing_shared"})
                    }
                }).collect::<Vec<_>>(),
                "memories": [{
                    "id": "m0",
                    "key": "k0",
                    "day": sunday,
                    "text": "Fixed a settings file on Sunday.",
                    "source": {
                        "kind": "briefing",
                        "uri": "sol://chronicle/20260308/talents/morning_briefing",
                        "briefing_day": sunday,
                        "refs": []
                    }
                }]
            })
            .to_string(),
        );
        // Seed a hidden experience, a blank experience, a muted experience,
        // a small experience, a richer experience, and a future-created experience.
        write(
            root.path(),
            "facets/personal/experiences/20260310.jsonl",
            &[
                json!({
                    "id": "exp_hidden",
                    "primary_facet": "personal",
                    "anchor_day": "20260310",
                    "started_at": "2026-03-10T09:00:00",
                    "ended_at": "2026-03-10T12:00:00",
                    "hidden": true,
                    "title": "Hidden marathon",
                    "summary": "Should never lead.",
                    "activities": [{"day":"20260310","stream":"s","id":"a1"},{"day":"20260310","stream":"s","id":"a2"},{"day":"20260310","stream":"s","id":"a3"}],
                })
                .to_string(),
                json!({
                    "id": "exp_blank",
                    "primary_facet": "personal",
                    "anchor_day": "20260310",
                    "started_at": "2026-03-10T13:00:00",
                    "ended_at": "2026-03-10T17:00:00",
                    "hidden": false,
                    "title": "  ",
                    "summary": "",
                    "activities": [{"day":"20260310","stream":"s","id":"b1"},{"day":"20260310","stream":"s","id":"b2"},{"day":"20260310","stream":"s","id":"b3"}],
                })
                .to_string(),
                json!({
                    "id": "exp_small",
                    "primary_facet": "personal",
                    "anchor_day": "20260310",
                    "started_at": "2026-03-10T18:00:00",
                    "ended_at": "2026-03-10T18:30:00",
                    "hidden": false,
                    "title": "Quick coffee",
                    "summary": "Brief chat.",
                    "created_at": "2026-03-11T08:00:00Z",
                    "activities": [{"day":"20260310","stream":"s","id":"c1"}],
                })
                .to_string(),
            ]
            .join("\n"),
        );
        write(
            root.path(),
            "facets/personal/experiences/20260312.jsonl",
            &json!({
                "id": "exp_rich",
                "primary_facet": "personal",
                "anchor_day": "20260312",
                "started_at": "2026-03-12T17:00:00",
                "ended_at": "2026-03-12T20:00:00",
                "hidden": false,
                "title": "Family dinner",
                "summary": "Cooked together and caught up.",
                "created_at": "2026-03-16T08:00:00Z",
                "activities": [{"day":"20260312","stream":"s","id":"d1"},{"day":"20260312","stream":"s","id":"d2"}],
            })
            .to_string(),
        );
        write(
            root.path(),
            "facets/muted/experiences/20260312.jsonl",
            &json!({
                "id": "exp_muted",
                "primary_facet": "muted",
                "anchor_day": "20260312",
                "started_at": "2026-03-12T10:00:00",
                "ended_at": "2026-03-12T16:00:00",
                "hidden": false,
                "title": "Muted giant",
                "summary": "Must not appear.",
                "activities": [{"day":"20260312","stream":"s","id":"m1"},{"day":"20260312","stream":"s","id":"m2"},{"day":"20260312","stream":"s","id":"m3"}],
            })
            .to_string(),
        );

        let now_live = Timestamp::from_second(1773700000).unwrap(); // 2026-03-16T22:26:40Z
        let ctx_live = HomeContext::new(root.path(), now_live);
        let live_card = card(&ctx_live);
        assert_eq!(live_card["state"], "week");
        assert_eq!(
            live_card["memory"],
            "**Family dinner**\n\nCooked together and caught up."
        );
        assert_eq!(live_card["memory_day"], "thu 12");
        assert!(live_card["empty"].is_null());

        // Historical replay before exp_rich's created_at (2026-03-16T08:00:00Z) picks exp_small instead.
        let now_earlier = Timestamp::from_second(1773580800).unwrap(); // 2026-03-15T13:20:00Z
        let ctx_earlier = HomeContext::new(root.path(), now_earlier);
        let historical_card = card_at(&ctx_earlier);
        assert_eq!(historical_card["memory"], "**Quick coffee**\n\nBrief chat.");
        assert_eq!(historical_card["memory_day"], "tue 10");

        // Unreadable week-left-out does NOT block a live experience on week_card...
        write(root.path(), "health/week-left-out.json", "{not json");
        let card_with_unreadable_left_out = card(&ctx_live);
        assert_eq!(
            card_with_unreadable_left_out["memory"],
            "**Family dinner**\n\nCooked together and caught up."
        );

        // ...but once experiences are gone, summary-only fallback fails closed on LeftOut::Unreadable.
        fs::remove_dir_all(root.path().join("facets")).unwrap();
        let summary_only_unreadable = card(&ctx_live);
        assert!(summary_only_unreadable["memory"].is_null());
        assert!(summary_only_unreadable["empty"].is_string());
    }

    #[test]
    fn regrouping_keeps_experiences_and_fills_only_uncovered_highlights() {
        let root = TempDir::new().unwrap();
        write(root.path(), "facets/work/facet.json", r#"{"title":"Work"}"#);
        write(
            root.path(),
            "reflections/weekly/20261227.json",
            &valid_week_json("20261227"),
        );
        write(
            root.path(),
            "facets/work/experiences/20270102.jsonl",
            &exp_line(
                "exp",
                "work",
                "20270102",
                "2027-01-02T10:00:00",
                "Saturday walk",
                false,
            ),
        );
        for day in ["20261231", "20270103"] {
            write(
                root.path(),
                &format!("facets/work/activities/{day}.jsonl"),
                r#"{"id":"act","title":"A walk","source":"user"}"#,
            );
        }
        let page = page_model(root.path(), "20261227", 2027, &|_| false).unwrap();
        let calendar = WeekView::Calendar(week_day("20261228").unwrap())
            .model(
                root.path(),
                week_day("20270105").unwrap(),
                &|_| false,
                ENGLISH,
            )
            .unwrap();
        let exp = &calendar["week_days"][1]["experiences"][0];
        assert_eq!(exp["id"], "exp");
        assert_eq!(exp["href"], page["week_days"][1]["experiences"][0]["href"]);
        assert_eq!(calendar["rows"].as_array().unwrap().len(), 1);
        assert_eq!(calendar["rows"][0]["day"], "20270103");
        assert!(calendar["rows"][0]["key"].is_null());
    }

    #[test]
    fn mixed_week_page_suppresses_experience_day_summaries_preserves_unreadable_and_marks_cells() {
        let root = TempDir::new().unwrap();
        let sunday = "20260308";
        write(
            root.path(),
            "facets/personal/facet.json",
            r#"{"title":"Personal"}"#,
        );
        // Day A (Sun 08): displayable experience + legacy left-out briefing memory -> suppress undo stub, cell="memory".
        // Day B (Mon 09): displayable experience + shown briefing memory -> suppress summary row, cell="memory".
        // Day C (Tue 10): NO experience + shown briefing memory -> keep summary row with day="20260310", cell="memory".
        // Day D (Wed 11): displayable experience + stored state="unreadable" -> suppress summary, PRESERVE cell="unreadable"!
        write(
            root.path(),
            "facets/personal/experiences/20260308.jsonl",
            &exp_line(
                "exp_sun",
                "personal",
                "20260308",
                "2026-03-08T10:00:00",
                "Sunday walk",
                false,
            ),
        );
        write(
            root.path(),
            "facets/personal/experiences/20260309.jsonl",
            &exp_line(
                "exp_mon",
                "personal",
                "20260309",
                "2026-03-09T10:00:00",
                "Monday lunch",
                false,
            ),
        );
        write(
            root.path(),
            "facets/personal/experiences/20260311.jsonl",
            &exp_line(
                "exp_wed",
                "personal",
                "20260311",
                "2026-03-11T10:00:00",
                "Wednesday hike",
                false,
            ),
        );
        write(
            root.path(),
            "reflections/weekly/20260308.json",
            &json!({
                "version": 1,
                "week": {"start": sunday, "end": "20260314"},
                "days": [
                    {"day": "20260308", "state": "memory", "memory_id": "m0"},
                    {"day": "20260309", "state": "memory", "memory_id": "m1"},
                    {"day": "20260310", "state": "memory", "memory_id": "m2"},
                    {"day": "20260311", "state": "unreadable", "memory_id": null},
                    {"day": "20260312", "state": "nothing_shared", "memory_id": null},
                    {"day": "20260313", "state": "nothing_shared", "memory_id": null},
                    {"day": "20260314", "state": "nothing_shared", "memory_id": null}
                ],
                "memories": [
                    {
                        "id": "m0", "key": "k0", "day": "20260308",
                        "text": "Legacy left-out Sunday summary.",
                        "source": {"kind": "briefing", "uri": "sol://chronicle/20260308/talents/morning_briefing", "briefing_day": "20260308", "refs": []}
                    },
                    {
                        "id": "m1", "key": "k1", "day": "20260309",
                        "text": "Legacy shown Monday summary.",
                        "source": {"kind": "briefing", "uri": "sol://chronicle/20260309/talents/morning_briefing", "briefing_day": "20260309", "refs": []}
                    },
                    {
                        "id": "m2", "key": "k2", "day": "20260310",
                        "text": "Tuesday summary without experiences.",
                        "source": {"kind": "briefing", "uri": "sol://chronicle/20260310/talents/morning_briefing", "briefing_day": "20260310", "refs": []}
                    }
                ]
            })
            .to_string(),
        );
        let mut hidden = BTreeSet::new();
        hidden.insert("k0".to_string());
        write(
            root.path(),
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&hidden)).unwrap(),
        );

        let model = page_model(root.path(), sunday, 2026, &|_| false).unwrap();
        let rows = model["rows"].as_array().unwrap();
        assert_eq!(
            rows.len(),
            1,
            "only experience-less Tuesday stays in rows: {rows:?}"
        );
        assert_eq!(rows[0]["day"], "20260310");
        assert_eq!(rows[0]["text"], "Tuesday summary without experiences.");

        let cells = model["cells"].as_array().unwrap();
        assert_eq!(cells[0]["state"], "memory", "Sun experience covers day");
        assert_eq!(cells[1]["state"], "memory", "Mon experience covers day");
        assert_eq!(cells[2]["state"], "memory", "Tue summary covers day");
        assert_eq!(
            cells[3]["state"], "unreadable",
            "Wed unreadable state must not be masked"
        );
        assert_eq!(model["intro"], "your week, a memory from each of 3 days.");
    }

    #[test]
    fn factual_week_suppresses_highlight_rows_on_experience_days() {
        let root = TempDir::new().unwrap();
        let sunday = "20260308";
        write(
            root.path(),
            "facets/personal/facet.json",
            r#"{"title":"Personal"}"#,
        );
        // Sun 08 has an experience + an activity; Mon 09 has only an activity.
        write(
            root.path(),
            "facets/personal/experiences/20260308.jsonl",
            &exp_line(
                "exp_sun",
                "personal",
                "20260308",
                "2026-03-08T10:00:00",
                "Park picnic",
                false,
            ),
        );
        write(
            root.path(),
            "facets/personal/activities/20260308.jsonl",
            r#"{"id":"a_sun","title":"Walk","description":"Walked in the park"}"#,
        );
        write(
            root.path(),
            "facets/personal/activities/20260309.jsonl",
            r#"{"id":"a_mon","title":"Dentist","description":"Routine cleaning"}"#,
        );

        let model = page_model(root.path(), sunday, 2026, &|_| false).unwrap();
        let rows = model["rows"].as_array().unwrap();
        assert_eq!(
            rows.len(),
            1,
            "Sun experience suppresses highlight row: {rows:?}"
        );
        assert_eq!(rows[0]["day"], "20260309");
        assert_eq!(rows[0]["text"], "Routine cleaning");
        assert_eq!(model["intro"], "your week, a memory from each of 2 days.");
    }

    #[test]
    fn uncomposed_experience_is_omitted_from_week_days_and_factual_admission() {
        let sunday = "20260308";
        let today = jiff::civil::date(2026, 3, 16);
        let blank_exp = json!({
            "id": "exp_blank",
            "primary_facet": "personal",
            "anchor_day": "20260308",
            "started_at": "2026-03-08T09:00:00",
            "ended_at": "2026-03-08T10:00:00",
            "hidden": false,
            "title": "   ",
            "summary": "",
        })
        .to_string();

        // 1. Factual week with only an uncomposed experience is absent in both probe and page.
        let factual = TempDir::new().unwrap();
        write(
            factual.path(),
            "facets/personal/facet.json",
            r#"{"title":"Personal"}"#,
        );
        write(
            factual.path(),
            "facets/personal/experiences/20260308.jsonl",
            &blank_exp,
        );
        assert!(!has_factual_week_data(factual.path(), sunday));
        assert_eq!(
            page_model_in(factual.path(), sunday, today, &|_| false, ENGLISH),
            Err(WeekJudgment::Absent)
        );

        // 2. Stored week with an uncomposed experience on Sun + summary on Sun + displayable
        //    experience on Mon omits the blank experience so Sun's summary renders once inline.
        let stored = TempDir::new().unwrap();
        write(
            stored.path(),
            "facets/personal/facet.json",
            r#"{"title":"Personal"}"#,
        );
        write(
            stored.path(),
            "facets/personal/experiences/20260308.jsonl",
            &blank_exp,
        );
        write(
            stored.path(),
            "facets/personal/experiences/20260309.jsonl",
            &exp_line(
                "exp_mon",
                "personal",
                "20260309",
                "2026-03-09T11:00:00",
                "Monday walk",
                false,
            ),
        );
        write(
            stored.path(),
            "reflections/weekly/20260308.json",
            &json!({
                "version": 1,
                "week": {"start": sunday, "end": "20260314"},
                "days": [
                    {"day": "20260308", "state": "memory", "memory_id": "m0"},
                    {"day": "20260309", "state": "not_on_page", "memory_id": null},
                    {"day": "20260310", "state": "nothing_shared", "memory_id": null},
                    {"day": "20260311", "state": "nothing_shared", "memory_id": null},
                    {"day": "20260312", "state": "nothing_shared", "memory_id": null},
                    {"day": "20260313", "state": "nothing_shared", "memory_id": null},
                    {"day": "20260314", "state": "nothing_shared", "memory_id": null}
                ],
                "memories": [{
                    "id": "m0",
                    "key": "k0",
                    "day": "20260308",
                    "text": "Sunday fallback summary.",
                    "source": {
                        "kind": "briefing",
                        "uri": "sol://chronicle/20260308/talents/morning_briefing",
                        "briefing_day": "20260308",
                        "refs": []
                    }
                }]
            })
            .to_string(),
        );

        let model = page_model(stored.path(), sunday, 2026, &|_| false).unwrap();
        let week_days = model["week_days"].as_array().unwrap();
        assert_eq!(week_days.len(), 1);
        assert_eq!(week_days[0]["day"], "20260309");
        let rows = model["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["day"], "20260308");
        assert_eq!(rows[0]["text"], "Sunday fallback summary.");
    }
}
