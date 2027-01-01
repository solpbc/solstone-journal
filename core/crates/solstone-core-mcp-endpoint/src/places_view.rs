// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Precision-gated location serialization for MCP read tools.
//!
//! Every coordinate, H3 cell, named-place roster row, and structured day item
//! returned over MCP passes through this module so `Full` / `Approx` /
//! `NamesOnly` and hidden-place rules are enforced in one place.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_format::content::kinds::PlacesPrecision;
use solstone_core_indexer_query::SearchedWords;
use solstone_core_journal_io::{
    DEFAULT_STREAM, PathOrDay, StreamLocation, iter_segments, path_lexists,
};
use solstone_core_location::accuracy::StopWords;
use solstone_core_location::area::AreaName;
use solstone_core_location::day::{DayLocation, Entry, LocalTime, Point};
use solstone_core_location::h3_cell::{ApproxCell, res8_cell};
use solstone_core_location::lately::Since;
use solstone_core_location::places::{
    Place, PlaceStore, StayRecord, joined, seen_away, stay_dates,
};
use solstone_core_location::projection::{Reach, hidden_reach};

use crate::dispatch::fold_literal;

pub(crate) const MAX_WEEK_DAY_PLACES: usize = 50;
pub(crate) const MAX_ROSTER_PLACES: usize = 200;
/// Soft serialized byte ceiling for the page-1 compact `places` roster (with
/// per-day `visits_by_day` rollups), leaving headroom for compact day rows
/// inside `MAX_SPAN_PAGE_BYTES`.
pub(crate) const MAX_COMPACT_PLACES_ROSTER_BYTES: usize = 72 * 1024;
const MAX_WEEK_RUN_CELLS: usize = 12;
const MAX_FETCH_FIXES_PER_DAY: usize = 500;
const READINGS_END_POINT_THRESHOLD_M: f64 = 50.0;

pub(crate) struct PlacesRoster {
    pub(crate) items: Vec<Value>,
    pub(crate) truncated: bool,
    /// The days behind the places in `items`, and no others.
    pub(crate) days_read: BTreeSet<String>,
}

fn round6(value: f64) -> f64 {
    (value * 1_000_000.0).round() / 1_000_000.0
}

fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn attach_point_precision(
    obj: &mut Map<String, Value>,
    precision: PlacesPrecision,
    latitude: f64,
    longitude: f64,
) {
    match precision {
        PlacesPrecision::Full => {
            obj.insert("lat".to_owned(), json!(round6(latitude)));
            obj.insert("lon".to_owned(), json!(round6(longitude)));
        }
        PlacesPrecision::Approx => {
            if let Some(cell) = res8_cell(latitude, longitude) {
                obj.insert("h3".to_owned(), json!(cell.h3));
                obj.insert("cell_lat".to_owned(), json!(cell.cell_lat));
                obj.insert("cell_lon".to_owned(), json!(cell.cell_lon));
            }
        }
        PlacesPrecision::NamesOnly => {}
    }
}

/// Format an activity's `place` object according to the connection's places precision.
pub(crate) fn beside_place_json(
    beside: &solstone_core_location::Beside,
    precision: PlacesPrecision,
) -> Value {
    let mut obj = Map::new();
    obj.insert("device".to_owned(), json!(beside.device));
    obj.insert("words".to_owned(), json!(beside.words));
    if let Some(point) = beside.point {
        attach_point_precision(&mut obj, precision, point.latitude, point.longitude);
    }
    Value::Object(obj)
}

fn place_name_for_stop(known: Option<&Place>, stop_words: Option<&StopWords>) -> Option<String> {
    if let Some(name) = known.and_then(Place::owner_name) {
        return Some(name);
    }
    let words = stop_words?;
    if let Some(at) = &words.at {
        return Some(at.name.clone());
    }
    words.near.first().map(|near| format!("near {}", near.name))
}

struct StopFields<'a> {
    name: Option<String>,
    id: Option<&'a str>,
    area: Option<String>,
}

fn stop_fields<'a>(
    store: &'a PlaceStore,
    point: &Point,
    place: Option<&StopWords>,
    area: &AreaName,
) -> Option<StopFields<'a>> {
    let known = store.known_place(point).filter(|p| !p.hidden);
    let name = place_name_for_stop(known, place);
    let area = area.label();
    (name.is_some() || area.is_some()).then(|| StopFields {
        name,
        id: known.filter(|p| !p.dormant).map(|p| p.id.as_str()),
        area,
    })
}

