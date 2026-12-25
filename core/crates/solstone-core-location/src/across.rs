// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A stay that runs over midnight, the same on every day it covers.
//!
//! A phone reports a visit when it arrives, and again with both ends when it
//! leaves. Each report is kept under the day it was made on. After two nights
//! somewhere, the first day holds an arrival with no end, the days between
//! hold nothing and the last day holds the whole stay. [`crate::day`] looks
//! for the complete report on the next day only; this looks further, in the
//! stays the days' build records hold.
//!
//! Each day a stay covers gets one entry for it: the ends its complete report
//! gives, at the spot of whichever of its reports puts it closest. Only a
//! complete report does this. An arrival none of them matches keeps no end,
//! and adds nothing to later days.
//!
//! A day's kept document says the same, so it depends on records of other
//! days. [`told`] is that dependence as a value: when it differs from the one
//! the document was written with, the document is written again. The stays a
//! record holds are the day's own reports, never what another day put there.

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use jiff::tz::TimeZone;
use sha2::{Digest, Sha256};
use solstone_core_time::{day_key, parse_day};

use crate::accuracy::StopWords;
use crate::area::AreaName;
use crate::day::{
    DayLocation, Device, Entry, Point, TWIN_ARRIVAL_SECONDS, TWIN_DISTANCE_M, add_sources,
    sort_entries,
};
use crate::pack::distance_m;
use crate::places::{PlaceStore, StayRecord};
use crate::projection::{Records, stay_records};

/// The longest stay shown on every day it covers: how many days after the one
/// it began on its complete report may be kept. It is how many days' build
/// records are opened past the last day asked for, so it covers a month away
/// from a phone left at home without reading the whole journal each time an
/// arrival has no end. A longer stay is shown on its first and last days, as
/// they report it.
const DAYS_AHEAD: i32 = 31;

/// The day's own reports, and where else to look.
pub(crate) struct Journal<'a> {
    pub store: &'a PlaceStore,
    pub owner: &'a TimeZone,
    /// The days' build records, for the stays they hold.
    pub records: &'a Records<'a>,
    /// The visits kept under a day, as its own segments tell them.
    pub visits: &'a dyn Fn(&str) -> DayLocation,
    /// The words for a spot.
    pub name: &'a dyn Fn(&Point) -> (AreaName, Option<StopWords>),
}

/// Whether two of one device's reports are of the same visit.
fn one_visit(a: &StayRecord, b: &StayRecord, apart: std::ops::RangeInclusive<i64>) -> bool {
    a.device == b.device
        && a.start
            .zip(b.start)
            .is_some_and(|(a, b)| apart.contains(&(b - a)))
        && distance_m(a.latitude, a.longitude, b.latitude, b.longitude) <= TWIN_DISTANCE_M
}

/// Whether `whole` is the complete report of the arrival `open` tells of: the
/// match [`crate::day`] makes with the next day's.
fn completes(whole: &StayRecord, open: &StayRecord) -> bool {
    is_open(open) && is_whole(whole) && one_visit(open, whole, 0..=TWIN_ARRIVAL_SECONDS)
}

fn is_open(stay: &StayRecord) -> bool {
    stay.kind == "reported" && stay.start.is_some() && stay.end.is_none()
}

fn is_whole(stay: &StayRecord) -> bool {
    stay.kind == "reported" && stay.start.zip(stay.end).is_some_and(|(from, to)| from < to)
}

/// What the owner's places say of a stay's spot: that it is hidden, at a place
/// they named, or at any place.
fn rank(stay: &StayRecord, store: &PlaceStore) -> [bool; 3] {
    let place = store.place_for(stay.latitude, stay.longitude, stay.margin_m);
    [
        store.hides(stay.latitude, stay.longitude),
        place.is_some_and(|place| place.owner_name().is_some()),
        place.is_some(),
    ]
}

/// Whether `a` says where a stay was better than `b` does. A spot the owner hid
/// comes first, so putting two reports together can't show it. Then one of
/// their named places, any place, and the closer margin.
fn closer(a: &StayRecord, b: &StayRecord, store: &PlaceStore) -> bool {
    rank(a, store)
        .cmp(&rank(b, store))
        .then_with(|| b.margin_m.total_cmp(&a.margin_m))
        == Ordering::Greater
}

