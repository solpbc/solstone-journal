// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Where a device was while an activity ran: the day's location entry that
//! covers the activity's middle, in the words the map uses. It says what a
//! device reported, never where the owner was, and never a coordinate.

use std::path::Path;

use jiff::civil::{Date, Time};
use solstone_core_window_catalog::{ENGLISH, strings};

use crate::day::{DayLocation, Entry, LocalTime, Point, Repeat};
use crate::places::PlaceStore;
use crate::record::{Platform, Precision};

const DAY_SECONDS: u32 = 24 * 60 * 60;

/// How an entry ranks against another covering the same moment.
type Ranked = (u8, std::cmp::Reverse<i64>);

/// What sits beside one activity.
#[derive(Debug, Clone, PartialEq)]
pub struct Beside {
    /// "your iphone", "your watch".
    pub device: String,
    /// "near Golden, Colorado", "at home". In another language a place the
    /// owner named is its name alone, as the map shows it.
    pub words: String,
    /// The place the spot belongs to, when the journal has worked one out.
    pub place_id: Option<String>,
    /// The representative point for this clear entry, for callers whose
    /// permission admits coordinates or low-resolution cells. Always absent
    /// when any part of the entry touches a hidden place.
    pub point: Option<Point>,
}

/// One day's location and the owner's places, read once for every activity
/// that day. A day without location, or one that cannot be read, has nothing
/// beside any activity.
pub struct DayBeside {
    day: Option<DayLocation>,
    store: PlaceStore,
    locale: String,
}

impl DayBeside {
    /// A places store that can't be read leaves nothing beside any activity:
    /// what the owner hid can't be told apart from what they didn't.
    pub fn read(journal: &Path, day: &str) -> Self {
        Self::read_in(journal, day, ENGLISH)
    }

    /// The same, with its words in `locale`.
    pub fn read_in(journal: &Path, day: &str, locale: &str) -> Self {
        let locale = locale.to_owned();
        let Ok(store) = PlaceStore::read_strict(journal) else {
            return Self {
                day: None,
                store: PlaceStore::default(),
                locale,
            };
        };
        let located = crate::projection::read_build_record(journal, day)
            .and_then(|_| crate::read_journal_day(journal, day, &store).ok());
        Self {
            day: located,
            store,
            locale,
        }
    }

    /// `span` is the activity's `[start, end)` in seconds of the day on the
    /// recording device's clock, as its segment keys are written; `stream`
    /// is the activity's stream.
    pub fn beside(&self, span: (u32, u32), stream: Option<&str>) -> Option<Beside> {
        beside_in(self.day.as_ref()?, &self.store, span, stream, &self.locale)
    }

    /// Where a segment that holds only location was recorded: the entry its own
    /// readings are in. A lone reading lasts no time, so it seldom falls on the
    /// segment's middle.
    pub fn recorded(&self, span: (u32, u32), stream: &str, segment: &str) -> Option<Beside> {
        recorded_in(
            self.day.as_ref()?,
            &self.store,
            span,
            (stream, segment),
            &self.locale,
        )
    }

    /// The entry covering `instant`, as each entry's device timed it, ranked
    /// as [`location_beside`] ranks: for an item that carries instants, not a
    /// device's clock.
    fn at_instant(&self, instant: i64) -> Option<(Ranked, Option<Beside>)> {
        let day = self.day.as_ref()?;
        let (entry, length) = day
            .entries
            .iter()
            .filter(|entry| !left_behind(day, entry))
            .filter_map(|entry| {
                let (start, end) = covered_instants(entry, &day.day)?;
                (start <= instant && instant <= end && speaks_for(entry, &day.day, instant))
                    .then_some((entry, end - start))
            })
            .max_by_key(|(entry, length)| (rank(entry), std::cmp::Reverse(*length)))?;
        // The covering entry wins even when it says nothing, so an entry at a
        // hidden place never gives way to a weaker one beside it.
        Some((
            (rank(entry), std::cmp::Reverse(length)),
            describe(day, &self.store, entry, Some(instant), None, &self.locale),
        ))
    }
}