impl StopFields<'_> {
    fn into_item(self, kind: &str) -> Map<String, Value> {
        let mut obj = Map::new();
        obj.insert("kind".to_owned(), json!(kind));
        if let Some(name) = self.name {
            obj.insert("place".to_owned(), json!(name));
        }
        if let Some(id) = self.id {
            obj.insert("place_id".to_owned(), json!(id));
        }
        if let Some(area) = self.area {
            obj.insert("area".to_owned(), json!(area));
        }
        obj
    }
}

fn ordered_unique_cells(points: &[Point]) -> Vec<ApproxCell> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for point in points {
        if let Some(cell) = res8_cell(point.latitude, point.longitude)
            && seen.insert(cell.h3.clone())
        {
            out.push(cell);
        }
    }
    out
}

fn approx_cell_json(cell: &ApproxCell) -> Value {
    json!({
        "h3": cell.h3,
        "cell_lat": cell.cell_lat,
        "cell_lon": cell.cell_lon,
    })
}

/// A stay's first or last time: its clock, and its date when that isn't the
/// day it is listed under, so "18:01 to 08:00" says how many nights it was.
fn put_end(obj: &mut Map<String, Value>, end: &str, time: &LocalTime, listed: &str) {
    obj.insert(end.to_owned(), json!(time.clock()));
    let on = time.day();
    if on != listed {
        obj.insert(format!("{end}_day"), json!(on));
    }
}