/// Every stay once: an arrival whose complete report is here too gives way to
/// it, at the spot of whichever of them puts it closest. Kept apart they could
/// count at two places.
pub fn settled(stays: Vec<StayRecord>, store: &PlaceStore) -> Vec<StayRecord> {
    let mut whole: BTreeMap<String, Vec<(i64, usize)>> = BTreeMap::new();
    for (index, stay) in stays.iter().enumerate() {
        if let Some(start) = stay.start.filter(|_| is_whole(stay)) {
            whole
                .entry(stay.device.clone())
                .or_default()
                .push((start, index));
        }
    }
    for starts in whole.values_mut() {
        starts.sort_unstable();
    }
    let mut stays: Vec<Option<StayRecord>> = stays.into_iter().map(Some).collect();
    for index in 0..stays.len() {
        let Some(open) = stays[index].as_ref().filter(|stay| is_open(stay)) else {
            continue;
        };
        let (Some(start), Some(starts)) = (open.start, whole.get(&open.device)) else {
            continue;
        };
        let from = starts.partition_point(|(other, _)| *other < start);
        let twin = starts[from..]
            .iter()
            .take_while(|(other, _)| *other <= start + TWIN_ARRIVAL_SECONDS)
            .filter_map(|&(_, at)| Some((at, stays[at].as_ref()?)))
            .filter(|(_, stay)| completes(stay, open))
            .max_by_key(|(_, stay)| stay.end)
            .map(|(at, _)| at);
        let Some(twin) = twin else {
            continue;
        };
        if let Some(open) = stays[index].take()
            && let Some(stay) = &mut stays[twin]
            && closer(&open, stay, store)
        {
            stay.latitude = open.latitude;
            stay.longitude = open.longitude;
            stay.margin_m = open.margin_m;
        }
    }
    stays.into_iter().flatten().collect()
}

/// The entry of a complete report in a day, and the device that made it.
fn entry_of<'a>(view: &'a DayLocation, stay: &StayRecord) -> Option<(&'a Entry, &'a Device)> {
    view.entries.iter().find_map(|entry| {
        let Entry::Visit {
            device,
            arrival: Some(arrival),
            departure: Some(departure),
            ..
        } = entry
        else {
            return None;
        };
        let device = &view.devices[*device];
        (device.key == stay.device
            && stay.start == Some(arrival.utc.as_second())
            && stay.end == Some(departure.utc.as_second()))
        .then_some((entry, device))
    })
}

/// Any other report of a stay's visit: its arrival, or a complete one that a
/// later one takes over from.
fn is_same_visit(other: &StayRecord, stay: &StayRecord) -> bool {
    completes(stay, other)
        || (is_whole(other) && one_visit(other, stay, -TWIN_ARRIVAL_SECONDS..=TWIN_ARRIVAL_SECONDS))
}

/// The first day whose page lists a stay: the one it began on by its device's
/// clock when its complete report is shown there, or the one it is kept under.
pub(crate) fn first_day(stay: &StayRecord) -> String {
    let began = || {
        let [offset, _] = stay.offsets?;
        let offset = jiff::tz::Offset::from_seconds(offset).ok()?;
        let began = date_of(stay.start?, &offset.to_time_zone())?;
        let ahead = (parse_day(&stay.day)? - began).get_days();
        (0..=DAYS_AHEAD).contains(&ahead).then(|| day_key(began))
    };
    is_whole(stay)
        .then(began)
        .flatten()
        .unwrap_or_else(|| stay.day.clone())
}

/// The complete reports that may be shown on more days than the one they are
/// kept under, one for each visit: the one that has it end last.
fn whole_stays(stays: impl Iterator<Item = StayRecord>, owner: &TimeZone) -> Vec<StayRecord> {
    let mut found: Vec<StayRecord> = stays
        .filter(is_whole)
        .filter(|stay| {
            stay.start
                .and_then(|start| date_of(start, owner))
                .zip(parse_day(&stay.day))
                .is_some_and(|(began, kept)| (kept - began).get_days() <= DAYS_AHEAD)
        })
        .collect();
    found.sort_by(|a, b| (&a.device, a.start).cmp(&(&b.device, b.start)));
    let mut visits: Vec<StayRecord> = Vec::new();
    for stay in found {
        match visits.last_mut() {
            Some(known) if is_same_visit(&stay, known) => {
                if known.end < stay.end {
                    *known = stay;
                }
            }
            _ => visits.push(stay),
        }
    }
    visits
}

