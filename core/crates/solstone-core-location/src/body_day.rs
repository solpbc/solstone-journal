// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The day's body document: `chronicle/<day>/body.md`, for search.
//!
//! It says what was recorded that day and by what, including held numeric
//! values or bounds for readings, non-overlapping totals for counts and
//! covered durations for sleep stages, so search finds the day by what a
//! person would type. Dated documents without values (such as Oura's daily
//! assessments) remain named only, and nothing is averaged, trended or judged.
//! It sits here because it shares location's whole lifecycle: rebuilt
//! deterministically from the segments that survive, in the same maintenance
//! pass and under the same owned-frame I/O. `chronicle/<day>/health/body.json`
//! records which state it was built from.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use solstone_core_format::chunker::format_markdown;
use solstone_core_format::content::body_hidden_days::{HiddenDays, RowDays, read_hidden_days};
use solstone_core_format::content::body_records::{
    BODY_RECORD_STREAMS, BODY_RECORDS_FILE, BodyRow, RowKind, decode_rows, is_womens_health_row,
    one_copy_per_row, parse_source_time, source_words, user_entered,
};
use solstone_core_format::stored_markdown::{
    Document, Message, TextList,
    body_day::{Copy, TallyKind},
};
use solstone_core_journal_io::{HealthMarkerKind, day_dirs, is_not_there};

use crate::projection::{
    ProjectionError, StreamTokenCache, UNREAD, Waiting, can_replace, marker_token, tells_of_change,
    write_over,
};

pub const BODY_DOCUMENT: &str = "body.md";
const BUILD_RECORD: &str = "body.json";
const RECORD_VERSION: u32 = 1;
/// Bumped whenever the document's wording changes, so each day is rewritten once.
/// Changing which records are women's health must bump it too: a day's record
/// says which entries are left without them, and search believes it.
const DOCUMENT_VERSION: u32 = 3;

fn document_path(journal: &Path, day: &str) -> PathBuf {
    journal.join("chronicle").join(day).join(BODY_DOCUMENT)
}

fn record_path(journal: &Path, day: &str) -> PathBuf {
    journal
        .join("chronicle")
        .join(day)
        .join("health")
        .join(BUILD_RECORD)
}

#[derive(Debug, Serialize, Deserialize)]
struct BuildRecord {
    version: u32,
    source: String,
    document: u32,
    /// A digest of each entry that is left without the women's health records.
    /// It has no part in whether the day is current.
    #[serde(default)]
    visible: BTreeSet<String>,
}

impl BuildRecord {
    /// Whether this is the record of a day built from `source`.
    fn certifies(&self, source: &str) -> bool {
        self.version == RECORD_VERSION && self.document == DOCUMENT_VERSION && self.source == source
    }
}

/// The entries of a day's document that a connection without women's health may
/// find, as the day's record says.
#[derive(Debug)]
pub struct VisibleEntries(BTreeSet<String>);

impl VisibleEntries {
    /// `None` when the day has no record of this version, or was built with
    /// other hidden days than `hidden`. A day the owner hides is hidden at once,
    /// but its document and those of the days a night runs into are built later.
    #[must_use]
    pub fn read(journal: &Path, day: &str, hidden: &BTreeSet<String>) -> Option<Self> {
        let record = read_record(&record_path(journal, day)).ok()??;
        let built = record.source.strip_suffix(UNREAD).unwrap_or(&record.source);
        let hid = built.find(HIDDEN).map_or("", |at| &built[at..]);
        (record.version == RECORD_VERSION
            && record.document == DOCUMENT_VERSION
            && hid == append_hidden_suffix(String::new(), day, hidden))
        .then_some(Self(record.visible))
    }

    /// Whether `entry`, as the index holds it, is one of them.
    #[must_use]
    pub fn holds(&self, entry: &str) -> bool {
        self.0.contains(&entry_digest(entry))
    }
}

/// Enough of a digest to tell a day's entries apart.
fn entry_digest(entry: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = format!("{:x}", Sha256::digest(entry.trim().as_bytes()));
    digest[..16].to_owned()
}

/// Starts the hidden days in a build token.
const HIDDEN: &str = "+hidden:";

/// How far back an experience can start and still have pieces on a day.
const REACH_DAYS: i64 = 14;

/// Body rows under the name of the source that recorded them.
type RowsBySource = BTreeMap<String, Vec<BodyRow>>;

/// Append any hidden days within `[day - REACH_DAYS, day]` to `markers`.
///
/// Precondition: `hidden` contains only valid `body_hidden_days::is_day` keys
/// (`00000101..=99991231`, enforced by `read_hidden_days`), whose lexical order
/// matches chronological order.
fn append_hidden_suffix(mut markers: String, day: &str, hidden: &BTreeSet<String>) -> String {
    if hidden.is_empty() {
        return markers;
    }
    if let Some(date) = solstone_core_time::parse_day(day) {
        // `jiff::civil::Date` supports years -9999..=9999, so even `00000105 - 14d`
        // formats as `-00011222` (`'-' < '0'` in ASCII), keeping `start <= day`
        // valid without panicking and matching only valid `is_day` entries in
        // `[00000101, day]`.
        let start = solstone_core_time::day_key(
            date.checked_sub(jiff::Span::new().days(REACH_DAYS))
                .expect("a day a few days back"),
        );
        let mut first = true;
        for hit in hidden.range::<str, _>((
            std::ops::Bound::Included(start.as_str()),
            std::ops::Bound::Included(day),
        )) {
            if first {
                markers.push_str(HIDDEN);
                first = false;
            } else {
                markers.push(',');
            }
            markers.push_str(hit);
        }
    } else if hidden.contains(day) {
        markers.push_str(HIDDEN);
        markers.push_str(day);
    }
    markers
}

/// What a day's document depends on: what its segments did, either way, and
/// which days within an experience's reach the owner hid. Nothing is added
/// while none is, so a journal with no hidden day builds as it did.
fn build_token(journal: &Path, day: &str, hidden: &BTreeSet<String>) -> String {
    let markers = format!(
        "{}+{}",
        marker_token(journal, day, HealthMarkerKind::Stream),
        marker_token(journal, day, HealthMarkerKind::Body)
    );
    append_hidden_suffix(markers, day, hidden)
}

fn build_token_cached(
    journal: &Path,
    day: &str,
    hidden: &BTreeSet<String>,
    cache: &mut StreamTokenCache,
) -> String {
    let markers = format!(
        "{}+{}",
        cache.stream_token(journal, day),
        marker_token(journal, day, HealthMarkerKind::Body)
    );
    append_hidden_suffix(markers, day, hidden)
}

/// A day's rows the owner hasn't hidden: none on a hidden day, and on another
/// day none of a night or workout that started on one.
fn shown_rows(
    journal: &Path,
    day: &str,
    hidden: &BTreeSet<String>,
    mut rows: RowsBySource,
) -> RowsBySource {
    if hidden.contains(day) {
        return BTreeMap::new();
    }
    if hidden.is_empty() {
        return rows;
    }
    for (source, rows) in &mut rows {
        let zone = solstone_core_journal_config::placed_zone(journal, source);
        let days = RowDays::new(day, zone, rows.iter());
        rows.retain(|row| !days.hidden(row, hidden));
    }
    rows.retain(|_, rows| !rows.is_empty());
    rows
}

/// A day's rows per source, and the paths that couldn't be read. A window's
/// damaged file stops the day: writing a document without it would state less than
/// the journal holds.
fn read_rows(journal: &Path, day: &str) -> Result<(RowsBySource, Vec<PathBuf>), ProjectionError> {
    let mut by_source: RowsBySource = BTreeMap::new();
    let mut unread = Vec::new();
    for stream in BODY_RECORD_STREAMS {
        let dir = journal.join("chronicle").join(day).join(stream);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                if !is_not_there(&error) {
                    unread.push(dir);
                }
                continue;
            }
        };
        let mut windows = Vec::new();
        for entry in entries {
            let Ok(entry) = entry else {
                unread.push(dir);
                break;
            };
            // The stream directory also holds each window's `<key>.lock`, and a removal
            // in progress keeps its file under a staged name.
            if !entry.file_type().is_ok_and(|kind| kind.is_dir())
                || entry.file_name().to_string_lossy().starts_with('.')
            {
                continue;
            }
            let path = entry.path().join(BODY_RECORDS_FILE);
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) if is_not_there(&error) => continue,
                Err(error) if error.kind() != std::io::ErrorKind::InvalidData => {
                    unread.push(path);
                    continue;
                }
                Err(error) => {
                    return Err(ProjectionError::Write {
                        path,
                        detail: error.to_string(),
                    });
                }
            };
            let rows = decode_rows(&text).map_err(|error| ProjectionError::Write {
                path,
                detail: error.to_string(),
            })?;
            windows.push((entry.file_name().to_string_lossy().into_owned(), rows));
        }
        // A moved row marks what is in another window now, so a source whose
        // rows here are all moved has nothing to say for the day. A row an
        // archive merge left a second copy of counts once.
        for (_, rows) in one_copy_per_row(windows) {
            for row in rows {
                by_source.entry(row.source.clone()).or_default().push(row);
            }
        }
    }
    Ok((by_source, unread))
}

/// A time on the clock that placed this source's windows, so the day reads as its
/// windows do, whatever offset an export rendered. Its own clock when there's no
/// such record.
fn on_clock(time: &ZonedDateTime, zone: Option<&TimeZone>) -> DateTime {
    zone.map_or_else(
        || time.datetime(),
        |zone| zone.to_datetime(time.timestamp()),
    )
}

fn clock(time: &ZonedDateTime, zone: Option<&TimeZone>) -> String {
    on_clock(time, zone).strftime("%H:%M").to_string()
}

fn time_of(text: Option<&str>) -> Option<ZonedDateTime> {
    parse_source_time(text?)
}

