// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The location write owner: one derived document per day, for search.
//!
//! `chronicle/<day>/location.md` holds the day's area words as plain text —
//! *"readings near Golden, Colorado, United States, 14:00 to 14:09"* — so the
//! existing search finds the day, and the owner's agents read the words through
//! the existing fetch. It never holds a coordinate. Beside it,
//! `chronicle/<day>/health/location.json` records which state of the day's
//! segments the document was built from: the day's stream marker, which every
//! accepted upload, every segment removal and every archive merge advances.
//!
//! Rebuilding is deterministic. An unchanged day writes nothing; a day whose
//! segments changed is rebuilt from the segments that survive, and a day left
//! with no location loses both files and its rows in the index.
//!
//! A stay over several nights is on every day it covers, days that sent nothing
//! of their own included. Its whole report is kept under the day it ended, so
//! each pass looks a second time once the days' stays are known, and writes
//! again the days such a stay has reached, changed on or left ([`across`]).

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_format::stored_markdown::{
    Document, Message,
    location_day::{Area, Copy as DayCopy, Landmarks, Location, Moment, OwnerName},
};
use solstone_core_journal_io::file_stamp::FileStamp;
use solstone_core_journal_io::side_by_side::side_by_side;
use solstone_core_journal_io::{
    HealthMarkerKind, HealthMarkerState, day_dirs, is_not_there, read_health_marker,
};

use crate::accuracy::{Packs, StopWords};
use crate::across;
use crate::area::{AreaName, AreaTier};
use crate::asset::AREA_TIER_SHA256;
use crate::day::{
    DayLocation, DeviceDirectory, Entry, LOCATION_FILE, LocalTime, Point, list_day, name_stop,
    read_day, read_day_visits,
};
use crate::places::{Place, PlaceStore, StayRecord};
use crate::record::Platform;

/// The day's search document, under `chronicle/<day>/`.
pub const DAY_DOCUMENT: &str = "location.md";
/// The build record, under `chronicle/<day>/health/`.
pub const BUILD_RECORD: &str = "location.json";
const RECORD_VERSION: u32 = 1;
/// Bumped whenever a day's document changes what it says of the same records, so
/// each is rewritten once by the next pass.
const DOCUMENT_VERSION: u32 = 6;
/// Ends a record's `source` when some of the day couldn't be read. No marker
/// token ends this way, so the record is never current: the day is built again,
/// and until then it holds its places.
pub(crate) const UNREAD: &str = "+unread";

/// What a day's document was built from, and what it counted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildRecord {
    pub version: u32,
    /// The day's stream marker and the next day's when the build read them.
    pub source: String,
    /// The area tier the names came from.
    pub area_tier: String,
    /// The location-accuracy packs the names came from, empty without them.
    #[serde(default)]
    pub packs: String,
    /// The version of the document's wording.
    pub document: u32,
    pub readings: u64,
    pub visits: u64,
    pub devices: u64,
    /// The day's stays and visits that are precise enough to make a place,
    /// for the places pass and for the other days a stay covers. They are what
    /// the day's own segments and the next day's tell, never a stay another
    /// record put on this day. This file is never indexed or shown to agents.
    #[serde(default)]
    pub stays: Vec<StayRecord>,
    /// What other days' records added to the document ([`across::told`]).
    #[serde(default)]
    pub across: String,
    /// The owner's place names the document was written with.
    #[serde(default)]
    pub names: String,
}

/// The stays and visits a day contributes to places. A visit completed by a
/// report on a later day is that day's to count, so it counts once.
pub fn stay_records(view: &DayLocation) -> Vec<StayRecord> {
    let mut records = Vec::new();
    for entry in &view.entries {
        let mut offsets = None;
        let (device, start, end, point, kind) = match entry {
            Entry::Visit { sources, .. } if sources.iter().any(|source| source.day > view.day) => {
                continue;
            }
            Entry::Visit {
                device,
                arrival,
                departure,
                point,
                ..
            } => {
                offsets = (arrival.zip(*departure))
                    .map(|(from, to)| [from.offset.seconds(), to.offset.seconds()]);
                (
                    *device,
                    arrival.map(|time| time.utc.as_second()),
                    departure.map(|time| time.utc.as_second()),
                    point,
                    match view.devices[*device].platform {
                        Platform::Photo => "photo",
                        Platform::CheckIn => "check_in",
                        _ => "reported",
                    },
                )
            }
            Entry::Stay {
                device,
                first,
                last,
                point,
                ..
            } => (
                *device,
                Some(first.utc.as_second()),
                Some(last.utc.as_second()),
                point,
                "worked",
            ),
            _ => continue,
        };
        let Some(margin_m) = crate::accuracy::margin_m(point.accuracy_m) else {
            continue;
        };
        records.push(StayRecord {
            day: view.day.clone(),
            start,
            end,
            latitude: point.latitude,
            longitude: point.longitude,
            margin_m,
            device: view.devices[device].key.clone(),
            kind: kind.to_owned(),
            offsets,
        });
    }
    records
}

/// A rebuild could not finish.
#[derive(Debug)]
pub enum ProjectionError {
    Write { path: PathBuf, detail: String },
    Index { path: PathBuf, detail: String },
}

impl fmt::Display for ProjectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Write { path, detail } => {
                write!(formatter, "could not write {}: {detail}", path.display())
            }
            Self::Index { path, detail } => write!(
                formatter,
                "wrote {} but the search index could not take it: {detail}",
                path.display()
            ),
        }
    }
}

impl std::error::Error for ProjectionError {}

/// What a rebuild did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rebuilt {
    /// The document already said exactly this.
    Unchanged,
    Written,
    /// The day no longer holds location; its files are gone.
    Removed,
    /// The day never held location.
    Nothing,
}

pub fn document_path(journal: &Path, day: &str) -> PathBuf {
    journal.join("chronicle").join(day).join(DAY_DOCUMENT)
}

pub fn record_path(journal: &Path, day: &str) -> PathBuf {
    journal
        .join("chronicle")
        .join(day)
        .join("health")
        .join(BUILD_RECORD)
}

/// Lazy single-tick cache of `chronicle/<day>/health/stream.updated` tokens.
///
/// Stack-local to one reconcile pass (`reconcile_journal` or `Reconciler::reconcile`)
/// and never stored across ticks so an early error return or concurrent ingest cannot
/// leave stale tokens behind. Rebuild paths bypass this cache and read fresh markers.
#[derive(Debug, Default)]
pub(crate) struct StreamTokenCache {
    tokens: HashMap<String, String>,
}

impl StreamTokenCache {
    pub(crate) fn stream_token(&mut self, journal: &Path, day: &str) -> &str {
        if !self.tokens.contains_key(day) {
            let token = source_token(journal, day);
            self.tokens.insert(day.to_owned(), token);
        }
        self.tokens
            .get(day)
            .expect("stream token just inserted")
            .as_str()
    }

    #[cfg(test)]
    pub(crate) fn insert_for_test(&mut self, day: impl Into<String>, token: impl Into<String>) {
        self.tokens.insert(day.into(), token.into());
    }
}

#[cfg(test)]
thread_local! {
    static MARKER_READ_COUNTS: std::cell::RefCell<Option<HashMap<(String, u8), usize>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn marker_kind_tag(kind: HealthMarkerKind) -> u8 {
    match kind {
        HealthMarkerKind::Stream => 0,
        HealthMarkerKind::Daily => 1,
        HealthMarkerKind::Body => 2,
    }
}

#[cfg(test)]
pub(crate) fn with_marker_read_counts<R>(
    run: impl FnOnce() -> R,
) -> (R, HashMap<(String, u8), usize>) {
    MARKER_READ_COUNTS.with(|slot| {
        *slot.borrow_mut() = Some(HashMap::new());
    });
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            MARKER_READ_COUNTS.with(|slot| {
                *slot.borrow_mut() = None;
            });
        }
    }
    let _reset = Reset;
    let output = run();
    let counts = MARKER_READ_COUNTS.with(|slot| slot.borrow_mut().take().unwrap_or_default());
    (output, counts)
}

#[cfg(test)]
pub(crate) fn count_for(
    counts: &HashMap<(String, u8), usize>,
    day: &str,
    kind: HealthMarkerKind,
) -> usize {
    counts
        .get(&(day.to_owned(), marker_kind_tag(kind)))
        .copied()
        .unwrap_or(0)
}

/// The day's stream marker as a comparable token. Unreadable reads as its own
/// token, so it is retried rather than mistaken for unchanged.
pub fn source_token(journal: &Path, day: &str) -> String {
    marker_token(journal, day, HealthMarkerKind::Stream)
}

/// Starts the token of a marker that can't be read.
const UNREADABLE_MARKER: &str = "unreadable:";

/// Whether a day's token moves when the day changes. While its own marker can't
/// be read it doesn't, and a deletion still has to reach the page, so the day is
/// built on every pass.
pub(crate) fn tells_of_change(token: &str) -> bool {
    !token.starts_with(UNREADABLE_MARKER)
}