fn date_of(instant: i64, zone: &TimeZone) -> Option<Date> {
    let instant = jiff::Timestamp::new(instant, 0).ok()?;
    Some(zone.to_datetime(instant).date())
}

/// The first and last days of a stay, by the clock its device was keeping. One
/// that ends as a day begins was over by then.
fn days_of(entry: &Entry) -> Option<(Date, Date)> {
    let Entry::Visit {
        arrival: Some(arrival),
        departure: Some(departure),
        ..
    } = entry
    else {
        return None;
    };
    let mut last = *departure;
    last.utc = last
        .utc
        .checked_sub(jiff::SignedDuration::from_secs(1))
        .ok()?;
    parse_day(&arrival.day()).zip(parse_day(&last.day()))
}

/// The days after `date` whose records may hold the complete report of a stay
/// that covers it.
fn days_ahead(date: Date) -> impl Iterator<Item = Date> {
    date.series(jiff::Span::new().days(1))
        .skip(1)
        .take(usize::try_from(DAYS_AHEAD).unwrap_or_default())
}

/// The date a bound of a range stands for. It may name none: `20260000` and
/// `20269999` hold a year, `20260200` and `20260299` a month.
fn bound(day: &str) -> Option<Date> {
    let number = |at: std::ops::Range<usize>| day.get(at)?.parse::<i16>().ok();
    let within = |value: i16, last: i8| i8::try_from(value.clamp(1, last.into())).ok();
    let month = Date::new(number(0..4)?, within(number(4..6)?, 12)?, 1).ok()?;
    let day = within(number(6..8)?, month.days_in_month())?;
    Date::new(month.year(), month.month(), day).ok()
}

/// The days from `from` to `to`, widened to every day that may hold a report of
/// a stay on one of them.
pub(crate) fn reach(from: &str, to: &str) -> (String, String) {
    let moved = |day: &str, days: i32| {
        bound(day)
            .and_then(|date| date.checked_add(jiff::Span::new().days(days)).ok())
            .map_or_else(|| day.to_owned(), day_key)
    };
    (moved(from, -DAYS_AHEAD), moved(to, DAYS_AHEAD))
}

/// Every date a complete report's stay may be shown on: those it ran on by its
/// device's clock or the owner's. Without the device's, a day more either side.
fn dates_of(stay: &StayRecord, owner: &TimeZone) -> Option<(Date, Date)> {
    let (start, end) = (stay.start?, stay.end? - 1);
    let (first, last) = (date_of(start, owner)?, date_of(end, owner)?);
    let device = |instant: i64, offset: i32| {
        let offset = jiff::tz::Offset::from_seconds(offset).ok()?;
        date_of(instant, &offset.to_time_zone())
    };
    let by_device = (stay.offsets)
        .and_then(|[from, to]| device(start, from).zip(device(end, to)))
        .or_else(|| first.yesterday().ok().zip(last.tomorrow().ok()));
    Some(by_device.map_or((first, last), |(from, to)| (first.min(from), last.max(to))))
}

/// The arrivals `stay` completes, from the records of every day that may hold
/// one, `here` aside. One made late in the evening is often kept under the next
/// day. Those of the last two days are left out: the whole report has already
/// taken their place, spot and all.
fn arrivals(
    stay: &StayRecord,
    records: &Records<'_>,
    owner: &TimeZone,
    here: impl Fn(Date) -> bool,
) -> Vec<StayRecord> {
    let Some(((first, _), kept)) = dates_of(stay, owner).zip(parse_day(&stay.day)) else {
        return Vec::new();
    };
    first
        .yesterday()
        .unwrap_or(first)
        .series(jiff::Span::new().days(1))
        .take_while(|date| (kept - *date).get_days() > 1)
        .filter(|date| !here(*date))
        .filter_map(|date| records.on(&day_key(date)))
        .flat_map(|record| record.stays.clone())
        .filter(|open| completes(stay, open))
        .collect()
}