fn span_times(row: &BodyRow, day: &str, zone: Option<&TimeZone>) -> (String, String) {
    let word = |text: Option<&str>| match time_of(text).map(|time| on_clock(&time, zone)) {
        Some(time) if solstone_core_time::day_key(time.date()) == day => {
            time.strftime("%H:%M").to_string()
        }
        Some(time) => time.strftime("%Y-%m-%d %H:%M").to_string(),
        None => String::new(),
    };
    (word(row.start.as_deref()), word(row.end.as_deref()))
}

const FRACTION_PERCENT_FRAGMENTS: [&str; 6] = [
    "OxygenSaturation",
    "AppleWalkingSteadiness",
    "WalkingAsymmetryPercentage",
    "WalkingDoubleSupportPercentage",
    "BodyFatPercentage",
    "AtrialFibrillationBurden",
];

fn friendly_unit_label(record_type: &str, unit: Option<&str>) -> Option<String> {
    let unit = unit?;
    if unit == "count/min" {
        if record_type.contains("RespiratoryRate") {
            return Some("breaths/min".to_owned());
        }
        if record_type.contains("HeartRate") || record_type == "heartrate" {
            return Some("bpm".to_owned());
        }
    }
    match unit {
        "dBASPL" => Some("dB".to_owned()),
        "mi/hr" => Some("mph".to_owned()),
        "km/hr" => Some("km/h".to_owned()),
        "degC" => Some("°C".to_owned()),
        "count" | "score" => Some(String::new()),
        other => Some(other.to_owned()),
    }
}

fn scale_percent(record_type: &str, value: f64, unit: Option<&str>) -> f64 {
    if unit == Some("%")
        && FRACTION_PERCENT_FRAGMENTS
            .iter()
            .any(|fragment| record_type.contains(fragment))
    {
        value * 100.0
    } else {
        value
    }
}

fn format_number(value: f64) -> String {
    let rounded = if (value * 1_000_000.0).is_finite() {
        (value * 1_000_000.0).round() / 1_000_000.0
    } else {
        value
    };
    let normalized = if rounded == 0.0 { 0.0 } else { rounded };
    let rendered = format!("{normalized:.6}");
    rendered
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn attach_unit(record_type: &str, number: String, unit: Option<&str>) -> String {
    match friendly_unit_label(record_type, unit).as_deref() {
        None | Some("") => number,
        Some("%") => format!("{number}%"),
        Some(label) => format!("{number} {label}"),
    }
}

fn format_duration(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let rem = seconds % 60;
    let mut parts = Vec::with_capacity(3);
    if hours > 0 {
        parts.push(format!("{hours} h"));
    }
    if minutes > 0 {
        parts.push(format!("{minutes} min"));
    }
    if rem > 0 || parts.is_empty() {
        parts.push(format!("{rem} s"));
    }
    parts.join(" ")
}

fn observed_interval(row: &BodyRow) -> Option<(Timestamp, Timestamp)> {
    let start = time_of(row.start.as_deref())?.timestamp();
    let end = time_of(row.end.as_deref())?.timestamp();
    (end >= start).then_some((start, end))
}

#[derive(Default)]
struct ReadingValue {
    invalid: bool,
    record_type: Option<String>,
    unit: Option<Option<String>>,
    min: Option<f64>,
    max: Option<f64>,
}

impl ReadingValue {
    fn add(&mut self, row: &BodyRow) {
        if self.invalid {
            return;
        }
        let Some(value) = row
            .value
            .as_deref()
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite())
        else {
            self.invalid = true;
            return;
        };
        match &self.unit {
            None => {
                self.unit = Some(row.unit.clone());
                self.record_type = Some(row.record_type.clone());
            }
            Some(existing) if existing != &row.unit => {
                self.invalid = true;
                return;
            }
            Some(_) => {}
        }
        self.min = Some(self.min.map_or(value, |current| current.min(value)));
        self.max = Some(self.max.map_or(value, |current| current.max(value)));
    }

    fn format(&self) -> Option<String> {
        if self.invalid {
            return None;
        }
        let (Some(min), Some(max)) = (self.min, self.max) else {
            return None;
        };
        let record_type = self.record_type.as_deref().unwrap_or_default();
        let unit = self.unit.as_ref().and_then(|unit| unit.as_deref());
        let lo = format_number(scale_percent(record_type, min, unit));
        let hi = format_number(scale_percent(record_type, max, unit));
        let span = if lo == hi { lo } else { format!("{lo}–{hi}") };
        Some(attach_unit(record_type, span, unit))
    }
}

struct CountObservation {
    value: f64,
    unit: Option<String>,
    interval: Option<(Timestamp, Timestamp)>,
}

#[derive(Default)]
struct CountValue {
    invalid: bool,
    record_type: Option<String>,
    observations: Vec<CountObservation>,
}

impl CountValue {
    fn add(&mut self, row: &BodyRow) {
        if self.invalid {
            return;
        }
        let Some(value) = row
            .value
            .as_deref()
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0)
        else {
            self.invalid = true;
            return;
        };
        let interval = observed_interval(row);
        if interval.is_none() && (row.start.is_some() || row.end.is_some()) {
            self.invalid = true;
            return;
        }
        if self.record_type.is_none() {
            self.record_type = Some(row.record_type.clone());
        }
        self.observations.push(CountObservation {
            value,
            unit: row.unit.clone(),
            interval,
        });
    }

    fn format(&self) -> Option<String> {
        if self.invalid || self.observations.is_empty() {
            return None;
        }
        let mut intervals: Vec<Option<(Timestamp, Timestamp)>> =
            self.observations.iter().map(|obs| obs.interval).collect();
        intervals.sort_unstable();
        if intervals.windows(2).any(|pair| match (pair[0], pair[1]) {
            (Some((previous_start, end)), Some((start, _))) => {
                start < end || (previous_start == end && start == end)
            }
            _ => true,
        }) {
            return None;
        }
        let first_unit = self.observations[0].unit.as_deref();
        let same_unit = self
            .observations
            .iter()
            .all(|obs| obs.unit.as_deref() == first_unit);
        let (total, unit) = if same_unit {
            let sum: f64 = self.observations.iter().map(|obs| obs.value).sum();
            (sum, first_unit)
        } else if let Some(meters) = self
            .observations
            .iter()
            .map(|obs| match obs.unit.as_deref() {
                Some("m") => Some(obs.value),
                Some("km") => Some(obs.value * 1000.0),
                Some("mi") => Some(obs.value * 1609.344),
                _ => None,
            })
            .try_fold(0.0, |acc, next| next.map(|v| acc + v))
        {
            (meters, Some("m"))
        } else {
            let kcal = self
                .observations
                .iter()
                .map(|obs| match obs.unit.as_deref() {
                    Some("kcal" | "Cal") => Some(obs.value),
                    Some("cal") => Some(obs.value * 0.001),
                    Some("kJ") => Some(obs.value / 4.184),
                    _ => None,
                })
                .try_fold(0.0, |acc, next| next.map(|v| acc + v))?;
            (kcal, Some("kcal"))
        };
        if !total.is_finite() {
            return None;
        }
        let record_type = self.record_type.as_deref().unwrap_or_default();
        Some(attach_unit(record_type, format_number(total), unit))
    }
}

#[derive(Default)]
struct StageValue {
    invalid: bool,
    spans: Vec<(i64, i64)>,
}

impl StageValue {
    fn add(&mut self, row: &BodyRow) {
        if self.invalid {
            return;
        }
        let Some((start, end)) = observed_interval(row) else {
            self.invalid = true;
            return;
        };
        let (start, end) = (start.as_second(), end.as_second());
        if end <= start {
            self.invalid = true;
            return;
        }
        self.spans.push((start, end));
    }

    fn format(&self) -> Option<String> {
        if self.invalid || self.spans.is_empty() {
            return None;
        }
        let mut spans = self.spans.clone();
        spans.sort_unstable();
        let mut end = i64::MIN;
        let mut seconds = 0_u64;
        for (start, stop) in spans {
            if stop > end {
                seconds += (stop - start.max(end)).unsigned_abs();
                end = stop;
            }
        }
        (seconds > 0).then(|| format_duration(seconds))
    }
}

#[derive(Default)]
struct Tally {
    count: u64,
    first: Option<ZonedDateTime>,
    last: Option<ZonedDateTime>,
    reading: ReadingValue,
    sum: CountValue,
    stage: StageValue,
}

impl Tally {
    fn add(&mut self, row: &BodyRow) {
        self.count += 1;
        if let Some(time) = time_of(row.begins()) {
            self.first = Some(
                self.first
                    .take()
                    .map_or_else(|| time.clone(), |first| first.min(time.clone())),
            );
            self.last = Some(self.last.take().map_or(time.clone(), |last| last.max(time)));
        }
        match row.kind {
            RowKind::Reading => self.reading.add(row),
            RowKind::Count => self.sum.add(row),
            RowKind::Stage => self.stage.add(row),
            _ => {}
        }
    }

    fn times(&self, zone: Option<&TimeZone>) -> (Option<String>, Option<String>) {
        let start = self.first.as_ref().map(|time| clock(time, zone));
        let end = self
            .last
            .as_ref()
            .filter(|time| Some(*time) != self.first.as_ref())
            .map(|time| clock(time, zone));
        (start, end)
    }

    fn value(&self, section: TallyKind) -> Option<String> {
        match section {
            TallyKind::Reading => self.reading.format(),
            TallyKind::Count => self.sum.format(),
            TallyKind::Stage => self.stage.format(),
            TallyKind::Logged => None,
        }
    }
}

fn line(document: &mut Document, prefix: &str, copy: Copy) {
    document.push_str(prefix);
    document.push_message(Message::BodyDay { copy });
    document.push_str("\n");
}