pub(crate) fn build_entry_item(
    store: &PlaceStore,
    day: &DayLocation,
    entry: &Entry,
    precision: PlacesPrecision,
    for_fetch: bool,
    remaining_fixes: &mut usize,
    fixes_truncated: &mut bool,
) -> Option<Value> {
    let reach = hidden_reach(store, entry);
    if reach == Reach::Whole {
        return None;
    }
    let finish_stop = |mut obj: Map<String, Value>, device: usize, point: &Point| {
        if for_fetch {
            obj.insert("device".to_owned(), json!(day.device_phrase(device)));
            if precision == PlacesPrecision::Full
                && let Some(acc) = point.accuracy_m
            {
                obj.insert("accuracy_m".to_owned(), json!(round1(acc)));
            }
        }
        attach_point_precision(&mut obj, precision, point.latitude, point.longitude);
        Some(Value::Object(obj))
    };
    match entry {
        Entry::Unreadable { .. } => None,
        Entry::Visit {
            device,
            area,
            place,
            arrival,
            departure,
            point,
            ..
        } => {
            let fields = stop_fields(store, point, place.as_ref(), area)?;
            let kind = match day.devices[*device].platform {
                solstone_core_location::record::Platform::CheckIn => "check_in",
                _ => "visit",
            };
            let mut obj = fields.into_item(kind);
            if let Some(start) = arrival {
                put_end(&mut obj, "start", start, &day.day);
            }
            if let Some(end) = departure {
                put_end(&mut obj, "end", end, &day.day);
            }
            finish_stop(obj, *device, point)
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
            let mut obj = stop_fields(store, point, place.as_ref(), area)?.into_item("stay");
            put_end(&mut obj, "start", first, &day.day);
            if first.utc != last.utc {
                put_end(&mut obj, "end", last, &day.day);
            }
            obj.insert("count".to_owned(), json!(*count));
            finish_stop(obj, *device, point)
        }
        Entry::Readings {
            device,
            area,
            first,
            last,
            points,
            times,
            ..
        } => {
            // A run partly within reach of a hidden place keeps its times without
            // area, coordinates, fixes or cells.
            if reach == Reach::Part {
                let mut obj = Map::new();
                obj.insert("kind".to_owned(), json!("readings"));
                put_end(&mut obj, "start", first, &day.day);
                if first.utc != last.utc {
                    put_end(&mut obj, "end", last, &day.day);
                }
                obj.insert("count".to_owned(), json!(points.len()));
                if for_fetch {
                    obj.insert("device".to_owned(), json!(day.device_phrase(*device)));
                }
                return Some(Value::Object(obj));
            }
            let area_label = area.label()?;
            let mut obj = Map::new();
            obj.insert("kind".to_owned(), json!("readings"));
            obj.insert("area".to_owned(), json!(area_label));
            put_end(&mut obj, "start", first, &day.day);
            if first.utc != last.utc {
                put_end(&mut obj, "end", last, &day.day);
            }
            obj.insert("count".to_owned(), json!(points.len()));
            if for_fetch {
                obj.insert("device".to_owned(), json!(day.device_phrase(*device)));
            }
            match precision {
                PlacesPrecision::Full => {
                    if let Some(first_pt) = points.first() {
                        attach_point_precision(
                            &mut obj,
                            precision,
                            first_pt.latitude,
                            first_pt.longitude,
                        );
                        if !for_fetch
                            && let Some(last_pt) = points.last()
                            && points.len() > 1
                            && solstone_core_location::pack::distance_m(
                                first_pt.latitude,
                                first_pt.longitude,
                                last_pt.latitude,
                                last_pt.longitude,
                            ) > READINGS_END_POINT_THRESHOLD_M
                        {
                            obj.insert("end_lat".to_owned(), json!(round6(last_pt.latitude)));
                            obj.insert("end_lon".to_owned(), json!(round6(last_pt.longitude)));
                        }
                    }
                    if for_fetch && !points.is_empty() {
                        let take = points.len().min(*remaining_fixes);
                        if take < points.len() {
                            *fixes_truncated = true;
                        }
                        *remaining_fixes = remaining_fixes.saturating_sub(take);
                        let mut fixes = Vec::with_capacity(take);
                        for (index, pt) in points.iter().take(take).enumerate() {
                            let mut fix = Map::new();
                            if let Some(time) = times.get(index) {
                                fix.insert("t".to_owned(), json!(time.clock()));
                            }
                            fix.insert("lat".to_owned(), json!(round6(pt.latitude)));
                            fix.insert("lon".to_owned(), json!(round6(pt.longitude)));
                            if let Some(acc) = pt.accuracy_m {
                                fix.insert("accuracy_m".to_owned(), json!(round1(acc)));
                            }
                            fixes.push(Value::Object(fix));
                        }
                        obj.insert("fixes".to_owned(), Value::Array(fixes));
                    }
                }
                PlacesPrecision::Approx => {
                    let cells = ordered_unique_cells(points);
                    if let Some(first_cell) = cells.first() {
                        obj.insert("h3".to_owned(), json!(first_cell.h3));
                        obj.insert("cell_lat".to_owned(), json!(first_cell.cell_lat));
                        obj.insert("cell_lon".to_owned(), json!(first_cell.cell_lon));
                    }
                    if for_fetch {
                        if !cells.is_empty() {
                            obj.insert(
                                "cells".to_owned(),
                                Value::Array(cells.iter().map(approx_cell_json).collect()),
                            );
                        }
                    } else if cells.len() > 1 {
                        let truncated = cells.len() > MAX_WEEK_RUN_CELLS;
                        obj.insert(
                            "cells".to_owned(),
                            Value::Array(
                                cells
                                    .iter()
                                    .take(MAX_WEEK_RUN_CELLS)
                                    .map(approx_cell_json)
                                    .collect(),
                            ),
                        );
                        if truncated {
                            obj.insert("cells_truncated".to_owned(), json!(true));
                        }
                    }
                }
                PlacesPrecision::NamesOnly => {}
            }
            Some(Value::Object(obj))
        }
    }
}

/// Build the per-day `summary.places` payload for `get_week(include=["places"])`.
/// Returns `None` when every entry on the day was hidden or unreadable.
pub(crate) fn build_week_day_places(
    store: &PlaceStore,
    day: &DayLocation,
    precision: PlacesPrecision,
    reference: Option<String>,
) -> Option<Value> {
    let mut items = Vec::new();
    let mut more = false;
    let mut unused_remaining = 0;
    let mut unused_truncated = false;
    for entry in &day.entries {
        if let Some(item) = build_entry_item(
            store,
            day,
            entry,
            precision,
            false,
            &mut unused_remaining,
            &mut unused_truncated,
        ) {
            if items.len() < MAX_WEEK_DAY_PLACES {
                items.push(item);
            } else {
                more = true;
                break;
            }
        }
    }
    if items.is_empty() {
        return None;
    }
    let mut obj = Map::new();
    obj.insert("items".to_owned(), Value::Array(items));
    obj.insert("more".to_owned(), json!(more));
    if let Some(reference) = reference {
        obj.insert("reference".to_owned(), json!(reference));
    }
    Some(Value::Object(obj))
}