/// What the build records of other days add to `day`'s document, as a value
/// that differs when the document would: empty when they add nothing. `own` are
/// the stays of the day's own reports.
pub(crate) fn told(
    day: &str,
    own: &[StayRecord],
    records: &Records<'_>,
    store: &PlaceStore,
    owner: &TimeZone,
) -> String {
    let Some(date) = parse_day(day) else {
        return String::new();
    };
    let mut lines: Vec<Vec<u8>> = Vec::new();
    let mut add = |stay: &StayRecord, kept_here: bool| {
        let elsewhere = arrivals(stay, records, owner, |other| other == date);
        // One whose reports are all here changes only with the day itself.
        if kept_here && elsewhere.is_empty() {
            return;
        }
        let here = own.iter().filter(|open| completes(stay, open));
        lines.extend(
            std::iter::once(stay)
                .chain(here)
                .chain(&elsewhere)
                .filter_map(|report| serde_json::to_vec(&(report, rank(report, store))).ok()),
        );
    };
    for stay in whole_stays(own.iter().cloned(), owner) {
        add(&stay, true);
    }
    for later in days_ahead(date) {
        let Some(record) = records.on(&day_key(later)) else {
            continue;
        };
        for stay in whole_stays(record.stays.iter().cloned(), owner) {
            let covers =
                dates_of(&stay, owner).is_some_and(|(first, last)| first <= date && date <= last);
            if covers || own.iter().any(|other| is_same_visit(other, &stay)) {
                add(&stay, false);
            }
        }
    }
    if lines.is_empty() {
        return String::new();
    }
    format!("{:x}", Sha256::digest(lines.join(&0u8)))
}

/// Where a day's own segments tell of an arrival its record holds.
fn arrival_of<'a>(view: &'a DayLocation, open: &StayRecord) -> Option<&'a Entry> {
    view.entries.iter().find(|entry| {
        matches!(entry, Entry::Visit { device, arrival: Some(arrival), departure: None, point, .. }
            if view.devices[*device].key == open.device
                && open.start == Some(arrival.utc.as_second())
                && (point.latitude, point.longitude) == (open.latitude, open.longitude))
    })
}

