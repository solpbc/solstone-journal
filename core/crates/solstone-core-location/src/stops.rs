// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One line for each stop.
//!
//! [`crate::day`] keeps every device's report apart, and the day's search
//! document, its build record and the places all rest on that. Read by the
//! owner, it says the same stop again: once for each device that was there,
//! once more for a report of arriving that was never followed by one of
//! leaving, and once for every loose reading made while the stop went on.
//! This module joins those, by one rule for every view:
//!
//! - a device's report with both ends stands for the same device's report of
//!   arriving at the same spot at the same time;
//! - one device's stay worked out up to midnight goes on in the one worked out
//!   from midnight: each day's readings are looked at apart;
//! - reports from different devices are one stop when they're at the same spot
//!   and their times overlap. A report missing an end is only a moment, so it
//!   joins the one that covers that moment;
//! - unless a device left and came back while the other stayed: a tablet at
//!   home all week isn't the same stop as each evening there. It left when it
//!   reported leaving or was recorded somewhere else, not when it went quiet;
//! - a stop goes on until the last device there left. One that reported arriving
//!   and not leaving is followed by [`crate::lately`], whatever another says;
//! - a loose reading made during a stop, at its spot, counts with the stop.
//!
//! A photo or check-in is one moment somebody recorded, and never says how long
//! a stop was. [`with_photos_folded`] lists photos with the stop they were
//! taken in.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::day::{
    DayLocation, Entry, LocalTime, Point, SourceRef, TWIN_ARRIVAL_SECONDS, TWIN_DISTANCE_M,
    add_sources,
};
use crate::lately::{Lately, Since};
use crate::pack::distance_m;
use crate::places::PlaceStore;
use crate::record::Platform;
use crate::stay::{STAY_MAX_GAP_SECONDS, STAY_RADIUS_M};

/// How far apart two devices may put the one end they both know.
const OPEN_REPORT_SECONDS: i64 = 15 * 60;
/// A device gone longer than this from a spot has left it.
const AWAY_SECONDS: i64 = 30 * 60;

/// When one device says it was at a spot. Either end may be unknown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Report<'a> {
    pub device: &'a str,
    /// The day it is kept under.
    pub day: &'a str,
    pub start: Option<i64>,
    pub end: Option<i64>,
    /// The device reported it, so its end is when the device left. The end of
    /// one worked out from readings is only the last of them.
    pub reported: bool,
}

/// The reports of one stop.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Stop {
    /// Each device's own reports of it, together. A device that went quiet in
    /// between has more than one group.
    pub groups: Vec<Vec<usize>>,
    /// The arrivals of devices that never reported leaving, when another
    /// device's end is known: the stop goes on until they left too.
    pub open: Vec<usize>,
}

impl Report<'_> {
    /// The first and last instants it names.
    fn known(&self) -> Option<(i64, i64)> {
        Some((self.start.or(self.end)?, self.end.or(self.start)?))
    }

    /// One device's reports of one stop, as one.
    fn whole(reports: &[Self], group: &[usize]) -> Self {
        Self {
            device: reports[group[0]].device,
            day: reports[group[0]].day,
            start: group.iter().filter_map(|&i| reports[i].start).min(),
            end: group.iter().filter_map(|&i| reports[i].end).max(),
            reported: group.iter().any(|&i| reports[i].reported),
        }
    }

    /// Whether `next` is this stay going on past midnight, both worked out.
    fn runs_into(&self, next: &Self) -> bool {
        !self.reported
            && !next.reported
            && self.day != next.day
            && self
                .end
                .zip(next.start)
                .is_some_and(|(end, start)| (0..=STAY_MAX_GAP_SECONDS).contains(&(start - end)))
    }

    fn overlaps(&self, other: &Self) -> bool {
        let reach = if self.device == other.device {
            if let (Some(a), Some(b)) = (self.start, other.start)
                && (a - b).abs() <= TWIN_ARRIVAL_SECONDS
            {
                return true;
            }
            if self.runs_into(other) || other.runs_into(self) {
                return true;
            }
            TWIN_ARRIVAL_SECONDS
        } else {
            OPEN_REPORT_SECONDS
        };
        match (self.start.zip(self.end), other.start.zip(other.end)) {
            (Some(a), Some(b)) => {
                let (from, to) = (a.0.max(b.0), a.1.min(b.1));
                from < to || (from == to && (a.0 == a.1 || b.0 == b.1))
            }
            (Some(span), None) => other.falls_in(span, reach),
            (None, Some(span)) => self.falls_in(span, reach),
            (None, None) => {
                let near = |a: Option<i64>, b: Option<i64>| {
                    a.zip(b).is_some_and(|(a, b)| (a - b).abs() <= reach)
                };
                near(self.start, other.start) || near(self.end, other.end)
            }
        }
    }

    /// Whether the one end this report knows belongs to `span`.
    fn falls_in(&self, span: (i64, i64), reach: i64) -> bool {
        match (self.start, self.end) {
            (Some(start), _) => span.0 - reach <= start && start < span.1,
            (None, Some(end)) => span.0 < end && end <= span.1 + reach,
            (None, None) => false,
        }
    }
}

/// Every pair of reports close enough in time to be looked at together.
fn neighbours(reports: &[Report<'_>]) -> Vec<(usize, usize)> {
    let mut order: Vec<(i64, i64, usize)> = reports
        .iter()
        .enumerate()
        .filter_map(|(index, report)| {
            let (first, last) = report.known()?;
            Some((first, last, index))
        })
        .collect();
    order.sort_unstable();
    let mut pairs = Vec::new();
    for (position, &(_, last, index)) in order.iter().enumerate() {
        for &(first, _, later) in &order[position + 1..] {
            if first > last + OPEN_REPORT_SECONDS {
                break;
            }
            pairs.push((index, later));
        }
    }
    pairs
}

/// Groups of `count` things, joined wherever a pair says so.
fn cluster(count: usize, pairs: impl Iterator<Item = (usize, usize)>) -> Vec<Vec<usize>> {
    let mut root: Vec<usize> = (0..count).collect();
    fn find(root: &mut [usize], mut at: usize) -> usize {
        while root[at] != at {
            root[at] = root[root[at]];
            at = root[at];
        }
        at
    }
    for (a, b) in pairs {
        let (a, b) = (find(&mut root, a), find(&mut root, b));
        root[a.max(b)] = a.min(b);
    }
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); count];
    for index in 0..count {
        let at = find(&mut root, index);
        groups[at].push(index);
    }
    groups.retain(|group| !group.is_empty());
    groups
}