/// One of a day's markers as a value that changes when the marker moves.
pub(crate) fn marker_token(journal: &Path, day: &str, kind: HealthMarkerKind) -> String {
    #[cfg(test)]
    MARKER_READ_COUNTS.with(|slot| {
        if let Some(map) = slot.borrow_mut().as_mut() {
            *map.entry((day.to_owned(), marker_kind_tag(kind)))
                .or_insert(0) += 1;
        }
    });
    let nanos = |modified: std::time::SystemTime| {
        modified
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos())
    };
    match read_health_marker(journal, day, kind) {
        Ok(HealthMarkerState::Absent) => "absent".to_owned(),
        Ok(HealthMarkerState::LegacyEmpty { modified }) => format!("legacy:{}", nanos(modified)),
        Ok(HealthMarkerState::MalformedNonEmpty { modified }) => {
            format!("malformed:{}", nanos(modified))
        }
        Ok(HealthMarkerState::Versioned { marker, .. }) => format!(
            "g{}:{}",
            marker.generation,
            marker.fingerprint.unwrap_or_default()
        ),
        Err(error) => format!("{UNREADABLE_MARKER}{error}"),
    }
}

/// What a day's build depends on: its own segments and the next day's, where
/// a visit's complete report lands when the owner leaves after midnight.
pub fn build_token(journal: &Path, day: &str) -> String {
    let next = solstone_core_time::parse_day(day)
        .and_then(|date| date.tomorrow().ok())
        .map(|date| source_token(journal, &solstone_core_time::day_key(date)))
        .unwrap_or_default();
    format!("{}+{next}", source_token(journal, day))
}

pub(crate) fn build_token_cached(
    journal: &Path,
    day: &str,
    cache: &mut StreamTokenCache,
) -> String {
    let current = cache.stream_token(journal, day).to_owned();
    let next = solstone_core_time::parse_day(day)
        .and_then(|date| date.tomorrow().ok())
        .map(|date| {
            let tomorrow = solstone_core_time::day_key(date);
            cache.stream_token(journal, &tomorrow)
        })
        .unwrap_or("");
    format!("{current}+{next}")
}

/// The days' build records, each read once and only when asked for.
pub(crate) struct Records<'a> {
    journal: &'a Path,
    read: RefCell<HashMap<String, Option<Rc<BuildRecord>>>>,
}

impl<'a> Records<'a> {
    pub(crate) fn new(journal: &'a Path) -> Self {
        Self {
            journal,
            read: RefCell::default(),
        }
    }

    pub(crate) fn on(&self, day: &str) -> Option<Rc<BuildRecord>> {
        if let Some(record) = self.read.borrow().get(day) {
            return record.clone();
        }
        let record = read_build_record(self.journal, day).map(Rc::new);
        (self.read.borrow_mut()).insert(day.to_owned(), record.clone());
        record
    }
}

/// Read a day's build record, if it has a current one.
pub fn read_build_record(journal: &Path, day: &str) -> Option<BuildRecord> {
    saved_record(journal, day).ok().flatten()
}

/// [`read_build_record`], telling a record that can't be read from none.
pub(crate) fn saved_record(journal: &Path, day: &str) -> std::io::Result<Option<BuildRecord>> {
    let bytes = match fs::read(record_path(journal, day)) {
        Ok(bytes) => bytes,
        Err(error) if is_not_there(&error) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(serde_json::from_slice::<BuildRecord>(&bytes)
        .ok()
        .filter(|record| record.version == RECORD_VERSION))
}

/// Days a pass couldn't read whole. Each waits on the paths that stopped it, so
/// a folder that stays unreadable costs one look a pass and not a rebuild.
#[derive(Debug, Default)]
pub(crate) struct Waiting(HashMap<String, (String, Vec<PathBuf>)>);

impl Waiting {
    /// Wait on `unread` too. What a day waited on under another token is done with.
    /// No day has the empty token, so one waiting under it is built on the next pass.
    pub(crate) fn add(&mut self, day: &str, token: &str, unread: Vec<PathBuf>) {
        let (asked, waits) = self.0.entry(day.to_owned()).or_default();
        if asked != token {
            token.clone_into(asked);
            waits.clear();
        }
        waits.extend(unread);
        waits.sort_unstable();
        waits.dedup();
    }

    /// Whether nothing about the day changed and none of its paths reads yet.
    pub(crate) fn still(&self, day: &str, token: &str) -> bool {
        (self.0.get(day)).is_some_and(|(asked, unread)| {
            asked == token && !unread.iter().any(|path| can_read(path))
        })
    }

    /// Stop waiting for `day`. The paths it waited on.
    pub(crate) fn end(&mut self, day: &str) -> Vec<PathBuf> {
        (self.0.remove(day)).map_or_else(Vec::new, |(_, unread)| unread)
    }

    pub(crate) fn keep(&mut self, days: &[String]) {
        self.0.retain(|day, _| days.binary_search(day).is_ok());
    }
}

/// Whether a path reads to its end. One that is gone does: there is nothing
/// left of it to wait for.
pub(crate) fn can_read(path: &Path) -> bool {
    let read = fs::metadata(path).and_then(|found| {
        if found.is_dir() {
            fs::read_dir(path)?.try_for_each(|entry| entry.map(drop))
        } else {
            fs::read(path).map(drop)
        }
    });
    read.map_or_else(|error| is_not_there(&error), |()| true)
}

fn long_name(area: &AreaName) -> Option<Area<String>> {
    let label = area.label()?;
    let mut parts: Vec<String> = Vec::new();
    let mut push = |value: &str| {
        if !value.is_empty() && !parts.iter().any(|part| part == value) {
            parts.push(value.to_owned());
        }
    };
    let inside = match &area.within {
        Some(within) if !within.is_empty() => {
            for name in [&within.neighbourhood, &within.locality]
                .into_iter()
                .flatten()
            {
                push(name);
            }
            true
        }
        _ => false,
    };
    let Some(town) = &area.town else {
        if inside {
            for name in [&area.region, &area.country].into_iter().flatten() {
                push(name);
            }
            return Some(Area::Inside(parts.join(", ")));
        }
        return Some(Area::NoTown(label));
    };
    if !inside {
        let mut name = town.name.clone();
        if let Some(ascii) = &town.ascii_name {
            name.push_str(&format!(" ({ascii})"));
        }
        push(&name);
    }
    if let Some(region) = &town.region {
        push(region);
    }
    push(&town.country);
    Some(if inside {
        Area::Inside(parts.join(", "))
    } else {
        Area::Near(parts.join(", "))
    })
}

/// A category as words: `coffee_shop` reads "coffee shop".
pub fn category_words(category: &str) -> String {
    category.replace('_', " ")
}

fn landmarks(place: &StopWords) -> Landmarks<String> {
    Landmarks {
        at: place
            .at
            .as_ref()
            .map(|at| (at.name.clone(), at.inside.clone())),
        near: place
            .near
            .iter()
            .map(|near| {
                if near.category.is_empty() {
                    near.name.clone()
                } else {
                    format!("{} ({})", near.name, category_words(&near.category))
                }
            })
            .collect(),
    }
}

fn moment(time: &LocalTime, day: &str) -> Moment<String> {
    let local_day = time.day();
    let month_day = (local_day != day)
        .then(|| solstone_core_time::parse_day(&local_day))
        .flatten()
        .map(|date| (date.month(), date.day()));
    Moment {
        month_day,
        clock: time.clock(),
    }
}

/// Only these names can change provenance without changing their English
/// bytes. Hidden places have no display dependency.
fn ambiguous_place_key(place: &Place) -> Option<String> {
    if place.hidden || place.dormant {
        return None;
    }
    match (place.name.as_deref(), place.alias) {
        (Some("home" | "work"), _) | (None, Some(_)) => {
            Some(format!("{:x}", Sha256::digest(place.id.as_bytes())))
        }
        _ => None,
    }
}

/// Only called after the hidden-place check. Coordinates stay inside the
/// lookup; the Markdown and its display receipt retain only the visible name.
fn naming(
    area: &AreaName,
    place: Option<&StopWords>,
    store: &PlaceStore,
    point: &Point,
) -> Option<Location<String>> {
    let area = long_name(area)?;
    let owner_place = store.known_place(point);
    let owner_name = owner_place.and_then(|place| {
        place.name.clone().map(OwnerName::Literal).or_else(|| {
            place.alias.map(|alias| match alias {
                crate::places::Alias::Home => OwnerName::Home,
                crate::places::Alias::Work => OwnerName::Work,
            })
        })
    });
    Some(Location {
        area,
        landmarks: place.map(landmarks),
        owner_name,
        place_key: owner_place.and_then(ambiguous_place_key),
    })
}

/// How much of an entry lies within reach of a place the owner hid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Clear,
    /// Some of a run of readings, but not all of it.
    Part,
    Whole,
}

/// Whether an entry was recorded within reach of a hidden place: a visit or
/// stay by its point, a run of readings by each of its readings. Where all the
/// good readings of a run are, the run is: a rough one among them doesn't say
/// its device went anywhere.
pub fn hidden_reach(store: &PlaceStore, entry: &Entry) -> Reach {
    let hides = |point: &Point| store.hides(point.latitude, point.longitude);
    match entry {
        Entry::Readings { points, .. } => {
            let mut good = points.iter().filter(|point| !point.is_rough()).peekable();
            let all_good = good.peek().is_some() && good.all(hides);
            if !points.iter().any(hides) {
                Reach::Clear
            } else if all_good || points.iter().all(hides) {
                Reach::Whole
            } else {
                Reach::Part
            }
        }
        Entry::Visit { point, .. } | Entry::Stay { point, .. } if hides(point) => Reach::Whole,
        _ => Reach::Clear,
    }
}