/// Where a device was at `instant`. A device's own day can differ from the
/// owner's, so the owner's day it falls on and the days either side are read,
/// once each through `days`.
pub fn place_at(
    journal: &Path,
    instant: i64,
    days: &mut std::collections::BTreeMap<String, DayBeside>,
) -> Option<Beside> {
    place_at_in(journal, instant, days, ENGLISH)
}

/// The same, with its words in `locale`. One `days` holds one language.
pub fn place_at_in(
    journal: &Path,
    instant: i64,
    days: &mut std::collections::BTreeMap<String, DayBeside>,
    locale: &str,
) -> Option<Beside> {
    let owner = solstone_core_journal_config::owner_zone(journal);
    let date = jiff::Timestamp::new(instant, 0)
        .ok()?
        .to_zoned_datetime(owner)
        .date();
    [date.yesterday().ok(), Some(date), date.tomorrow().ok()]
        .into_iter()
        .flatten()
        .filter_map(|date| {
            let on = solstone_core_time::day_key(date);
            days.entry(on.clone())
                .or_insert_with(|| DayBeside::read_in(journal, &on, locale))
                .at_instant(instant)
        })
        .max_by_key(|(rank, _)| *rank)
        .and_then(|(_, beside)| beside)
}

/// The instants an entry covers. An end its device didn't report is the end of
/// its day on that device's clock, and a start the start.
fn covered_instants(entry: &Entry, day: &str) -> Option<(i64, i64)> {
    let (first, last) = match entry {
        Entry::Readings { first, last, .. } | Entry::Stay { first, last, .. } => {
            (Some(first), Some(last))
        }
        Entry::Visit {
            arrival, departure, ..
        } => (arrival.as_ref(), departure.as_ref()),
        Entry::Unreadable { .. } => return None,
    };
    let offset = first.or(last)?.offset;
    let date = solstone_core_time::parse_day(day)?;
    let edge = |date: Date| {
        offset
            .to_timestamp(date.to_datetime(Time::midnight()))
            .ok()
            .map(|time| time.as_second())
    };
    let start = match first {
        Some(time) => time.utc.as_second(),
        None => edge(date)?,
    };
    let end = match last {
        Some(time) => time.utc.as_second(),
        None => edge(date.tomorrow().ok()?)?,
    };
    (start <= end).then_some((start, end))
}

/// Whether a stay says where its device was and not where the owner may have
/// been: the device sent nothing on this day and another one did. An iPad left at
/// home for a week is there on every day of a trip. A photo or a check-in is a
/// moment, not a device that went along.
pub fn left_behind(day: &DayLocation, entry: &Entry) -> bool {
    let moment = |entry: &Entry| {
        let platform = day.devices[entry.device()].platform;
        matches!(platform, Platform::Photo | Platform::CheckIn)
    };
    if moment(entry) {
        return false;
    }
    let sent = |entry: &&Entry| {
        !moment(entry) && entry.sources().iter().any(|source| source.day == day.day)
    };
    let device = entry.device();
    let mut others = false;
    for sent in day.entries.iter().filter(sent) {
        if sent.device() == device {
            return false;
        }
        others = true;
    }
    others
}

/// Whether a day's entry answers for `instant`. A stay over several midnights is
/// on every day it covers, and each of those answers for itself.
fn speaks_for(entry: &Entry, day: &str, instant: i64) -> bool {
    let Entry::Visit {
        arrival: Some(arrival),
        departure: Some(departure),
        ..
    } = entry
    else {
        return true;
    };
    let on = |time: &LocalTime| time.offset.to_datetime(time.utc).date();
    if (on(departure) - on(arrival)).get_days() <= 1 {
        return true;
    }
    jiff::Timestamp::new(instant, 0).is_ok_and(|utc| {
        let offset = arrival.offset;
        LocalTime { utc, offset }.day() == day
    })
}