/// The reports that describe each stop. `away` says whether anything but these
/// reports puts a report's device somewhere else between two instants.
pub(crate) fn join(
    reports: &[Report<'_>],
    same_spot: impl Fn(usize, usize) -> bool,
    away: impl Fn(usize, i64, i64) -> bool,
) -> Vec<Stop> {
    let own = cluster(
        reports.len(),
        neighbours(reports).into_iter().filter(|&(a, b)| {
            reports[a].device == reports[b].device
                && reports[a].overlaps(&reports[b])
                && same_spot(a, b)
        }),
    );
    let whole: Vec<Report<'_>> = own
        .iter()
        .map(|group| Report::whole(reports, group))
        .collect();
    let one_spot = |a: usize, b: usize| {
        own[a]
            .iter()
            .any(|&x| own[b].iter().any(|&y| same_spot(x, y)))
    };
    let together: Vec<(usize, usize)> = neighbours(&whole)
        .into_iter()
        .filter(|&(a, b)| {
            whole[a].device != whole[b].device && whole[a].overlaps(&whole[b]) && one_spot(a, b)
        })
        .collect();
    let mut beside: Vec<Vec<usize>> = vec![Vec::new(); whole.len()];
    for &(a, b) in &together {
        beside[a].push(b);
        beside[b].push(a);
    }
    // Whether a device was recorded somewhere else between two instants.
    let elsewhere = |at: usize, from: i64, to: i64| {
        let between = |time: Option<i64>| time.is_some_and(|time| from < time && time < to);
        whole.iter().enumerate().any(|(other, report)| {
            report.device == whole[at].device
                && (between(report.start) || between(report.end))
                && !one_spot(at, other)
        }) || away(own[at][0], from, to)
    };
    // Whether a device stayed while another left the spot and came back to it.
    let stayed: Vec<bool> = beside
        .iter()
        .map(|others| {
            let mut others = others.clone();
            others.sort_by_key(|&other| (whole[other].device, whole[other].known()));
            others.windows(2).any(|pair| {
                let (before, after) = (&whole[pair[0]], &whole[pair[1]]);
                before.device == after.device
                    && before.end.zip(after.start).is_some_and(|(end, start)| {
                        start - end > AWAY_SECONDS
                            && (before.reported || elsewhere(pair[0], end, start))
                    })
            })
        })
        .collect();
    // The arrival a device's own reports hold with no end to it.
    let arrived = |at: usize| {
        let arrival = own[at].iter().copied().min_by_key(|&i| reports[i].start)?;
        (whole[at].end.is_none() && reports[arrival].start.is_some()).then_some(arrival)
    };
    cluster(
        whole.len(),
        together
            .into_iter()
            .filter(|&(a, b)| stayed[a] == stayed[b]),
    )
    .into_iter()
    .map(|stop| Stop {
        open: if stop.iter().any(|&at| whole[at].end.is_some()) {
            stop.iter().filter_map(|&at| arrived(at)).collect()
        } else {
            Vec::new()
        },
        groups: stop.into_iter().map(|at| own[at].clone()).collect(),
    })
    .collect()
}

/// One line of a day.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// What the line says. For a stop: the place from the report that knows it
    /// best, the times of the whole stop and the segments of every report.
    pub entry: Entry,
    /// For a stop, what each device reported of it, once for each time a device
    /// that went quiet was recorded there. Empty for anything else.
    pub reports: Vec<Entry>,
    /// When a device in `reports` left, by the view's index for it, if it only
    /// said so on a day this view doesn't hold.
    pub left_later: BTreeMap<usize, LocalTime>,
    /// The loose readings that count with a stop.
    pub readings: usize,
    /// A visit's place and margin are from a stay worked out from readings.
    pub placed_by_stay: bool,
    /// When each photo the line stands for was taken, in order. Filled in by
    /// [`with_photos_folded`].
    pub photos: Vec<LocalTime>,
}

impl Line {
    fn of(entry: Entry) -> Self {
        Self {
            entry,
            reports: Vec::new(),
            left_later: BTreeMap::new(),
            readings: 0,
            placed_by_stay: false,
            photos: Vec::new(),
        }
    }
}

/// A visit's or stay's two ends and its point.
fn stop_of(entry: &Entry) -> Option<(Option<LocalTime>, Option<LocalTime>, &Point)> {
    match entry {
        Entry::Visit {
            arrival,
            departure,
            point,
            ..
        } => Some((*arrival, *departure, point)),
        Entry::Stay {
            first, last, point, ..
        } => Some((Some(*first), Some(*last), point)),
        _ => None,
    }
}

fn device_of(entry: &Entry) -> usize {
    match entry {
        Entry::Readings { device, .. }
        | Entry::Visit { device, .. }
        | Entry::Stay { device, .. }
        | Entry::Unreadable { device, .. } => *device,
    }
}

/// Which of two entries says better where it was: the owner's own name, one of
/// their places, what it was inside, what was near, then the closer margin.
fn by_precision(a: &Entry, b: &Entry, store: &PlaceStore) -> Ordering {
    let rank = |entry: &Entry| {
        let (Entry::Visit { place, point, .. } | Entry::Stay { place, point, .. }) = entry else {
            return ([false; 4], f64::INFINITY);
        };
        let known = known_place(point, store);
        let words = place.as_ref();
        (
            [
                known.is_some_and(|place| place.owner_name().is_some()),
                known.is_some(),
                words.is_some_and(|words| words.at.is_some()),
                words.is_some_and(|words| !words.near.is_empty()),
            ],
            point.accuracy_m.unwrap_or(f64::INFINITY),
        )
    };
    let ((named_a, margin_a), (named_b, margin_b)) = (rank(a), rank(b));
    named_a
        .cmp(&named_b)
        .then_with(|| margin_b.total_cmp(&margin_a))
}

