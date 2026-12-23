// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A stay that runs over midnight, the same on every day it covers.
//!
//! A phone reports a visit when it arrives, and again with both ends when it
//! leaves. Each report is kept under the day it was made on. After two nights
//! somewhere, the first day holds an arrival with no end, the days between
//! hold nothing and the last day holds the whole stay. [`crate::day`] looks
//! for the complete report on the next day only, because a day's document is
//! written again whenever a day it was read from changes.
//!
//! The map isn't kept, so it looks further. Each day a stay covers gets one
//! entry for it: the ends its complete report gives, at the spot of whichever
//! of its reports puts it closest. Only a complete report does this. An
//! arrival none of them matches keeps no end, and adds nothing to later days.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use solstone_core_time::{day_key, parse_day};

use crate::accuracy::StopWords;
use crate::area::AreaName;
use crate::day::{
    DayLocation, Device, Entry, Point, TWIN_ARRIVAL_SECONDS, TWIN_DISTANCE_M, add_sources,
    sort_entries,
};
use crate::pack::distance_m;
use crate::places::{PlaceStore, StayRecord};
use crate::projection::stay_records;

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
    /// The stays a day's build record holds.
    pub recorded: &'a dyn Fn(&str) -> Vec<StayRecord>,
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

/// Whether `a` says where a stay was better than `b` does. A spot the owner hid
/// comes first, so putting two reports together can't show it. Then one of
/// their named places, any place, and the closer margin.
fn closer(a: &StayRecord, b: &StayRecord, store: &PlaceStore) -> bool {
    let rank = |stay: &StayRecord| {
        let place = store.place_for(stay.latitude, stay.longitude, stay.margin_m);
        [
            store.hides(stay.latitude, stay.longitude),
            place.is_some_and(|place| place.owner_name().is_some()),
            place.is_some(),
        ]
    };
    rank(a)
        .cmp(&rank(b))
        .then_with(|| b.margin_m.total_cmp(&a.margin_m))
        == Ordering::Greater
}

/// Every stay once: an arrival whose complete report is here too gives way to
/// it, at the spot of whichever of them puts it closest. Kept apart they could
/// count at two places.
pub(crate) fn settled(stays: Vec<StayRecord>, store: &PlaceStore) -> Vec<StayRecord> {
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

/// Put every stay that runs over midnight on each of `views` it covers. The
/// views are of days in a row, in order.
pub(crate) fn show_on_every_day(views: &mut [DayLocation], journal: &Journal<'_>) {
    let Some(last) = views.last().and_then(|view| parse_day(&view.day)) else {
        return;
    };
    let dates: Vec<Option<Date>> = views.iter().map(|view| parse_day(&view.day)).collect();
    let held: Vec<Vec<StayRecord>> = views.iter().map(stay_records).collect();
    let ahead = last
        .series(jiff::Span::new().days(1))
        .skip(1)
        .take(usize::try_from(DAYS_AHEAD).unwrap_or_default())
        .flat_map(|date| (journal.recorded)(&day_key(date)));
    // A stay in what couldn't be read of a day here is known from its record.
    let unread = (views.iter())
        .filter(|view| !view.unread.is_empty())
        .flat_map(|view| {
            let mut stays = (journal.recorded)(&view.day);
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
        let began = stay.start.and_then(|start| date_of(start, journal.owner));
        let ended = stay.end.and_then(|end| date_of(end - 1, journal.owner));
        let lacking: Vec<usize> = (0..views.len())
            .filter(|&index| {
                told[index]
                    || (began <= dates[index]
                        && dates[index] <= ended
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
        // Over one midnight, the next day's report has already replaced the
        // arrival, spot and all.
        let long = (last - first).get_days() > 1;
        if !long
            && shown
                .iter()
                .all(|&index| !told[index] && entry_of(&views[index], &stay).is_some())
        {
            continue;
        }
        let (mut entry, device) = (entry.clone(), device.clone());
        if long {
            let earlier = if dates.contains(&Some(first)) {
                Vec::new()
            } else {
                (journal.recorded)(&day_key(first))
            };
            let spot = (held.iter().flatten().chain(&earlier))
                .filter(|open| completes(&stay, open))
                .fold(&stay, |best, open| {
                    if closer(open, best, journal.store) {
                        open
                    } else {
                        best
                    }
                });
            if spot != &stay
                && let Entry::Visit {
                    area, place, point, ..
                } = &mut entry
            {
                *point = Point {
                    latitude: spot.latitude,
                    longitude: spot.longitude,
                    accuracy_m: Some(spot.margin_m),
                };
                (*area, *place) = (journal.name)(point);
            }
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
}