/// The entry covering the middle of `span`. The device that recorded the
/// activity wins over another, a visit or stay over loose readings, precise
/// readings over approximate ones, and a shorter entry over a longer one. A
/// device that may have been left somewhere says nothing of another's activity.
pub fn location_beside(
    day: &DayLocation,
    store: &PlaceStore,
    span: (u32, u32),
    stream: Option<&str>,
) -> Option<Beside> {
    beside_in(day, store, span, stream, ENGLISH)
}

fn beside_in(
    day: &DayLocation,
    store: &PlaceStore,
    span: (u32, u32),
    stream: Option<&str>,
    locale: &str,
) -> Option<Beside> {
    describe(
        day,
        store,
        covering(day, span, stream)?,
        None,
        Some(middle_of(span)),
        locale,
    )
}

fn recorded_in(
    day: &DayLocation,
    store: &PlaceStore,
    span: (u32, u32),
    (stream, segment): (&str, &str),
    locale: &str,
) -> Option<Beside> {
    let middle = middle_of(span);
    let own: Vec<&Entry> = day
        .entries
        .iter()
        .filter(|entry| {
            entry.sources().iter().any(|source| {
                source.day == day.day && source.stream == stream && source.segment == segment
            }) || day.repeats.iter().any(|repeat| {
                repeat.stream == stream && repeat.segment == segment && holds(entry, repeat)
            })
        })
        .collect();
    // Part of it at a hidden place leaves all of it unsaid.
    if own.iter().any(|entry| {
        crate::projection::hidden_reach(store, entry) != crate::projection::Reach::Clear
    }) {
        return None;
    }
    // Its own readings say where it was, whatever another device has over the
    // same minutes.
    let entry = own
        .into_iter()
        .max_by_key(|entry| {
            let over = covered(entry, &day.day)
                .is_some_and(|(start, end)| start <= middle && middle <= end);
            (over, rank(entry))
        })
        .or_else(|| covering(day, span, Some(stream)))?;
    describe(day, store, entry, None, Some(middle), locale)
}

/// Whether an entry has the reading a segment sent again.
fn holds(entry: &Entry, repeat: &Repeat) -> bool {
    entry.device() == repeat.device
        && match entry {
            Entry::Readings { times, .. } => times.iter().any(|time| time.utc == repeat.taken),
            Entry::Stay { first, last, .. } => {
                first.utc <= repeat.taken && repeat.taken <= last.utc
            }
            Entry::Visit { .. } | Entry::Unreadable { .. } => false,
        }
}

fn middle_of(span: (u32, u32)) -> u32 {
    span.0 + span.1.saturating_sub(span.0) / 2
}

fn covering<'a>(day: &'a DayLocation, span: (u32, u32), stream: Option<&str>) -> Option<&'a Entry> {
    let middle = middle_of(span);
    let same_stream = |entry: &Entry| {
        stream.is_some_and(|stream| entry.sources().iter().any(|source| source.stream == stream))
    };
    day.entries
        .iter()
        .filter(|entry| same_stream(entry) || !left_behind(day, entry))
        .filter_map(|entry| {
            let (start, end) = covered(entry, &day.day)?;
            (start <= middle && middle <= end).then_some((entry, end - start))
        })
        .max_by_key(|(entry, length)| (same_stream(entry), rank(entry), std::cmp::Reverse(*length)))
        .map(|(entry, _)| entry)
}

fn rank(entry: &Entry) -> u8 {
    match entry {
        Entry::Visit { .. } | Entry::Stay { .. } => 2,
        Entry::Readings {
            precision: Precision::Precise,
            ..
        } => 1,
        _ => 0,
    }
}

