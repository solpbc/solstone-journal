// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only ICS calendar source parsing.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::Path;

use jiff::civil::{Date, DateTime};
use jiff::tz::{Offset, TimeZone};
use jiff::{SignedDuration, Timestamp, ZonedDateTime};
use serde_json::{Map, Value, json};
use solstone_core_import::{ImportPreview, RegistrySource};
use solstone_core_time::Precision;
use zip::ZipArchive;

use crate::ics_calendar::{
    Calendar, CalendarDateTime, DatePerhapsTime, Event, Parameter, Property, parse_ical_date,
    parse_ical_datetime,
};
use crate::ics_notes::{ImportNotes, ImportStamp, MAX_IMPORT_LINES, Placement, SourceEvent};
use crate::save::{RenderedImport, SegmentFile};
use crate::shared::day_key;

/// A calendar person read from an organizer or attendee property.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalendarAttendee {
    pub name: String,
    pub email: String,
}

/// A calendar event's read-only source facts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalendarEntry {
    pub title: String,
    pub content: String,
    pub create_ts: Timestamp,
    pub ts: Option<String>,
    pub end_ts: Option<String>,
    pub duration_minutes: Option<i64>,
    pub location: Option<String>,
    pub attendees: Vec<CalendarAttendee>,
    pub recurrence: Option<String>,
    pub(crate) title_fallback: bool,
    pub(crate) recurrence_structured:
        Option<solstone_core_format::stored_markdown::imported::EventRecurrence>,
}

/// Failure while reading or decoding calendar source material.
#[derive(Debug)]
pub enum IcsError {
    Read {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    Archive {
        path: std::path::PathBuf,
        source: zip::result::ZipError,
    },
}

impl fmt::Display for IcsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::Archive { path, source } => write!(formatter, "{}: {source}", path.display()),
        }
    }
}

impl Error for IcsError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Archive { source, .. } => Some(source),
        }
    }
}

/// Return whether a path has the reference ICS source shape.
#[must_use]
pub fn detect(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    if has_extension(path, "ics") {
        return true;
    }
    if !has_extension(path, "zip") {
        return false;
    }

    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(archive) = ZipArchive::new(file) else {
        return false;
    };
    let Ok((_archive, names)) = crate::zip_names::prove_open_zip(archive) else {
        return false;
    };
    names
        .iter()
        .any(|name| name.to_ascii_lowercase().ends_with(".ics"))
}

/// Read source calendars into in-memory event facts without mutating the source.
/// A floating or all-day time, which names no zone, is read in `zone`.
pub fn parse_events(path: &Path, zone: &TimeZone) -> Result<Vec<CalendarEntry>, IcsError> {
    Ok(parse_ics_data(extract_ics_data(path)?, zone))
}

/// Aggregate a calendar source into the fixed import preview contract, on the zone's days.
pub fn preview(path: &Path, zone: &TimeZone) -> Result<ImportPreview, IcsError> {
    let locale = solstone_core_cli_copy::cli_locale();
    let data = extract_ics_data(path)?;
    if data.is_empty() {
        return Ok(ImportPreview {
            date_range: (String::new(), String::new()),
            item_count: 0,
            entity_count: 0,
            summary: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.importer.preview.ics.none",
                &[],
            ),
        });
    }
    let entries = parse_ics_data(data, zone);
    if entries.is_empty() {
        return Ok(ImportPreview {
            date_range: (String::new(), String::new()),
            item_count: 0,
            entity_count: 0,
            summary: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.importer.preview.ics.no.events",
                &[],
            ),
        });
    }

    let mut days = entries
        .iter()
        .map(|entry| day_key(entry.create_ts, zone))
        .collect::<Vec<_>>();
    days.sort_unstable();
    let emails = entries
        .iter()
        .flat_map(|entry| {
            entry
                .attendees
                .iter()
                .map(|attendee| attendee.email.as_str())
        })
        .collect::<HashSet<_>>();
    let item_count = u64::try_from(entries.len()).expect("entry count fits u64");
    let entity_count = u64::try_from(emails.len()).expect("email count fits u64");
    let events =
        crate::save::cardinal_count(locale, "journal.cli.importer.count.event", item_count);
    let attendees =
        crate::save::cardinal_count(locale, "journal.cli.importer.count.attendee", entity_count);

    Ok(ImportPreview {
        date_range: (days[0].clone(), days[days.len() - 1].clone()),
        item_count,
        entity_count,
        summary: solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.importer.preview.ics.counts",
            [("events", &events), ("attendees", &attendees)],
        ),
    })
}

/// The transcript file a calendar segment carries.
pub const TRANSCRIPT_FILE: &str = "event_transcript.md";

/// Render a calendar for saving.
///
/// Each event is placed at the moment it was created or last changed, not when it is
/// scheduled: the journal keeps when something entered the owner's life, and talents
/// read what it is about.
pub fn render(path: &Path, zone: &TimeZone) -> Result<RenderedImport, IcsError> {
    render_with_notes(path, zone, None)
}