fn known_place<'a>(point: &Point, store: &'a PlaceStore) -> Option<&'a crate::places::Place> {
    crate::accuracy::margin_m(point.accuracy_m)
        .and_then(|margin| store.place_for(point.latitude, point.longitude, margin))
}

/// A spot with what the owner's places say of it.
struct Spot<'a> {
    point: Point,
    hidden: bool,
    place: Option<&'a crate::places::Place>,
}

impl<'a> Spot<'a> {
    fn of(point: &Point, store: &'a PlaceStore) -> Self {
        Self {
            point: *point,
            hidden: store.hides(point.latitude, point.longitude),
            place: known_place(point, store),
        }
    }

    /// Whether two reports put a stop at the same spot. A spot the owner hid is
    /// never the same as one they didn't, so joining can't show what they hid.
    fn is(&self, other: &Self) -> bool {
        if self.hidden != other.hidden {
            return false;
        }
        if let (Some(a), Some(b)) = (self.place, other.place) {
            return a.id == b.id;
        }
        let (a, b) = (&self.point, &other.point);
        let margins = a.accuracy_m.unwrap_or(0.0) + b.accuracy_m.unwrap_or(0.0);
        distance_m(a.latitude, a.longitude, b.latitude, b.longitude)
            <= margins.clamp(STAY_RADIUS_M, TWIN_DISTANCE_M)
    }
}

fn same_spot(a: &Point, b: &Point, store: &PlaceStore) -> bool {
    Spot::of(a, store).is(&Spot::of(b, store))
}

/// One stop from the reports of it, which index the view's entries.
fn stop_line(
    view: &DayLocation,
    stop: &Stop,
    store: &PlaceStore,
    lately: &Lately<'_>,
) -> Option<Line> {
    let entry = |&index: &usize| &view.entries[index];
    let members: Vec<&Entry> = stop.groups.iter().flatten().map(entry).collect();
    let (mut start, mut end) = (None::<LocalTime>, None::<LocalTime>);
    let mut sources = Vec::new();
    for member in &members {
        let (first, last, _) = stop_of(member)?;
        if first.is_some_and(|first| start.is_none_or(|start| first.utc < start.utc)) {
            start = first;
        }
        if last.is_some_and(|last| end.is_none_or(|end| last.utc > end.utc)) {
            end = last;
        }
        add_sources(&mut sources, member.sources());
    }
    let mut left_later = BTreeMap::new();
    let mut still_there = false;
    for arrived in stop.open.iter().map(entry) {
        let (Some(first), _, point) = stop_of(arrived)? else {
            continue;
        };
        let device = device_of(arrived);
        match lately.since(&view.devices[device].key, point, first.utc.as_second()) {
            Since::There => still_there = true,
            Since::Left(at) => left_later.extend(Some(device).zip(lately.clock(at, first))),
            Since::Gone => {}
        }
    }
    end = if still_there {
        None
    } else {
        (end.into_iter().chain(left_later.values().copied())).max_by_key(|time| time.utc)
    };
    // Where it was is from the report that knows best. A visit any device
    // reported is one, even when another device's stay says better where.
    let best = |visits: bool| {
        members
            .iter()
            .rev()
            .copied()
            .filter(|member| !visits || matches!(member, Entry::Visit { .. }))
            .max_by(|a, b| by_precision(a, b, store))
    };
    let closest = best(false)?;
    let mut line = best(true).unwrap_or(closest).clone();
    let (Entry::Visit {
        area: closest_area,
        place: closest_place,
        point: closest_point,
        ..
    }
    | Entry::Stay {
        area: closest_area,
        place: closest_place,
        point: closest_point,
        ..
    }) = closest
    else {
        return None;
    };
    match &mut line {
        Entry::Visit {
            area,
            place,
            arrival,
            departure,
            point,
            sources: from,
            ..
        } => {
            (*area, *place, *point) = (closest_area.clone(), closest_place.clone(), *closest_point);
            (*arrival, *departure) = (start, end);
            *from = sources;
        }
        Entry::Stay {
            first,
            last,
            sources: from,
            ..
        } => {
            (*first, *last) = (start?, end?);
            *from = sources;
        }
        _ => return None,
    }
    // What a device says of the stop is its report with the most ends known,
    // and a visit it reported before a stay worked out from its readings.
    let mut reports: Vec<Entry> = stop
        .groups
        .iter()
        .filter_map(|own| {
            own.iter().map(entry).rev().max_by_key(|member| {
                let ends = stop_of(member).map_or(0, |(first, last, _)| {
                    usize::from(first.is_some()) + usize::from(last.is_some())
                });
                (ends, matches!(member, Entry::Visit { .. }))
            })
        })
        .cloned()
        .collect();
    reports.sort_by_key(Entry::sort_time);
    Some(Line {
        placed_by_stay: matches!((&line, closest), (Entry::Visit { .. }, Entry::Stay { .. })),
        entry: line,
        reports,
        left_later,
        readings: 0,
        photos: Vec::new(),
    })
}

/// The day's visits and stays, one line for each stop, in time order.
pub fn stop_lines(view: &DayLocation, store: &PlaceStore, lately: &Lately<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut stops: Vec<usize> = Vec::new();
    for (index, entry) in view.entries.iter().enumerate() {
        if stop_of(entry).is_none() {
            continue;
        }
        if matches!(
            view.devices[device_of(entry)].platform,
            Platform::Photo | Platform::CheckIn
        ) {
            lines.push(Line::of(entry.clone()));
        } else {
            stops.push(index);
        }
    }
    let seconds = |time: Option<LocalTime>| time.map(|time| time.utc.as_second());
    let reports: Vec<Report<'_>> = stops
        .iter()
        .map(|&index| {
            let entry = &view.entries[index];
            let (first, last) =
                stop_of(entry).map_or((None, None), |(first, last, _)| (first, last));
            Report {
                device: &view.devices[device_of(entry)].key,
                day: &view.day,
                start: seconds(first),
                end: seconds(last),
                reported: matches!(entry, Entry::Visit { .. }),
            }
        })
        .collect();
    let point = |index: usize| stop_of(&view.entries[stops[index]]).map(|(_, _, point)| point);
    let same = |a: usize, b: usize| {
        point(a)
            .zip(point(b))
            .is_some_and(|(a, b)| same_spot(a, b, store))
    };
    // A loose reading out of reach of the stop puts its device elsewhere.
    let away = |at: usize, from: i64, to: i64| {
        view.entries.iter().any(|entry| {
            let Entry::Readings {
                device,
                points,
                times,
                ..
            } = entry
            else {
                return false;
            };
            *device == device_of(&view.entries[stops[at]])
                && points.iter().zip(times).any(|(reading, time)| {
                    let time = time.utc.as_second();
                    from < time
                        && time < to
                        && !point(at).is_some_and(|point| reaches(reading, point))
                })
        })
    };
    for mut stop in join(&reports, same, away) {
        for index in stop.groups.iter_mut().flatten().chain(&mut stop.open) {
            *index = stops[*index];
        }
        lines.extend(stop_line(view, &stop, store, lately));
    }
    lines.sort_by_key(|line| line.entry.sort_time());
    lines
}