/// Seconds of `day` an entry covers, on its device's own clock. A time on an
/// earlier day starts the day; one on a later day ends it. A visit with no
/// reported arrival or departure is taken to run from the start or to the end.
fn covered(entry: &Entry, day: &str) -> Option<(u32, u32)> {
    let (first, last) = match entry {
        Entry::Readings { first, last, .. } | Entry::Stay { first, last, .. } => {
            (Some(first), Some(last))
        }
        Entry::Visit {
            arrival, departure, ..
        } => (arrival.as_ref(), departure.as_ref()),
        Entry::Unreadable { .. } => return None,
    };
    let date = solstone_core_time::parse_day(day)?;
    let start = match first {
        None => 0,
        Some(time) => clock_on(time, date, 0)?,
    };
    let end = match last {
        None => DAY_SECONDS,
        Some(time) => clock_on(time, date, DAY_SECONDS)?,
    };
    (start <= end).then_some((start, end))
}

/// Seconds since midnight when `time` falls on `date`; `outside` when it falls
/// on the side of `date` that `outside` stands for; otherwise none.
fn clock_on(time: &LocalTime, date: Date, outside: u32) -> Option<u32> {
    let local = time.offset.to_datetime(time.utc);
    let on = local.date();
    if on == date {
        Some(crate::seconds_into_day(local.time()))
    } else if (on < date) == (outside == 0) {
        Some(outside)
    } else {
        None
    }
}

/// An entry recorded within reach of a hidden place, even in part, has no
/// description: no name, no venue and no area.
fn describe(
    day: &DayLocation,
    store: &PlaceStore,
    entry: &Entry,
    instant: Option<i64>,
    middle_sec: Option<u32>,
    locale: &str,
) -> Option<Beside> {
    if crate::projection::hidden_reach(store, entry) != crate::projection::Reach::Clear {
        return None;
    }
    let (device, words, place_id, point) = match entry {
        Entry::Readings {
            device,
            area,
            points,
            times,
            ..
        } => {
            let point = nearest_reading_point(day, points, times, instant, middle_sec);
            (*device, area.label_in(locale)?, None, point)
        }
        Entry::Visit {
            device,
            area,
            place,
            point,
            ..
        }
        | Entry::Stay {
            device,
            area,
            place,
            point,
            ..
        } => {
            let known = crate::accuracy::margin_m(point.accuracy_m)
                .and_then(|margin| store.place_for(point.latitude, point.longitude, margin));
            let words = known
                .and_then(|place| place.owner_name_in(locale))
                .map(|name| {
                    if locale == ENGLISH {
                        format!("at {name}")
                    } else {
                        name
                    }
                })
                .or_else(|| {
                    let place = place.as_ref()?;
                    let at = |name: &str| {
                        strings(
                            locale,
                            "journal.window.map.area.label.at.place",
                            [("name", name)],
                        )
                    };
                    let near = |name: &str| {
                        strings(
                            locale,
                            "journal.window.map.area.label.near.place",
                            [("name", name)],
                        )
                    };
                    place
                        .at
                        .as_ref()
                        .map(|place| at(&place.name))
                        .or_else(|| place.near.first().map(|place| near(&place.name)))
                })
                .or_else(|| area.label_in(locale))?;
            (
                *device,
                words,
                known.map(|place| place.id.clone()),
                Some(*point),
            )
        }
        Entry::Unreadable { .. } => return None,
    };
    Some(Beside {
        device: day.device_phrase_in(device, locale),
        words,
        place_id,
        point,
    })
}