/// Render a calendar for saving, and with an import's stamp also the calendar
/// note files that list each event under the days it happens.
///
/// Each window's notes sit beside its transcript, stamped at the instant that
/// placed each event, in the journal zone's offset.
pub fn render_with_notes(
    path: &Path,
    zone: &TimeZone,
    stamp: Option<&ImportStamp>,
) -> Result<RenderedImport, IcsError> {
    render_with_line_cap(path, zone, stamp, MAX_IMPORT_LINES)
}

pub(crate) fn render_with_line_cap(
    path: &Path,
    zone: &TimeZone,
    stamp: Option<&ImportStamp>,
    line_cap: usize,
) -> Result<RenderedImport, IcsError> {
    let members = extract_ics_members(path)?;
    let calendars = members
        .into_iter()
        .filter_map(|(member, data)| {
            let contents = String::from_utf8(data).ok()?;
            let calendar = Calendar::parse(&contents)?;
            Some((member, calendar))
        })
        .collect::<Vec<_>>();
    let mut sources = Vec::new();
    for (member, calendar) in &calendars {
        let name = calendar
            .property_value("X-WR-CALNAME")
            .or_else(|| calendar.get_name())
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .or_else(|| member.clone());
        for event in calendar.events() {
            sources.push(SourceEvent {
                event,
                calendar: name.clone(),
            });
        }
    }
    let entries = sources
        .iter()
        .map(|source| parse_event(source.event, zone))
        .collect::<Vec<_>>();
    // Calendar notes are stamped only by a readable change time, never by the
    // start a transcript falls back to.
    let placements = sources
        .iter()
        .zip(&entries)
        .map(|(source, entry)| match entry {
            None => Placement::NotPlaced,
            Some(entry) => match change_time(source.event, zone) {
                Some(_) => Placement::Stamped(entry.create_ts),
                None => Placement::Unstamped,
            },
        })
        .collect::<Vec<_>>();
    let mut notes =
        stamp.map(|stamp| ImportNotes::new(&sources, placements, stamp, zone, line_cap));
    let entries = entries
        .into_iter()
        .enumerate()
        .filter_map(|(index, entry)| entry.map(|entry| (entry, index)))
        .collect::<Vec<_>>();
    let entry_count = u64::try_from(entries.len()).expect("event count fits u64");
    let stream = format!("import.{}", RegistrySource::Ics.name());
    // A window closes where the zone's offset changes, so each calendar file's
    // times read in one offset inside its segment.
    let windows = crate::shared::window_by_offset(
        entries
            .into_iter()
            .map(|(entry, index)| (entry.create_ts, (entry, index)))
            .collect(),
        zone,
    );
    let mut files = Vec::with_capacity(windows.len());
    let mut items = Vec::new();
    for window in &windows {
        let mut doc = solstone_core_format::stored_markdown::Document::default();
        for (idx, (_, (entry, _))) in window.items.iter().enumerate() {
            if idx > 0 {
                doc.push_str("\n\n");
            }
            push_event_markdown(&mut doc, entry, zone);
        }
        doc.push_str("\n");
        let display_receipt = match doc.display_receipt_bytes() {
            Ok(bytes) => bytes,
            Err(error) => {
                log::warn!("ics display metadata unavailable: {error}");
                None
            }
        };
        files.push(SegmentFile {
            day: window.day.clone(),
            segment: window.segment_key.clone(),
            name: TRANSCRIPT_FILE.to_owned(),
            calendar: false,
            contents: doc.into_text(),
            units: window.items.len() as u64,
            display_receipt,
        });
        let records = match notes.as_mut() {
            Some(notes) => crate::ics_notes::one_per_identity(
                window
                    .items
                    .iter()
                    .flat_map(|(_, (_, index))| notes.lines(*index))
                    .collect(),
            ),
            None => Vec::new(),
        };
        for (name, bytes) in solstone_core_format::calendar::write_calendar_files(records) {
            files.push(SegmentFile {
                day: window.day.clone(),
                segment: window.segment_key.clone(),
                name,
                calendar: true,
                contents: String::from_utf8(bytes).expect("calendar notes are UTF-8"),
                units: 0,
                display_receipt: None,
            });
        }
        for (_, (entry, _)) in &window.items {
            items.push(event_item(
                items.len(),
                entry,
                &window.day,
                &window.segment_key,
                &stream,
                zone,
            ));
        }
    }
    let days = windows
        .iter()
        .map(|window| window.day.as_str())
        .collect::<HashSet<_>>()
        .len();
    let counts = notes.as_ref().map(ImportNotes::counts).unwrap_or_default();
    Ok(RenderedImport {
        skipped: 0,
        source: RegistrySource::Ics,
        files,
        items,
        entries: entry_count,
        summary: crate::save::ics_summary(entry_count, days, &counts),
        previous_text: Default::default(),
        calendar_counts: counts,
    })
}