/// The day's search text. It names areas, places and times, never a
/// coordinate. Names the owner gave a place are used where they apply.
/// Nothing drawn from where the owner was within reach of a place they hid
/// is written: a stay or visit there is left out, a run of readings all there
/// is left out, and a run partly there keeps its times without its area.
pub fn render_day_document(day: &DayLocation, store: &PlaceStore) -> String {
    render_day_display_document(day, store).to_string()
}

/// Identify this report by its current search text, if visible.
pub fn entry_search_key(day: &DayLocation, store: &PlaceStore, entry: &Entry) -> Option<String> {
    entry_copy(day, store, entry)?.indexed_key(&day.day)
}

fn entry_copy(day: &DayLocation, store: &PlaceStore, entry: &Entry) -> Option<DayCopy> {
    let reach = hidden_reach(store, entry);
    if reach == Reach::Whole {
        return None;
    }
    Some(match entry {
        Entry::Readings {
            device,
            area,
            precision,
            first,
            last,
            points,
            ..
        } => {
            let area = long_name(area)?;
            DayCopy::Readings {
                area: (reach == Reach::Clear).then_some(area),
                first: moment(first, &day.day),
                last: (first.utc != last.utc).then(|| moment(last, &day.day)),
                approximate: matches!(
                    precision,
                    crate::record::Precision::Approximate | crate::record::Precision::Reduced
                ),
                count: points.len(),
                device: day.display_device(*device),
            }
        }
        Entry::Visit {
            device,
            area,
            place,
            arrival,
            departure,
            point,
            ..
        } => {
            let location = naming(area, place.as_ref(), store, point)?;
            // The post's time, which says nothing of arriving or leaving.
            if let (Platform::CheckIn, Some(time)) = (day.devices[*device].platform, arrival) {
                DayCopy::CheckIn {
                    location,
                    time: moment(time, &day.day),
                }
            } else {
                DayCopy::Visit {
                    location,
                    device: day.display_device(*device),
                    arrival: arrival.as_ref().map(|t| moment(t, &day.day)),
                    departure: departure.as_ref().map(|t| moment(t, &day.day)),
                }
            }
        }
        Entry::Stay {
            device,
            area,
            place,
            first,
            last,
            count,
            point,
            ..
        } => {
            let location = naming(area, place.as_ref(), store, point)?;
            DayCopy::Stay {
                location,
                device: day.display_device(*device),
                first: moment(first, &day.day),
                last: moment(last, &day.day),
                count: *count,
            }
        }
        Entry::Unreadable { .. } => return None,
    })
}

pub(crate) fn render_day_display_document(day: &DayLocation, store: &PlaceStore) -> Document {
    let heading = match solstone_core_time::parse_day(&day.day) {
        Some(date) => DayCopy::Heading { date },
        None => DayCopy::HeadingLiteral {
            day: day.day.clone(),
        },
    };
    let mut document = Document::plain("# ".to_owned());
    document.push_message(Message::LocationDay {
        copy: Box::new(heading),
    });
    document.push_str("\n\n");
    let mut has_lines = false;
    if !day.unread.is_empty() {
        // First, so a reader who gets only the top of the page still sees it.
        document.push_str("- ");
        document.push_message(Message::LocationDay {
            copy: Box::new(DayCopy::Unread),
        });
        document.push_str("\n");
        has_lines = true;
    }
    for entry in &day.entries {
        let Some(line) = entry_copy(day, store, entry) else {
            continue;
        };
        document.push_str("- ");
        document.push_message(Message::LocationDay {
            copy: Box::new(line),
        });
        document.push_str("\n");
        has_lines = true;
    }
    if !has_lines {
        document.push_str("- ");
        document.push_message(Message::LocationDay {
            copy: Box::new(DayCopy::Empty),
        });
        document.push_str("\n");
    }
    document
}

/// Whether a record that can't be read can be written over: its folder opens.
/// Where it doesn't, the record waits, and the rest of the pass goes on.
pub(crate) fn can_replace(record: &Path) -> bool {
    record.parent().is_some_and(can_read)
}

/// Write a build record over the last one, which may not read.
pub(crate) fn write_over(record: &Path, bytes: &[u8], reads: bool) -> std::io::Result<()> {
    if reads {
        crate::reconcile_io::replace(record, bytes)
    } else {
        crate::reconcile_io::replace_unread(record, bytes)
    }
}

fn remove(path: &Path) -> Result<bool, ProjectionError> {
    crate::reconcile_io::remove(path).map_err(|error| ProjectionError::Write {
        path: path.to_path_buf(),
        detail: error.to_string(),
    })
}

fn index_document(journal: &Path, path: &Path) -> Result<(), ProjectionError> {
    crate::reconcile_io::enqueue(journal, path).map_err(|error| ProjectionError::Index {
        path: path.to_path_buf(),
        detail: error.to_string(),
    })
}

fn forget_document(journal: &Path, day: &str) -> Result<(), ProjectionError> {
    let rel = format!("{day}/{DAY_DOCUMENT}");
    crate::reconcile_io::enqueue(journal, Path::new(&rel)).map_err(|error| ProjectionError::Index {
        path: document_path(journal, day),
        detail: error.to_string(),
    })
}

/// Rebuild one day's document from the segments it holds now.
pub fn rebuild_day(
    journal: &Path,
    day: &str,
    tier: &AreaTier,
    packs: Option<&Packs>,
    store: &PlaceStore,
    directory: &dyn DeviceDirectory,
    owner: &TimeZone,
) -> Result<Rebuilt, ProjectionError> {
    build_day(journal, day, tier, packs, store, directory, owner).map(|(rebuilt, _)| rebuilt)
}

/// [`rebuild_day`], and what of the day couldn't be read.
fn build_day(
    journal: &Path,
    day: &str,
    tier: &AreaTier,
    packs: Option<&Packs>,
    store: &PlaceStore,
    directory: &dyn DeviceDirectory,
    owner: &TimeZone,
) -> Result<(Rebuilt, Vec<PathBuf>), ProjectionError> {
    crate::reconcile_io::transaction(|| {
        rebuild_day_inner(journal, day, tier, packs, store, directory, owner)
    })
}

fn rebuild_day_inner(
    journal: &Path,
    day: &str,
    tier: &AreaTier,
    packs: Option<&Packs>,
    store: &PlaceStore,
    directory: &dyn DeviceDirectory,
    owner: &TimeZone,
) -> Result<(Rebuilt, Vec<PathBuf>), ProjectionError> {
    // Read the marker before the segments: a removal that lands while this
    // build reads advances it, and the next pass rebuilds again.
    let mut source = build_token(journal, day);
    let mut view = read_day(journal, day, tier, packs, directory, owner);
    // Before a stay kept under another day is put on this one: a record that
    // held it would be read back as a report of its own.
    let stays = stay_records(&view);
    let records = Records::new(journal);
    let across = across::told(day, &stays, &records, store, owner);
    across::show_on_every_day(
        std::slice::from_mut(&mut view),
        &across::Journal {
            store,
            owner,
            records: &records,
            visits: &|day| read_day_visits(journal, day, tier, packs, directory, owner),
            name: &|point| name_stop(tier, packs, point),
        },
    );
    let document = document_path(journal, day);
    let record = record_path(journal, day);
    // A deletion and a hide win over a folder that can't be read, so the page
    // follows what can be. The record waits for the rest.
    let mut unread = view.unread.clone();
    if !unread.is_empty() {
        // An unread folder is no evidence of location, so it starts no page.
        // Nothing can be said of a day whose own folder can't be listed.
        let day_dir = journal.join("chronicle").join(day);
        if unread.contains(&day_dir) || (view.is_empty() && !document.exists() && !record.exists())
        {
            return Ok((Rebuilt::Nothing, unread));
        }
        source.push_str(UNREAD);
    }
    let record_reads = saved_record(journal, day).is_ok();
    let record_waits = !record_reads && !can_replace(&record);
    if record_waits {
        unread.push(record.clone());
    }
    if view.is_empty() && view.unread.is_empty() {
        let had_document = crate::day_display::publish(journal, &document, None, || Ok(()))
            .map_err(|error| ProjectionError::Write {
                path: document.clone(),
                detail: error.to_string(),
            })?;
        if had_document {
            forget_document(journal, day)?;
        }
        let had_record = !record_waits && remove(&record)?;
        let rebuilt = if had_document || had_record {
            Rebuilt::Removed
        } else {
            Rebuilt::Nothing
        };
        return Ok((rebuilt, unread));
    }
    let text = render_day_display_document(&view, store);
    let built = BuildRecord {
        version: RECORD_VERSION,
        source,
        area_tier: AREA_TIER_SHA256.to_owned(),
        packs: packs
            .map(|packs| packs.identity().to_owned())
            .unwrap_or_default(),
        document: DOCUMENT_VERSION,
        readings: view.readings() as u64,
        visits: view.visits() as u64,
        devices: view.devices.len() as u64,
        stays,
        across,
        names: store.names_fingerprint(),
    };
    let changed = crate::day_display::publish(journal, &document, Some(&text), || {
        // A restored current record must not hide an owed hint if rebuilding
        // its missing/corrupt document succeeds but hint publication refuses.
        if read_build_record(journal, day).as_ref() == Some(&built) {
            crate::reconcile_io::remove(&record)?;
        }
        Ok(())
    })
    .map_err(|error| ProjectionError::Write {
        path: document.clone(),
        detail: error.to_string(),
    })?;
    // A current record certifies both the document and its index hint. If hint
    // publication refuses, leave the old record so reconciliation retries.
    let owed = !record_waits && read_build_record(journal, day).as_ref() != Some(&built);
    // A day built on every pass isn't queued on every pass.
    if changed || owed || tells_of_change(&built.source) {
        index_document(journal, &document)?;
    }
    if owed {
        let mut bytes = serde_json::to_vec_pretty(&built).unwrap_or_default();
        bytes.push(b'\n');
        write_over(&record, &bytes, record_reads).map_err(|error| ProjectionError::Write {
            path: record.clone(),
            detail: error.to_string(),
        })?;
    }
    let rebuilt = if changed {
        Rebuilt::Written
    } else {
        Rebuilt::Unchanged
    };
    Ok((rebuilt, unread))
}