/// Build the compact per-day place/area label object for
/// `get_week(day_from, day_to, include=["places"], compact=true)`.
///
/// Enforces hidden-place suppression (`Reach::Whole` dropped; `Reach::Part`
/// emits no area) and omits all coordinates, cells, and raw fixes. Returns
/// `None` when no visible place or area survives on the day.
pub(crate) fn build_compact_week_day_places(
    store: &PlaceStore,
    day: &DayLocation,
) -> Option<Value> {
    let mut seen_places = BTreeSet::new();
    let mut places = Vec::new();
    let mut seen_areas = BTreeSet::new();
    let mut areas = Vec::new();
    let mut more = false;
    for entry in &day.entries {
        let reach = hidden_reach(store, entry);
        if reach == Reach::Whole {
            continue;
        }
        let area = match entry {
            Entry::Unreadable { .. } => continue,
            Entry::Visit {
                area, place, point, ..
            }
            | Entry::Stay {
                area, place, point, ..
            } => {
                let Some(fields) = stop_fields(store, point, place.as_ref(), area) else {
                    continue;
                };
                if let Some(label) = fields.name
                    && seen_places.insert(label.clone())
                {
                    if places.len() < MAX_WEEK_DAY_PLACES {
                        places.push(label);
                    } else {
                        more = true;
                    }
                }
                fields.area
            }
            Entry::Readings { area, .. } if reach != Reach::Part => area.label(),
            Entry::Readings { .. } => continue,
        };
        if let Some(label) = area
            && seen_areas.insert(label.clone())
        {
            if areas.len() < MAX_WEEK_DAY_PLACES {
                areas.push(label);
            } else {
                more = true;
            }
        }
    }
    if places.is_empty() && areas.is_empty() {
        return None;
    }
    let mut obj = Map::new();
    if !places.is_empty() {
        obj.insert("places".to_owned(), json!(places));
    }
    if !areas.is_empty() {
        obj.insert("areas".to_owned(), json!(areas));
    }
    if more {
        obj.insert("more".to_owned(), Value::Bool(true));
    }
    Some(Value::Object(obj))
}

/// Build structured items for `fetch` on a day's location.
/// Returns `(items, fixes_truncated)`, or `None` when no visible items survive.
pub(crate) fn build_fetch_day_places(
    store: &PlaceStore,
    day: &DayLocation,
    precision: PlacesPrecision,
) -> Option<(Vec<Value>, bool)> {
    let mut items = Vec::new();
    let mut remaining_fixes = MAX_FETCH_FIXES_PER_DAY;
    let mut fixes_truncated = false;
    for entry in &day.entries {
        if let Some(item) = build_entry_item(
            store,
            day,
            entry,
            precision,
            true,
            &mut remaining_fixes,
            &mut fixes_truncated,
        ) {
            items.push(item);
        }
    }
    if items.is_empty() {
        return None;
    }
    Some((items, fixes_truncated))
}

/// Compact day summary snippet for empty-query `search(kind=["places"])` browse hits.
pub(crate) fn search_day_places_snippet(full_text: &str, max_chars: usize) -> String {
    let joined = full_text
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("; ");
    let mut out: String = joined.chars().take(max_chars).collect();
    if joined.chars().count() > max_chars {
        out.push_str("...");
    }
    out
}