fn push_event_markdown(
    doc: &mut solstone_core_format::stored_markdown::Document,
    entry: &CalendarEntry,
    zone: &TimeZone,
) {
    use solstone_core_format::stored_markdown::imported::Copy;

    doc.push_str(&format!("## {}", entry.title));
    if let Some(days) = all_day_span(entry) {
        let start = entry
            .ts
            .as_deref()
            .unwrap_or_default()
            .get(..10)
            .unwrap_or_default();
        doc.push_str("\n");
        doc.push_imported(Copy::EventAllDay {
            date: start.to_owned(),
            days,
        });
    } else if let Some(start) = entry.ts.as_deref().and_then(|ts| wall_time(ts, zone)) {
        let mut when = start.strftime("%Y-%m-%d %I:%M %p").to_string();
        if let Some(end) = entry.end_ts.as_deref().and_then(|ts| wall_time(ts, zone)) {
            when.push_str(&format!(" – {}", end.strftime("%I:%M %p")));
        }
        doc.push_str("\n");
        if let Some(minutes) = entry.duration_minutes {
            doc.push_imported(Copy::EventTimedDuration { when, minutes });
        } else {
            doc.push_str(&format!("**{when}**"));
        }
    }
    if let Some(recurrence) = &entry.recurrence_structured {
        doc.push_str("\n");
        doc.push_imported(Copy::EventRepeats {
            recurrence: recurrence.clone(),
        });
    } else if let Some(recurrence) = &entry.recurrence {
        doc.push_str(&format!("\nRepeats: {recurrence}"));
    }
    if let Some(location) = &entry.location {
        doc.push_str("\n");
        doc.push_imported(Copy::EventWhere {
            location: location.clone(),
        });
    }
    if let Some(names) =
        solstone_core_format::stored_markdown::TextList::from_items(attendee_names(entry))
    {
        doc.push_str("\n");
        doc.push_imported(Copy::EventWith { names });
    }
    if !entry.content.is_empty() {
        doc.push_str("\n\n");
        doc.push_str(&entry.content);
    }
}

fn event_item(
    index: usize,
    entry: &CalendarEntry,
    day: &str,
    segment: &str,
    stream: &str,
    zone: &TimeZone,
) -> Value {
    let mut meta = Map::new();
    let start = entry.ts.as_deref().and_then(|ts| wall_time(ts, zone));
    let end = entry.end_ts.as_deref().and_then(|ts| wall_time(ts, zone));
    let time_range = start
        .zip(end)
        .filter(|_| all_day_span(entry).is_none())
        .map(|(start, end)| {
            format!(
                "{}–{}",
                clock(&start.strftime("%I:%M %p").to_string()),
                clock(&end.strftime("%I:%M %p").to_string())
            )
        });
    if let Some(range) = &time_range {
        meta.insert("time_range".to_owned(), json!(range));
    }
    if let Some(location) = &entry.location {
        meta.insert("location".to_owned(), json!(location));
    }
    if let Some(minutes) = entry.duration_minutes {
        meta.insert("duration_minutes".to_owned(), json!(minutes));
    }
    let names = attendee_names(entry);
    if !names.is_empty() {
        meta.insert("attendee_count".to_owned(), json!(names.len()));
        meta.insert(
            "attendee_names".to_owned(),
            json!(names.iter().take(5).collect::<Vec<_>>()),
        );
    }
    if let Some(recurrence) = &entry.recurrence {
        meta.insert("recurrence".to_owned(), json!(recurrence));
    }
    let all_day_days = all_day_span(entry);
    let description = entry.content.trim();
    let preview = if description.is_empty() {
        let mut parts = Vec::new();
        parts.extend(time_range.clone());
        parts.extend(all_day_days.map(|days| match days {
            1 => "all day".to_owned(),
            days => format!("{days} days"),
        }));
        parts.extend(entry.location.clone());
        if !names.is_empty() {
            parts.push(names.iter().take(5).cloned().collect::<Vec<_>>().join(", "));
        }
        parts.extend(entry.recurrence.clone());
        parts.join(" · ")
    } else {
        description.to_owned()
    };
    let mut item = json!({
        "id": format!("event-{index}"),
        "title": entry.title,
        "date": day,
        "type": "event",
        "preview": preview.chars().take(200).collect::<String>(),
        "meta": meta,
        "segments": [{ "day": day, "key": segment, "stream": stream }],
    });
    let has_meta_preview = description.is_empty()
        && (all_day_days.is_some() || entry.recurrence_structured.is_some() || names.len() >= 2);
    if entry.title_fallback
        || all_day_days.is_some()
        || entry.recurrence_structured.is_some()
        || has_meta_preview
    {
        let mut display = Map::new();
        if entry.title_fallback {
            display.insert("title_fallback".to_owned(), json!("event_untitled"));
        }
        if let Some(days) = all_day_days {
            display.insert("all_day_days".to_owned(), json!(days));
        }
        if let Some(recurrence) = &entry.recurrence_structured
            && let Ok(value) = serde_json::to_value(recurrence)
        {
            display.insert("recurrence".to_owned(), value);
        }
        if has_meta_preview {
            display.insert("preview_from_meta".to_owned(), json!(true));
        }
        item["display"] = Value::Object(display);
    }
    item
}