/// Whether a day holds location, or the paths that keep that from being known.
fn holds_location(journal: &Path, day: &str) -> Result<bool, Vec<PathBuf>> {
    let (segments, mut unread) = list_day(journal, day);
    for segment in segments {
        let path = segment.path().join(LOCATION_FILE);
        match fs::metadata(&path) {
            Ok(found) if found.is_file() => return Ok(true),
            Err(error) if !is_not_there(&error) => unread.push(path),
            _ => {}
        }
    }
    if unread.is_empty() {
        Ok(false)
    } else {
        Err(unread)
    }
}

/// What one reconcile pass did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReconcileReport {
    pub checked: usize,
    pub written: usize,
    pub removed: usize,
    pub failures: Vec<String>,
    /// Days found this pass that couldn't be read whole, and what stopped each.
    /// They are tried again once it reads.
    pub unread: Vec<String>,
}

/// Remembers, across passes, which days are already current.
#[derive(Debug, Default)]
pub struct Reconciler {
    seen: HashMap<String, String>,
    waiting: Waiting,
    /// The packs the seen days were checked against.
    packs: String,
    /// The owner's place names the seen days were checked against.
    names: String,
    /// Whether each potentially ambiguous name came from the literal name field.
    literal_names: HashMap<String, bool>,
    /// Whether places have been worked out since this process started, from
    /// every day that reads now.
    places_current: bool,
    /// What the trash held when places were last worked out.
    trash: String,
    /// The days the last pass found.
    days: Vec<String>,
    /// Whether every day's document has the stays other days' records put on it.
    across_current: bool,
    /// The day's body documents, which share this pass.
    pub(crate) body: crate::body_day::BodyDays,
}

impl Reconciler {
    /// Bring every day's document up to date with its segments. A day whose
    /// marker has not moved since the last pass costs one small read.
    pub fn reconcile(
        &mut self,
        journal: &Path,
        tier: &AreaTier,
        packs: Option<&Packs>,
        directory: &dyn DeviceDirectory,
        owner: &TimeZone,
    ) -> ReconcileReport {
        let mut cache = StreamTokenCache::default();
        self.reconcile_with_cache(journal, tier, packs, directory, owner, &mut cache)
    }

    pub(crate) fn reconcile_with_cache(
        &mut self,
        journal: &Path,
        tier: &AreaTier,
        packs: Option<&Packs>,
        directory: &dyn DeviceDirectory,
        owner: &TimeZone,
        cache: &mut StreamTokenCache,
    ) -> ReconcileReport {
        let mut report = ReconcileReport::default();
        let identity = packs
            .map(|packs| packs.identity().to_owned())
            .unwrap_or_default();
        // The owner's names and hides decide what each day may say. A store
        // that can't be read renders no day: the documents stay as they
        // were until it reads again, and the fingerprint then rebuilds them.
        let store = match PlaceStore::read_strict(journal) {
            Ok(store) => store,
            Err(error) => {
                report
                    .failures
                    .push(format!("places unreadable, no day rendered: {error}"));
                return report;
            }
        };
        let names = store.names_fingerprint();
        let literal_names = store
            .places
            .iter()
            .filter_map(|place| Some((ambiguous_place_key(place)?, place.name.is_some())))
            .collect();
        if identity != self.packs || names != self.names || self.literal_names != literal_names {
            // Downloading or removing the packs, or renaming a place,
            // rewrites each day once.
            self.seen.clear();
            self.waiting = Waiting::default();
            self.packs.clone_from(&identity);
            self.names.clone_from(&names);
            self.literal_names = literal_names;
        }
        let mut days: Vec<String> = match day_dirs(journal) {
            Ok(days) => days.into_keys().collect(),
            Err(error) => {
                (report.failures).push(format!("days unreadable, no day rendered: {error}"));
                return report;
            }
        };
        days.sort_unstable();
        self.seen.retain(|day, _| days.binary_search(day).is_ok());
        self.waiting.keep(&days);
        if self.days != days {
            // A stay may cover the new one, or have been kept under one that went.
            self.across_current = false;
            self.days.clone_from(&days);
        }
        for day in &days {
            report.checked += 1;
            let token = build_token_cached(journal, day, cache);
            if tells_of_change(&token)
                && (self.seen.get(day) == Some(&token) || self.waiting.still(day, &token))
            {
                continue;
            }
            self.seen.remove(day);
            let waited = self.waiting.end(day);
            let places_current = self.places_current;
            // What it waited on may bring stays, once it reads.
            self.places_current &= !waited.iter().any(|path| can_read(path));
            let mut wait = |unread: Vec<PathBuf>| {
                (report.unread).extend(
                    (unread.iter().filter(|path| !waited.contains(path)))
                        .map(|path| format!("{day}: couldn't read {}", path.display())),
                );
                self.waiting.add(day, &token, unread);
            };
            let saved = saved_record(journal, day);
            // A record says nothing of what happened while the day waited.
            let current = tells_of_change(&token)
                && waited.is_empty()
                && matches!(&saved, Ok(Some(record)) if record.source == token
                    && record.area_tier == AREA_TIER_SHA256
                    && record.packs == identity
                    && record.names == names
                    && record.document == DOCUMENT_VERSION);
            let path = document_path(journal, day);
            if current
                && path.is_file()
                && solstone_core_format::stored_markdown::location_day::name_origins_current(
                    journal,
                    &path,
                    &self.literal_names,
                )
            {
                // Its stays may be new to the places: the day wasn't here before.
                self.places_current = false;
                self.seen.insert(day.clone(), token);
                continue;
            }
            let has_files = path.exists() || record_path(journal, day).exists();
            if !has_files {
                match holds_location(journal, day) {
                    Ok(true) => {}
                    Ok(false) => {
                        self.seen.insert(day.clone(), token);
                        continue;
                    }
                    Err(unread) => {
                        wait(unread);
                        continue;
                    }
                }
            }
            match build_day(journal, day, tier, packs, &store, directory, owner) {
                Ok((rebuilt, unread)) => {
                    match rebuilt {
                        Rebuilt::Written => report.written += 1,
                        Rebuilt::Removed => report.removed += 1,
                        Rebuilt::Unchanged | Rebuilt::Nothing => {}
                    }
                    let built = saved_record(journal, day);
                    // Written over one that didn't read, so its stays are new.
                    self.places_current &= saved.is_ok() || built.is_err();
                    // A stay at a hidden place moves without the document.
                    let stays = |record: &std::io::Result<Option<BuildRecord>>| {
                        (record.as_ref().ok().and_then(Option::as_ref))
                            .map(|record| record.stays.clone())
                    };
                    self.across_current &= stays(&saved) == stays(&built);
                    if !unread.is_empty() {
                        wait(unread);
                        continue;
                    }
                }
                Err(error) => {
                    report.failures.push(format!("{day}: {error}"));
                    // The next pass picks up where this one did.
                    self.places_current = places_current;
                    self.waiting.add(day, "", waited);
                    continue;
                }
            }
            self.seen.insert(day.clone(), token);
        }
        let trash = trash_state(journal);
        if report.written + report.removed > 0 || !self.places_current || trash != self.trash {
            self.places_current = false;
            match recompute_places(journal, &days) {
                Ok(unread) => {
                    self.places_current = true;
                    self.trash = trash;
                    for day in unread {
                        // The next pass writes it again, if its folder opens.
                        self.seen.remove(&day);
                        let record = record_path(journal, &day);
                        if !can_replace(&record) {
                            let token = build_token_cached(journal, &day, cache);
                            self.waiting.add(&day, &token, vec![record]);
                        }
                    }
                }
                Err(error) => report.failures.push(format!("places: {error}")),
            }
            // A stay's spot can depend on the places.
            self.across_current = false;
        }
        if !self.across_current {
            self.show_long_stays(journal, tier, packs, directory, owner, cache, &mut report);
        }
        report
    }