/// Put every stay that runs over midnight on each of `views` it covers.
pub(crate) fn show_on_every_day(views: &mut [DayLocation], journal: &Journal<'_>) {
    let recorded =
        |day: &str| (journal.records.on(day)).map_or_else(Vec::new, |record| record.stays.clone());
    let dates: Vec<Option<Date>> = views.iter().map(|view| parse_day(&view.day)).collect();
    let held: Vec<Vec<StayRecord>> = views.iter().map(stay_records).collect();
    let mut later: BTreeSet<Date> = dates
        .iter()
        .flatten()
        .copied()
        .flat_map(days_ahead)
        .collect();
    for date in dates.iter().flatten() {
        later.remove(date);
    }
    let ahead = later.into_iter().flat_map(|date| recorded(&day_key(date)));
    // A stay in what couldn't be read of a day here is known from its record.
    let unread = (views.iter())
        .filter(|view| !view.unread.is_empty())
        .flat_map(|view| {
            let mut stays = recorded(&view.day);
            stays.retain(|stay| entry_of(view, stay).is_none());
            stays
        });
    let stays = whole_stays(
        held.iter().flatten().cloned().chain(unread).chain(ahead),
        journal.owner,
    );

    let mut read: BTreeMap<String, DayLocation> = BTreeMap::new();
    for stay in stays {
        // The days that hold another report of the same visit.
        let told: Vec<bool> = held
            .iter()
            .map(|day| {
                day.iter()
                    .any(|other| other != &stay && is_same_visit(other, &stay))
            })
            .collect();
        // The days that should show it and don't have it from their own reports.
        let covers = |date: Date| {
            dates_of(&stay, journal.owner).is_some_and(|(from, to)| from <= date && date <= to)
        };
        let lacking: Vec<usize> = (0..views.len())
            .filter(|&index| {
                told[index]
                    || (dates[index].is_some_and(covers)
                        && entry_of(&views[index], &stay).is_none())
            })
            .collect();
        let kept = match views.iter().find(|view| view.day == stay.day) {
            Some(view) => view,
            // The day it is kept under is read only if a day here lacks it.
            None if lacking.is_empty() => continue,
            None => read
                .entry(stay.day.clone())
                .or_insert_with(|| (journal.visits)(&stay.day)),
        };
        // A build record can be older than the day's segments, and only they
        // say what is there. What couldn't be read of them may still hold it,
        // so the days it covers aren't known to be without it.
        let Some((entry, device)) = entry_of(kept, &stay) else {
            let unread = kept.unread.clone();
            for index in lacking {
                if views[index].day != stay.day {
                    views[index].unread.extend(unread.iter().cloned());
                }
            }
            continue;
        };
        let Some((first, last)) = days_of(entry) else {
            continue;
        };
        let shown: Vec<usize> = (0..views.len())
            .filter(|&index| {
                told[index]
                    || views[index].day == stay.day
                    || (Some(first) <= dates[index] && dates[index] <= Some(last))
            })
            .collect();
        let mut opens: Vec<StayRecord> = (held.iter().flatten())
            .filter(|open| completes(&stay, open))
            .cloned()
            .collect();
        opens.extend(arrivals(&stay, journal.records, journal.owner, |date| {
            dates.contains(&Some(date))
        }));
        opens.retain(|open| closer(open, &stay, journal.store));
        if opens.is_empty()
            && (last - first).get_days() <= 1
            && shown
                .iter()
                .all(|&index| !told[index] && entry_of(&views[index], &stay).is_some())
        {
            continue;
        }
        // The one that says best where it was comes first.
        opens.sort_by_key(|open| (Reverse(rank(open, journal.store)), open.margin_m.to_bits()));
        let (mut entry, device) = (entry.clone(), device.clone());
        for open in opens {
            // Like the whole report, it counts only while its segment is there.
            // The entry then rests on both: who may see it is asked of each.
            let on = match views.iter().find(|view| view.day == open.day) {
                Some(view) => view,
                None => read
                    .entry(open.day.clone())
                    .or_insert_with(|| (journal.visits)(&open.day)),
            };
            let told_by = arrival_of(on, &open).map(|entry| entry.sources().to_vec());
            if told_by.is_none() {
                let unread = on.unread.clone();
                // What can't be read may still put it where the owner hid.
                let hidden = journal.store.hides(open.latitude, open.longitude);
                let unsure = !unread.is_empty();
                for &index in &shown {
                    if views[index].day != open.day {
                        views[index].unread.extend(unread.iter().cloned());
                    }
                }
                if !(unsure && hidden) {
                    continue;
                }
            }
            if let Entry::Visit {
                area,
                place,
                point,
                sources,
                ..
            } = &mut entry
            {
                *point = Point {
                    latitude: open.latitude,
                    longitude: open.longitude,
                    accuracy_m: Some(open.margin_m),
                };
                (*area, *place) = (journal.name)(point);
                add_sources(sources, told_by.as_deref().unwrap_or_default());
            }
            break;
        }
        for index in shown {
            put(&mut views[index], &entry, &device, &stay);
        }
    }
}