fn attendee_names(entry: &CalendarEntry) -> Vec<String> {
    entry
        .attendees
        .iter()
        .map(|attendee| {
            if attendee.name.is_empty() {
                attendee.email.clone()
            } else {
                attendee.name.clone()
            }
        })
        .collect()
}

/// How many days an all-day event spans: floating midnight to midnight, whole days apart.
fn all_day_span(entry: &CalendarEntry) -> Option<i64> {
    let floating_midnight = |value: Option<&str>| {
        value.is_some_and(|value| value.len() == 19 && value.ends_with("T00:00:00"))
    };
    let minutes = entry.duration_minutes?;
    (floating_midnight(entry.ts.as_deref())
        && floating_midnight(entry.end_ts.as_deref())
        && minutes > 0
        && minutes % (24 * 60) == 0)
        .then_some(minutes / (24 * 60))
}

/// An event time as the owner would read it: a zoned time in the owner's zone, a floating
/// or all-day time as written.
fn wall_time(value: &str, zone: &TimeZone) -> Option<DateTime> {
    solstone_core_time::parse_rfc3339(value)
        .map(|time| time.with_time_zone(zone.clone()).datetime())
        .ok()
        .or_else(|| DateTime::strptime("%Y-%m-%dT%H:%M:%S", value).ok())
}

fn clock(value: &str) -> &str {
    value.strip_prefix('0').unwrap_or(value)
}

fn parse_ics_data(data: Vec<Vec<u8>>, zone: &TimeZone) -> Vec<CalendarEntry> {
    let mut entries = Vec::new();
    for data in data {
        // Python treats an unreadable calendar blob as a zero-event calendar, so one malformed
        // member cannot prevent previewing the other members of an archive.
        let Ok(contents) = String::from_utf8(data) else {
            continue;
        };
        let Some(calendar) = Calendar::parse(&contents) else {
            continue;
        };
        entries.extend(
            calendar
                .events()
                .filter_map(|event| parse_event(event, zone)),
        );
    }
    entries
}

fn extract_ics_data(path: &Path) -> Result<Vec<Vec<u8>>, IcsError> {
    Ok(extract_ics_members(path)?
        .into_iter()
        .map(|(_, data)| data)
        .collect())
}

/// One calendar's bytes, with the calendar name its archive member gives.
type IcsMember = (Option<String>, Vec<u8>);