    /// Write again each day that other days' records now tell something else of.
    /// The main loop can't: it reaches a stay's first day before the day its
    /// whole report is kept under, and never builds a day that sent nothing.
    #[allow(clippy::too_many_arguments)]
    fn show_long_stays(
        &mut self,
        journal: &Path,
        tier: &AreaTier,
        packs: Option<&Packs>,
        directory: &dyn DeviceDirectory,
        owner: &TimeZone,
        cache: &mut StreamTokenCache,
        report: &mut ReconcileReport,
    ) {
        // Read again: working out the places may have moved them.
        let store = match PlaceStore::read_strict(journal) {
            Ok(store) => store,
            Err(error) => {
                (report.failures).push(format!("places unreadable, long stays wait: {error}"));
                return;
            }
        };
        self.across_current = true;
        // A build here changes no day's own stays, so one reading serves all.
        let records = Records::new(journal);
        for day in &self.days {
            let kept = records.on(day);
            let (own, shown) = kept.as_ref().map_or((&[][..], ""), |record| {
                (record.stays.as_slice(), record.across.as_str())
            });
            let across = across::told(day, own, &records, &store, owner);
            if across == shown {
                continue;
            }
            let waited = self.waiting.end(day);
            let unread = match build_day(journal, day, tier, packs, &store, directory, owner) {
                Ok((rebuilt, unread)) => {
                    match rebuilt {
                        Rebuilt::Written => report.written += 1,
                        Rebuilt::Removed => report.removed += 1,
                        Rebuilt::Unchanged | Rebuilt::Nothing => {}
                    }
                    unread
                }
                Err(error) => {
                    report.failures.push(format!("{day}: {error}"));
                    self.across_current = false;
                    if !waited.is_empty() {
                        self.waiting.add(day, "", waited);
                    }
                    continue;
                }
            };
            if !unread.is_empty() {
                self.seen.remove(day);
                let token = build_token_cached(journal, day, cache);
                (report.unread).extend(
                    (unread.iter().filter(|path| !waited.contains(path)))
                        .map(|path| format!("{day}: couldn't read {}", path.display())),
                );
                self.waiting.add(day, &token, unread);
            }
        }
    }
}

/// Every stay and visit the days' build records hold, in day order.
pub fn all_stays(journal: &Path) -> Vec<StayRecord> {
    stays_on(journal, &recorded_days(journal))
}

/// [`all_stays`] for the days from `from` to `to`, and for as many on either
/// side as a stay shown on every day it covers can reach: its whole report is
/// kept under the day it ended, and its arrival under the day it began. No other
/// day's build record is opened.
///
/// What it returns can lie outside the range: count it by
/// [`crate::places::stay_dates`], cut to the range.
pub fn stays_through(journal: &Path, from: &str, to: &str) -> Vec<StayRecord> {
    stays_on(journal, &days_through(journal, from, to))
}

/// The days [`stays_through`] opens the build record of.
pub(crate) fn days_through(journal: &Path, from: &str, to: &str) -> Vec<String> {
    let mut days = recorded_days(journal);
    let (from, to) = across::reach(from, to);
    let (first, past) = day_range(&days, &from, &to);
    days.truncate(past);
    days.drain(..first.min(days.len()));
    days
}

/// Where the days from `from` to `to` start and stop in `days`, which are
/// in order.
fn day_range(days: &[String], from: &str, to: &str) -> (usize, usize) {
    (
        days.partition_point(|day| day.as_str() < from),
        days.partition_point(|day| day.as_str() <= to),
    )
}

/// Every day the journal holds, in order.
pub(crate) fn recorded_days(journal: &Path) -> Vec<String> {
    let mut days: Vec<String> = day_dirs(journal)
        .map(|days| days.into_keys().collect())
        .unwrap_or_default();
    days.sort_unstable();
    days
}

fn stays_on(journal: &Path, days: &[String]) -> Vec<StayRecord> {
    let mut stays = Vec::new();
    for day in days {
        if let Some(record) = read_build_record(journal, day) {
            stays.extend(record.stays);
        }
    }
    stays
}

/// One day's stays as its build record had them, and the record's
/// [`record_stamp`] from just before it was read.
pub(crate) struct StampedStays {
    pub(crate) day: String,
    pub(crate) stamp: Option<Option<FileStamp>>,
    pub(crate) stays: Vec<StayRecord>,
}

/// The stays of each of `days`, in order.
pub(crate) fn stamped_stays(journal: &Path, days: &[String]) -> Vec<StampedStays> {
    side_by_side(days, |day| StampedStays {
        day: day.clone(),
        stamp: record_stamp(journal, day),
        stays: read_build_record(journal, day).map_or_else(Vec::new, |record| record.stays),
    })
}

/// The stamp of a day's build record, itself `None` when the day has no record,
/// and nothing when that can't be told.
pub(crate) fn record_stamp(journal: &Path, day: &str) -> Option<Option<FileStamp>> {
    FileStamp::at(&record_path(journal, day)).ok()
}

/// Work out the places again from the recorded stays of `days`. Returns the
/// days whose record couldn't be read.
///
/// A place the owner touched whose stays are all gone stays dormant while one
/// of its days may still bring them back: something of that day is in the
/// trash or can't be read, or the day hasn't been rebuilt since its recordings
/// last changed (a recovery between the read of the stays and this pass).
fn recompute_places(journal: &Path, days: &[String]) -> std::io::Result<Vec<String>> {
    let mut stays = Vec::new();
    let mut unread = Vec::new();
    let mut partly = BTreeSet::new();
    for day in days {
        match saved_record(journal, day) {
            Ok(Some(record)) => {
                if record.source.ends_with(UNREAD) {
                    partly.insert(day.clone());
                }
                stays.extend(record.stays);
            }
            Ok(None) => {}
            Err(_) => unread.push(day.clone()),
        }
    }
    let trashed = solstone_core_trash::held_paths(journal);
    PlaceStore::update(journal, |store| {
        let held = |day: &str| {
            let in_trash = match &trashed {
                Ok(paths) => {
                    let prefix = format!("chronicle/{day}/");
                    paths.iter().any(|path| path.starts_with(&prefix))
                }
                // A trash that can't be read never lets an owner's name go.
                Err(_) => true,
            };
            // Not rebuilt since its recordings changed: a record that no
            // longer matches, or none yet for a day that holds location. A day
            // that can't be read may hold anything. Nor did the owner delete a
            // day that isn't there: a deletion leaves its folder.
            in_trash
                || !journal.join("chronicle").join(day).is_dir()
                || match saved_record(journal, day) {
                    Ok(Some(record)) => record.source != build_token(journal, day),
                    Ok(None) => holds_location(journal, day).unwrap_or(true),
                    Err(_) => true,
                }
        };
        crate::places::recompute_holding(store, &stays, &held, &partly);
    })?;
    Ok(unread)
}