/// A source's rows for one day. The same rows make the same bytes, in any order.
/// No line holds both a women's health record and another one: search finds a
/// line whole, and a connection may be allowed only the other.
fn render_source(
    document: &mut Document,
    source: &str,
    rows: &[BodyRow],
    day: &str,
    zone: Option<&TimeZone>,
) {
    line(
        document,
        "## ",
        Copy::Source {
            source: source_words(source).to_owned(),
        },
    );
    document.push_str("\n");
    let starts_today: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row.kind == RowKind::Experience)
        .map(|row| row.id.as_str())
        .collect();
    let mut experiences = Vec::new();
    let mut continuing = BTreeMap::new();
    // Logged entries sort under who recorded them, and say the owner entered one
    // only where the source says so.
    let mut tallies: BTreeMap<(u8, String, String, bool), Tally> = BTreeMap::new();
    let mut dated = Vec::new();
    // Both by whether they're women's health, and the words first by whose they are.
    let mut documents: BTreeMap<bool, (usize, BTreeSet<String>)> = BTreeMap::new();
    let mut words: BTreeMap<(bool, bool), BTreeSet<String>> = BTreeMap::new();
    for row in rows {
        let withheld = is_womens_health_row(row);
        match row.kind {
            RowKind::Experience | RowKind::ExperienceTile => {
                let tile = row.kind == RowKind::ExperienceTile;
                let of = row.of.as_deref().unwrap_or_default();
                if tile && starts_today.contains(of) {
                    continue;
                }
                let (start, end) = span_times(row, day, zone);
                let copy = Copy::Experience {
                    continuing: tile,
                    experience: row.experience.clone(),
                    name: row.label.clone(),
                    start,
                    end,
                    recorder: row.by.clone(),
                    words: (!tile)
                        .then(|| TextList::from_items(row.words.clone()))
                        .flatten(),
                };
                let english = copy.render("en-US");
                if tile {
                    // A repeated tile may supply the same words as a fallback.
                    // Only mark their one displayed line when the sources agree.
                    continuing
                        .entry((of.to_owned(), english))
                        .and_modify(|previous: &mut Option<Copy>| {
                            if previous.as_ref() != Some(&copy) {
                                *previous = None;
                            }
                        })
                        .or_insert(Some(copy));
                } else {
                    let begins =
                        time_of(row.begins()).map(|time| time.timestamp().as_millisecond());
                    experiences.push(((begins, row.id.clone(), english), copy));
                }
            }
            // A dated row with a value says it. One without, such as Oura's daily
            // documents, is named only: what it holds stays for an agent to read.
            RowKind::Dated => match row.value.as_deref() {
                Some(value) => dated.push(Copy::Dated {
                    name: row.label.clone(),
                    value: value.to_owned(),
                }),
                None => {
                    let (count, names) = documents.entry(withheld).or_default();
                    *count += 1;
                    names.insert(row.label.clone());
                }
            },
            RowKind::Event | RowKind::Moved => {}
            RowKind::Stage | RowKind::Reading | RowKind::Count | RowKind::Logged => {
                let by = row.by.clone().unwrap_or_default();
                let key = match row.kind {
                    RowKind::Stage => (0, row.label.clone(), by, false),
                    RowKind::Reading => (1, row.label.clone(), by, false),
                    RowKind::Count => (2, row.label.clone(), by, false),
                    _ => (3, by, row.label.clone(), user_entered(row)),
                };
                tallies.entry(key).or_default().add(row);
                if row.kind == RowKind::Logged {
                    // The owner's own words, where the source marks them so, say
                    // whose they are; any other words are the source's.
                    let own =
                        solstone_core_format::content::body_records::owner_words(&row.source, row);
                    let owner = !own.is_empty();
                    let said = if owner { own } else { row.words.clone() };
                    words.entry((owner, withheld)).or_default().extend(said);
                }
            }
        }
    }
    experiences.sort_by(|(left, _), (right, _)| left.cmp(right));
    for (_, copy) in experiences {
        line(document, "- ", copy);
    }
    for ((_, english), agreed) in continuing {
        if let Some(copy) = agreed {
            line(document, "- ", copy);
        } else {
            document.push_str("- ");
            document.push_str(&english);
            document.push_str("\n");
        }
    }
    for (count, names) in documents.into_values() {
        let mut names: Vec<_> = names.into_iter().collect();
        names.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
        if let Some(last) = names.pop() {
            dated.push(Copy::Documents {
                count,
                source: source_words(source).to_owned(),
                leading: TextList::from_items(names),
                last,
            });
        }
    }
    dated.sort_by_cached_key(|copy| copy.render("en-US"));
    for copy in dated {
        line(document, "- ", copy);
    }
    for ((order, first, second, entered), tally) in &tallies {
        let (section, name, by) = match order {
            0 => (TallyKind::Stage, first, second),
            1 => (TallyKind::Reading, first, second),
            2 => (TallyKind::Count, first, second),
            _ => (TallyKind::Logged, second, first),
        };
        let (start, end) = tally.times(zone);
        line(
            document,
            "- ",
            Copy::Tally {
                section,
                count: tally.count,
                name: name.clone(),
                value: tally.value(section),
                start,
                end,
                recorder: (!by.is_empty()).then(|| by.clone()),
                entered: *entered,
            },
        );
    }
    for ((owner, withheld), terms) in &words {
        // The same line twice would tell a connection given one that there's another.
        if *withheld && words.get(&(*owner, false)) == Some(terms) {
            continue;
        }
        if let Some(words) = TextList::from_items(terms.iter().cloned().collect()) {
            let owner = *owner;
            line(document, "- ", Copy::Words { owner, words });
        }
    }
}

pub(crate) fn render_display_document(
    journal: &Path,
    day: &str,
    rows: &RowsBySource,
    unread: bool,
) -> Document {
    let mut document = Document::default();
    let heading = solstone_core_time::parse_day(day).map_or_else(
        || Copy::RawDay {
            day: day.to_owned(),
        },
        |date| Copy::Heading { date },
    );
    line(&mut document, "# ", heading);
    if unread {
        document.push_str("\n");
        line(&mut document, "- ", Copy::Unread);
    }
    for (source, rows) in rows {
        document.push_str("\n");
        let zone = solstone_core_journal_config::placed_zone(journal, source);
        render_source(&mut document, source, rows, day, zone.as_ref());
    }
    while document.ends_with("\n\n") {
        document.truncate(document.len() - 1);
    }
    document
}

/// The day's document without the women's health records, or `None` when there
/// is nothing else.
fn document_without_womens_health(
    journal: &Path,
    day: &str,
    mut rows: RowsBySource,
    unread: bool,
) -> Option<Document> {
    for source_rows in rows.values_mut() {
        source_rows.retain(|row| !is_womens_health_row(row));
    }
    rows.retain(|_, source_rows| !source_rows.is_empty());
    (!rows.is_empty()).then(|| render_display_document(journal, day, &rows, unread))
}

/// Render a day's `body.md` document for an agent connection, withholding
/// Women's Health rows when `include_womens_health` is false. Returns `None`
/// when the day is hidden, unreadable, or holds no permitted rows.
#[must_use]
pub fn render_day_document_for_agent(
    journal: &Path,
    day: &str,
    include_womens_health: bool,
) -> Option<String> {
    let hidden = read_hidden_days(journal);
    let hidden = hidden.days()?;
    let (rows, unread) = read_rows(journal, day).ok()?;
    let rows = shown_rows(journal, day, hidden, rows);
    let unread = !unread.is_empty();
    if !include_womens_health {
        return document_without_womens_health(journal, day, rows, unread).map(Document::into_text);
    }
    (!rows.is_empty()).then(|| render_display_document(journal, day, &rows, unread).into_text())
}