/// Each calendar in the source, with the calendar name its archive member
/// gives (an export of several calendars holds one file per calendar).
fn extract_ics_members(path: &Path) -> Result<Vec<IcsMember>, IcsError> {
    if has_extension(path, "ics") {
        return fs::read(path)
            .map(|data| vec![(None, data)])
            .map_err(|source| IcsError::Read {
                path: path.to_path_buf(),
                source,
            });
    }
    if !has_extension(path, "zip") {
        return Ok(Vec::new());
    }

    let file = fs::File::open(path).map_err(|source| IcsError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let archive = ZipArchive::new(file).map_err(|source| IcsError::Archive {
        path: path.to_path_buf(),
        source,
    })?;
    let (mut archive, names) =
        crate::zip_names::prove_open_zip(archive).map_err(|failure| IcsError::Archive {
            path: path.to_path_buf(),
            source: crate::zip_names::zip2_failure_to_zip_error(failure),
        })?;
    let mut data = Vec::new();
    for (index, name) in names.iter().enumerate() {
        if !name.to_ascii_lowercase().ends_with(".ics") {
            continue;
        }
        let mut entry = archive
            .by_index(index)
            .map_err(|source| IcsError::Archive {
                path: path.to_path_buf(),
                source,
            })?;
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|source| IcsError::Read {
                path: path.to_path_buf(),
                source,
            })?;
        let member = Path::new(name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(str::trim)
            .filter(|stem| !stem.is_empty())
            .map(str::to_owned);
        data.push((member, bytes));
    }
    Ok(data)
}

fn parse_event(event: &Event, zone: &TimeZone) -> Option<CalendarEntry> {
    let create_ts = creation_timestamp(event, zone)?;
    let start = event.get_start();
    let end = event.get_end();
    let mut attendees = Vec::new();
    let mut seen_emails = HashSet::new();

    if let Some(organizer) = event.properties().get("ORGANIZER").and_then(parse_attendee) {
        push_attendee(&mut attendees, &mut seen_emails, organizer);
    }
    if let Some(raw_attendees) = event.multi_properties().get("ATTENDEE") {
        for attendee in raw_attendees.iter().filter_map(parse_attendee) {
            push_attendee(&mut attendees, &mut seen_emails, attendee);
        }
    }

    let recurrence_structured = event
        .property_value("RRULE")
        .and_then(parse_rrule_structured);
    let recurrence = recurrence_structured
        .as_ref()
        .map(|rule| rule.render(solstone_core_window_catalog::ENGLISH));
    let summary = nonempty(event.property_value("SUMMARY"));
    let title_fallback = summary.is_none();
    Some(CalendarEntry {
        title: summary.unwrap_or("Untitled event").to_owned(),
        content: event
            .property_value("DESCRIPTION")
            .unwrap_or_default()
            .to_owned(),
        create_ts,
        ts: start.as_ref().and_then(date_perhaps_time_iso),
        end_ts: end.as_ref().and_then(date_perhaps_time_iso),
        duration_minutes: start
            .as_ref()
            .zip(end.as_ref())
            .and_then(|(start, end)| duration_minutes(start, end, zone)),
        location: nonempty(event.property_value("LOCATION")).map(str::to_owned),
        attendees,
        recurrence,
        title_fallback,
        recurrence_structured,
    })
}

/// The change time a calendar note is stamped with: the event's
/// `LAST-MODIFIED`, or with none its `CREATED`. One that is present but
/// unreadable gives none; the start a transcript may fall back to never does.
fn change_time(event: &Event, zone: &TimeZone) -> Option<Timestamp> {
    let properties = event.properties();
    let property = properties
        .get("LAST-MODIFIED")
        .or_else(|| properties.get("CREATED"))?;
    DatePerhapsTime::from_property(property)
        .as_ref()
        .and_then(|value| date_perhaps_time_utc(value, zone))
}

fn creation_timestamp(event: &Event, zone: &TimeZone) -> Option<Timestamp> {
    ["LAST-MODIFIED", "CREATED"]
        .into_iter()
        .find_map(|field| {
            event
                .properties()
                .get(field)
                .and_then(DatePerhapsTime::from_property)
                .as_ref()
                .and_then(|value| date_perhaps_time_utc(value, zone))
        })
        .or_else(|| {
            event
                .get_start()
                .as_ref()
                .and_then(|value| date_perhaps_time_utc(value, zone))
        })
}

/// The instant of a calendar time. A time that names its own zone keeps it; a
/// floating time or an all-day date names none, so it is read in `zone`.
fn date_perhaps_time_utc(value: &DatePerhapsTime, zone: &TimeZone) -> Option<Timestamp> {
    match value {
        DatePerhapsTime::Date(date) => {
            in_zone(date.to_datetime(jiff::civil::Time::midnight()), zone)
        }
        DatePerhapsTime::DateTime(CalendarDateTime::Floating(date_time)) => {
            in_zone(*date_time, zone)
        }
        DatePerhapsTime::DateTime(date_time) => date_time
            .try_into_utc()
            .or_else(|| mapped_zone_time(date_time).map(|time| time.timestamp())),
    }
}

/// A time whose `TZID` the parser cannot read, such as a Windows zone name as
/// Outlook writes it, read through the same zone table the calendar notes use.
fn mapped_zone_time(value: &CalendarDateTime) -> Option<ZonedDateTime> {
    let CalendarDateTime::WithTimezone { date_time, tzid } = value else {
        return None;
    };
    let zone = crate::ics_notes::resolve_zone(tzid)?;
    solstone_core_time::from_local(&zone, *date_time).earliest()
}

/// A wall time in `zone`; one the clocks skip reads an hour on, as it would on
/// a clock that sprang forward.
fn in_zone(wall: DateTime, zone: &TimeZone) -> Option<Timestamp> {
    solstone_core_time::from_local(zone, wall)
        .earliest()
        .or_else(|| {
            let later = wall.checked_add(SignedDuration::from_hours(1)).ok()?;
            solstone_core_time::from_local(zone, later).earliest()
        })
        .map(|instant| instant.timestamp())
}

fn date_perhaps_time_iso(value: &DatePerhapsTime) -> Option<String> {
    match value {
        DatePerhapsTime::Date(date) => Some(
            date.to_datetime(jiff::civil::Time::midnight())
                .strftime("%Y-%m-%dT%H:%M:%S")
                .to_string(),
        ),
        DatePerhapsTime::DateTime(CalendarDateTime::Floating(date_time)) => {
            Some(date_time.strftime("%Y-%m-%dT%H:%M:%S").to_string())
        }
        DatePerhapsTime::DateTime(CalendarDateTime::Utc(date_time)) => {
            Some(solstone_core_time::utc_rfc3339(*date_time))
        }
        DatePerhapsTime::DateTime(date_time @ CalendarDateTime::WithTimezone { .. }) => {
            let written = |time: ZonedDateTime| {
                solstone_core_time::zoned_rfc3339(&time, Precision::AutoSi, false)
            };
            if date_time.try_into_utc().is_none() {
                return mapped_zone_time(date_time).map(written);
            }
            date_time.with_zone().map(written)
        }
    }
}

fn duration_minutes(
    start: &DatePerhapsTime,
    end: &DatePerhapsTime,
    zone: &TimeZone,
) -> Option<i64> {
    let duration = if has_offset(start) != has_offset(end) {
        naive_wall_time(end).duration_since(naive_wall_time(start))
    } else {
        date_perhaps_time_utc(end, zone)?.duration_since(date_perhaps_time_utc(start, zone)?)
    };
    Some((duration.as_secs() / 60).max(0))
}

fn naive_wall_time(value: &DatePerhapsTime) -> DateTime {
    match value {
        DatePerhapsTime::Date(date) => date.to_datetime(jiff::civil::Time::midnight()),
        DatePerhapsTime::DateTime(CalendarDateTime::Floating(date_time)) => *date_time,
        DatePerhapsTime::DateTime(CalendarDateTime::Utc(date_time)) => {
            Offset::UTC.to_datetime(*date_time)
        }
        DatePerhapsTime::DateTime(CalendarDateTime::WithTimezone { date_time, .. }) => *date_time,
    }
}

fn has_offset(value: &DatePerhapsTime) -> bool {
    matches!(
        value,
        DatePerhapsTime::DateTime(CalendarDateTime::Utc(_) | CalendarDateTime::WithTimezone { .. })
    )
}

fn parse_attendee(property: &Property) -> Option<CalendarAttendee> {
    let email = property
        .value()
        .trim()
        .strip_prefix("mailto:")
        .or_else(|| property.value().trim().strip_prefix("MAILTO:"))
        .unwrap_or(property.value().trim())
        .trim();
    if email.is_empty() || !email.contains('@') {
        return None;
    }
    let name = property
        .params()
        .get("CN")
        .map_or("", Parameter::value)
        .trim()
        .to_owned();
    Some(CalendarAttendee {
        name,
        email: email.to_ascii_lowercase(),
    })
}

fn push_attendee(
    attendees: &mut Vec<CalendarAttendee>,
    seen_emails: &mut HashSet<String>,
    attendee: CalendarAttendee,
) {
    if seen_emails.insert(attendee.email.clone()) {
        attendees.push(attendee);
    }
}

pub(crate) fn parse_rrule_structured(
    value: &str,
) -> Option<solstone_core_format::stored_markdown::imported::EventRecurrence> {
    use solstone_core_format::stored_markdown::imported::{
        EventRecurrence, MonthToken, RecurrenceFrequency, WeekdayToken,
    };

    let fields = value
        .split(';')
        .filter_map(|part| part.split_once('='))
        .collect::<std::collections::HashMap<_, _>>();
    let frequency = match *fields.get("FREQ")? {
        "DAILY" => RecurrenceFrequency::Daily,
        "WEEKLY" => RecurrenceFrequency::Weekly,
        "MONTHLY" => RecurrenceFrequency::Monthly,
        "YEARLY" => RecurrenceFrequency::Yearly,
        _ => return None,
    };
    let interval = fields
        .get("INTERVAL")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(1);
    // Each entry's number, such as the 1 in `1MO`, and its weekday.
    let days = fields
        .get("BYDAY")
        .map(|days| {
            days.split(',')
                .map(|day| {
                    let weekday = day.trim_matches(|character: char| {
                        character.is_ascii_digit() || character == '+' || character == '-'
                    });
                    (day.strip_suffix(weekday).unwrap_or_default(), weekday)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut by_day = days
        .iter()
        .map(|(_, weekday)| match *weekday {
            "MO" => WeekdayToken::Mon,
            "TU" => WeekdayToken::Tue,
            "WE" => WeekdayToken::Wed,
            "TH" => WeekdayToken::Thu,
            "FR" => WeekdayToken::Fri,
            "SA" => WeekdayToken::Sat,
            "SU" => WeekdayToken::Sun,
            other => WeekdayToken::Other(other.to_owned()),
        })
        .collect::<Vec<_>>();
    let mut by_month_day = fields.get("BYMONTHDAY").map(|days| (*days).to_owned());
    let mut by_month = fields
        .get("BYMONTH")
        .map(|months| {
            months
                .split(',')
                .map(|month| match month {
                    "1" => MonthToken::Jan,
                    "2" => MonthToken::Feb,
                    "3" => MonthToken::Mar,
                    "4" => MonthToken::Apr,
                    "5" => MonthToken::May,
                    "6" => MonthToken::Jun,
                    "7" => MonthToken::Jul,
                    "8" => MonthToken::Aug,
                    "9" => MonthToken::Sep,
                    "10" => MonthToken::Oct,
                    "11" => MonthToken::Nov,
                    "12" => MonthToken::Dec,
                    other => MonthToken::Other(other.to_owned()),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    // A part that can't be said truly is left out, so the description is less
    // exact but never names a day the event isn't on.
    let mut by_nth_day = Vec::new();
    if let Some(position) = fields.get("BYSETPOS") {
        // The position picks among the period's dates, which are one weekday's
        // only when nothing but the month narrows them.
        let one_month = match frequency {
            RecurrenceFrequency::Monthly => true,
            RecurrenceFrequency::Yearly => by_month.len() == 1,
            RecurrenceFrequency::Daily | RecurrenceFrequency::Weekly => false,
        };
        let only_weekday = fields.keys().all(|name| {
            !name.starts_with("BY") || matches!(*name, "BYDAY" | "BYMONTH" | "BYSETPOS")
        });
        if one_month
            && only_weekday
            && let [("", weekday)] = days.as_slice()
        {
            by_nth_day.extend(nth_weekday(position, weekday));
        }
        by_day.clear();
        by_month_day = None;
        if frequency == RecurrenceFrequency::Yearly && by_month.len() > 1 {
            by_month.clear();
        }
    } else if matches!(
        frequency,
        RecurrenceFrequency::Monthly | RecurrenceFrequency::Yearly
    ) && days.iter().any(|(number, _)| !number.is_empty())
    {
        by_nth_day = days
            .iter()
            .map(|(number, weekday)| nth_weekday(number, weekday))
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default();
        by_day.clear();
    }
    let count = fields
        .get("COUNT")
        .and_then(|count| count.parse::<u64>().ok());
    let until = fields
        .get("UNTIL")
        .and_then(|until| parse_until(until))
        .map(|until| until.strftime("%Y-%m-%d").to_string());
    Some(EventRecurrence {
        frequency,
        interval,
        by_day,
        by_nth_day,
        by_month_day,
        by_month,
        count,
        until,
    })
}

fn nth_weekday(
    number: &str,
    weekday: &str,
) -> Option<solstone_core_format::stored_markdown::imported::NthWeekday> {
    use solstone_core_format::stored_markdown::imported::{NthWeekday, Weekday, WeekdayPosition};

    Some(NthWeekday {
        position: match number.parse::<i32>().ok()? {
            1 => WeekdayPosition::First,
            2 => WeekdayPosition::Second,
            3 => WeekdayPosition::Third,
            4 => WeekdayPosition::Fourth,
            5 => WeekdayPosition::Fifth,
            -1 => WeekdayPosition::Last,
            _ => return None,
        },
        weekday: match weekday {
            "MO" => Weekday::Mon,
            "TU" => Weekday::Tue,
            "WE" => Weekday::Wed,
            "TH" => Weekday::Thu,
            "FR" => Weekday::Fri,
            "SA" => Weekday::Sat,
            "SU" => Weekday::Sun,
            _ => return None,
        },
    })
}

fn parse_until(value: &str) -> Option<Date> {
    parse_ical_date(value)
        .or_else(|| parse_ical_datetime(value.trim_end_matches('Z')).map(|value| value.date()))
}

fn nonempty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

fn has_extension(path: &Path, expected: &str) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(expected))
}

#[cfg(test)]
mod zip2_name_tests {
    use super::*;
    use crate::zip_names::fixtures::{ascii, colliding};

    #[test]
    fn extract_ics_zip_selects_literal_ics_and_refuses_collision() {
        let dir = tempfile::tempdir().unwrap();
        let ics = b"BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:1\nDTSTART:20260101T120000Z\nSUMMARY:Test\nEND:VEVENT\nEND:VCALENDAR\n";
        let ok = dir.path().join("ok.zip");
        std::fs::write(
            &ok,
            crate::zip_names::fixtures::build_zip(&[ascii("meet.ics", ics)]),
        )
        .unwrap();
        let extracted = extract_ics_data(&ok).expect("literal .ics");
        assert_eq!(extracted, vec![ics.to_vec()]);

        let bad = dir.path().join("bad.zip");
        std::fs::write(&bad, colliding("meet.ics", ics)).unwrap();
        assert!(matches!(
            extract_ics_data(&bad),
            Err(IcsError::Archive { .. })
        ));
    }

    #[test]
    fn ics_attendees_keep_items_apart_past_32_and_set_manifest_preview_flag() {
        use solstone_core_format::stored_markdown::{
            MAX_RECEIPT, display_receipt_path, project_file,
        };

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // 1. Timed non-recurring event with empty description and comma-bearing attendee name,
        // plus negative twins: (a) non-empty description, (b) single attendee.
        let ics = "\
BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\n\
UID:evt-three\r\n\
DTSTART:20260401T140000Z\r\n\
DTEND:20260401T150000Z\r\n\
SUMMARY:Design sync\r\n\
ATTENDEE;CN=Alice:mailto:alice@example.com\r\n\
ATTENDEE;CN=\"Doe, Jane\":mailto:jane@example.com\r\n\
ATTENDEE;CN=Bob:mailto:bob@example.com\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:evt-with-desc\r\n\
DTSTART:20260402T140000Z\r\n\
DTEND:20260402T150000Z\r\n\
SUMMARY:Planning\r\n\
DESCRIPTION:Bring notes, Alice, Bob\r\n\
ATTENDEE;CN=Alice:mailto:alice@example.com\r\n\
ATTENDEE;CN=Bob:mailto:bob@example.com\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:evt-one\r\n\
DTSTART:20260403T140000Z\r\n\
DTEND:20260403T150000Z\r\n\
SUMMARY:One-on-one\r\n\
ATTENDEE;CN=Alice:mailto:alice@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";
        let ics_path = root.join("sample.ics");
        std::fs::write(&ics_path, ics).unwrap();
        let rendered = render(&ics_path, &TimeZone::UTC).unwrap();

        let evt_three = rendered
            .items
            .iter()
            .find(|item| item["title"] == "Design sync")
            .unwrap();
        assert_eq!(evt_three["display"]["preview_from_meta"], true);
        let evt_desc = rendered
            .items
            .iter()
            .find(|item| item["title"] == "Planning")
            .unwrap();
        assert!(evt_desc.get("display").is_none(), "{evt_desc}");
        let evt_one = rendered
            .items
            .iter()
            .find(|item| item["title"] == "One-on-one")
            .unwrap();
        assert!(evt_one.get("display").is_none(), "{evt_one}");

        let file = rendered
            .files
            .iter()
            .find(|f| f.contents.contains("With: Alice, Doe, Jane, Bob"))
            .expect("canonical English With line");
        let receipt = file.display_receipt.as_deref().expect("event receipt");
        let path = root
            .join("chronicle")
            .join(&file.day)
            .join("import.ics")
            .join(&file.segment)
            .join(&file.name);
        let receipt_path = display_receipt_path(&path);
        std::fs::create_dir_all(receipt_path.parent().unwrap()).unwrap();
        std::fs::write(&path, &file.contents).unwrap();
        std::fs::write(&receipt_path, receipt).unwrap();
        for (locale, sep) in [("ja", "、"), ("zh-Hans", "、"), ("my", "၊ "), ("th", " ")] {
            let projected = project_file(root, &path, file.contents.trim(), locale, None)
                .unwrap_or_else(|| panic!("ics projected in {locale}"));
            let expected = format!("Alice{sep}Doe, Jane{sep}Bob");
            assert!(projected.contains(&expected), "{locale}: {projected}");
            assert!(
                !projected.contains("Alice, Doe") && !projected.contains("Jane, Bob"),
                "{locale}: {projected}"
            );
        }

        // 2. 50-attendee and 1,000-attendee events keep their receipts and project cleanly in ja.
        for count in [50usize, 1_000usize] {
            let mut large = String::from(
                "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:evt-large\r\nDTSTART:20260405T140000Z\r\nSUMMARY:All Hands\r\n",
            );
            let mut expected_names = Vec::with_capacity(count);
            for i in 1..=count {
                let name = format!("Guest {i:04}");
                large.push_str(&format!(
                    "ATTENDEE;CN={name}:mailto:g{i:04}@example.com\r\n"
                ));
                expected_names.push(name);
            }
            large.push_str("END:VEVENT\r\nEND:VCALENDAR\r\n");
            let large_path = root.join(format!("large-{count}.ics"));
            std::fs::write(&large_path, large).unwrap();
            let rendered = render(&large_path, &TimeZone::UTC).unwrap();
            let file = &rendered.files[0];
            let receipt = file
                .display_receipt
                .as_deref()
                .unwrap_or_else(|| panic!("{count}-attendee event lost display receipt"));
            assert!(receipt.len() < MAX_RECEIPT, "{}", receipt.len());
            let transcript_path = root
                .join("chronicle")
                .join(&file.day)
                .join("import.ics")
                .join(format!("large_{count}"))
                .join(&file.name);
            let receipt_path = display_receipt_path(&transcript_path);
            std::fs::create_dir_all(receipt_path.parent().unwrap()).unwrap();
            std::fs::write(&transcript_path, &file.contents).unwrap();
            std::fs::write(&receipt_path, receipt).unwrap();
            let ja = project_file(root, &transcript_path, file.contents.trim(), "ja", None)
                .unwrap_or_else(|| panic!("{count}-attendee event failed ja projection"));
            assert!(ja.contains(&expected_names.join("、")));
        }
    }
}