/// What the trash holds, so the places pass runs again when it changes: an
/// erase moves no day's marker, and is what lets a dormant place go.
fn trash_state(journal: &Path) -> String {
    match solstone_core_trash::held_paths(journal) {
        Ok(paths) => paths.join("\n"),
        Err(error) => format!("unreadable: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::tests::{directory, fix, iphone_header, tier, write};

    const DAY: &str = "20261001";

    fn seed(root: &Path) {
        let header = iphone_header("full", "full");
        write(
            root,
            DAY,
            "phone_mobile-segment",
            "140000_300",
            &format!(
                "{header}\n{}\n{}\n",
                fix("2026-10-01T20:00:10Z", 39.7555, -105.2211, 10.0),
                fix("2026-10-01T20:04:10Z", 39.7556, -105.2212, 10.0)
            ),
        );
        write(
            root,
            DAY,
            "phone_mobile-segment",
            "150000_300",
            &format!(
                "{header}\n{}\n",
                r#"{"arrival":"2026-10-01T21:02:00Z","departure":"2026-10-01T22:40:00Z","h_acc":40,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#
            ),
        );
    }

    fn rebuild(root: &Path) -> Rebuilt {
        rebuild_day(
            root,
            DAY,
            tier(),
            None,
            &PlaceStore::default(),
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn location_save_and_removal_queue_without_waiting_for_the_index() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(root.path()),
            Default::default(),
        )
        .unwrap();
        assert_eq!(rebuild(root.path()), Rebuilt::Written);
        let expected = format!("{DAY}/{DAY_DOCUMENT}");
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(root.path())
                .unwrap()
                .keys
                .as_slice(),
            std::slice::from_ref(&expected)
        );
        drop(lease);
        assert_eq!(
            solstone_core_indexer_store::todo::drain(root.path(), Default::default())
                .unwrap()
                .failed,
            0
        );
        let conn = solstone_core_indexer_store::open_index_reader(root.path()).unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE path=?1 AND chunks MATCH 'Golden'",
                [&expected],
                |row| row.get(0),
            )
            .unwrap();
        assert!(count > 0);
        let check = solstone_core_indexer_store::scan::scan_journal(root.path(), false).unwrap();
        assert_eq!((check.indexed, check.removed), (0, 0));
        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(root.path()),
            Default::default(),
        )
        .unwrap();
        fs::remove_dir_all(
            root.path()
                .join("chronicle")
                .join(DAY)
                .join("phone_mobile-segment"),
        )
        .unwrap();
        rebuild(root.path());
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(root.path())
                .unwrap()
                .keys
                .as_slice(),
            std::slice::from_ref(&expected)
        );
        drop(lease);
        assert_eq!(
            solstone_core_indexer_store::todo::drain(root.path(), Default::default())
                .unwrap()
                .failed,
            0
        );
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM files WHERE path=?1",
                [&expected],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
        let check = solstone_core_indexer_store::scan::scan_journal(root.path(), false).unwrap();
        assert_eq!((check.indexed, check.removed), (0, 0));
    }

    #[test]
    fn a_check_in_is_told_as_one_and_never_as_a_device_or_a_photo() {
        let root = tempfile::tempdir().unwrap();
        crate::day::tests::write(
            root.path(),
            DAY,
            "import.facebook",
            "150000_300",
            concat!(
                r#"{"schema":"solstone.location.segment/1","kind":"location","source":"facebook","platform":"check_in","accuracy":"full","fix_count":0,"gap":false}"#,
                "\n",
                r#"{"schema":"solstone.location.sighting/1","t":"2026-10-01T21:02:00Z","lat":39.7527,"lon":-105.0001,"h_acc":100.0}"#,
                "\n"
            ),
        );
        assert_eq!(rebuild(root.path()), Rebuilt::Written);
        let text = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        assert!(
            text.contains("- a check-in near Denver, Colorado, United States, posted 15:02."),
            "{text}"
        );
        for word in ["visit", "phone", "photo", "arrived", "left"] {
            assert!(!text.contains(word), "{word} in {text}");
        }
        let day = crate::day::read_day(
            root.path(),
            DAY,
            tier(),
            None,
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        );
        assert_eq!(day.devices[0].word, "check-in");
        let stays = stay_records(&day);
        assert_eq!((stays.len(), stays[0].kind.as_str()), (1, "check_in"));
    }

    #[test]
    fn a_map_link_uses_the_same_words_as_the_indexed_day() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        assert_eq!(rebuild(root.path()), Rebuilt::Written);
        let text = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        let day = crate::day::read_day(
            root.path(),
            DAY,
            tier(),
            None,
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        );
        let indexed = solstone_core_format::chunker::format_markdown(&text).chunks;
        let store = PlaceStore::default();
        let keys: Vec<_> = day
            .entries
            .iter()
            .filter_map(|entry| entry_search_key(&day, &store, entry))
            .collect();
        assert_eq!(keys.len(), 2);
        assert_eq!(indexed.len(), keys.len());
        for (chunk, key) in indexed.iter().zip(keys) {
            let (_, body) = chunk.markdown.split_once("\n\n").unwrap();
            assert_eq!(
                key,
                solstone_core_format::stored_markdown::location_day::search_key(DAY, body)
            );
        }
    }

    #[test]
    fn the_document_holds_area_words_and_times_and_no_coordinates() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        assert_eq!(rebuild(root.path()), Rebuilt::Written);
        let text = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        assert!(text.starts_with("# location on Thursday, October 1, 2026\n"));
        assert!(text.contains(
            "- readings near Golden, Colorado, United States, 14:00 to 14:04: 2 readings from your iphone."
        ));
        assert!(text.contains(
            "- a visit your iphone reported near Denver, Colorado, United States: arrived 15:02, left 16:40."
        ));
        for coordinate in ["39.75", "105.2", "105.0"] {
            assert!(
                !text.contains(coordinate),
                "{coordinate} leaked into {text}"
            );
        }
        assert!(text.lines().any(|line| line.starts_with("- ")));
        let store = crate::places::PlaceStore {
            version: 1,
            places: vec![crate::places::Place {
                id: "named".to_owned(),
                latitude: 39.7527,
                longitude: -105.0001,
                name: Some("$source_packet".to_owned()),
                alias: None,
                hidden: false,
                days: Vec::new(),
                dormant: false,
            }],
        };
        assert_eq!(
            rebuild_day(
                root.path(),
                DAY,
                tier(),
                None,
                &store,
                &directory(),
                &solstone_core_time::zone("America/Denver").unwrap(),
            )
            .unwrap(),
            Rebuilt::Written
        );
        let named = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        assert!(named.contains("$source_packet"), "{named}");
        assert!(
            named
                .lines()
                .any(|line| { line.starts_with("- ") && line.contains("$source_packet") })
        );
        for coordinate in ["39.75", "105.2", "105.0"] {
            assert!(
                !named.contains(coordinate),
                "{coordinate} leaked into {named}"
            );
        }
        let record = read_build_record(root.path(), DAY).unwrap();
        assert_eq!((record.readings, record.visits, record.devices), (2, 1, 1));
        assert!(matches!(
            solstone_core_indexer_store::scan::rescan_file(
                root.path(),
                &document_path(root.path(), DAY)
            ),
            Ok(solstone_core_indexer_store::scan::RescanFileStatus::Indexed { .. })
        ));
    }

    #[test]
    fn with_the_download_a_stop_is_at_and_near_and_a_reading_is_in() {
        let root = tempfile::tempdir().unwrap();
        let header = iphone_header("full", "full");
        // The fixture's invented plaza is centred here; its coffee shop is
        // 30 m east and its diner 45 m south.
        write(
            root.path(),
            DAY,
            "phone_mobile-segment",
            "150000_300",
            &format!(
                "{header}\n{}\n{}\n",
                r#"{"arrival":"2026-10-01T21:02:00Z","departure":"2026-10-01T22:40:00Z","h_acc":48,"lat":39.7527,"lon":-105.0003,"schema":"solstone.location.visit/1"}"#,
                fix("2026-10-01T21:00:10Z", 39.7527, -105.0003, 8.0)
            ),
        );
        let packs = crate::accuracy::tests::fixture_packs();
        let built = rebuild_day(
            root.path(),
            DAY,
            tier(),
            Some(&packs),
            &PlaceStore::default(),
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        )
        .unwrap();
        assert_eq!(built, Rebuilt::Written);
        let text = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        assert!(
            text.contains("- readings in Lower Invented, Inventedville, Colorado, United States, at 15:00: 1 reading from your iphone."),
            "{text}"
        );
        assert!(
            text.contains("- a visit your iphone reported at Invented Plaza; near Invented Coffee (coffee shop) and Invented Diner (restaurant); in Lower Invented, Inventedville, Colorado, United States: arrived 15:02, left 16:40."),
            "{text}"
        );
        let record = read_build_record(root.path(), DAY).unwrap();
        assert_eq!(record.packs, "venues:fixture-1;containment:fixture-1");
        // Without the download the same day is named from the area tier.
        rebuild(root.path());
        let text = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        assert!(!text.contains("Invented"), "{text}");
        assert!(
            read_build_record(root.path(), DAY)
                .unwrap()
                .packs
                .is_empty()
        );
    }

    #[test]
    fn visits_on_two_dates_make_a_place_and_its_owner_name_reaches_search() {
        let root = tempfile::tempdir().unwrap();
        let header = iphone_header("full", "light");
        for (day, iso) in [("20261001", "2026-10-01"), ("20261002", "2026-10-02")] {
            write(
                root.path(),
                day,
                "phone_mobile-segment",
                "150000_300",
                &format!(
                    "{header}\n{{\"arrival\":\"{iso}T21:02:00Z\",\"departure\":\"{iso}T22:40:00Z\",\"h_acc\":20,\"lat\":39.7527,\"lon\":-105.0001,\"schema\":\"solstone.location.visit/1\"}}\n"
                ),
            );
        }
        let mut reconciler = Reconciler::default();
        let mut pass = || {
            reconciler.reconcile(
                root.path(),
                tier(),
                None,
                &directory(),
                &solstone_core_time::zone("America/Denver").unwrap(),
            )
        };
        let first = pass();
        assert_eq!((first.written, first.failures.len()), (2, 0), "{first:?}");
        let store = PlaceStore::read(root.path());
        assert_eq!(store.places.len(), 1);
        PlaceStore::update(root.path(), |store| {
            store.places[0].name = Some("the climbing gym".to_owned());
        })
        .unwrap();
        assert_eq!(
            pass().written,
            2,
            "a new name rewrites the days that use it"
        );
        let text = fs::read_to_string(document_path(root.path(), "20261002")).unwrap();
        assert!(
            text.contains("- a visit your iphone reported at the climbing gym (a place you named); near Denver"),
            "{text}"
        );
        assert_eq!(pass().written, 0);
        // An owner can type the alias verbatim. It is then literal in every
        // locale even though the indexed Markdown and build token stay equal.
        PlaceStore::update(root.path(), |store| {
            store.places[0].name = None;
            store.places[0].alias = Some(crate::places::Alias::Home);
        })
        .unwrap();
        assert_eq!(pass().written, 2);
        let path = document_path(root.path(), "20261002");
        let receipt =
            solstone_core_format::stored_markdown::day_projection_receipt(root.path(), &path)
                .unwrap();
        let before = fs::read(&receipt).unwrap();
        let markdown = fs::read(&path).unwrap();
        let build = fs::read(record_path(root.path(), "20261002")).unwrap();
        PlaceStore::update(root.path(), |store| {
            store.places[0].name = Some("home".into());
        })
        .unwrap();
        assert_eq!(pass().written, 0);
        let after = fs::read(&receipt).unwrap();
        assert_ne!(before, after);
        assert_eq!(fs::read(path).unwrap(), markdown);
        assert_eq!(
            fs::read(record_path(root.path(), "20261002")).unwrap(),
            build
        );
        assert_eq!(pass().written, 0);
        assert_eq!(fs::read(receipt).unwrap(), after);
        // Deleting both days' segments takes the place, and its name, away.
        for day in ["20261001", "20261002"] {
            fs::remove_dir_all(
                root.path()
                    .join("chronicle")
                    .join(day)
                    .join("phone_mobile-segment"),
            )
            .unwrap();
            solstone_core_journal_io::bump_stream_marker(root.path(), day).unwrap();
        }
        assert_eq!(pass().removed, 2);
        assert!(PlaceStore::read(root.path()).places.is_empty());
    }

    #[test]
    fn a_visit_completed_the_next_day_rewrites_its_arrival_day_and_counts_once() {
        let root = tempfile::tempdir().unwrap();
        let header = iphone_header("full", "light");
        let visit = |arrival: &str, departure: &str| {
            format!(
                "{header}\n{{\"arrival\":\"{arrival}\",\"departure\":{departure},\"h_acc\":20,\"lat\":39.7527,\"lon\":-105.0001,\"schema\":\"solstone.location.visit/1\"}}\n"
            )
        };
        write(
            root.path(),
            "20261001",
            "phone_mobile-segment",
            "211000_300",
            &visit("2026-10-02T03:10:00Z", "null"),
        );
        solstone_core_journal_io::bump_stream_marker(root.path(), "20261001").unwrap();
        let mut reconciler = Reconciler::default();
        let mut pass = || {
            reconciler.reconcile(
                root.path(),
                tier(),
                None,
                &directory(),
                &solstone_core_time::zone("America/Denver").unwrap(),
            )
        };
        assert_eq!(pass().written, 1);
        let text = fs::read_to_string(document_path(root.path(), "20261001")).unwrap();
        assert!(
            text.contains("arrived 21:10, no departure reported."),
            "{text}"
        );
        // The owner leaves after midnight: the complete report lands on the
        // next day, and the arrival day is written again without the orphan.
        write(
            root.path(),
            "20261002",
            "phone_mobile-segment",
            "080000_300",
            &visit("2026-10-02T03:11:00Z", "\"2026-10-02T14:00:00Z\""),
        );
        solstone_core_journal_io::bump_stream_marker(root.path(), "20261002").unwrap();
        assert_eq!(pass().written, 2);
        let text = fs::read_to_string(document_path(root.path(), "20261001")).unwrap();
        assert!(!text.contains("no departure reported"), "{text}");
        assert!(
            text.contains("arrived 21:11, left October 2 at 08:00."),
            "{text}"
        );
        let stays = all_stays(root.path());
        assert_eq!(stays.len(), 1, "{stays:?}");
        assert_eq!(stays[0].day, "20261002");
        assert_eq!(pass().written, 0);
    }

    #[test]
    fn downloading_the_packs_renames_every_day_once() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        let packs = crate::accuracy::tests::fixture_packs();
        let mut reconciler = Reconciler::default();
        let mut pass = |packs: Option<&Packs>| {
            reconciler.reconcile(
                root.path(),
                tier(),
                packs,
                &directory(),
                &solstone_core_time::zone("America/Denver").unwrap(),
            )
        };
        assert_eq!(pass(None).written, 1);
        assert_eq!(pass(None).written, 0);
        let renamed = pass(Some(&packs));
        assert_eq!(
            (renamed.written, renamed.failures.len()),
            (1, 0),
            "a new identity rewrites the day"
        );
        assert_eq!(pass(Some(&packs)).written, 0);
        assert_eq!(pass(None).written, 1, "removing them renames it back");
    }

    #[test]
    fn a_reading_far_from_any_town_reads_as_a_sentence_without_in() {
        let root = tempfile::tempdir().unwrap();
        let header = iphone_header("full", "full");
        write(
            root.path(),
            DAY,
            "phone_mobile-segment",
            "120000_300",
            &format!(
                "{header}\n{}\n",
                fix("2026-10-01T18:00:10Z", 43.0, -107.5, 10.0)
            ),
        );
        rebuild(root.path());
        let text = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        assert!(
            text.contains("- readings with no named town nearby (Wyoming, United States), at 12:00: 1 reading from your iphone."),
            "{text}"
        );
    }

    #[test]
    fn an_unchanged_day_writes_nothing_on_replay() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        rebuild(root.path());
        let before = fs::metadata(document_path(root.path(), DAY))
            .unwrap()
            .modified()
            .unwrap();
        assert_eq!(rebuild(root.path()), Rebuilt::Unchanged);
        let after = fs::metadata(document_path(root.path(), DAY))
            .unwrap()
            .modified()
            .unwrap();
        assert_eq!(before, after);
    }

    #[test]
    fn deleting_a_segment_rebuilds_from_what_survives_and_an_empty_day_loses_its_files() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        rebuild(root.path());
        let segments = root
            .path()
            .join("chronicle")
            .join(DAY)
            .join("phone_mobile-segment");
        fs::remove_dir_all(segments.join("150000_300")).unwrap();
        assert_eq!(rebuild(root.path()), Rebuilt::Written);
        let text = fs::read_to_string(document_path(root.path(), DAY)).unwrap();
        assert!(
            !text.contains("Denver"),
            "the deleted visit is gone: {text}"
        );
        fs::remove_dir_all(segments.join("140000_300")).unwrap();
        assert_eq!(rebuild(root.path()), Rebuilt::Removed);
        assert!(!document_path(root.path(), DAY).exists());
        assert!(!record_path(root.path(), DAY).exists());
    }

    #[test]
    fn a_reconcile_rebuilds_a_day_only_when_its_marker_moves() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        fs::create_dir_all(root.path().join("chronicle/20261002/laptop/090000_300")).unwrap();
        let mut reconciler = Reconciler::default();
        let pass = |reconciler: &mut Reconciler| {
            reconciler.reconcile(
                root.path(),
                tier(),
                None,
                &directory(),
                &solstone_core_time::zone("America/Denver").unwrap(),
            )
        };
        let first = pass(&mut reconciler);
        assert_eq!((first.checked, first.written, first.removed), (2, 1, 0));
        assert!(first.failures.is_empty(), "{:?}", first.failures);
        assert!(!document_path(root.path(), "20261002").exists());
        assert_eq!(pass(&mut reconciler).written, 0);

        fs::remove_dir_all(
            root.path()
                .join("chronicle")
                .join(DAY)
                .join("phone_mobile-segment/150000_300"),
        )
        .unwrap();
        assert_eq!(
            pass(&mut reconciler).written,
            0,
            "the marker has not moved yet"
        );
        solstone_core_journal_io::bump_stream_marker(root.path(), DAY).unwrap();
        assert_eq!(pass(&mut reconciler).written, 1);
        let mut fresh = Reconciler::default();
        assert_eq!(
            pass(&mut fresh).written,
            0,
            "a restart trusts a current record"
        );
    }

    fn wedged_files(dir: &Path) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.contains(".wedged-"))
            })
            .collect()
    }

    #[test]
    fn lazy_cache_skips_marker_reads_on_early_bailout_and_reads_after_repair() {
        let root = tempfile::tempdir().unwrap();
        let health_dir = root.path().join("chronicle/20261001/health");
        fs::create_dir_all(&health_dir).unwrap();
        let malformed = b"{corrupt marker";
        fs::write(health_dir.join("stream.updated"), malformed).unwrap();

        let hidden_path = root.path().join("solstone/apps/body/hidden-days.json");
        fs::create_dir_all(hidden_path.parent().unwrap()).unwrap();
        fs::write(&hidden_path, b"{unreadable").unwrap();

        let places_path = root.path().join("solstone/apps/map/places.json");
        fs::create_dir_all(places_path.parent().unwrap()).unwrap();
        fs::write(&places_path, b"{unreadable").unwrap();

        // Standalone Reconciler::reconcile must bail before opening any marker.
        let mut standalone = Reconciler::default();
        let standalone_report = standalone.reconcile(
            root.path(),
            tier(),
            None,
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        );
        assert!(!standalone_report.failures.is_empty());
        assert!(
            wedged_files(&health_dir).is_empty(),
            "standalone reconcile must not open markers when places.json is unreadable"
        );

        // Full reconcile_journal with both stores unreadable must also write zero copy-asides.
        let mut reconciler = Reconciler::default();
        let report = crate::reconcile_journal(root.path(), &mut reconciler).unwrap();
        assert!(!report.failures.is_empty());
        assert!(
            wedged_files(&health_dir).is_empty(),
            "reconcile_journal must stay lazy before early bailouts"
        );

        // Negative twin: repairing hidden-days.json on the same fixture allows BodyDays
        // to read the marker and triggers copy_aside of the exact malformed bytes.
        fs::write(&hidden_path, br#"{"days":[]}"#).unwrap();
        let _ = crate::reconcile_journal(root.path(), &mut reconciler).unwrap();
        let wedged = wedged_files(&health_dir);
        assert_eq!(
            wedged.len(),
            1,
            "expected one .wedged-* copy-aside after repair"
        );
        assert_eq!(fs::read(&wedged[0]).unwrap(), malformed);
    }

    #[test]
    fn build_token_cached_matches_uncached_across_all_marker_states_and_edges() {
        let root = tempfile::tempdir().unwrap();
        let write_raw = |day: &str, bytes: &[u8]| {
            let p = root
                .path()
                .join("chronicle")
                .join(day)
                .join("health/stream.updated");
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, bytes).unwrap();
        };

        // 20260230 (non-calendar) and 99991231 (tomorrow overflows) with versioned g1 (no fp).
        write_raw(
            "20260230",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        write_raw(
            "99991231",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );

        // 20261001: g1 without fp, tomorrow 20261002 absent -> "g1:+absent".
        write_raw(
            "20261001",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );

        // 20261010: g1 without fp, tomorrow 20261011 g2 with fp "fp" -> "g1:+g2:fp".
        write_raw(
            "20261010",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        write_raw(
            "20261011",
            br#"{"version":1,"generation":2,"fingerprint":"fp"}"#,
        );

        // 20261020: LegacyEmpty, tomorrow 20261021: MalformedNonEmpty.
        write_raw("20261020", b"");
        write_raw("20261021", b"{not-json");

        // 20261030: Absent, tomorrow 20261031: Io (directory at marker path).
        fs::create_dir_all(root.path().join("chronicle/20261031/health/stream.updated")).unwrap();

        let mut cache = StreamTokenCache::default();

        // Literal assertions on key edge cases (cold miss + warm hit).
        for (day, expected) in [
            ("20260230", "g1:+"),
            ("99991231", "g1:+"),
            ("20261001", "g1:+absent"),
            ("20261010", "g1:+g2:fp"),
        ] {
            assert_eq!(build_token(root.path(), day), expected, "uncached {day}");
            assert_eq!(
                build_token_cached(root.path(), day, &mut cache),
                expected,
                "cached cold {day}"
            );
            assert_eq!(
                build_token_cached(root.path(), day, &mut cache),
                expected,
                "cached warm {day}"
            );
        }

        // LegacyEmpty + MalformedNonEmpty parity.
        let uncached_legacy = build_token(root.path(), "20261020");
        assert!(uncached_legacy.starts_with("legacy:"), "{uncached_legacy}");
        assert!(uncached_legacy.contains("+malformed:"), "{uncached_legacy}");
        assert_eq!(
            build_token_cached(root.path(), "20261020", &mut cache),
            uncached_legacy
        );
        assert_eq!(
            build_token_cached(root.path(), "20261020", &mut cache),
            uncached_legacy
        );

        // Absent + Io parity.
        let uncached_io = build_token(root.path(), "20261030");
        assert!(
            uncached_io.starts_with("absent+unreadable:"),
            "{uncached_io}"
        );
        assert_eq!(
            build_token_cached(root.path(), "20261030", &mut cache),
            uncached_io
        );
        assert_eq!(
            build_token_cached(root.path(), "20261030", &mut cache),
            uncached_io
        );
    }

    #[test]
    fn steady_state_reconcile_reads_each_stream_marker_once_per_tick() {
        let root = tempfile::tempdir().unwrap();
        let days = ["20261001", "20261002", "20261003", "20261004"];
        let tomorrow_of_last = "20261005";
        for day in days {
            fs::create_dir_all(root.path().join("chronicle").join(day).join("health")).unwrap();
            solstone_core_journal_io::bump_stream_marker(root.path(), day).unwrap();
        }

        // Warm pass so steady state only checks tokens.
        let mut reconciler = Reconciler::default();
        let first = crate::reconcile_journal(root.path(), &mut reconciler).unwrap();
        assert_eq!(first.checked, days.len());
        assert!(first.failures.is_empty(), "{:?}", first.failures);

        // Steady-state reconcile_journal: 1 Stream read for each of D_1..=D_{N+1},
        // 1 Body read for each of D_1..=D_N, 0 Body reads for D_{N+1}.
        let (report, counts) = with_marker_read_counts(|| {
            crate::reconcile_journal(root.path(), &mut reconciler).unwrap()
        });
        assert_eq!(report.checked, days.len());
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        for day in days {
            assert_eq!(
                count_for(&counts, day, HealthMarkerKind::Stream),
                1,
                "reconcile_journal stream reads for {day}"
            );
            assert_eq!(
                count_for(&counts, day, HealthMarkerKind::Body),
                1,
                "reconcile_journal body reads for {day}"
            );
        }
        assert_eq!(
            count_for(&counts, tomorrow_of_last, HealthMarkerKind::Stream),
            1,
            "reconcile_journal stream reads for D_{{N+1}}"
        );
        assert_eq!(
            count_for(&counts, tomorrow_of_last, HealthMarkerKind::Body),
            0,
            "reconcile_journal must not read body marker for D_{{N+1}}"
        );
        let total_stream: usize = counts
            .iter()
            .filter(|((_, tag), _)| *tag == marker_kind_tag(HealthMarkerKind::Stream))
            .map(|(_, c)| *c)
            .sum();
        let total_body: usize = counts
            .iter()
            .filter(|((_, tag), _)| *tag == marker_kind_tag(HealthMarkerKind::Body))
            .map(|(_, c)| *c)
            .sum();
        assert_eq!(total_stream, days.len() + 1);
        assert_eq!(total_body, days.len());

        // Standalone Reconciler::reconcile steady state: 1 Stream read for each of D_1..=D_{N+1}.
        let (standalone_report, standalone_counts) = with_marker_read_counts(|| {
            reconciler.reconcile(
                root.path(),
                tier(),
                None,
                &directory(),
                &solstone_core_time::zone("America/Denver").unwrap(),
            )
        });
        assert_eq!(standalone_report.checked, days.len());
        assert!(standalone_report.failures.is_empty());
        for day in days
            .iter()
            .copied()
            .chain(std::iter::once(tomorrow_of_last))
        {
            assert_eq!(
                count_for(&standalone_counts, day, HealthMarkerKind::Stream),
                1,
                "standalone reconcile stream reads for {day}"
            );
        }
        let standalone_stream_total: usize = standalone_counts
            .iter()
            .filter(|((_, tag), _)| *tag == marker_kind_tag(HealthMarkerKind::Stream))
            .map(|(_, c)| *c)
            .sum();
        assert_eq!(standalone_stream_total, days.len() + 1);
    }

    #[test]
    fn rebuild_paths_bypass_stream_token_cache_and_persist_fresh_marker() {
        let root = tempfile::tempdir().unwrap();
        let untouched = "20261001";
        let target = "20261005"; // U != D + 1 and D != U + 1.

        // Untouched day U: empty day directory with g1 marker.
        fs::create_dir_all(root.path().join("chronicle").join(untouched)).unwrap();
        solstone_core_journal_io::bump_stream_marker(root.path(), untouched).unwrap();

        // Target day D: both location data and body data so both reconcilers rebuild,
        // with on-disk stream marker at g2.
        let header = iphone_header("full", "full");
        write(
            root.path(),
            target,
            "phone_mobile-segment",
            "140000_300",
            &format!(
                "{header}\n{}\n{}\n",
                fix("2026-10-05T20:00:10Z", 39.7555, -105.2211, 10.0),
                fix("2026-10-05T20:04:10Z", 39.7556, -105.2212, 10.0)
            ),
        );
        let body_dir = root
            .path()
            .join("chronicle")
            .join(target)
            .join("import.apple_health/060000_300");
        fs::create_dir_all(&body_dir).unwrap();
        let mut row = solstone_core_format::content::body_records::BodyRow::new(
            solstone_core_format::content::body_records::RowKind::Reading,
            "r1".into(),
            "apple_health",
            "HKQuantityTypeIdentifierHeartRate",
            "heart rate".into(),
        );
        row.start = Some("2026-10-05T06:00:00-06:00".into());
        row.value = Some("64".into());
        row.unit = Some("count/min".into());
        fs::write(
            body_dir.join(solstone_core_format::content::body_records::BODY_RECORDS_FILE),
            solstone_core_format::content::body_records::encode_rows(&[row]),
        )
        .unwrap();

        solstone_core_journal_io::bump_stream_marker(root.path(), target).unwrap();
        solstone_core_journal_io::bump_stream_marker(root.path(), target).unwrap();

        // Pre-seed cache with stale g1: for target day D while disk holds g2:.
        let mut cache = StreamTokenCache::default();
        cache.insert_for_test(target, "g1:");

        let mut reconciler = Reconciler::default();
        let (report, counts) = with_marker_read_counts(|| {
            reconciler
                .body
                .reconcile_with_cache(root.path(), &mut cache);
            reconciler.reconcile_with_cache(
                root.path(),
                tier(),
                None,
                &directory(),
                &solstone_core_time::zone("America/Denver").unwrap(),
                &mut cache,
            )
        });
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        assert_eq!(report.written, 1);

        // Both build records must persist fresh on-disk g2:, never stale g1:.
        let body_rec: serde_json::Value = serde_json::from_slice(
            &fs::read(
                root.path()
                    .join("chronicle")
                    .join(target)
                    .join("health/body.json"),
            )
            .unwrap(),
        )
        .unwrap();
        let body_source = body_rec["source"].as_str().unwrap();
        assert!(
            body_source.starts_with("g2:+"),
            "body.json must record fresh g2:, got {body_source}"
        );
        let loc_rec = read_build_record(root.path(), target).expect("location.json");
        assert!(
            loc_rec.source.starts_with("g2:+"),
            "location.json must record fresh g2:, got {}",
            loc_rec.source
        );

        // Target day D was cached at check time (0 reads) and read fresh twice during rebuilds
        // (1 from BodyDays rebuild + 1 from Reconciler rebuild) = 2 total Stream reads.
        // Untouched day U had 1 Stream read (cached across both reconcilers).
        assert_eq!(count_for(&counts, target, HealthMarkerKind::Stream), 2);
        assert_eq!(count_for(&counts, untouched, HealthMarkerKind::Stream), 1);
    }
}

#[cfg(test)]
#[path = "hidden_places_tests.rs"]
mod hidden_places_tests;