fn rebuild_day(
    journal: &Path,
    day: &str,
    hidden: &BTreeSet<String>,
) -> Result<Vec<PathBuf>, ProjectionError> {
    // The marker is read first: a change that lands while this reads moves it, and
    // the next pass builds again.
    let mut source = build_token(journal, day, hidden);
    // A hidden day loses its document whatever can be read of it.
    let (rows, mut unread) = if hidden.contains(day) {
        Default::default()
    } else {
        read_rows(journal, day)?
    };
    let rows = shown_rows(journal, day, hidden, rows);
    let document = document_path(journal, day);
    let record = record_path(journal, day);
    let write_error = |path: &Path, error: std::io::Error| ProjectionError::Write {
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
    let partly = !unread.is_empty();
    if partly {
        if rows.is_empty() && !document.exists() {
            return Ok(unread);
        }
        source.push_str(UNREAD);
    }
    let saved = read_record(&record);
    let record_reads = saved.is_ok();
    let record_waits = !record_reads && !can_replace(&record);
    // A current record certifies the document and its index hint alike.
    let owed =
        !record_waits && (saved.ok().flatten()).is_none_or(|record| !record.certifies(&source));
    if record_waits {
        unread.push(record.clone());
    }
    if rows.is_empty() && !partly {
        let had = crate::day_display::publish(journal, &document, None, || Ok(()))
            .map_err(|e| write_error(&document, e))?;
        if had {
            let rel = format!("{day}/{BODY_DOCUMENT}");
            crate::reconcile_io::enqueue(journal, Path::new(&rel)).map_err(|error| {
                ProjectionError::Index {
                    path: document.clone(),
                    detail: error.to_string(),
                }
            })?;
        }
        if record_waits {
            return Ok(unread);
        }
        if !hidden.contains(day) {
            crate::reconcile_io::remove(&record).map(drop)
        } else if owed {
            // A hidden day is current with no document: its record says so.
            write_record(&record, source, BTreeSet::new(), record_reads)
        } else {
            Ok(())
        }
        .map_err(|e| write_error(&record, e))?;
        return Ok(unread);
    }
    let text = render_display_document(journal, day, &rows, partly);
    let changed = crate::day_display::publish(journal, &document, Some(&text), || Ok(()))
        .map_err(|e| write_error(&document, e))?;
    // A day built on every pass isn't queued on every pass.
    if changed || owed || tells_of_change(&source) {
        crate::reconcile_io::enqueue(journal, &document).map_err(|error| {
            ProjectionError::Index {
                path: document.clone(),
                detail: error.to_string(),
            }
        })?;
    }
    if owed || (changed && !record_waits) {
        let visible = document_without_womens_health(journal, day, rows, partly)
            .map(|document| format_markdown(&document.into_text()).chunks)
            .into_iter()
            .flatten()
            .map(|entry| entry_digest(&entry.markdown))
            .collect();
        write_record(&record, source, visible, record_reads)
            .map_err(|e| write_error(&record, e))?;
    }
    Ok(unread)
}

/// A day's build record, if it has one that isn't damaged.
fn read_record(record: &Path) -> std::io::Result<Option<BuildRecord>> {
    match fs::read(record) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).ok()),
        Err(error) if is_not_there(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

fn write_record(
    record: &Path,
    source: String,
    visible: BTreeSet<String>,
    reads: bool,
) -> std::io::Result<()> {
    let built = BuildRecord {
        version: RECORD_VERSION,
        source,
        document: DOCUMENT_VERSION,
        visible,
    };
    let mut bytes = serde_json::to_vec_pretty(&built).unwrap_or_default();
    bytes.push(b'\n');
    write_over(record, &bytes, reads)
}

/// Whether a day has a body stream, or the paths that keep that from being known.
fn holds_body_stream(journal: &Path, day: &str) -> Result<bool, Vec<PathBuf>> {
    let mut unread = Vec::new();
    for stream in BODY_RECORD_STREAMS {
        let dir = journal.join("chronicle").join(day).join(stream);
        match fs::metadata(&dir) {
            Ok(found) if found.is_dir() => return Ok(true),
            Err(error) if !is_not_there(&error) => unread.push(dir),
            _ => {}
        }
    }
    if unread.is_empty() {
        Ok(false)
    } else {
        Err(unread)
    }
}

/// Remembers, across passes, which days are already current.
#[derive(Debug, Default)]
pub struct BodyDays {
    seen: HashMap<String, String>,
    waiting: Waiting,
}

impl BodyDays {
    /// Bring every day's document up to date. A day whose markers haven't moved
    /// costs their read. Failures are logged here, since this pass runs whatever
    /// happens to location's.
    pub fn reconcile(&mut self, journal: &Path) {
        let mut cache = StreamTokenCache::default();
        self.reconcile_with_cache(journal, &mut cache);
    }

    pub(crate) fn reconcile_with_cache(&mut self, journal: &Path, cache: &mut StreamTokenCache) {
        // While the owner's hidden days can't be read no day is rendered: the
        // documents stay as they were until it reads again. From a store a
        // later version wrote, the days read are hidden here too; search and
        // connections decide the rest for themselves.
        let hidden = match read_hidden_days(journal) {
            HiddenDays::Days(hidden) | HiddenDays::Partly(hidden, _) => hidden,
            HiddenDays::Unreadable => {
                log::warn!("body documents wait: the hidden body days can't be read");
                return;
            }
        };
        let mut days: Vec<String> = match day_dirs(journal) {
            Ok(days) => days.into_keys().collect(),
            Err(error) => {
                log::warn!("body documents wait: {error}");
                return;
            }
        };
        days.sort_unstable();
        self.seen.retain(|day, _| days.binary_search(day).is_ok());
        self.waiting.keep(&days);
        for day in days {
            let token = build_token_cached(journal, &day, &hidden, cache);
            if tells_of_change(&token)
                && (self.seen.get(&day) == Some(&token) || self.waiting.still(&day, &token))
            {
                continue;
            }
            self.seen.remove(&day);
            let waited = self.waiting.end(&day);
            let mut wait = |unread: Vec<PathBuf>| {
                for path in unread.iter().filter(|path| !waited.contains(path)) {
                    log::warn!("body document for {day}: couldn't read {}", path.display());
                }
                self.waiting.add(&day, &token, unread);
            };
            let document = document_path(journal, &day);
            let record = record_path(journal, &day);
            // A record says nothing of what happened while the day waited.
            let current = tells_of_change(&token)
                && waited.is_empty()
                && (read_record(&record).ok().flatten())
                    .is_some_and(|record| record.certifies(&token));
            let quiet = if current {
                document.is_file() || hidden.contains(&day)
            } else if document.exists() || record.exists() {
                false
            } else {
                match holds_body_stream(journal, &day) {
                    Ok(holds) => !holds,
                    Err(unread) => {
                        wait(unread);
                        continue;
                    }
                }
            };
            if !quiet {
                match crate::reconcile_io::transaction(|| rebuild_day(journal, &day, &hidden)) {
                    Ok(unread) if unread.is_empty() => {}
                    Ok(unread) => {
                        wait(unread);
                        continue;
                    }
                    Err(error) => {
                        log::warn!("body document for {day}: {error}");
                        // The next pass picks up where this one did.
                        self.waiting.add(&day, "", waited);
                        continue;
                    }
                }
            }
            self.seen.insert(day, token);
        }
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)]
pub(crate) mod tests {
    use super::*;
    use solstone_core_format::content::body_records::encode_rows;
    use solstone_core_journal_io::{bump_body_marker, bump_stream_marker};

    const STREAM: &str = "import.apple_health";

    pub(crate) fn reading(id: &str, at: &str, value: &str) -> BodyRow {
        let mut row = BodyRow::new(
            RowKind::Reading,
            id.into(),
            "apple_health",
            "HKQuantityTypeIdentifierHeartRate",
            "heart rate".into(),
        );
        row.at = Some(at.into());
        row.value = Some(value.into());
        row.unit = Some("count/min".into());
        row.by = Some("Synthetic Watch".into());
        row
    }

    fn night(kind: RowKind, id: &str, of: Option<&str>) -> BodyRow {
        let mut row = BodyRow::new(
            kind,
            id.into(),
            "apple_health",
            "HKCategoryTypeIdentifierSleepAnalysis",
            "night".into(),
        );
        row.experience = Some("sleep".into());
        row.start = Some("2026-10-10 22:40:00 -0600".into());
        row.end = Some("2026-10-11 06:10:00 -0600".into());
        row.by = Some("Synthetic Watch".into());
        row.of = of.map(str::to_owned);
        row
    }

    fn logged(id: &str, at: &str, label: &str, words: &[&str]) -> BodyRow {
        let mut row = BodyRow::new(
            RowKind::Logged,
            id.into(),
            "apple_health",
            "HKQuantityTypeIdentifierDietaryEnergyConsumed",
            label.into(),
        );
        row.start = Some(at.into());
        row.value = Some("312".into());
        row.words = words.iter().map(|word| (*word).to_owned()).collect();
        row
    }

    pub(crate) fn window(root: &Path, day: &str, key: &str, rows: &[BodyRow]) -> PathBuf {
        window_in(root, STREAM, day, key, rows)
    }

    fn window_in(root: &Path, stream: &str, day: &str, key: &str, rows: &[BodyRow]) -> PathBuf {
        let dir = root.join("chronicle").join(day).join(stream).join(key);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(BODY_RECORDS_FILE), encode_rows(rows)).unwrap();
        // The real writer leaves a lock beside the window and one inside it.
        fs::write(dir.with_extension("lock"), "").unwrap();
        fs::write(dir.join("body.jsonl.lock"), "").unwrap();
        bump_body_marker(root, day).unwrap();
        dir
    }

    fn document(root: &Path, day: &str) -> Option<String> {
        fs::read_to_string(document_path(root, day)).ok()
    }

    #[test]
    fn a_row_an_archive_merge_left_a_second_copy_of_counts_once_and_reads_the_live_copy() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        // The target's frozen copy, and the merged copy the importer now writes to.
        window(
            root,
            "20261010",
            "090000_3600",
            &[reading("r1", "2026-10-10 09:05:00 -0600", "60")],
        );
        window(
            root,
            "20261010",
            "090000_3601",
            &[
                reading("r1", "2026-10-10 09:05:00 -0600", "61"),
                reading("r2", "2026-10-10 09:10:00 -0600", "62"),
            ],
        );
        let (rows, _) = read_rows(root, "20261010").unwrap();
        let rows = &rows["apple_health"];
        assert_eq!(rows.len(), 2, "{rows:?}");
        let first = rows.iter().find(|row| row.id == "r1").unwrap();
        assert_eq!(first.value.as_deref(), Some("61"));
    }

    #[test]
    fn a_day_reads_on_the_clock_that_placed_it_whatever_offset_a_row_states() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        fs::create_dir_all(root.join("imports")).unwrap();
        fs::write(
            root.join("imports/.apple_health-zone.json"),
            r#"{"zone":"America/Denver"}"#,
        )
        .unwrap();
        // Written at -0400: 21:30 and 22:30 in Denver, the second one's own clock on
        // the next day.
        window(
            root,
            "20261010",
            "210000_3600",
            &[
                reading("a", "2026-10-10 23:30:00 -0400", "70"),
                reading("b", "2026-10-11 00:30:00 -0400", "71"),
            ],
        );
        let mut days = BodyDays::default();
        days.reconcile(root);
        let text = document(root, "20261010").unwrap();
        assert!(text.contains("21:30 to 22:30"), "{text}");
    }

    #[test]
    fn the_document_says_what_was_recorded_with_held_values_and_no_logged_numbers() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        window(
            root,
            "20261010",
            "063000_300",
            &[
                reading("a", "2026-10-10 06:31:10 -0600", "4817"),
                logged(
                    "c",
                    "2026-10-10 06:32:00 -0600",
                    "dietary energy consumed",
                    &["Oatmeal"],
                ),
            ],
        );
        window(
            root,
            "20261010",
            "224000_300",
            &[night(RowKind::Experience, "n", None)],
        );
        let mut days = BodyDays::default();
        days.reconcile(root);
        let text = document(root, "20261010").unwrap();
        assert!(text.contains("Apple Health · imported"), "{text}");
        assert!(
            text.contains("- heart rate: 4817 bpm, 1 reading, 06:31 (Synthetic Watch)"),
            "{text}"
        );
        assert!(text.contains("Oatmeal"));
        assert!(text.contains("sleep: night, 22:40 to 2026-10-11 06:10"));
        assert!(!text.contains("312"));
        assert!(record_path(root, "20261010").is_file());
    }

    #[test]
    fn an_entry_is_the_owners_only_where_the_source_says_so() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let mut watch = logged("w", "2026-10-10 08:00:00 -0600", "handwashing event", &[]);
        watch.by = Some("Synthetic Watch".into());
        let mut typed = logged("t", "2026-10-10 09:00:00 -0600", "dietary water", &[]);
        typed.by = Some("Health".into());
        typed.fields.insert(
            "metadata".into(),
            serde_json::json!({"HKWasUserEntered": "1"}),
        );
        window(root, "20261010", "080000_300", &[watch, typed]);
        let mut days = BodyDays::default();
        days.reconcile(root);
        let text = document(root, "20261010").unwrap();
        assert!(
            text.contains("- handwashing event: 1 entry, 08:00 (recorded by Synthetic Watch)"),
            "{text}"
        );
        assert!(
            text.contains("- dietary water: 1 entry, 09:00 (entered by the owner in Health)"),
            "{text}"
        );
        assert_eq!(text.matches("the owner").count(), 1, "{text}");
        assert!(
            text.find("dietary water") < text.find("handwashing"),
            "grouped by who recorded them"
        );
    }

    #[test]
    fn it_is_deterministic_and_follows_the_segments_that_survive() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let first = window(
            root,
            "20261010",
            "063000_300",
            &[reading("a", "2026-10-10 06:31:10 -0600", "70")],
        );
        let second = window(
            root,
            "20261010",
            "120000_300",
            &[reading("b", "2026-10-10 12:01:00 -0600", "71")],
        );
        let mut days = BodyDays::default();
        days.reconcile(root);
        let built = document(root, "20261010").unwrap();
        assert!(
            built.contains("heart rate: 70–71 bpm, 2 readings, 06:31 to 12:01"),
            "{built}"
        );

        // A fresh reconciler over the same state writes the same bytes.
        fs::remove_file(document_path(root, "20261010")).unwrap();
        BodyDays::default().reconcile(root);
        assert_eq!(document(root, "20261010").unwrap(), built);

        fs::remove_dir_all(&first).unwrap();
        bump_stream_marker(root, "20261010").unwrap();
        days.reconcile(root);
        assert!(
            document(root, "20261010")
                .unwrap()
                .contains("71 bpm, 1 reading, 12:01")
        );

        fs::remove_dir_all(&second).unwrap();
        bump_stream_marker(root, "20261010").unwrap();
        days.reconcile(root);
        assert!(document(root, "20261010").is_none());
        assert!(!record_path(root, "20261010").exists());
    }

    #[test]
    fn a_hidden_day_takes_its_night_whole_and_the_next_day_keeps_its_own() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        window(
            root,
            "20261010",
            "224000_300",
            &[night(RowKind::Experience, "n", None)],
        );
        let mut tile = night(RowKind::ExperienceTile, "n-1", Some("n"));
        tile.index = Some(1);
        tile.count = Some(90);
        window(root, "20261011", "000000_300", &[tile]);
        window(
            root,
            "20261011",
            "120000_3600",
            &[reading("r", "2026-10-11 12:01:00 -0600", "70")],
        );
        let mut days = BodyDays::default();
        days.reconcile(root);
        let next = document(root, "20261011").unwrap();
        assert!(next.contains("sleep continuing: night"), "{next}");

        // Hiding the day the night starts: that day has no document, and the
        // next day loses the night's later part and keeps its own reading.
        let hide = |day: &str, hidden: bool| {
            crate::body_hidden::set_body_days_hidden(
                root,
                &BTreeSet::from([day.to_owned()]),
                hidden,
            )
            .unwrap();
        };
        hide("20261010", true);
        days.reconcile(root);
        assert!(document(root, "20261010").is_none());
        let after = document(root, "20261011").unwrap();
        assert!(!after.contains("continuing"), "{after}");
        assert!(after.contains("12:01"), "{after}");

        // Hiding the next day instead leaves the night.
        hide("20261010", false);
        hide("20261011", true);
        days.reconcile(root);
        assert!(document(root, "20261011").is_none());
        assert!(document(root, "20261010").unwrap().contains("night"));

        // Unhiding brings each back as it was.
        hide("20261011", false);
        days.reconcile(root);
        assert_eq!(document(root, "20261011").unwrap(), next);
    }

    #[cfg(unix)]
    #[test]
    fn a_body_day_read_in_part_says_so_and_a_hidden_one_goes_all_the_same() {
        use crate::unreadable_tests::Locked;
        const PART: &str = "- part of this day couldn't be read.\n";
        for locked in ["", "090000_3600", "090000_3600/body.jsonl"] {
            let journal = tempfile::tempdir().unwrap();
            let root = journal.path();
            let day = "20261010";
            let row = |id: &str, value: &str| reading(id, "2026-10-10 09:05:00 -0600", value);
            window(root, day, "090000_3600", &[row("r1", "61")]);
            window_in(root, "import.oura", day, "090000_3600", &[row("r2", "99")]);
            let mut days = BodyDays::default();
            days.reconcile(root);
            let whole = document(root, day).unwrap();
            assert!(whole.contains("61") && whole.contains("99"), "{whole}");

            let folder = root.join("chronicle").join(day);
            let hold = Locked::new([folder.join("import.oura").join(locked)]);
            bump_stream_marker(root, day).unwrap();
            days.reconcile(root);
            let part = document(root, day).unwrap();
            assert!(
                part.split_once("\n\n").unwrap().1.starts_with(PART),
                "{part}"
            );
            assert!(part.contains("61") && !part.contains("99"), "{part}");
            assert_eq!(
                render_day_document_for_agent(root, day, true).unwrap(),
                part
            );

            // It is not built again until the folder reads.
            fs::write(document_path(root, day), "as it was").unwrap();
            days.reconcile(root);
            assert_eq!(document(root, day).unwrap(), "as it was");

            let hide = |hidden: bool| {
                let days = BTreeSet::from([day.to_owned()]);
                crate::body_hidden::set_body_days_hidden(root, &days, hidden).unwrap();
            };
            hide(true);
            days.reconcile(root);
            assert!(document(root, day).is_none());
            hide(false);
            days.reconcile(root);
            assert_eq!(document(root, day).unwrap(), part);
            drop(hold);
            days.reconcile(root);
            assert_eq!(document(root, day).unwrap(), whole);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_hidden_body_day_goes_when_its_record_cant_be_read() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let rows = [reading("r1", "2026-10-10 09:05:00 -0600", "61")];
        window(root, "20261010", "090000_3600", &rows);
        let mut days = BodyDays::default();
        days.reconcile(root);
        assert!(document(root, "20261010").is_some());
        let _hold = crate::unreadable_tests::Locked::new([record_path(root, "20261010")]);
        let hidden = BTreeSet::from(["20261010".to_owned()]);
        crate::body_hidden::set_body_days_hidden(root, &hidden, true).unwrap();
        days.reconcile(root);
        assert!(document(root, "20261010").is_none());
        let record = record_path(root, "20261010");
        assert!(fs::read(&record).is_ok());

        // Built on every pass while its marker can't be read, and written once.
        bump_stream_marker(root, "20261010").unwrap();
        let marker = record.with_file_name("stream.updated");
        let _marker = crate::unreadable_tests::Locked::new([marker]);
        days.reconcile(root);
        let file = fs::File::options().write(true).open(&record).unwrap();
        file.set_modified(std::time::UNIX_EPOCH).unwrap();
        days.reconcile(root);
        let written = fs::metadata(&record).unwrap().modified().unwrap();
        assert_eq!(written, std::time::UNIX_EPOCH);
    }

    #[cfg(unix)]
    #[test]
    fn a_deleted_body_window_goes_while_the_marker_cant_move() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let rows = [reading("r1", "2026-10-10 09:05:00 -0600", "61")];
        let window = window(root, "20261010", "090000_3600", &rows);
        let mut days = BodyDays::default();
        days.reconcile(root);
        let _hold = crate::unreadable_tests::Locked::new([root.join("chronicle/20261010/health")]);
        days.reconcile(root);
        assert!(document(root, "20261010").is_some());
        solstone_core_indexer_store::todo::drain(root, Default::default()).unwrap();
        days.reconcile(root);
        let queued = || crate::unreadable_tests::queued(root);
        assert!(queued().is_empty());
        fs::remove_dir_all(window).unwrap();
        assert!(bump_stream_marker(root, "20261010").is_err());
        days.reconcile(root);
        assert!(document(root, "20261010").is_none());
        assert_eq!(queued(), ["20261010/body.md"]);
    }

    /// Its marker never moved, and the first pass after `health` reads fails.
    #[cfg(unix)]
    #[test]
    fn a_body_window_deleted_while_the_marker_cant_move_goes_once_it_can() {
        use std::os::unix::fs::PermissionsExt;
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let day = root.join("chronicle/20261010");
        let rows = [reading("r1", "2026-10-10 09:05:00 -0600", "61")];
        let window = window(root, "20261010", "090000_3600", &rows);
        let mut days = BodyDays::default();
        days.reconcile(root);
        let hold = crate::unreadable_tests::Locked::new([day.join("health")]);
        days.reconcile(root);
        fs::remove_dir_all(window).unwrap();
        drop(hold);
        fs::set_permissions(&day, fs::Permissions::from_mode(0o555)).unwrap();
        days.reconcile(root);
        fs::set_permissions(&day, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(document(root, "20261010").is_some());
        days.reconcile(root);
        assert!(document(root, "20261010").is_none());
    }

    #[test]
    fn a_crossing_experience_reads_from_each_days_own_tiles() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let first = window(
            root,
            "20261010",
            "224000_300",
            &[night(RowKind::Experience, "n", None)],
        );
        let mut tile = night(RowKind::ExperienceTile, "n-1", Some("n"));
        tile.index = Some(1);
        tile.count = Some(90);
        window(root, "20261011", "000000_300", &[tile]);
        let mut days = BodyDays::default();
        days.reconcile(root);
        let next = document(root, "20261011").unwrap();
        assert!(next.contains("sleep continuing: night"), "{next}");

        // A window mid-removal no longer counts.
        let staged = root
            .join("chronicle/20261011")
            .join(STREAM)
            .join(".removing_120000_300");
        fs::create_dir_all(&staged).unwrap();
        fs::write(
            staged.join(BODY_RECORDS_FILE),
            encode_rows(&[reading("gone", "2026-10-11 12:01:00 -0600", "70")]),
        )
        .unwrap();
        bump_stream_marker(root, "20261011").unwrap();
        days.reconcile(root);
        assert_eq!(document(root, "20261011").unwrap(), next);

        // The first tile deleted leaves the next day's document as it was, and true.
        fs::remove_dir_all(&first).unwrap();
        bump_stream_marker(root, "20261010").unwrap();
        days.reconcile(root);
        assert_eq!(document(root, "20261011").unwrap(), next);
        assert!(document(root, "20261010").is_none());
    }

    const OURA: &str = "import.oura";

    /// A row as Oura's reader writes it: `by` Oura, the whole document in `fields`.
    fn oura_row(
        kind: RowKind,
        id: &str,
        record_type: &str,
        label: &str,
        document: serde_json::Value,
    ) -> BodyRow {
        let mut row = BodyRow::new(kind, id.into(), "oura", record_type, label.into());
        row.by = Some("Oura".into());
        row.fields = document
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        row
    }

    /// A day of Garmin's with two daily documents and two logged entries, one of
    /// each a women's health record when `both`.
    fn garmin_day(root: &Path, both: bool) {
        let dated = |label: &str| {
            let mut row = BodyRow::new(
                RowKind::Dated,
                label.into(),
                "garmin",
                &label.replace(' ', "_"),
                label.into(),
            );
            row.date = Some("2026-10-10".into());
            row
        };
        let mut rows = vec![
            dated("daily summary"),
            logged("ache", "2026-10-10 09:00:00 -0600", "headache", &["aura"]),
        ];
        if both {
            rows.push(dated("menstrual cycle summary"));
            let mut flow = logged("flow", "2026-10-10 09:05:00 -0600", "menstrual flow", &[]);
            flow.words = vec!["cramps".into()];
            rows.push(flow);
        }
        window_in(root, "import.garmin", "20261010", "090000_3600", &rows);
        BodyDays::default().reconcile(root);
    }

    #[test]
    fn womens_health_records_share_no_line_with_others_and_the_record_tells_them_apart() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        garmin_day(root, false);
        let without = document(root, "20261010").unwrap();
        garmin_day(root, true);
        let whole = document(root, "20261010").unwrap();
        // The lines of the day without them are all there, worded the same.
        for line in without.lines() {
            assert!(whole.lines().any(|other| other == line), "{line}: {whole}");
        }
        let withheld = ["menstrual", "cramps"];
        let none = BTreeSet::new();
        let visible = VisibleEntries::read(root, "20261010", &none).unwrap();
        let entries = format_markdown(&whole).chunks;
        assert_eq!(
            entries.len(),
            without.matches("\n- ").count() + 3,
            "{whole}"
        );
        for entry in entries {
            let entry = entry.markdown;
            let is_withheld = withheld.iter().any(|word| entry.contains(word));
            assert_eq!(visible.holds(&entry), !is_withheld, "{entry}");
        }
        let rendered = render_day_document_for_agent(root, "20261010", false).unwrap();
        assert_eq!(rendered, without);
        // Until the day is written again, it says nothing for other hidden days.
        for hidden in ["20261010", "20261009"] {
            let hidden = BTreeSet::from([hidden.to_owned()]);
            assert!(VisibleEntries::read(root, "20261010", &hidden).is_none());
        }
    }

    #[test]
    fn a_day_whose_entries_are_all_that_differs_is_current() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        garmin_day(root, true);
        let path = record_path(root, "20261010");
        let mut built = read_record(&path).unwrap().unwrap();
        assert!(!built.visible.is_empty());
        built.visible.clear();
        fs::write(&path, serde_json::to_vec(&built).unwrap()).unwrap();
        BodyDays::default().reconcile(root);
        let kept = read_record(&path).unwrap().unwrap();
        assert!(kept.visible.is_empty(), "the day was written again");
    }

    /// Every daily document Oura sends, with each score and assessment it holds.
    fn oura_daily_documents() -> Vec<BodyRow> {
        use serde_json::json;
        [
            (
                "daily_readiness",
                "daily readiness",
                json!({"score": 82, "temperature_deviation": -0.31,
                "contributors": {"hrv_balance": 63, "resting_heart_rate": 91}}),
            ),
            (
                "daily_sleep",
                "daily sleep",
                json!({"score": 74, "contributors": {"deep_sleep": 63}}),
            ),
            (
                "daily_activity",
                "daily activity",
                json!({"score": 91, "class_5_min": "0012345",
                "contributors": {"stay_active": 63}, "inactivity_alerts": 3}),
            ),
            (
                "daily_stress",
                "daily stress",
                json!({"day_summary": "stressful",
                "stress_high": 5400, "recovery_high": 1800}),
            ),
            (
                "daily_resilience",
                "daily resilience",
                json!({"level": "limited",
                "contributors": {"sleep_recovery": 41.2, "stress": 66.0}}),
            ),
            (
                "daily_spo2",
                "daily SpO2",
                json!({"spo2_percentage": {"average": 96.5},
                "breathing_disturbance_index": 23}),
            ),
            (
                "daily_cardiovascular_age",
                "cardiovascular age",
                json!({"vascular_age": 47}),
            ),
            ("vO2_max", "VO2 max", json!({"vo2_max": 39})),
        ]
        .into_iter()
        .map(|(endpoint, label, mut document)| {
            document["id"] = json!(format!("synthetic-{endpoint}"));
            document["day"] = json!("2026-10-10");
            let mut row = oura_row(RowKind::Dated, endpoint, endpoint, label, document);
            row.date = Some("2026-10-10".into());
            row
        })
        .collect()
    }

    /// Oura's daily documents are named on one line for their date, and nothing
    /// they or a session or workout judge reaches the day: no score, no level, no
    /// summary, no mood and no intensity. Tags are the owner's own entries.
    #[test]
    fn oura_documents_are_named_for_their_date_and_nothing_oura_judges_reaches_the_day() {
        use serde_json::json;
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        fs::create_dir_all(root.join("imports")).unwrap();
        fs::write(
            root.join("imports/.oura-zone.json"),
            r#"{"zone":"America/Denver"}"#,
        )
        .unwrap();
        window_in(
            root,
            OURA,
            "20261010",
            "000000_86400",
            &oura_daily_documents(),
        );
        let mut session = oura_row(
            RowKind::Experience,
            "session",
            "meditation",
            "meditation session",
            json!({"id": "synthetic-session", "type": "meditation", "mood": "bad"}),
        );
        session.experience = Some("mindfulness".into());
        session.start = Some("2026-10-10T06:00:00.000-06:00".into());
        session.end = Some("2026-10-10T06:30:00.000-06:00".into());
        window_in(root, OURA, "20261010", "060000_300", &[session]);
        let mut workout = oura_row(
            RowKind::Experience,
            "workout",
            "running",
            "running",
            json!({"id": "synthetic-workout", "activity": "running", "intensity": "hard",
                "source": "autodetected", "calories": 410.0, "distance": 8020.0}),
        );
        workout.experience = Some("workout".into());
        workout.start = Some("2026-10-10T07:00:00.000-06:00".into());
        workout.end = Some("2026-10-10T07:50:00.000-06:00".into());
        workout.values.insert("distance".into(), "8020.0 m".into());
        workout.values.insert("energy".into(), "410.0 kcal".into());
        window_in(root, OURA, "20261010", "070000_300", &[workout]);
        let mut caffeine = oura_row(
            RowKind::Logged,
            "tag",
            "tag_generic_caffeine",
            "caffeine",
            json!({"id": "synthetic-tag", "tag_type_code": "tag_generic_caffeine",
                "comment": "second cup", "custom_name": null}),
        );
        caffeine.start = Some("2026-10-10T09:15:00-06:00".into());
        caffeine.words = vec!["second cup".into()];
        window_in(root, OURA, "20261010", "090000_3600", &[caffeine]);
        // Apple's dated row with a value, beside it, reads as it always has.
        let mut apple = BodyRow::new(
            RowKind::Dated,
            "apple-dated".into(),
            "apple_health",
            "HKDataTypeSleepDurationGoal",
            "sleep duration goal".into(),
        );
        apple.date = Some("2026-10-10".into());
        apple.value = Some("8 hr".into());
        window(root, "20261010", "000000_86400", &[apple]);

        BodyDays::default().reconcile(root);
        let text = document(root, "20261010").unwrap();

        let (apple, oura) = text
            .split_once("## Oura · imported")
            .unwrap_or_else(|| panic!("{text}"));
        // Every daily document is named, on one line of Oura's own section.
        let named: Vec<&str> = oura
            .lines()
            .filter(|line| line.starts_with("- Oura's daily documents for this date: "))
            .collect();
        assert_eq!(named.len(), 1, "{text}");
        for label in oura_daily_documents().iter().map(|row| row.label.clone()) {
            assert!(named[0].contains(&label), "{label}: {text}");
        }
        assert!(
            apple.ends_with(
                "## Apple Health · imported\n\n- for this date: sleep duration goal 8 hr\n\n"
            ),
            "{text}"
        );
        let tag = oura
            .lines()
            .find(|line| line.starts_with("- caffeine:"))
            .unwrap_or_else(|| panic!("{text}"));
        assert!(tag.contains("entered by the owner in Oura"), "{text}");
        // The tag's note is the owner's, and says so.
        assert!(
            oura.contains("- in the owner's words: second cup"),
            "{text}"
        );
        assert!(!oura.contains("source's words"), "{text}");
        assert!(
            oura.contains("- workout: running, 07:00 to 07:50 (Oura)"),
            "{text}"
        );
        for judged in [
            "stressful",
            "limited",
            "bad",
            "hard",
            "intensity",
            "mood",
            "score",
            "level",
            "summary",
            "contributor",
        ] {
            assert!(!text.contains(judged), "{judged}: {text}");
        }
        for number in [
            "82", "74", "91", "63", "0.31", "5400", "1800", "41.2", "66", "96.5", "23", "47", "39",
            "8020", "410",
        ] {
            assert!(!text.contains(number), "{number}: {text}");
        }
    }

    fn moved(id: &str, of: &str) -> BodyRow {
        let mut row = BodyRow::new(
            RowKind::Moved,
            id.into(),
            "oura",
            "running",
            "running".into(),
        );
        row.of = Some(of.into());
        row
    }

    /// A day whose Oura rows have all moved says nothing of Oura, and a moved row
    /// beside live ones never reads as one of them.
    #[test]
    fn moved_rows_say_nothing_and_a_day_of_only_them_has_no_heading_for_their_source() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        window_in(root, OURA, "20261010", "070000_300", &[moved("w", "w")]);
        window_in(
            root,
            OURA,
            "20261010",
            "080000_3600",
            &[moved("w@20261010/080000_3600", "w")],
        );
        window(
            root,
            "20261010",
            "063000_300",
            &[reading("a", "2026-10-10 06:31:10 -0600", "70")],
        );
        BodyDays::default().reconcile(root);
        let text = document(root, "20261010").unwrap();
        assert!(!text.contains("Oura"), "{text}");
        assert!(text.contains("## Apple Health · imported"), "{text}");

        // With a live row of Oura's beside the marks, only it reads.
        let mut walk = oura_row(
            RowKind::Experience,
            "walk",
            "walking",
            "walking",
            serde_json::json!({"id": "synthetic-walk"}),
        );
        walk.experience = Some("workout".into());
        walk.start = Some("2026-10-10T09:00:00.000-06:00".into());
        walk.end = Some("2026-10-10T09:20:00.000-06:00".into());
        window_in(root, OURA, "20261010", "090000_300", &[walk]);
        BodyDays::default().reconcile(root);
        let text = document(root, "20261010").unwrap();
        let (_, oura) = text
            .split_once("## Oura · imported")
            .unwrap_or_else(|| panic!("{text}"));
        assert_eq!(
            oura.trim(),
            "- workout: walking, 09:00 to 09:20 (Oura)",
            "{text}"
        );
        assert!(!text.contains("running"), "{text}");
    }

    #[test]
    fn a_day_with_no_body_stream_writes_nothing() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        fs::create_dir_all(root.join("chronicle/20261010/phone/090000_300")).unwrap();
        BodyDays::default().reconcile(root);
        assert!(document(root, "20261010").is_none());
        assert!(!record_path(root, "20261010").exists());
    }

    #[test]
    fn counts_stages_and_readings_render_held_values_and_version_bump_rewrites_v1() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();

        let mut deep = BodyRow::new(
            RowKind::Stage,
            "st-deep".into(),
            "apple_health",
            "HKCategoryValueSleepAnalysisAsleepDeep",
            "asleep deep".into(),
        );
        deep.start = Some("2026-10-09T21:40:00+00:00".into());
        deep.end = Some("2026-10-09T23:18:00+00:00".into());

        let mut awake = BodyRow::new(
            RowKind::Stage,
            "st-awake".into(),
            "apple_health",
            "HKCategoryValueSleepAnalysisAwake",
            "awake".into(),
        );
        awake.start = Some("2026-10-10T06:25:00+00:00".into());
        awake.end = Some("2026-10-10T06:45:00+00:00".into());

        let mut steps_a = BodyRow::new(
            RowKind::Count,
            "steps-a".into(),
            "apple_health",
            "HKQuantityTypeIdentifierStepCount",
            "step count".into(),
        );
        steps_a.start = Some("2026-10-10T07:00:00+00:00".into());
        steps_a.end = Some("2026-10-10T08:00:00+00:00".into());
        steps_a.unit = Some("count".into());
        steps_a.value = Some("400".into());

        let mut steps_b = steps_a.clone();
        steps_b.id = "steps-b".into();
        steps_b.start = Some("2026-10-10T08:00:00+00:00".into());
        steps_b.end = Some("2026-10-10T09:00:00+00:00".into());
        steps_b.value = Some("500".into());

        let mut overlap_a = BodyRow::new(
            RowKind::Count,
            "dist-a".into(),
            "apple_health",
            "HKQuantityTypeIdentifierDistanceWalkingRunning",
            "distance walking running".into(),
        );
        overlap_a.start = Some("2026-10-10T07:00:00+00:00".into());
        overlap_a.end = Some("2026-10-10T08:30:00+00:00".into());
        overlap_a.unit = Some("km".into());
        overlap_a.value = Some("1.5".into());
        let mut overlap_b = overlap_a.clone();
        overlap_b.id = "dist-b".into();
        overlap_b.start = Some("2026-10-10T08:00:00+00:00".into());
        overlap_b.end = Some("2026-10-10T09:00:00+00:00".into());
        overlap_b.value = Some("1.0".into());

        let mut energy = BodyRow::new(
            RowKind::Count,
            "energy".into(),
            "apple_health",
            "HKQuantityTypeIdentifierActiveEnergyBurned",
            "active energy burned".into(),
        );
        energy.start = Some("2026-10-10T00:00:00+00:00".into());
        energy.end = Some("2026-10-11T00:00:00+00:00".into());
        energy.unit = Some("kcal".into());
        energy.value = Some("158".into());

        let mut hrv = BodyRow::new(
            RowKind::Reading,
            "hrv".into(),
            "apple_health",
            "HKQuantityTypeIdentifierHeartRateVariabilitySDNN",
            "heart rate variability sdnn".into(),
        );
        hrv.at = Some("2026-10-10T06:45:00+00:00".into());
        hrv.unit = Some("ms".into());
        hrv.value = Some("57".into());

        let mut spo2 = BodyRow::new(
            RowKind::Reading,
            "spo2".into(),
            "apple_health",
            "HKQuantityTypeIdentifierOxygenSaturation",
            "oxygen saturation".into(),
        );
        spo2.at = Some("2026-10-10T06:46:00+00:00".into());
        spo2.unit = Some("%".into());
        spo2.value = Some("0.98".into());

        window(
            root,
            "20261010",
            "060000_300",
            &[
                deep, awake, steps_a, steps_b, overlap_a, overlap_b, energy, hrv, spo2,
            ],
        );

        // Simulate a v1 build record and stale v1 body.md on disk; reconcile must write the day again.
        let token = build_token(root, "20261010", &BTreeSet::new());
        let rec_path = record_path(root, "20261010");
        fs::create_dir_all(rec_path.parent().unwrap()).unwrap();
        fs::write(
            &rec_path,
            serde_json::to_vec_pretty(&BuildRecord {
                version: RECORD_VERSION,
                source: token,
                document: 1,
                visible: BTreeSet::new(),
            })
            .unwrap(),
        )
        .unwrap();
        fs::write(document_path(root, "20261010"), "# stale v1\n").unwrap();

        BodyDays::default().reconcile(root);
        let built: BuildRecord = serde_json::from_slice(&fs::read(&rec_path).unwrap()).unwrap();
        assert_eq!(built.document, DOCUMENT_VERSION);

        let text = document(root, "20261010").unwrap();
        assert!(
            text.contains("- sleep stage asleep deep: 1 h 38 min, 1 interval, 21:40"),
            "{text}"
        );
        assert!(
            text.contains("- sleep stage awake: 20 min, 1 interval, 06:25"),
            "{text}"
        );
        assert!(
            text.contains("- step count: 900, 2 intervals, 07:00 to 08:00"),
            "{text}"
        );
        assert!(
            text.contains("- active energy burned: 158 kcal, 1 interval, 00:00"),
            "{text}"
        );
        assert!(
            text.contains("- heart rate variability sdnn: 57 ms, 1 reading, 06:45"),
            "{text}"
        );
        assert!(
            text.contains("- oxygen saturation: 98%, 1 reading, 06:46"),
            "{text}"
        );
        // Overlapping counts fall back cleanly to the valueless count tally without double-counting.
        assert!(
            text.contains("- distance walking running: intervals 2, 07:00 to 08:00"),
            "{text}"
        );
        assert!(!text.contains("2.5"), "{text}");
    }

    #[test]
    fn build_token_matches_days_reaching_reference_across_boundaries() {
        let root = tempfile::tempdir().unwrap();
        let reference = |day: &str, hidden: &BTreeSet<String>| {
            let markers = format!(
                "{}+{}",
                marker_token(root.path(), day, HealthMarkerKind::Stream),
                marker_token(root.path(), day, HealthMarkerKind::Body)
            );
            let reach: BTreeSet<String> = match solstone_core_time::parse_day(day) {
                Some(date) => (0..=REACH_DAYS)
                    .map(|back| {
                        solstone_core_time::day_key(
                            date.checked_sub(jiff::Span::new().days(back)).unwrap(),
                        )
                    })
                    .collect(),
                None => BTreeSet::from([day.to_owned()]),
            };
            let within: Vec<&str> = hidden
                .iter()
                .filter(|item| reach.contains(*item))
                .map(String::as_str)
                .collect();
            if within.is_empty() {
                markers
            } else {
                format!("{markers}+hidden:{}", within.join(","))
            }
        };

        let set = |items: &[&str]| -> BTreeSet<String> {
            items.iter().map(|s| (*s).to_owned()).collect()
        };

        // Exact reach boundary on 20261015: 20261001 (date-14) included,
        // 20260930 (date-15) excluded, 20261016 (date+1) excluded.
        let cases: &[(&str, BTreeSet<String>, Option<&str>)] = &[
            ("20261015", set(&[]), Some("absent+absent")),
            (
                "20261015",
                set(&["20260930", "20261016"]),
                Some("absent+absent"),
            ),
            (
                "20261015",
                set(&["20260930", "20261005", "20261016"]),
                Some("absent+absent+hidden:20261005"),
            ),
            (
                "20261015",
                set(&["20260930", "20261001", "20261010", "20261015", "20261016"]),
                Some("absent+absent+hidden:20261001,20261010,20261015"),
            ),
            (
                "20260105",
                set(&["20251221", "20251222", "20260101", "20260106"]),
                Some("absent+absent+hidden:20251222,20260101"),
            ),
            (
                "20240310",
                set(&["20240224", "20240225", "20240229", "20240311"]),
                Some("absent+absent+hidden:20240225,20240229"),
            ),
            (
                "00000105",
                set(&["00000101", "00000105", "00000106"]),
                Some("absent+absent+hidden:00000101,00000105"),
            ),
            (
                "20260230",
                set(&["20260228", "20260301"]),
                Some("absent+absent"),
            ),
            (
                "20260230",
                set(&["20260228", "20260230", "20260301"]),
                Some("absent+absent+hidden:20260230"),
            ),
        ];

        let mut cache = StreamTokenCache::default();
        for (day, hidden, literal) in cases {
            let expected = reference(day, hidden);
            if let Some(lit) = literal {
                assert_eq!(expected, *lit, "reference literal for {day}");
            }
            assert_eq!(
                build_token(root.path(), day, hidden),
                expected,
                "uncached build_token for {day}"
            );
            assert_eq!(
                build_token_cached(root.path(), day, hidden, &mut cache),
                expected,
                "cached build_token cold for {day}"
            );
            assert_eq!(
                build_token_cached(root.path(), day, hidden, &mut cache),
                expected,
                "cached build_token warm for {day}"
            );
        }
    }

    #[test]
    fn new_body_days_keep_list_items_apart_and_certified_days_stay_untouched() {
        use sha2::{Digest, Sha256};
        use solstone_core_format::stored_markdown::{day_projection_receipt, project_file};

        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();

        // Day 1 (uncertified): exercises Experience.words, Documents.leading, owner/source Words,
        // comma-bearing items sorted before `last`, and 50-item lists well past 32 slots.
        let mut workout = oura_row(
            RowKind::Experience,
            "workout",
            "running",
            "running",
            serde_json::json!({"id": "w1"}),
        );
        workout.experience = Some("workout".into());
        workout.start = Some("2026-10-12T07:00:00-06:00".into());
        workout.end = Some("2026-10-12T07:45:00-06:00".into());
        workout.words = vec!["Home".into(), "Work, personal".into(), "Zebra".into()];

        let mut rows = vec![workout];
        for (idx, label) in ["Home", "Work, personal", "Zebra"].into_iter().enumerate() {
            let mut doc = oura_row(
                RowKind::Dated,
                &format!("daily-{idx}"),
                &format!("doc-{idx}"),
                label,
                serde_json::json!({"id": format!("d-{idx}")}),
            );
            doc.date = Some("2026-10-12".into());
            rows.push(doc);
        }
        let mut owner_tag = oura_row(
            RowKind::Logged,
            "tag-owner",
            "tag_owner",
            "caffeine",
            serde_json::json!({"id": "t-owner", "comment": "Home", "custom_name": "Work, personal"}),
        );
        owner_tag.start = Some("2026-10-12T08:00:00-06:00".into());
        owner_tag.words = vec!["Home".into(), "Work, personal".into()];
        let mut owner_tag_z = oura_row(
            RowKind::Logged,
            "tag-owner-z",
            "tag_owner_z",
            "caffeine",
            serde_json::json!({"id": "t-owner-z", "comment": "Zebra"}),
        );
        owner_tag_z.start = Some("2026-10-12T08:05:00-06:00".into());
        owner_tag_z.words = vec!["Zebra".into()];
        let mut source_logged = BodyRow::new(
            RowKind::Logged,
            "src-logged".into(),
            "apple_health",
            "HKCategoryTypeIdentifierSymptom",
            "symptom".into(),
        );
        source_logged.start = Some("2026-10-12T09:00:00-06:00".into());
        source_logged.words = vec!["Home".into(), "Work, personal".into(), "Zebra".into()];
        rows.push(owner_tag);
        rows.push(owner_tag_z);
        window_in(root, OURA, "20261012", "070000_3600", &rows);

        // Second source with 50 distinct words and 50 distinct dated document labels.
        let mut fifty_rows = vec![source_logged];
        let fifty_docs: Vec<String> = (1..=50).map(|n| format!("doc-{n:02}")).collect();
        let fifty_words: Vec<String> = (1..=50).map(|n| format!("word-{n:02}")).collect();
        for label in &fifty_docs {
            let mut d = BodyRow::new(
                RowKind::Dated,
                format!("dated-{label}"),
                "apple_health",
                "HKDated",
                label.clone(),
            );
            d.date = Some("2026-10-12".into());
            fifty_rows.push(d);
        }
        let mut many_words = BodyRow::new(
            RowKind::Logged,
            "many-words".into(),
            "apple_health",
            "HKCategoryTypeIdentifierNote",
            "note".into(),
        );
        many_words.start = Some("2026-10-12T10:00:00-06:00".into());
        many_words.words = fifty_words.clone();
        fifty_rows.push(many_words);
        window(root, "20261012", "090000_3600", &fifty_rows);

        // Day 2 (already certified at DOCUMENT_VERSION with a legacy v1 joined receipt):
        // reconcile must NOT rewrite its body.md or its legacy receipt.
        let mut certified_row = BodyRow::new(
            RowKind::Logged,
            "cert-words".into(),
            "apple_health",
            "HKCategoryTypeIdentifierNote",
            "note".into(),
        );
        certified_row.start = Some("2026-10-13T09:00:00-06:00".into());
        certified_row.words = vec!["alpha".into(), "beta".into()];
        window(root, "20261013", "090000_3600", &[certified_row]);
        let certified_body_path = document_path(root, "20261013");
        let certified_receipt_path = day_projection_receipt(root, &certified_body_path).unwrap();
        let certified_rec_path = record_path(root, "20261013");
        fs::create_dir_all(certified_receipt_path.parent().unwrap()).unwrap();
        let legacy_body = "# legacy certified body\n- in the source's words: alpha, beta\n";
        let legacy_sha = format!("{:x}", Sha256::digest(legacy_body.as_bytes()));
        let span_start = legacy_body.find("in the source's words").unwrap();
        let span_end = legacy_body.len() - 1;
        let legacy_receipt = format!(
            r#"{{"version":1,"source_sha256":"{legacy_sha}","spans":[{{"start":{span_start},"end":{span_end},"copy":{{"message":"body_day","copy":{{"kind":"words","owner":false,"words":{{"start":23,"end":34}}}}}}}}]}}"#
        );
        fs::write(&certified_body_path, legacy_body).unwrap();
        fs::write(&certified_receipt_path, &legacy_receipt).unwrap();
        let certified_token = build_token(root, "20261013", &BTreeSet::new());
        fs::write(
            &certified_rec_path,
            serde_json::to_vec_pretty(&BuildRecord {
                version: RECORD_VERSION,
                source: certified_token,
                document: DOCUMENT_VERSION,
                visible: BTreeSet::new(),
            })
            .unwrap(),
        )
        .unwrap();

        BodyDays::default().reconcile(root);

        // Certified day was left completely untouched (no migration).
        assert_eq!(
            fs::read_to_string(&certified_body_path).unwrap(),
            legacy_body
        );
        assert_eq!(
            fs::read_to_string(&certified_receipt_path).unwrap(),
            legacy_receipt
        );

        // New day wrote canonical English + separated TextList::Items receipt that projects in all 4 locales.
        let new_body_path = document_path(root, "20261012");
        let new_body = fs::read_to_string(&new_body_path).unwrap();
        assert!(
            new_body
                .contains("- workout: running, 07:00 to 07:45 (Oura): Home, Work, personal, Zebra"),
            "{new_body}"
        );
        assert!(
            new_body
                .contains("- Oura's daily documents for this date: Home, Work, personal and Zebra"),
            "{new_body}"
        );
        assert!(
            new_body.contains("- in the owner's words: Home, Work, personal, Zebra"),
            "{new_body}"
        );
        let leading_49 = &fifty_docs[..49];
        for (locale, sep) in [("ja", "、"), ("zh-Hans", "、"), ("my", "၊ "), ("th", " ")] {
            let projected = project_file(root, &new_body_path, new_body.trim(), locale, None)
                .unwrap_or_else(|| panic!("body_day projected in {locale}"));
            let three = format!("Home{sep}Work, personal{sep}Zebra");
            let two = format!("Home{sep}Work, personal");
            assert!(
                projected.matches(&three).count() >= 2,
                "{locale}: {projected}"
            );
            assert!(
                projected.matches(&two).count() >= 3,
                "{locale}: {projected}"
            );
            assert!(
                projected.contains(&leading_49.join(sep)),
                "{locale}: 50-doc list missing in {projected}"
            );
            assert!(
                projected.contains(&fifty_words.join(sep)),
                "{locale}: 50-word list missing in {projected}"
            );
            assert!(
                !projected.contains("Home, Work") && !projected.contains("word-01, word-02"),
                "{locale}: {projected}"
            );
        }
    }
}