/// The good reading nearest in time, or the nearest of all when none is good.
fn nearest_reading_point(
    day: &DayLocation,
    points: &[Point],
    times: &[LocalTime],
    instant: Option<i64>,
    middle_sec: Option<u32>,
) -> Option<Point> {
    let any_good = points.iter().any(|point| !point.is_rough());
    let speaks = |index: usize| !any_good || !points[index].is_rough();
    if let Some(target) = instant
        && times.len() == points.len()
        && let Some((index, _)) = times
            .iter()
            .enumerate()
            .filter(|(index, _)| speaks(*index))
            .min_by_key(|(_, time)| (time.utc.as_second() - target).abs())
    {
        return Some(points[index]);
    }
    if let Some(target_sec) = middle_sec
        && times.len() == points.len()
        && let Some(date) = solstone_core_time::parse_day(&day.day)
        && let Some((index, _)) = times
            .iter()
            .enumerate()
            .filter(|(index, _)| speaks(*index))
            .filter_map(|(index, time)| {
                let sec = clock_on(time, date, 0).or_else(|| clock_on(time, date, DAY_SECONDS))?;
                Some((index, sec.abs_diff(target_sec)))
            })
            .min_by_key(|(_, diff)| *diff)
    {
        return Some(points[index]);
    }
    let spoken: Vec<&Point> = (0..points.len())
        .filter(|index| speaks(*index))
        .map(|index| &points[index])
        .collect();
    spoken.get(spoken.len() / 2).map(|point| **point)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::read_day;
    use crate::day::tests::{directory, fix, iphone_header, tier, write};
    use crate::places::Place;

    const DAY: &str = "20261001";

    /// Readings near Golden 14:00–14:04 and a visit near Denver 15:02–16:40,
    /// both from the phone; readings near Golden 15:30–15:34 from a second device.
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
        write(
            root,
            DAY,
            "watch_audio",
            "153000_300",
            &format!(
                "{header}\n{}\n{}\n",
                fix("2026-10-01T21:30:10Z", 39.7555, -105.2211, 10.0),
                fix("2026-10-01T21:34:10Z", 39.7556, -105.2212, 10.0)
            ),
        );
    }

    fn day(root: &Path) -> DayLocation {
        read_day(
            root,
            DAY,
            tier(),
            None,
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        )
    }

    fn at(h: u32, m: u32) -> u32 {
        h * 3600 + m * 60
    }

    #[test]
    fn an_instant_finds_where_a_device_was_whatever_the_owners_zone() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        crate::projection::rebuild_day(
            root.path(),
            DAY,
            tier(),
            None,
            &PlaceStore::default(),
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        )
        .unwrap();
        // 14:02 in Denver, where the phone read near Golden; 16:02 in New York
        // and the next morning in Tokyo.
        let instant = "2026-10-01T20:02:00Z"
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_second();
        for zone in ["America/Denver", "America/New_York", "Asia/Tokyo"] {
            let config = root.path().join("config/journal.json");
            std::fs::create_dir_all(config.parent().unwrap()).unwrap();
            std::fs::write(
                &config,
                serde_json::json!({"identity": {"timezone": zone}}).to_string(),
            )
            .unwrap();
            let mut days = std::collections::BTreeMap::new();
            let place = place_at(root.path(), instant, &mut days)
                .unwrap_or_else(|| panic!("{zone}: nothing"));
            assert!(place.words.starts_with("near Golden"), "{zone}: {place:?}");
        }
    }

    #[test]
    fn an_activity_gets_the_entry_that_covers_its_middle_in_area_words() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        let day = day(root.path());
        let store = PlaceStore::default();
        let golden = location_beside(&day, &store, (at(14, 0), at(14, 4)), None).unwrap();
        assert!(golden.words.starts_with("near Golden"), "{golden:?}");
        assert!(golden.device.contains("iphone"), "{golden:?}");
        assert_eq!(golden.place_id, None);
        let visit = location_beside(&day, &store, (at(15, 10), at(16, 0)), None).unwrap();
        assert!(visit.words.starts_with("near Denver"), "{visit:?}");
        assert!(location_beside(&day, &store, (at(9, 0), at(9, 30)), None).is_none());
        for beside in [&golden, &visit] {
            for coordinate in ["39.75", "105."] {
                assert!(!beside.words.contains(coordinate), "{beside:?}");
            }
        }
    }

    #[test]
    fn the_recording_device_wins_and_otherwise_a_visit_beats_loose_readings() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        let day = day(root.path());
        let store = PlaceStore::default();
        let span = (at(15, 30), at(15, 34));
        let watch = location_beside(&day, &store, span, Some("watch_audio")).unwrap();
        assert!(watch.words.starts_with("near Golden"), "{watch:?}");
        let other = location_beside(&day, &store, span, Some("laptop")).unwrap();
        assert!(other.words.starts_with("near Denver"), "{other:?}");
    }

    #[test]
    fn a_segment_with_one_reading_is_named_where_that_reading_was() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        let header = iphone_header("full", "full");
        let golden = fix("2026-10-01T18:00:05Z", 39.7555, -105.2211, 10.0);
        let denver = fix("2026-10-01T18:15:05Z", 39.7527, -105.0001, 10.0);
        let during = fix("2026-10-01T21:20:05Z", 39.7555, -105.2211, 10.0);
        write(
            root.path(),
            DAY,
            "tablet_mobile-segment",
            "120000_300",
            &format!("{header}\n{golden}\n"),
        );
        write(
            root.path(),
            DAY,
            "tablet_mobile-segment",
            "121500_300",
            &format!("{header}\n{denver}\n"),
        );
        write(
            root.path(),
            DAY,
            "tablet_mobile-segment",
            "152000_300",
            &format!("{header}\n{during}\n"),
        );
        let day = day(root.path());
        let recorded = |store: &PlaceStore, start: u32, segment: &str| {
            let segment = ("tablet_mobile-segment", segment);
            recorded_in(&day, store, (start, start + 300), segment, ENGLISH)
        };
        let clear = PlaceStore::default();
        // Nothing covers the middle, so an activity then has nothing beside it.
        let span = (at(12, 0), at(12, 5));
        assert!(location_beside(&day, &clear, span, None).is_none());
        let first = recorded(&clear, at(12, 0), "120000_300").unwrap();
        assert!(first.words.starts_with("near Golden"), "{first:?}");
        let second = recorded(&clear, at(12, 15), "121500_300").unwrap();
        assert!(second.words.starts_with("near Denver"), "{second:?}");
        assert_eq!(recorded(&clear, at(12, 30), "123000_300"), None);
        // A phone's visit over the same minutes doesn't speak for the tablet.
        let third = recorded(&clear, at(15, 20), "152000_300").unwrap();
        assert!(third.words.starts_with("near Golden"), "{third:?}");
        // Hidden, the reading says nothing; its neighbour still does.
        let hidden = PlaceStore {
            version: 1,
            places: vec![Place {
                id: "hidden".to_owned(),
                latitude: 39.7555,
                longitude: -105.2211,
                name: None,
                alias: None,
                hidden: true,
                days: Vec::new(),
                dormant: false,
            }],
        };
        assert_eq!(recorded(&hidden, at(12, 0), "120000_300"), None);
        assert!(recorded(&hidden, at(12, 15), "121500_300").is_some());
    }

    #[test]
    fn a_segment_that_only_sends_a_reading_again_is_named_where_that_reading_was() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        let header = iphone_header("full", "full");
        let golden = fix("2026-10-01T21:20:05Z", 39.7555, -105.2211, 10.0);
        for segment in ["152000_300", "152500_300"] {
            write(
                root.path(),
                DAY,
                "tablet_mobile-segment",
                segment,
                &format!("{header}\n{golden}\n"),
            );
        }
        let day = day(root.path());
        let recorded = |store: &PlaceStore| {
            let segment = ("tablet_mobile-segment", "152500_300");
            recorded_in(&day, store, (at(15, 25), at(15, 30)), segment, ENGLISH)
        };
        // A phone's visit covers those minutes, and doesn't speak for the tablet.
        let words = recorded(&PlaceStore::default()).unwrap().words;
        assert!(words.starts_with("near Golden"), "{words}");
        let hidden = PlaceStore {
            version: 1,
            places: vec![Place {
                id: "hidden".to_owned(),
                latitude: 39.7555,
                longitude: -105.2211,
                name: None,
                alias: None,
                hidden: true,
                days: Vec::new(),
                dormant: false,
            }],
        };
        assert_eq!(recorded(&hidden), None);
    }

    #[test]
    fn a_run_stands_where_its_good_readings_are() {
        let good = Point {
            latitude: 39.7555,
            longitude: -105.2211,
            accuracy_m: Some(12.0),
        };
        let rough = Point {
            latitude: 39.7527,
            longitude: -105.0001,
            accuracy_m: Some(2_519.0),
        };
        let time = |second: i64| LocalTime {
            utc: jiff::Timestamp::from_second(1_790_000_000 + second).unwrap(),
            offset: jiff::tz::Offset::UTC,
        };
        let day = DayLocation::default();
        let times = [time(0), time(600), time(900)];
        let near = |points: &[Point]| {
            nearest_reading_point(&day, points, &times, Some(1_790_000_600), None)
        };
        assert_eq!(near(&[good, rough, good]), Some(good));
        assert_eq!(near(&[rough, rough, rough]), Some(rough));
    }

    #[test]
    fn a_named_place_is_said_by_its_name_and_carries_its_id() {
        let root = tempfile::tempdir().unwrap();
        seed(root.path());
        let day = day(root.path());
        let mut store = PlaceStore {
            version: 1,
            places: vec![Place {
                id: "office".to_owned(),
                latitude: 39.7527,
                longitude: -105.0001,
                name: None,
                alias: None,
                hidden: false,
                days: Vec::new(),
                dormant: false,
            }],
        };
        let span = (at(15, 10), at(16, 0));
        let unnamed = location_beside(&day, &store, span, None).unwrap();
        assert!(unnamed.words.starts_with("near Denver"), "{unnamed:?}");
        assert_eq!(unnamed.place_id.as_deref(), Some("office"));
        store.places[0].name = Some("the office".to_owned());
        let named = location_beside(&day, &store, span, None).unwrap();
        assert_eq!(named.words, "at the office");
        assert_eq!(named.place_id.as_deref(), Some("office"));
    }

    #[test]
    fn the_device_and_the_place_are_worded_in_the_readers_language() {
        use solstone_core_window_catalog::text;

        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        seed(root.path());
        crate::projection::rebuild_day(
            root.path(),
            DAY,
            tier(),
            None,
            &PlaceStore::default(),
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        )
        .unwrap();
        let span = (at(14, 0), at(14, 4));
        let instant = "2026-10-01T20:02:00Z"
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_second();
        let read = |locale| {
            let beside = DayBeside::read_in(root.path(), DAY, locale)
                .beside(span, None)
                .unwrap();
            let mut days = std::collections::BTreeMap::new();
            let place = place_at_in(root.path(), instant, &mut days, locale).unwrap();
            assert_eq!(
                (&place.device, &place.words),
                (&beside.device, &beside.words)
            );
            beside
        };
        let (english, german) = (read(ENGLISH), read("de"));
        assert_eq!(english.device, "your iphone");
        assert_ne!(german.device, english.device);
        assert!(!german.device.contains("your"), "{german:?}");
        assert!(german.words.contains("Golden"), "{german:?}");
        assert!(!german.words.contains("near"), "{german:?}");

        // A place the owner named has no word for "at" in front of it: "home"
        // and "the office" would each need their own.
        let day = day(root.path());
        let mut store = PlaceStore {
            version: 1,
            places: vec![Place {
                id: "home".to_owned(),
                latitude: 39.7527,
                longitude: -105.0001,
                name: None,
                alias: Some(crate::places::Alias::Home),
                hidden: false,
                days: Vec::new(),
                dormant: false,
            }],
        };
        let span = (at(15, 10), at(16, 0));
        let named = |store: &PlaceStore| beside_in(&day, store, span, None, "de").unwrap().words;
        assert_eq!(
            named(&store),
            text("de", "journal.window.map.option.label.home")
        );
        store.places[0].name = Some("the office".to_owned());
        assert_eq!(named(&store), "the office");
    }

    #[test]
    fn a_day_without_location_has_nothing_beside_its_activities() {
        let root = tempfile::tempdir().unwrap();
        let beside = DayBeside::read(root.path(), DAY);
        assert_eq!(beside.beside((at(15, 0), at(16, 0)), None), None);
    }
}