/// Put `stay` in a day in place of what the day's own reports say of it.
fn put(view: &mut DayLocation, stay: &Entry, from: &Device, record: &StayRecord) {
    let device = match (view.devices.iter()).position(|device| device.key == from.key) {
        Some(index) => index,
        None => {
            // It sent nothing else that day.
            view.devices.push(Device {
                tier: None,
                readings: 0,
                visits: 0,
                stays: 0,
                interrupted_segments: 0,
                unreadable_lines: 0,
                unrecognised_lines: 0,
                unreadable_files: 0,
                first: None,
                last: None,
                ..from.clone()
            });
            view.devices.len() - 1
        }
    };
    let mut stay = stay.clone();
    let Entry::Visit {
        device: of,
        arrival: Some(arrival),
        departure: Some(departure),
        point,
        sources,
        ..
    } = &mut stay
    else {
        return;
    };
    *of = device;
    let mut own = 0;
    let mut entries = Vec::with_capacity(view.entries.len() + 1);
    for entry in std::mem::take(&mut view.entries) {
        let replaced = match &entry {
            Entry::Visit {
                device: other,
                arrival: began,
                departure: ended,
                point: at,
                ..
            } if *other == device => {
                let other = StayRecord {
                    start: began.map(|time| time.utc.as_second()),
                    end: ended.map(|time| time.utc.as_second()),
                    latitude: at.latitude,
                    longitude: at.longitude,
                    ..record.clone()
                };
                let replaced = is_same_visit(&other, record);
                own += usize::from(replaced);
                replaced
            }
            // The journal's own stay at the spot meanwhile is this visit, as
            // it is on a day that holds the report.
            Entry::Stay {
                device: other,
                first,
                last,
                point: at,
                ..
            } if *other == device => {
                let replaced = arrival.utc <= last.utc
                    && first.utc <= departure.utc
                    && distance_m(at.latitude, at.longitude, point.latitude, point.longitude)
                        <= at.accuracy_m.unwrap_or(0.0) + point.accuracy_m.unwrap_or(0.0);
                if replaced {
                    view.devices[device].stays = view.devices[device].stays.saturating_sub(1);
                }
                replaced
            }
            _ => false,
        };
        if replaced {
            add_sources(sources, entry.sources());
        } else {
            entries.push(entry);
        }
    }
    entries.push(stay);
    view.devices[device].visits = (view.devices[device].visits + 1).saturating_sub(own);
    view.entries = entries;
    sort_entries(&mut view.entries);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARRIVED: i64 = 1_790_000_000;

    fn stay(day: &str, start: i64, end: Option<i64>, latitude: f64) -> StayRecord {
        StayRecord {
            day: day.to_owned(),
            start: Some(start),
            end,
            latitude,
            longitude: -105.0,
            margin_m: 20.0,
            device: "phone".to_owned(),
            kind: "reported".to_owned(),
            offsets: None,
        }
    }

    #[test]
    fn an_arrival_and_its_complete_report_are_one_stay() {
        let store = PlaceStore::default();
        let open = stay("20261002", ARRIVED, None, 39.75);
        let whole = stay("20261005", ARRIVED + 60, Some(ARRIVED + 200_000), 39.751);
        // The ends are the complete report's, the spot the closer one's.
        let found = settled(vec![open.clone(), whole.clone()], &store);
        assert_eq!(found, std::slice::from_ref(&whole));
        let coarse = StayRecord {
            margin_m: 45.0,
            ..whole.clone()
        };
        let found = settled(vec![open.clone(), coarse.clone()], &store);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].start, found[0].end), (coarse.start, coarse.end));
        assert_eq!(found[0].day, coarse.day);
        assert_eq!((found[0].latitude, found[0].margin_m), (39.75, 20.0));
    }

    #[test]
    fn an_arrival_no_report_completes_stays_as_it_is() {
        let store = PlaceStore::default();
        let open = stay("20261002", ARRIVED, None, 39.75);
        let end = Some(ARRIVED + 200_000);
        let worked = StayRecord {
            kind: "worked".to_owned(),
            ..stay("20261002", ARRIVED, end, 39.75)
        };
        let of_another = StayRecord {
            device: "tablet".to_owned(),
            ..stay("20261005", ARRIVED, end, 39.75)
        };
        for other in [
            // Before it, too long after it, too far away, another device's,
            // and one the journal worked out.
            stay("20261005", ARRIVED - 1, end, 39.75),
            stay("20261005", ARRIVED + TWIN_ARRIVAL_SECONDS + 1, end, 39.75),
            stay("20261005", ARRIVED, end, 39.754),
            of_another,
            worked,
        ] {
            let both = vec![open.clone(), other];
            assert_eq!(settled(both.clone(), &store), both);
        }
        assert_eq!(settled(vec![open.clone()], &store), [open]);
    }

    #[test]
    fn a_spot_the_owner_hid_is_where_the_stay_was() {
        let mut store = PlaceStore::default();
        store.places.push(crate::places::Place {
            id: "0123456789ab".to_owned(),
            latitude: 39.751,
            longitude: -105.0,
            name: None,
            alias: None,
            hidden: true,
            days: Vec::new(),
            dormant: false,
        });
        let open = stay("20261002", ARRIVED, None, 39.751);
        let whole = StayRecord {
            margin_m: 10.0,
            ..stay("20261005", ARRIVED, Some(ARRIVED + 200_000), 39.75)
        };
        assert_eq!(settled(vec![open, whole], &store)[0].latitude, 39.751);
    }

    #[test]
    fn a_range_reaches_a_month_either_side_of_the_dates_it_stands_for() {
        let reached = |from: &str, to: &str| {
            let (from, to) = reach(from, to);
            format!("{from}-{to}")
        };
        assert_eq!(reached("20250000", "20259999"), "20241201-20260131");
        assert_eq!(reached("20240200", "20240299"), "20240101-20240331");
        assert_eq!(reached("20241231", "20250101"), "20241130-20250201");
    }
}