fn day_has_live_location_segment(journal: &Path, day: &str) -> bool {
    let Ok(segments) = iter_segments(journal, PathOrDay::Day(day)) else {
        return false;
    };
    segments.into_iter().any(|segment| {
        // Most segments have no readings. Only skip known misses. A candidate
        // still needs a live marker and a bounded, contained read after it.
        if matches!(
            path_lexists(&segment.path().join("location.jsonl")),
            Ok(false)
        ) {
            return false;
        }
        let Ok(identity) = segment.record_identity() else {
            return false;
        };
        let (stream, rel_path) = match segment.stream() {
            StreamLocation::Direct => (
                DEFAULT_STREAM.to_owned(),
                format!("chronicle/{day}/{}/location.jsonl", identity.name),
            ),
            StreamLocation::Named(_) => (
                identity.stream.to_owned(),
                format!(
                    "chronicle/{day}/{}/{}/location.jsonl",
                    identity.stream, identity.name
                ),
            ),
        };
        crate::source_release::check_segment_transcript_release(
            journal,
            day,
            &stream,
            identity.name,
        ) && crate::activity_admit::read_contained_source(journal, &rel_path).is_some()
    })
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
fn roster_skips_missing_sources_and_rechecks_live_candidates_after_sampling() {
    use crate::source_freeze_barrier::{FreezePoint, run_with_source_freeze_barrier};
    use std::fs;

    for dir in ["090000_60", "phone/090000_60"] {
        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20250101").join(dir);
        fs::create_dir_all(&segment).unwrap();
        let source = segment.join("location.jsonl");
        let live = || day_has_live_location_segment(journal.path(), "20250101");
        let sample = FreezePoint::MarkerSampled;
        assert_eq!(
            run_with_source_freeze_barrier(sample, 1, || {}, live),
            (false, false)
        );
        fs::write(&source, "{}").unwrap();
        assert_eq!(
            run_with_source_freeze_barrier(sample, 1, || {}, live),
            (true, true)
        );
        let removed = source.clone();
        assert_eq!(
            run_with_source_freeze_barrier(
                sample,
                1,
                move || fs::remove_file(removed).unwrap(),
                live
            ),
            (false, true)
        );
        fs::File::create(&source)
            .unwrap()
            .set_len(crate::activity_admit::ACTIVITY_SOURCE_BUDGET + 1)
            .unwrap();
        assert!(!live());

        #[cfg(unix)]
        {
            fs::remove_file(&source).unwrap();
            let outside = tempfile::tempdir().unwrap();
            let target = outside.path().join("location.jsonl");
            fs::write(&target, "{}").unwrap();
            std::os::unix::fs::symlink(&target, &source).unwrap();
            assert!(!live());
            // A dangling link is a candidate too. Its target should never
            // influence the negative lookup before the live check.
            fs::remove_file(target).unwrap();
            assert_eq!(
                run_with_source_freeze_barrier(sample, 1, || {}, live),
                (false, true)
            );
        }
    }
}

/// Whether `text` shows a place as it was typed: any part of its name finds it,
/// and so does what search would find it by.
pub(crate) fn shows_place(text: &str, typed: &str) -> bool {
    (!typed.contains(solstone_core_indexer_store::word_search::is_arabic)
        && fold_literal(text).contains(&fold_literal(typed)))
        || SearchedWords::of_name(typed).all_show_in(text)
}

fn place_matches_filters(
    place: &Place,
    area_label: Option<&str>,
    filter_query: Option<&str>,
    filter_place: Option<&str>,
) -> bool {
    let mut hay = String::new();
    if let Some(name) = &place.name {
        hay.push_str(name);
        hay.push(' ');
    }
    if let Some(alias) = place.alias {
        hay.push_str(alias.as_str());
        hay.push(' ');
    }
    if let Some(area) = area_label {
        hay.push_str(area);
    }
    let shows = |typed: &str| shows_place(&hay, typed);
    if let Some(place_filter) = filter_place.map(str::trim).filter(|s| !s.is_empty())
        && !shows(place_filter)
    {
        return false;
    }
    if let Some(query_filter) = filter_query.map(str::trim).filter(|s| !s.is_empty()) {
        if shows(query_filter) {
            return true;
        }
        // Uppercase AND, OR and NOT join search keywords rather than being
        // words, and a word after NOT is one the place should not need.
        let mut tokens: Vec<&str> = Vec::new();
        let mut negated = false;
        for word in query_filter
            .split(|c: char| {
                !c.is_alphanumeric() && !solstone_core_indexer_store::word_search::is_arabic(c)
            })
            .filter(|t| !t.is_empty())
        {
            match word {
                "AND" | "OR" => continue,
                "NOT" => {
                    negated = true;
                    continue;
                }
                _ => {}
            }
            if !std::mem::take(&mut negated) && word.chars().count() >= 2 {
                tokens.push(word);
            }
        }
        return tokens.into_iter().any(shows);
    }
    true
}

/// Build the owner's visible named-places roster (`places.json`), counted from
/// surviving non-future stays in `[from, to]`, sorted by `days_count` desc. A
/// stay counts on each date it ran on, by the owner's clock, as on their own
/// place page, and only its dates and hours inside the range are counted.
///
/// Fails closed (`None`) if `places.json` is unreadable, corrupt, or escapes
/// containment.
pub(crate) fn build_places_roster(
    journal: &Path,
    from: Option<&str>,
    to: Option<&str>,
    today: &str,
    precision: PlacesPrecision,
    filter_query: Option<&str>,
    filter_place: Option<&str>,
) -> Option<PlacesRoster> {
    build_places_roster_inner(
        journal,
        from,
        to,
        today,
        precision,
        filter_query,
        filter_place,
        false,
        None,
    )
}

/// Build the compact places roster with per-day `visits_by_day` rollups for
/// `get_week(day_from, day_to, include=["places"], compact=true)`, honoring
/// hidden-place suppression, `precision`, `MAX_ROSTER_PLACES`, and `max_bytes`.
///
/// Fails closed (`None`) if `places.json` is unreadable, corrupt, or escapes
/// containment.
pub(crate) fn build_places_roster_with_days(
    journal: &Path,
    from: Option<&str>,
    to: Option<&str>,
    today: &str,
    precision: PlacesPrecision,
    max_bytes: usize,
) -> Option<PlacesRoster> {
    build_places_roster_inner(
        journal,
        from,
        to,
        today,
        precision,
        None,
        None,
        true,
        Some(max_bytes),
    )
}

#[allow(clippy::too_many_arguments)]
fn build_places_roster_inner(
    journal: &Path,
    from: Option<&str>,
    to: Option<&str>,
    today: &str,
    precision: PlacesPrecision,
    filter_query: Option<&str>,
    filter_place: Option<&str>,
    include_by_day: bool,
    max_bytes: Option<usize>,
) -> Option<PlacesRoster> {
    if solstone_core_location::places::store_path(journal).exists()
        && crate::activity_admit::read_contained_source(journal, "solstone/apps/map/places.json")
            .is_none()
    {
        return None;
    }
    let store = PlaceStore::read_strict(journal).ok()?;
    let tier = solstone_core_location::area_tier().ok()?;
    let eff_to = match to {
        Some(bound) if bound < today => bound,
        _ => today,
    };
    let eff_from = from.unwrap_or("00000101");
    if eff_from > eff_to {
        return Some(PlacesRoster {
            items: Vec::new(),
            truncated: false,
            days_read: BTreeSet::new(),
        });
    }

    #[derive(Default)]
    struct PlaceTally {
        days: BTreeSet<String>,
        visits: usize,
        duration_sec: u64,
        by_day: BTreeMap<String, (usize, u64)>,
        /// The days of the range whose records told of a visit.
        told_on: BTreeSet<String>,
    }

    let zone = solstone_core_journal_config::owner_zone(journal);
    let offset = solstone_core_location::owner_offset(&zone);
    // A stay still going at the end of the range is kept under a later day.
    // Nothing of it outside the range is counted.
    let dates_in_range = |stay: &StayRecord| -> BTreeSet<String> {
        let mut dates = stay_dates(stay, &offset);
        dates.retain(|day| eff_from <= day.as_str() && day.as_str() <= eff_to);
        dates
    };
    let mut live_days: BTreeMap<String, bool> = BTreeMap::new();
    let mut stays: Vec<StayRecord> = Vec::new();
    for stay in solstone_core_location::projection::stays_through(journal, eff_from, eff_to) {
        // An arrival from before the range may say where a stay in it was.
        let arrival = stay.kind == "reported" && stay.end.is_none();
        if stay.day.as_str() > today || !(arrival || !dates_in_range(&stay).is_empty()) {
            continue;
        }
        let live = *live_days.entry(stay.day.clone()).or_insert_with(|| {
            let record_rel = format!("chronicle/{}/health/location.json", stay.day);
            crate::activity_admit::read_contained_source(journal, &record_rel).is_some()
                && day_has_live_location_segment(journal, &stay.day)
        });
        if live {
            stays.push(stay);
        }
    }
    // An arrival and its whole report are at one spot, the one the days show.
    let mut stays = solstone_core_location::settled_stays(stays, &store);
    stays.retain(|stay| {
        // Nor is anything at a place the owner hid, even to say a device left.
        let shown = match store.place_for(stay.latitude, stay.longitude, stay.margin_m) {
            Some(place) => !place.hidden && !place.dormant,
            None => !store.hides(stay.latitude, stay.longitude),
        };
        shown && !dates_in_range(stay).is_empty()
    });
    let mut stays_by_place: BTreeMap<&str, Vec<StayRecord>> = BTreeMap::new();
    for stay in &stays {
        if let Some(place) = store.place_for(stay.latitude, stay.longitude, stay.margin_m) {
            stays_by_place
                .entry(place.id.as_str())
                .or_default()
                .push(stay.clone());
        }
    }
    let seconds_on = |day: &str, (start, end): (i64, i64)| -> u64 {
        // A day starts later where the clocks skip midnight.
        let midnight = |date: jiff::civil::Date| {
            (0..24)
                .find_map(|hour| {
                    solstone_core_time::from_local(&zone, date.at(hour, 0, 0, 0)).earliest()
                })
                .map(|first| first.timestamp().as_second())
        };
        solstone_core_time::parse_day(day)
            .and_then(|date| Some((midnight(date)?, midnight(date.tomorrow().ok()?)?)))
            .and_then(|(from, to)| u64::try_from(end.min(to) - start.max(from)).ok())
            .unwrap_or(0)
    };
    // Two devices at one stop, or a report of arriving and the full one after
    // it, are one visit, as on the map.
    let mut tallies_by_place: BTreeMap<&str, PlaceTally> = BTreeMap::new();
    for (id, at_place) in stays_by_place {
        let Some(place) = store.get(id) else {
            continue;
        };
        let tally = tallies_by_place.entry(id).or_default();
        // Whether one is still going isn't asked: only known hours are counted.
        for stop in joined(&at_place, seen_away(&stays, &store, place), |_| Since::Gone) {
            tally.visits += 1;
            tally.told_on.extend(
                (stop.reports.iter().map(|stay| &stay.day))
                    .filter(|day| eff_from <= day.as_str() && day.as_str() <= eff_to)
                    .cloned(),
            );
            // The hours any device knows of, though another is still there.
            let span = (stop.reports.iter().filter_map(|stay| stay.start).min())
                .zip(stop.reports.iter().filter_map(|stay| stay.end).max());
            let dates: BTreeSet<String> = stop.reports.iter().flat_map(&dates_in_range).collect();
            for day in dates {
                let elapsed = span.map_or(0, |span| seconds_on(&day, span));
                tally.duration_sec = tally.duration_sec.saturating_add(elapsed);
                if include_by_day {
                    let day_entry = tally.by_day.entry(day.clone()).or_insert((0, 0));
                    day_entry.0 += 1;
                    day_entry.1 = day_entry.1.saturating_add(elapsed);
                }
                tally.days.insert(day);
            }
        }
    }

    let mut rows: Vec<(&Place, Option<String>, PlaceTally)> = store
        .places
        .iter()
        .filter(|place| !place.hidden && !place.dormant)
        .filter_map(|place| {
            let tally = tallies_by_place.remove(place.id.as_str())?;
            if tally.days.is_empty() {
                return None;
            }
            let area = tier.name_point(place.latitude, place.longitude).label();
            if !place_matches_filters(place, area.as_deref(), filter_query, filter_place) {
                return None;
            }
            Some((place, area, tally))
        })
        .collect();

    rows.sort_by(|(a_place, a_area, a_tally), (b_place, b_area, b_tally)| {
        let a_label = a_place
            .name
            .as_deref()
            .or_else(|| a_place.alias.map(|a| a.as_str()))
            .or(a_area.as_deref())
            .unwrap_or("")
            .to_lowercase();
        let b_label = b_place
            .name
            .as_deref()
            .or_else(|| b_place.alias.map(|a| a.as_str()))
            .or(b_area.as_deref())
            .unwrap_or("")
            .to_lowercase();
        Reverse(a_tally.days.len())
            .cmp(&Reverse(b_tally.days.len()))
            .then_with(|| a_label.cmp(&b_label))
            .then_with(|| a_place.id.cmp(&b_place.id))
    });

    let mut truncated = rows.len() > MAX_ROSTER_PLACES;
    let mut items = Vec::with_capacity(rows.len().min(MAX_ROSTER_PLACES));
    let mut days_read = BTreeSet::new();
    let mut used_bytes = 2usize; // "[]"
    for (place, area, tally) in rows.into_iter().take(MAX_ROSTER_PLACES) {
        let mut obj = Map::new();
        obj.insert("id".to_owned(), json!(place.id));
        if let Some(name) = &place.name {
            obj.insert("name".to_owned(), json!(name));
        }
        if let Some(alias) = place.alias {
            obj.insert("alias".to_owned(), json!(alias.as_str()));
        }
        if let Some(area) = area {
            obj.insert("area".to_owned(), json!(area));
        }
        obj.insert("days_count".to_owned(), json!(tally.days.len()));
        obj.insert("visits".to_owned(), json!(tally.visits));
        obj.insert("duration_sec".to_owned(), json!(tally.duration_sec));
        if let Some(first) = tally.days.first() {
            obj.insert("first_day".to_owned(), json!(first));
        }
        if let Some(last) = tally.days.last() {
            obj.insert("last_day".to_owned(), json!(last));
        }
        attach_point_precision(&mut obj, precision, place.latitude, place.longitude);
        if include_by_day {
            let by_day_items: Vec<Value> = tally
                .by_day
                .into_iter()
                .map(|(day, (visits, duration_sec))| {
                    let mut day_obj = Map::new();
                    day_obj.insert("day".to_owned(), json!(day));
                    day_obj.insert("visits".to_owned(), json!(visits));
                    if duration_sec > 0 {
                        day_obj.insert("duration_sec".to_owned(), json!(duration_sec));
                    }
                    Value::Object(day_obj)
                })
                .collect();
            obj.insert("visits_by_day".to_owned(), Value::Array(by_day_items));
        }
        let item = Value::Object(obj);
        if let Some(budget) = max_bytes {
            let item_bytes = serde_json::to_string(&item).map_or(0, |s| s.len()) + 1;
            if !items.is_empty() && used_bytes.saturating_add(item_bytes) > budget {
                truncated = true;
                break;
            }
            used_bytes = used_bytes.saturating_add(item_bytes);
        }
        items.push(item);
        days_read.extend(tally.told_on);
        days_read.extend(tally.days);
    }

    Some(PlacesRoster {
        items,
        truncated,
        days_read,
    })
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use solstone_core_location::places::Place;

    use super::place_matches_filters;

    fn place(name: &str) -> Place {
        Place {
            id: "p1".to_owned(),
            latitude: 0.0,
            longitude: 0.0,
            name: Some(name.to_owned()),
            alias: None,
            hidden: false,
            days: Vec::new(),
            dormant: false,
        }
    }

    #[test]
    fn search_operators_are_not_place_words() {
        let matches =
            |name: &str, query: &str| place_matches_filters(&place(name), None, Some(query), None);
        // "or" sits inside Work and Airport, but OR only joins keywords.
        assert!(!matches("Work", "tooth OR jaw"));
        assert!(!matches("Airport", "tooth AND jaw"));
        assert!(matches("Jaw Clinic", "tooth OR jaw"));
        assert!(matches("Tooth Hall", "tooth OR jaw"));
        // A word after NOT is not one the place needs.
        assert!(!matches("Jaw Clinic", "tooth NOT jaw"));
        assert!(matches("Tooth Hall", "tooth NOT jaw"));
        // Lowercase or is an ordinary word.
        assert!(matches("Work", "work or play"));
    }

    #[test]
    fn a_place_is_found_by_its_name_typed_without_its_marks() {
        let by_place =
            |name: &str, typed: &str| place_matches_filters(&place(name), None, None, Some(typed));
        let by_query =
            |name: &str, typed: &str| place_matches_filters(&place(name), None, Some(typed), None);
        for (name, typed) in [
            ("Phở Thìn", "Pho Thin"),
            ("Phở Thìn", "phở thìn"),
            ("Café Olive", "cafe olive"),
            ("Phở Thìn", "Thìn"),
        ] {
            assert!(by_place(name, typed), "{name} {typed}");
            assert!(by_query(name, typed), "{name} {typed}");
        }
        assert!(by_query("Café Olive", "cafe OR museum"));
        assert!(!by_query("Café Olive", "museum NOT cafe"));
        assert!(by_place("ريم", "ريم"));
        assert!(!by_place("كريم", "ريم"));
        assert!(!by_query("كندا", "ندا"));
        assert!(!by_query("ريم", "كَريم"));
        assert!(!by_query("ريم", "سوق NOT كَريم"));
        assert!(!by_place("Phở Thìn", "museum"));
        assert!(!by_query("Phở Thìn", "museum"));
    }
}
