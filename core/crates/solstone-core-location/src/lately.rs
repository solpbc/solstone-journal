// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What became of a device that reported arriving somewhere.
//!
//! A phone reports arriving and leaving apart. The report that holds both is
//! kept under the day it left, which after a weekend at home is days later: it
//! says when, however long ago that was.
//!
//! Or it never comes: it was lost, or the phone was put away for good. So an
//! arrival with no departure is only still going on while the device's latest
//! record anywhere
//!
//! - is less than [`SILENT_SECONDS`] old, and
//! - is at the spot. One reading out of reach with more at the spot after it
//!   is a jump, or the last of the way there;
//!
//! and while no later stop says otherwise: a visit it reported, or a stay
//! worked out from its readings somewhere else.
//!
//! Every page asks here, so they agree.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::Path;

use jiff::Timestamp;

use crate::day::{DayLocation, Entry, LocalTime, Point, TWIN_ARRIVAL_SECONDS, TWIN_DISTANCE_M};
use crate::pack::distance_m;
use crate::places::StayRecord;
use crate::projection::{all_stays, recorded_days, stay_records};
use crate::stops::reaches;

/// A device silent this long no longer counts as still where it arrived.
pub const SILENT_SECONDS: i64 = 24 * 60 * 60;

/// What became of a device that reported arriving and not, that day, leaving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Since {
    /// It is still there.
    There,
    /// It left at this instant, by its full report.
    Left(i64),
    /// It has gone, or gone silent, and never said when.
    Gone,
}

/// What each device recorded last, and every stop since. Read from the journal
/// only when a page holds an arrival that needs it.
pub struct Lately<'a> {
    journal: &'a Path,
    now: i64,
    records: OnceCell<Records>,
}

#[derive(Default)]
struct Records {
    last: BTreeMap<String, (i64, Point)>,
    stays: Vec<StayRecord>,
}

impl Records {
    fn of(views: &[DayLocation], mut stays: Vec<StayRecord>) -> Self {
        let mut last: BTreeMap<String, (i64, Point)> = BTreeMap::new();
        for view in views {
            // A day's own record may not have been rebuilt yet.
            stays.extend(stay_records(view));
            for entry in &view.entries {
                let (device, seen): (usize, Vec<(i64, Point)>) = match entry {
                    Entry::Readings {
                        device,
                        points,
                        times,
                        ..
                    } => (
                        *device,
                        times
                            .iter()
                            .map(|time| time.utc.as_second())
                            .zip(points.iter().copied())
                            .collect(),
                    ),
                    Entry::Visit {
                        device,
                        arrival,
                        departure,
                        point,
                        ..
                    } => (
                        *device,
                        [arrival, departure]
                            .into_iter()
                            .flatten()
                            .map(|time| (time.utc.as_second(), *point))
                            .collect(),
                    ),
                    Entry::Stay {
                        device,
                        last,
                        point,
                        ..
                    } => (*device, vec![(last.utc.as_second(), *point)]),
                    Entry::Unreadable { .. } => continue,
                };
                let Some(latest) = seen.into_iter().max_by_key(|(at, _)| *at) else {
                    continue;
                };
                last.entry(view.devices[device].key.clone())
                    .and_modify(|known| {
                        if latest.0 >= known.0 {
                            *known = latest;
                        }
                    })
                    .or_insert(latest);
            }
        }
        Self { last, stays }
    }
}

impl<'a> Lately<'a> {
    pub fn new(journal: &'a Path, now: Timestamp) -> Self {
        Self {
            journal,
            now: now.as_second(),
            records: OnceCell::new(),
        }
    }

    /// Only what `view` holds, for a test of one day.
    #[cfg(test)]
    pub(crate) fn of(view: &DayLocation, now: i64) -> Lately<'static> {
        Lately {
            journal: Path::new(""),
            now,
            records: OnceCell::from(Records::of(std::slice::from_ref(view), Vec::new())),
        }
    }

    fn read(&self) -> Records {
        let zone = solstone_core_journal_config::owner_zone(self.journal);
        let Ok(since) = Timestamp::new(self.now - SILENT_SECONDS, 0) else {
            return Records::default();
        };
        let since = solstone_core_time::day_key(since.to_zoned_datetime(zone).date());
        let mut days = recorded_days(self.journal);
        days.retain(|day| *day >= since);
        let views = crate::read_journal_days_with_unnamed_readings(self.journal, &days)
            .unwrap_or_else(|error| {
                log::warn!("map: the last day's records were not read: {error}");
                Vec::new()
            });
        Records::of(&views, all_stays(self.journal))
    }

    /// What became of `device`, which reported arriving at `spot`.
    pub(crate) fn since(&self, device: &str, spot: &Point, arrival: i64) -> Since {
        let records = self.records.get_or_init(|| self.read());
        // A first report of arriving can be this much early.
        let settled = arrival + TWIN_ARRIVAL_SECONDS;
        // The same match the day after's report is found by.
        let full = |stay: &&StayRecord| {
            stay.device == device
                && stay.kind == "reported"
                && stay
                    .start
                    .is_some_and(|start| (arrival..=settled).contains(&start))
                && distance_m(spot.latitude, spot.longitude, stay.latitude, stay.longitude)
                    <= TWIN_DISTANCE_M
        };
        if let Some(left) = (records.stays.iter().filter(full))
            .filter_map(|stay| stay.end)
            .max()
        {
            return Since::Left(left);
        }
        let Some((at, point)) = records.last.get(device) else {
            return Since::Gone;
        };
        if self.now - at >= SILENT_SECONDS || (*at > settled && !reaches(point, spot)) {
            return Since::Gone;
        }
        let moved_on = records.stays.iter().any(|stay| {
            if stay.device != device {
                return false;
            }
            let reported = stay.kind == "reported";
            let here = || {
                let point = Point {
                    latitude: stay.latitude,
                    longitude: stay.longitude,
                    accuracy_m: Some(stay.margin_m),
                };
                reaches(&point, spot)
            };
            let stopped_again = stay.start > Some(settled) && (reported || !here());
            let left = reported && stay.end > Some(arrival) && here();
            stopped_again || left
        });
        if moved_on { Since::Gone } else { Since::There }
    }

    /// An instant on the clock a device that arrived at `arrival` was keeping:
    /// the owner's, through a change of the clocks, unless it kept another.
    pub(crate) fn clock(&self, at: i64, arrival: LocalTime) -> Option<LocalTime> {
        let utc = Timestamp::new(at, 0).ok()?;
        let zone = solstone_core_journal_config::owner_zone(self.journal);
        let offset = if zone.to_offset(arrival.utc) == arrival.offset {
            zone.to_offset(utc)
        } else {
            arrival.offset
        };
        Some(LocalTime { utc, offset })
    }
}