/// A day's lines with its photos counted: one taken during a stop at its spot
/// goes with that stop, and the others at one spot are one line, at the time of
/// the first.
pub fn with_photos_folded(lines: Vec<Line>, view: &DayLocation, store: &PlaceStore) -> Vec<Line> {
    let is_photo = |line: &Line| {
        matches!(line.entry, Entry::Visit { .. })
            && view.devices[device_of(&line.entry)].platform == Platform::Photo
    };
    let (photos, mut lines): (Vec<Line>, Vec<Line>) = lines.into_iter().partition(is_photo);
    // Each spot is looked up once: a day can hold hundreds of photos.
    let ends = |line: &Line| {
        stop_of(&line.entry).map(|(first, last, point)| (first, last, Spot::of(point, store)))
    };
    let stops: Vec<_> = (lines.iter().enumerate())
        .filter(|(_, line)| !line.reports.is_empty())
        .filter_map(|(index, line)| Some((index, ends(line)?)))
        .collect();
    let mut alone: Vec<(Line, Option<Spot<'_>>)> = Vec::new();
    for photo in photos {
        let Some((Some(taken), _, spot)) = ends(&photo) else {
            alone.push((photo, None));
            continue;
        };
        let stop = (stops.iter())
            .filter(|(_, (first, last, at))| {
                first.is_none_or(|first| first.utc <= taken.utc)
                    && last.is_none_or(|last| taken.utc <= last.utc)
                    && at.is(&spot)
            })
            .map(|&(index, _)| index)
            .max_by_key(|&index| lines[index].entry.sort_time());
        let line = if let Some(index) = stop {
            &mut lines[index]
        } else if let Some(index) =
            (alone.iter()).position(|(_, at)| at.as_ref().is_some_and(|at| at.is(&spot)))
        {
            &mut alone[index].0
        } else {
            let photos = vec![taken];
            alone.push((Line { photos, ..photo }, Some(spot)));
            continue;
        };
        line.photos.push(taken);
        if let Entry::Visit { sources, .. } | Entry::Stay { sources, .. } = &mut line.entry {
            add_sources(sources, photo.entry.sources());
        }
    }
    lines.extend(alone.into_iter().map(|(line, _)| line));
    lines.sort_by_key(|line| line.entry.sort_time());
    lines
}

/// Whether a reading could have been made at a stop's point: the two margins
/// reach.
pub(crate) fn reaches(reading: &Point, point: &Point) -> bool {
    let margins = reading.accuracy_m.unwrap_or(0.0) + point.accuracy_m.unwrap_or(0.0);
    distance_m(
        reading.latitude,
        reading.longitude,
        point.latitude,
        point.longitude,
    ) <= margins.max(STAY_RADIUS_M)
}

/// Whether a reading could have been made at a stop, by any report of it.
fn made_at(reading: &Point, line: &Line) -> bool {
    std::iter::once(&line.entry)
        .chain(&line.reports)
        .filter_map(stop_of)
        .any(|(_, _, point)| reaches(reading, point))
}

/// The instants a stop runs between, for the readings that count with it. An
/// end that isn't known is where the devices that didn't report it were next,
/// or were last, somewhere else: at another stop, or out of reach with nothing
/// at the spot after.
fn runs(line: &Line, lines: &[Line], view: &DayLocation) -> Option<(i64, i64)> {
    let (first, last, _) = stop_of(&line.entry)?;
    let known = first.or(last)?.utc.as_second();
    if line.reports.is_empty() {
        return None;
    }
    let missing = |end: bool| -> Vec<usize> {
        line.reports
            .iter()
            .filter(|report| {
                stop_of(report)
                    .is_some_and(|(first, last, _)| if end { last } else { first }.is_none())
            })
            .map(device_of)
            .collect()
    };
    // Each reading the devices made, and whether it is at the spot.
    let readings = |devices: &[usize]| -> Vec<(i64, bool)> {
        view.entries
            .iter()
            .flat_map(|entry| match entry {
                Entry::Readings {
                    device,
                    points,
                    times,
                    ..
                } if devices.contains(device) => points.iter().zip(times).collect::<Vec<_>>(),
                _ => Vec::new(),
            })
            .map(|(point, time)| (time.utc.as_second(), made_at(point, line)))
            .collect()
    };
    let other_stops = |devices: &[usize]| -> Vec<i64> {
        lines
            .iter()
            .filter(|other| {
                *other != line
                    && other
                        .reports
                        .iter()
                        .any(|report| devices.contains(&device_of(report)))
            })
            .filter_map(|other| stop_of(&other.entry))
            .flat_map(|(first, last, _)| [first, last])
            .flatten()
            .map(|time| time.utc.as_second())
            .collect()
    };
    let start = match first {
        Some(first) => first.utc.as_second(),
        None => {
            let devices = missing(false);
            let away = readings(&devices).into_iter().filter(|(_, here)| !here);
            away.map(|(at, _)| at)
                .chain(other_stops(&devices))
                .filter(|&at| at < known)
                .max()
                .map_or(i64::MIN, |at| at + 1)
        }
    };
    let end = match last {
        Some(last) => last.utc.as_second(),
        None => {
            let devices = missing(true);
            let next = other_stops(&devices)
                .into_iter()
                .filter(|&at| at > known)
                .min()
                .unwrap_or(i64::MAX);
            let mut readings = readings(&devices);
            readings.retain(|&(at, _)| known < at && at < next);
            let back = (readings.iter().filter(|(_, here)| *here))
                .map(|&(at, _)| at)
                .max();
            (readings.iter().filter(|(_, here)| !here))
                .map(|&(at, _)| at)
                .filter(|&at| Some(at) > back)
                .min()
                .unwrap_or(next)
                .saturating_sub(1)
        }
    };
    Some((start, end))
}

/// The day as the owner reads it: a line for each stop with the readings made
/// at it, and the readings between stops in runs that never reach past the
/// next one.
pub fn day_lines(view: &DayLocation, store: &PlaceStore, lately: &Lately<'_>) -> Vec<Line> {
    let mut lines = stop_lines(view, store, lately);
    let spans: Vec<Option<(i64, i64)>> =
        lines.iter().map(|line| runs(line, &lines, view)).collect();
    let starts: Vec<i64> = lines
        .iter()
        .filter(|line| !line.reports.is_empty())
        .filter_map(|line| line.entry.sort_time())
        .map(|time| time.as_second())
        .collect();
    let mut rest = Vec::new();
    for entry in &view.entries {
        let Entry::Readings {
            points,
            times,
            origins,
            sources,
            ..
        } = entry
        else {
            if matches!(entry, Entry::Unreadable { .. }) {
                rest.push(entry.clone());
            }
            continue;
        };
        let mut run: Vec<usize> = Vec::new();
        let mut taken: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (index, (point, time)) in points.iter().zip(times).enumerate() {
            let at = time.utc.as_second();
            let stop = (0..lines.len()).find(|&stop| {
                spans[stop].is_some_and(|(start, end)| start <= at && at <= end)
                    && made_at(point, &lines[stop])
            });
            if let Some(stop) = stop {
                taken.entry(stop).or_default().push(index);
                continue;
            }
            if let Some(&last) = run.last() {
                let last = times[last].utc.as_second();
                if starts.iter().any(|&start| last < start && start <= at) {
                    rest.extend(part(entry, &run));
                    run.clear();
                }
            }
            run.push(index);
        }
        rest.extend(part(entry, &run));
        for (stop, readings) in taken {
            let line = &mut lines[stop];
            line.readings += readings.len();
            if let Entry::Visit { sources: into, .. } | Entry::Stay { sources: into, .. } =
                &mut line.entry
            {
                add_sources(into, &sources_of(sources, origins, &readings).0);
            }
        }
    }
    lines.extend(rest.into_iter().map(Line::of));
    lines.sort_by_key(|line| line.entry.sort_time());
    lines
}

/// The segments the readings at `keep` are from, with each one's place in them.
fn sources_of(
    sources: &[SourceRef],
    origins: &[(usize, u32)],
    keep: &[usize],
) -> (Vec<SourceRef>, Vec<(usize, u32)>) {
    let mut lines: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for &index in keep {
        let (source, line) = origins[index];
        lines.entry(source).or_default().push(line);
    }
    let own = keep
        .iter()
        .map(|&index| {
            let (source, line) = origins[index];
            (lines.range(..source).count(), line)
        })
        .collect();
    let sources = lines
        .into_iter()
        .map(|(source, mut lines)| {
            lines.sort_unstable();
            SourceRef {
                lines,
                ..sources[source].clone()
            }
        })
        .collect();
    (sources, own)
}

/// The readings of a run at `keep`, as a run of their own.
fn part(run: &Entry, keep: &[usize]) -> Option<Entry> {
    let Entry::Readings {
        device,
        area,
        precision,
        points,
        times,
        origins,
        sources,
        ..
    } = run
    else {
        return None;
    };
    let (&first, &last) = (keep.first()?, keep.last()?);
    if keep.len() == points.len() {
        return Some(run.clone());
    }
    let (sources, origins) = sources_of(sources, origins, keep);
    Some(Entry::Readings {
        device: *device,
        area: area.clone(),
        precision: *precision,
        first: times[first],
        last: times[last],
        points: keep.iter().map(|&index| points[index]).collect(),
        times: keep.iter().map(|&index| times[index]).collect(),
        origins,
        sources,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::read_day;
    use crate::day::tests::{directory, fix, iphone_header, tier, write};
    use crate::places::{Joined, Place, StayRecord, joined};

    const DAY: &str = "20261001";
    const PHONE: &str = "phone_mobile-segment";
    const PIXEL: &str = "pixel_location";
    /// Near Denver.
    const SPOT: (f64, f64) = (39.7527, -105.0001);
    /// About 40 m from it.
    const BESIDE: (f64, f64) = (39.75306, -105.0001);
    /// About 80 m from it: another place, but inside two loose margins.
    const NEXT_DOOR: (f64, f64) = (39.75342, -105.0001);
    /// 2 km south, in the same town.
    const ACROSS_TOWN: (f64, f64) = (39.7347, -105.0001);

    fn stay(device: &str, start: Option<i64>, end: Option<i64>) -> StayRecord {
        StayRecord {
            day: DAY.to_owned(),
            start: start.map(|minute| minute * 60),
            end: end.map(|minute| minute * 60),
            latitude: SPOT.0,
            longitude: SPOT.1,
            margin_m: 25.0,
            device: device.to_owned(),
            kind: "reported".to_owned(),
            offsets: None,
        }
    }

    fn worked(device: &str, start: i64, end: i64) -> StayRecord {
        StayRecord {
            kind: "worked".to_owned(),
            ..stay(device, Some(start), Some(end))
        }
    }

    /// The two ends of each stay [`joined`] makes, in minutes, when no device
    /// was recorded anywhere else.
    fn ends(stays: &[StayRecord]) -> Vec<(Option<i64>, Option<i64>)> {
        ends_when(stays, |_, _, _| false)
    }

    fn ends_when(
        stays: &[StayRecord],
        away: impl Fn(&str, i64, i64) -> bool,
    ) -> Vec<(Option<i64>, Option<i64>)> {
        joined(stays, away, |_| Since::Gone)
            .iter()
            .map(|Joined { stay, .. }| (stay.start.map(|at| at / 60), stay.end.map(|at| at / 60)))
            .collect()
    }

    #[test]
    fn a_visit_that_ended_replaces_its_own_open_report() {
        assert_eq!(
            ends(&[
                stay("phone", Some(600), None),
                stay("phone", Some(601), Some(900)),
            ]),
            [(Some(600), Some(900))]
        );
        // Another arrival later the same day is another visit.
        assert_eq!(
            ends(&[
                stay("phone", Some(600), Some(900)),
                stay("phone", Some(1000), None),
            ]),
            [(Some(600), Some(900)), (Some(1000), None)]
        );
    }

    #[test]
    fn devices_that_were_there_together_make_one_stay() {
        assert_eq!(
            ends(&[
                stay("phone", Some(600), Some(900)),
                stay("tablet", Some(595), Some(905)),
            ]),
            [(Some(595), Some(905))]
        );
        // One after the other is two.
        assert_eq!(
            ends(&[
                stay("phone", Some(600), Some(700)),
                stay("tablet", Some(700), Some(800)),
            ]),
            [(Some(600), Some(700)), (Some(700), Some(800))]
        );
    }

    #[test]
    fn a_device_left_behind_does_not_run_two_stays_together() {
        assert_eq!(
            ends(&[
                stay("tablet", Some(0), Some(2000)),
                stay("phone", Some(100), Some(500)),
                stay("phone", Some(1100), Some(1900)),
            ]),
            [
                (Some(0), Some(2000)),
                (Some(100), Some(500)),
                (Some(1100), Some(1900)),
            ]
        );
    }

    #[test]
    fn a_device_that_went_quiet_has_not_left() {
        let phone = stay("phone", Some(540), Some(1020));
        let quiet = [
            phone.clone(),
            worked("tablet", 545, 600),
            worked("tablet", 840, 900),
        ];
        assert_eq!(ends(&quiet), [(Some(540), Some(1020))]);
        // It left when it was recorded somewhere else in between.
        let away = |device: &str, from: i64, to: i64| {
            device == "tablet" && from < 700 * 60 && 700 * 60 < to
        };
        assert_eq!(ends_when(&quiet, away).len(), 3);
        // Or when it reported leaving.
        let left = [
            phone,
            stay("tablet", Some(545), Some(600)),
            stay("tablet", Some(840), Some(900)),
        ];
        assert_eq!(ends(&left).len(), 3);
    }

    #[test]
    fn a_stay_has_no_end_while_a_device_that_arrived_is_still_there() {
        let stays = [
            stay("phone", Some(1080), None),
            worked("tablet", 1085, 1200),
        ];
        let end = |phone: Since| {
            let rows = joined(
                &stays,
                |_, _, _| false,
                |open| {
                    assert_eq!(open.device, "phone");
                    phone
                },
            );
            assert_eq!(rows.len(), 1);
            rows[0].stay.end.map(|at| at / 60)
        };
        assert_eq!(end(Since::There), None);
        assert_eq!(end(Since::Left(1500 * 60)), Some(1500));
        assert_eq!(end(Since::Gone), Some(1200));
    }

    #[test]
    fn a_stay_worked_out_on_both_sides_of_midnight_is_one() {
        let after = |start: i64| StayRecord {
            day: "20261002".to_owned(),
            ..worked("phone", start, 1860)
        };
        // 21:00 to 23:58, then 00:01 to 07:00.
        let evening = worked("phone", 1260, 1438);
        assert_eq!(
            ends(&[evening.clone(), after(1441)]),
            [(Some(1260), Some(1860))]
        );
        // A longer silence ends a stay at midnight as at any other time.
        assert_eq!(ends(&[evening, after(1450)]).len(), 2);
    }

    #[test]
    fn a_photo_or_check_in_stays_its_own_row() {
        for kind in ["photo", "check_in"] {
            let moment = StayRecord {
                kind: kind.to_owned(),
                ..stay("phone", Some(650), Some(650))
            };
            let stays = [stay("phone", Some(600), Some(900)), moment];
            let rows = joined(&stays, |_, _, _| false, |_| Since::Gone);
            let kinds: Vec<&str> = rows.iter().map(|row| row.stay.kind.as_str()).collect();
            assert_eq!(kinds, ["reported", kind]);
        }
    }

    fn alone(stay: StayRecord) -> crate::places::Joined {
        crate::places::Joined {
            reports: vec![stay.clone()],
            stay,
        }
    }

    #[test]
    fn a_row_of_a_place_is_under_the_first_day_that_lists_it() {
        // 21:00 on October 7 to 07:00 on October 8 in Tokyo, kept under the 8th.
        let night = StayRecord {
            day: "20261008".to_owned(),
            start: Some(1_791_374_400),
            end: Some(1_791_410_400),
            offsets: Some([9 * 3600; 2]),
            ..stay("phone", None, None)
        };
        let open = StayRecord {
            end: None,
            ..night.clone()
        };
        let no_clock = StayRecord {
            offsets: None,
            ..night.clone()
        };
        let days = [night, open, no_clock].map(|stay| {
            let rows = crate::places::with_photos_folded(vec![alone(stay)]);
            rows[0].day.clone()
        });
        assert_eq!(days, ["20261007", "20261008", "20261008"]);
    }

    #[test]
    fn photos_go_with_the_stay_they_were_taken_in_and_the_rest_are_one_row_a_day() {
        let photo = |minute: i64| StayRecord {
            kind: "photo".to_owned(),
            ..stay("photos", Some(minute), Some(minute))
        };
        let check_in = StayRecord {
            kind: "check_in".to_owned(),
            ..stay("phone", Some(650), Some(650))
        };
        let stays = vec![
            photo(500),
            stay("phone", Some(600), Some(900)),
            photo(600),
            check_in,
            photo(700),
            photo(900),
            photo(1000),
            StayRecord {
                day: "20261002".to_owned(),
                ..photo(1500)
            },
        ];
        let rows = crate::places::with_photos_folded(stays.into_iter().map(alone).collect());
        let brief: Vec<_> = rows
            .iter()
            .map(|row| {
                let minute = |at: Option<i64>| at.unwrap() / 60;
                let stay = &row.stay;
                (
                    stay.kind.as_str(),
                    minute(stay.start),
                    minute(stay.end),
                    row.photos,
                )
            })
            .collect();
        assert_eq!(
            brief,
            [
                ("photo", 500, 1000, 2),
                ("reported", 600, 900, 3),
                ("check_in", 650, 650, 0),
                ("photo", 1500, 1500, 1),
            ]
        );
    }

    #[test]
    fn a_photo_goes_with_a_stay_of_no_known_end_only_on_its_own_day() {
        let photo = |minute: i64, day: &str| StayRecord {
            kind: "photo".to_owned(),
            day: day.to_owned(),
            ..stay("photos", Some(minute), Some(minute))
        };
        let stays = vec![
            stay("phone", Some(600), None),
            photo(700, DAY),
            photo(2200, "20261002"),
        ];
        let rows = crate::places::with_photos_folded(stays.into_iter().map(alone).collect());
        let photos: Vec<usize> = rows.iter().map(|row| row.photos).collect();
        assert_eq!(photos, [1, 1]);
    }

    #[test]
    fn a_days_photos_go_with_the_stop_at_their_spot() {
        const PHOTO: &str = r#"{"schema":"solstone.location.segment/1","kind":"location","source":"photo_exif","platform":"photo","accuracy":"full","fix_count":0,"visit_count":1}"#;
        let root = tempfile::tempdir().unwrap();
        let spot = (39.7527, -105.0001);
        let away = (39.7599, -105.0001);
        let phone = visit("15:00", Some("17:00"), 10.0, spot);
        write(
            root.path(),
            DAY,
            PHONE,
            "140000_300",
            &format!("{}\n{phone}\n", iphone_header("full", "full")),
        );
        for (segment, clock, at) in [
            ("093000_1", "15:30", spot),
            ("094000_1", "15:40", away),
            ("120000_1", "18:00", away),
            ("130000_1", "19:00", spot),
        ] {
            let taken = visit(clock, Some(clock), 10.0, at);
            write(
                root.path(),
                DAY,
                "photos",
                segment,
                &format!("{PHOTO}\n{taken}\n"),
            );
        }
        let zone = solstone_core_time::zone("America/Denver").unwrap();
        let view = read_day(root.path(), DAY, tier(), None, &directory(), &zone);
        let store = PlaceStore::default();
        let now: jiff::Timestamp = "2026-10-02T18:00:00Z".parse().unwrap();
        let lines = day_lines(&view, &store, &Lately::of(&view, now.as_second()));
        assert_eq!(lines.len(), 5);
        let folded = with_photos_folded(lines, &view, &store);
        let brief: Vec<(usize, usize)> = folded
            .iter()
            .map(|line| (line.photos.len(), line.entry.sources().len()))
            .collect();
        // The visit with its photo, the two taken away from it, and the one
        // taken at the spot after it ended.
        assert_eq!(brief, [(1, 2), (2, 2), (1, 1)]);
    }

    fn visit(arrival: &str, departure: Option<&str>, h_acc: f64, at: (f64, f64)) -> String {
        let time = |clock: &str| format!("\"2026-10-01T{clock}:00Z\"");
        format!(
            r#"{{"arrival":{},"departure":{},"h_acc":{h_acc},"lat":{},"lon":{},"schema":"solstone.location.visit/1"}}"#,
            time(arrival),
            departure.map_or("null".to_owned(), time),
            at.0,
            at.1
        )
    }

    fn reading(clock: &str, at: (f64, f64)) -> String {
        fix(&format!("2026-10-01T{clock}:00Z"), at.0, at.1, 10.0)
    }

    /// The day as [`day_lines`] reads it, from one segment for each stream.
    fn lines_of(streams: &[(&str, &[String])], store: &PlaceStore) -> Vec<Line> {
        lines_at("2026-10-01T18:00:00Z", streams, store)
    }

    /// [`lines_of`], as of `now`.
    fn lines_at(now: &str, streams: &[(&str, &[String])], store: &PlaceStore) -> Vec<Line> {
        let root = tempfile::tempdir().unwrap();
        for (stream, records) in streams {
            write(
                root.path(),
                DAY,
                stream,
                "140000_300",
                &format!(
                    "{}\n{}\n",
                    iphone_header("full", "full"),
                    records.join("\n")
                ),
            );
        }
        let zone = solstone_core_time::zone("America/Denver").unwrap();
        let view = read_day(root.path(), DAY, tier(), None, &directory(), &zone);
        let now: jiff::Timestamp = now.parse().unwrap();
        day_lines(&view, store, &Lately::of(&view, now.as_second()))
    }

    /// Each line in brief: its kind, its UTC clocks and its count of readings.
    fn brief(lines: &[Line]) -> Vec<(&'static str, Option<String>, Option<String>, usize)> {
        let clock = |time: LocalTime| time.utc.strftime("%H:%M").to_string();
        lines
            .iter()
            .map(|line| match &line.entry {
                Entry::Readings {
                    first,
                    last,
                    points,
                    ..
                } => (
                    "readings",
                    Some(clock(*first)),
                    Some(clock(*last)),
                    points.len(),
                ),
                entry => {
                    let (first, last, _) = stop_of(entry).unwrap();
                    ("stop", first.map(clock), last.map(clock), line.readings)
                }
            })
            .collect()
    }

    fn row(
        kind: &'static str,
        first: &str,
        last: &str,
        readings: usize,
    ) -> (&'static str, Option<String>, Option<String>, usize) {
        (
            kind,
            Some(first.to_owned()),
            Some(last.to_owned()),
            readings,
        )
    }

    #[test]
    fn readings_at_a_stop_count_with_it_and_the_rest_stop_at_it() {
        let lines = lines_of(
            &[(
                PHONE,
                &[
                    reading("14:50", ACROSS_TOWN),
                    visit("15:00", Some("15:20"), 40.0, SPOT),
                    reading("15:10", BESIDE),
                    reading("15:30", ACROSS_TOWN),
                    reading("15:40", ACROSS_TOWN),
                ],
            )],
            &PlaceStore::default(),
        );
        assert_eq!(
            brief(&lines),
            [
                row("readings", "14:50", "14:50", 1),
                row("stop", "15:00", "15:20", 1),
                row("readings", "15:30", "15:40", 2),
            ]
        );
        // Each names the lines its own records are on.
        let sources: Vec<&[u32]> = lines
            .iter()
            .map(|line| line.entry.sources()[0].lines.as_slice())
            .collect();
        assert_eq!(sources, [&[1][..], &[2, 3], &[4, 5]]);
    }

    #[test]
    fn an_open_visit_keeps_its_readings_until_the_device_is_somewhere_else() {
        let lines = lines_of(
            &[(
                PHONE,
                &[
                    visit("15:00", None, 40.0, SPOT),
                    reading("15:10", SPOT),
                    // A jump and back isn't leaving.
                    reading("15:20", ACROSS_TOWN),
                    reading("15:30", SPOT),
                    reading("15:40", ACROSS_TOWN),
                    reading("15:50", ACROSS_TOWN),
                ],
            )],
            &PlaceStore::default(),
        );
        assert_eq!(
            brief(&lines),
            [
                ("stop", Some("15:00".to_owned()), None, 2),
                row("readings", "15:20", "15:50", 3),
            ]
        );
    }

    #[test]
    fn a_stop_two_devices_reported_is_one_line_from_the_closer_report() {
        let lines = lines_of(
            &[
                (PHONE, &[visit("15:00", Some("15:20"), 90.0, SPOT)]),
                (PIXEL, &[visit("15:02", Some("15:25"), 20.0, BESIDE)]),
            ],
            &PlaceStore::default(),
        );
        assert_eq!(brief(&lines), [row("stop", "15:00", "15:25", 0)]);
        assert_eq!(lines[0].reports.len(), 2);
        assert_eq!(lines[0].entry.sources().len(), 2);
        let (_, _, point) = stop_of(&lines[0].entry).unwrap();
        assert_eq!(point.latitude, BESIDE.0);
    }

    /// Readings at the spot, close enough together to be a stay.
    fn stay_of(clocks: [&str; 3]) -> Vec<String> {
        clocks.map(|clock| reading(clock, BESIDE)).to_vec()
    }

    /// The end of the stop a phone arrived at at 15:00 and a tablet was last
    /// recorded at at 15:13, with what the phone recorded after, as of `now`.
    fn end_with(now: &str, after: &[String]) -> Option<String> {
        let mut phone = vec![visit("15:00", None, 40.0, SPOT)];
        phone.extend_from_slice(after);
        let tablet = stay_of(["15:05", "15:09", "15:13"]);
        let lines = lines_at(
            now,
            &[(PHONE, &phone), (PIXEL, &tablet)],
            &PlaceStore::default(),
        );
        let (_, first, last, _) = brief(&lines).remove(0);
        assert_eq!(first.as_deref(), Some("15:00"));
        last
    }

    #[test]
    fn a_stop_goes_on_while_the_phone_that_arrived_is_still_there() {
        let now = "2026-10-01T18:00:00Z";
        let ended = Some("15:13".to_owned());
        assert_eq!(end_with(now, &[]), None);
        // The last of the way there: arriving can be reported early.
        assert_eq!(end_with(now, &[reading("15:01", ACROSS_TOWN)]), None);
        // A jump and back.
        let jump = [reading("15:20", ACROSS_TOWN), reading("15:30", SPOT)];
        assert_eq!(end_with(now, &jump), None);
        // Gone for good, it has left.
        let gone = [reading("15:30", SPOT), reading("15:40", ACROSS_TOWN)];
        assert_eq!(end_with(now, &gone), ended);
        // So has one that reported arriving again, there or elsewhere.
        for at in [SPOT, ACROSS_TOWN] {
            let again = [visit("17:00", None, 40.0, at), reading("17:30", SPOT)];
            assert_eq!(end_with(now, &again), ended);
        }
    }

    #[test]
    fn a_phone_that_goes_silent_does_not_keep_a_stop_going_past_a_day() {
        let after = [reading("15:30", SPOT)];
        assert_eq!(end_with("2026-10-02T15:29:00Z", &after), None);
        assert_eq!(
            end_with("2026-10-02T15:31:00Z", &after),
            Some("15:13".to_owned())
        );
    }

    #[test]
    fn a_visit_one_device_reported_is_a_visit_wherever_its_place_is_from() {
        let lines = lines_of(
            &[
                (PHONE, &[visit("15:00", Some("15:20"), 90.0, SPOT)]),
                (PIXEL, &stay_of(["15:05", "15:09", "15:13"])),
            ],
            &PlaceStore::default(),
        );
        assert_eq!(brief(&lines), [row("stop", "15:00", "15:20", 0)]);
        let Entry::Visit { point, .. } = &lines[0].entry else {
            panic!("{:?}", lines[0].entry);
        };
        assert!((point.latitude - BESIDE.0).abs() < 1e-9, "{point:?}");
    }

    #[test]
    fn a_reading_somewhere_else_tells_a_device_that_left_from_a_quiet_one() {
        let tablet = |more: &[String]| {
            let mut records = stay_of(["15:05", "15:09", "15:13"]);
            records.extend_from_slice(more);
            records.extend(stay_of(["16:20", "16:24", "16:28"]));
            records
        };
        let stops = |tablet: Vec<String>| {
            let phone = [visit("15:00", Some("17:00"), 40.0, SPOT)];
            lines_of(&[(PHONE, &phone), (PIXEL, &tablet)], &PlaceStore::default())
                .iter()
                .filter(|line| !line.reports.is_empty())
                .count()
        };
        assert_eq!(stops(tablet(&[])), 1);
        assert_eq!(stops(tablet(&[reading("15:45", ACROSS_TOWN)])), 3);
    }

    #[test]
    fn a_stop_the_owner_hid_is_never_joined_to_one_they_did_not() {
        let streams: [(&str, &[String]); 2] = [
            (PHONE, &[visit("15:00", Some("15:20"), 60.0, SPOT)]),
            (PIXEL, &[visit("15:02", Some("15:25"), 60.0, NEXT_DOOR)]),
        ];
        assert_eq!(lines_of(&streams, &PlaceStore::default()).len(), 1);
        let hidden = PlaceStore {
            version: 1,
            places: vec![Place {
                id: "p-hidden".to_owned(),
                latitude: SPOT.0,
                longitude: SPOT.1,
                name: None,
                alias: None,
                hidden: true,
                days: Vec::new(),
                dormant: false,
            }],
        };
        assert_eq!(lines_of(&streams, &hidden).len(), 2);
    }
}
