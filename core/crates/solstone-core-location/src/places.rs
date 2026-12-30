// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places: stays that recur at the same spot, and what the owner calls them.
//!
//! A place is worked out from the record, never from a guess about the owner:
//!
//! - only stays whose margin is [`PLACE_RADIUS_M`] or less take part, so a
//!   coarse position never makes or joins a place;
//! - a new place needs stays on two different dates whose centres all lie
//!   within [`PLACE_RADIUS_M`] of each other;
//! - a stay joins the place whose centre is within [`PLACE_RADIUS_M`]; places
//!   keep at least twice that apart, so there is never more than one;
//! - a place's centre is recomputed from the stays that survive, and a place
//!   with none left is gone, with whatever the owner called it;
//! - except while those stays may come back: a place the owner named, called
//!   home or work, or hid, whose stays are gone while one of its days has
//!   something in the trash (or has not been rebuilt yet), is kept dormant.
//!   It is not shown, and its stays rejoin it by distance when they are
//!   recovered, so its id and the owner's words come back with them. Once
//!   nothing of its days is held, it is gone.
//!
//! The owner may name a place, call it "home" or "work", or hide it from the
//! map. Nothing asks them to. Those choices live in
//! `solstone/apps/map/places.json` beside the places themselves, written only
//! here.

use solstone_core_window_catalog::{ENGLISH, text};
use std::cmp::Reverse;
use std::collections::btree_map::Entry::{Occupied, Vacant};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use jiff::tz::Offset;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::LockOptions;

use crate::day::Point;
use crate::lately::Since;
use crate::pack::distance_m;
use crate::stops::Report;

/// How close stays must be to make, or join, one place.
pub const PLACE_RADIUS_M: f64 = 50.0;
/// Places keep at least this far apart, twice the radius, so a stay is never
/// within reach of two.
const PLACE_SPACING_M: f64 = 2.0 * PLACE_RADIUS_M;

fn mean(stays: &[StayRecord], group: &[usize]) -> (f64, f64) {
    let count = group.len().max(1) as f64;
    (
        group
            .iter()
            .map(|&index| stays[index].latitude)
            .sum::<f64>()
            / count,
        group
            .iter()
            .map(|&index| stays[index].longitude)
            .sum::<f64>()
            / count,
    )
}
const STORE_VERSION: u32 = 1;
/// The longest name an owner may give a place.
pub const NAME_LIMIT: usize = 80;

/// The words an owner may add to a place: never inferred, never asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Alias {
    Home,
    Work,
}

impl Alias {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Work => "work",
        }
    }
}

/// One stay as the places pass sees it, from a day's build record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StayRecord {
    pub day: String,
    /// Seconds since the epoch, when known.
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub latitude: f64,
    pub longitude: f64,
    pub margin_m: f64,
    /// The device key the stay came from.
    pub device: String,
    /// `reported` (a visit the phone reported) or `worked` (worked out from
    /// readings).
    pub kind: String,
    /// Seconds east of UTC on the device's clock at each end, when both are
    /// known: a stay is on the days its device's clock says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offsets: Option<[i32; 2]>,
}

impl StayRecord {
    fn eligible(&self) -> bool {
        self.margin_m <= PLACE_RADIUS_M
    }

    /// A photo or check-in: one moment, never part of a longer stay.
    fn is_moment(&self) -> bool {
        matches!(self.kind.as_str(), "photo" | "check_in")
    }

    fn identity(&self) -> String {
        format!(
            "{}|{}|{:?}|{:.6}|{:.6}",
            self.day, self.device, self.start, self.latitude, self.longitude
        )
    }
}

/// One place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub id: String,
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<Alias>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// The dates of the stays it rests on, kept so a place whose stays are
    /// all in the trash knows which days could bring them back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<String>,
    /// Its stays are gone for now (see the module notes): kept, not shown.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dormant: bool,
}

impl Place {
    /// Whether the owner gave it any words or hid it: what a recovered stay
    /// would otherwise lose.
    pub fn owner_touched(&self) -> bool {
        self.name.is_some() || self.alias.is_some() || self.hidden
    }

    /// What the owner calls it, if anything: their name, else their alias.
    pub fn owner_name(&self) -> Option<String> {
        self.owner_name_in(ENGLISH)
    }

    pub fn owner_name_in(&self, locale: &str) -> Option<String> {
        self.name.clone().or_else(|| {
            self.alias.map(|alias| {
                let id = match alias {
                    Alias::Home => "journal.window.map.option.label.home",
                    Alias::Work => "journal.window.map.option.label.work",
                };
                text(locale, id)
            })
        })
    }
}

/// `solstone/apps/map/places.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaceStore {
    pub version: u32,
    pub places: Vec<Place>,
}

impl Default for PlaceStore {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            places: Vec::new(),
        }
    }
}

pub fn store_path(journal: &Path) -> PathBuf {
    journal
        .join("solstone")
        .join("apps")
        .join("map")
        .join("places.json")
}

impl PlaceStore {
    pub fn read(journal: &Path) -> Self {
        crate::reconcile_io::read(&store_path(journal))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|store| store.version == STORE_VERSION)
            .unwrap_or_default()
    }

    /// Read the store for a fingerprint.
    ///
    /// A missing file is an empty store, unless the journal itself is a broken
    /// link: then the hidden places are unknown, not none. That, IO, invalid
    /// JSON, and a wrong version are errors. This read takes no place-store
    /// lock.
    pub fn read_strict(journal: &Path) -> std::io::Result<Self> {
        let bytes = match crate::reconcile_io::read(&store_path(journal)) {
            Ok(bytes) => bytes,
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound
                    && (journal.exists() || !journal.is_symlink()) =>
            {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };
        let store: Self = serde_json::from_slice(&bytes)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        if store.version != STORE_VERSION {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "place store version",
            ));
        }
        Ok(store)
    }

    pub fn write(&self, journal: &Path) -> std::io::Result<()> {
        let path = store_path(journal);
        let mut bytes = serde_json::to_vec_pretty(self).unwrap_or_default();
        bytes.push(b'\n');
        crate::reconcile_io::replace(&path, &bytes)
    }

    /// Read, change and write the store under its lock, so the background
    /// pass and an owner's edit never overwrite each other. Writes only when
    /// the store changed. Returns what `change` returned.
    pub fn update<T>(journal: &Path, change: impl FnOnce(&mut Self) -> T) -> std::io::Result<T> {
        crate::reconcile_io::transaction(|| Self::update_inner(journal, change))
    }

    fn update_inner<T>(journal: &Path, change: impl FnOnce(&mut Self) -> T) -> std::io::Result<T> {
        let _admission = crate::reconcile_io::hold_lock(
            &solstone_core_journal_io::locking::daily_location_admission_path(journal),
            LockOptions::default(),
            false,
        )?;
        Self::update_admitted(journal, change)
    }

    fn update_admitted<T>(
        journal: &Path,
        change: impl FnOnce(&mut Self) -> T,
    ) -> std::io::Result<T> {
        let path = store_path(journal);
        let _lock = crate::reconcile_io::hold_lock(&path, LockOptions::default(), false)?;
        let mut store = Self::read_strict(journal)?;
        let before = store.clone();
        let result = change(&mut store);
        if store != before {
            store.write(journal)?;
        }
        Ok(result)
    }

    /// The archive publisher holds daily location admission through publication.
    /// Return the number of changed places and newly hidden centres.
    pub fn merge_archive_admitted(
        journal: &Path,
        incoming: Self,
    ) -> std::io::Result<(usize, usize)> {
        let choices: Vec<_> = incoming
            .places
            .into_iter()
            .filter(Place::owner_touched)
            .collect();
        if choices.is_empty() {
            return Ok((0, 0));
        }
        for place in &choices {
            if !(-90.0..=90.).contains(&place.latitude)
                || !(-180.0..=180.).contains(&place.longitude)
                || place
                    .days
                    .iter()
                    .any(|day| day.len() != 8 || !day.bytes().all(|b| b.is_ascii_digit()))
                || place
                    .name
                    .as_deref()
                    .is_some_and(|name| clean_name(name).as_deref() != Some(name))
            {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
        }
        Self::update_admitted(journal, |store| {
            let before = store.clone();
            let mut hidden = 0;
            for mut place in choices {
                // The first match is local even on a retry with a second,
                // overlapping centre added solely for coverage.
                if let Some(local) = store.places.iter_mut().find(|p| {
                    distance_m(p.latitude, p.longitude, place.latitude, place.longitude)
                        <= PLACE_RADIUS_M
                }) {
                    local.name = local.name.take().or(place.name.take());
                    local.alias = local.alias.or(place.alias.take());
                    local.days.extend(place.days.iter().cloned());
                    local.days.sort();
                    local.days.dedup();
                    hidden += usize::from(place.hidden && !local.hidden);
                    local.hidden |= place.hidden;
                    if !place.hidden {
                        continue;
                    }
                    if let Some(exact) = store
                        .places
                        .iter_mut()
                        .find(|p| p.latitude == place.latitude && p.longitude == place.longitude)
                    {
                        hidden += usize::from(!exact.hidden);
                        exact.hidden = true;
                        exact.days.extend(place.days);
                        exact.days.sort();
                        exact.days.dedup();
                        continue;
                    }
                }
                if !place.owner_touched() {
                    continue;
                }
                // A different centre covers a different disk, even a metre away.
                let mut salt = 0u64;
                while place.id.len() != 12
                    || !place
                        .id
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                    || store.get(&place.id).is_some()
                {
                    let digest =
                        Sha256::digest(format!("{},{},{}", place.latitude, place.longitude, salt));
                    place.id = format!("{digest:x}")[..12].to_owned();
                    salt += 1;
                }
                hidden += usize::from(place.hidden);
                store.places.push(place);
            }
            let changed = store
                .places
                .iter()
                .enumerate()
                .filter(|(i, p)| before.places.get(*i) != Some(*p))
                .count();
            (changed, hidden)
        })
    }

    pub fn get(&self, id: &str) -> Option<&Place> {
        self.places.iter().find(|place| place.id == id)
    }

    pub fn known_place(&self, point: &Point) -> Option<&Place> {
        let margin = crate::accuracy::margin_m(point.accuracy_m)?;
        self.place_for(point.latitude, point.longitude, margin)
    }

    /// The place a stay belongs to: the only one whose centre is close enough.
    pub fn place_for(&self, latitude: f64, longitude: f64, margin_m: f64) -> Option<&Place> {
        if margin_m > PLACE_RADIUS_M {
            return None;
        }
        let mut close = self.places.iter().filter(|place| {
            distance_m(place.latitude, place.longitude, latitude, longitude) <= PLACE_RADIUS_M
        });
        let first = close.next()?;
        close.next().is_none().then_some(first)
    }

    /// Whether a position is within reach of a place the owner hid from the
    /// map. Everything there stays off the map, whatever it is.
    pub fn hides(&self, latitude: f64, longitude: f64) -> bool {
        self.places.iter().any(|place| {
            place.hidden
                && distance_m(place.latitude, place.longitude, latitude, longitude)
                    <= PLACE_RADIUS_M
        })
    }

    /// A fingerprint of every name and alias, and of which places are hidden,
    /// so day documents that use them are rewritten when the owner changes
    /// one. Only a hidden place's id counts, not its centre, which moves as
    /// stays come and go. With no place hidden it is the names alone, so
    /// days built before hiding counted keep their records.
    pub fn names_fingerprint(&self) -> String {
        let mut digest = Sha256::new();
        for place in &self.places {
            if let Some(name) = place.owner_name() {
                digest.update(place.id.as_bytes());
                digest.update([0]);
                digest.update(name.as_bytes());
                digest.update([0]);
            }
        }
        if self.places.iter().any(|place| place.hidden) {
            digest.update(b"hidden\0");
            for place in self.places.iter().filter(|place| place.hidden) {
                digest.update(place.id.as_bytes());
                digest.update([0]);
            }
        }
        format!("{:x}", digest.finalize())
    }
}

/// Recompute the places from every surviving stay. Returns the stays each
/// place rests on, by place id.
pub fn recompute(store: &mut PlaceStore, stays: &[StayRecord]) -> BTreeMap<String, Vec<usize>> {
    recompute_holding(store, stays, &|_| false, &BTreeSet::new())
}

/// [`recompute`], keeping dormant an owner-touched place whose stays are all
/// gone while `held` says one of its days may still bring them back. `partly`
/// are the days read only in part: they add stays and may bring back more.
pub fn recompute_holding(
    store: &mut PlaceStore,
    stays: &[StayRecord],
    held: &dyn Fn(&str) -> bool,
    partly: &BTreeSet<String>,
) -> BTreeMap<String, Vec<usize>> {
    let eligible: Vec<usize> = (0..stays.len())
        .filter(|&index| stays[index].eligible())
        .collect();
    let mut members: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut unassigned = Vec::new();
    for &index in &eligible {
        let stay = &stays[index];
        match store.place_for(stay.latitude, stay.longitude, stay.margin_m) {
            Some(place) => members.entry(place.id.clone()).or_default().push(index),
            None => {
                // An ambiguous stay still supports each overlapping archive
                // choice. It cannot seed a new place or pick a unique name.
                let mut near_any = false;
                for place in &store.places {
                    if distance_m(
                        place.latitude,
                        place.longitude,
                        stay.latitude,
                        stay.longitude,
                    ) <= PLACE_RADIUS_M
                    {
                        near_any = true;
                        if place.owner_touched() {
                            members.entry(place.id.clone()).or_default().push(index);
                        }
                    }
                }
                if !near_any {
                    unassigned.push(index);
                }
            }
        }
    }
    // New places from what is left: a stay, and every later one within the
    // radius of all already chosen, on at least two dates.
    let mut used: BTreeSet<usize> = BTreeSet::new();
    unassigned.sort_by_key(|&index| (stays[index].day.clone(), stays[index].start));
    for (position, &seed) in unassigned.iter().enumerate() {
        if used.contains(&seed) {
            continue;
        }
        let mut group = vec![seed];
        for &other in &unassigned[position + 1..] {
            if used.contains(&other) {
                continue;
            }
            let fits = group.iter().all(|&chosen| {
                distance_m(
                    stays[chosen].latitude,
                    stays[chosen].longitude,
                    stays[other].latitude,
                    stays[other].longitude,
                ) <= PLACE_RADIUS_M
            });
            if fits {
                group.push(other);
            }
        }
        let dates: BTreeSet<&str> = group
            .iter()
            .map(|&index| stays[index].day.as_str())
            .collect();
        if dates.len() < 2 {
            continue;
        }
        // A new place keeps clear of every other, so no stay is ever within
        // reach of two places.
        let (latitude, longitude) = mean(stays, &group);
        if store.places.iter().any(|place| {
            distance_m(place.latitude, place.longitude, latitude, longitude) <= PLACE_SPACING_M
        }) {
            continue;
        }
        used.extend(group.iter().copied());
        let id = {
            let digest = Sha256::digest(stays[seed].identity().as_bytes());
            format!("{:x}", digest)[..12].to_owned()
        };
        store.places.push(Place {
            id: id.clone(),
            latitude,
            longitude,
            name: None,
            alias: None,
            hidden: false,
            days: Vec::new(),
            dormant: false,
        });
        members.insert(id, group);
    }
    // Places with a day that may bring back stays and adds none now, or was read
    // only in part.
    let mut waiting: BTreeSet<String> = BTreeSet::new();
    // A place with no stays left is gone, unless the owner touched it and one
    // of its days may still bring its stays back: then it waits, dormant.
    store
        .places
        .retain_mut(|place| match members.get(&place.id) {
            Some(group) => {
                // Its days are where its stays are now, and any earlier day
                // of it that could still bring stays back: a place whose
                // recordings go to the trash a day at a time keeps every day
                // it may need.
                let mut days: BTreeSet<String> = group
                    .iter()
                    .map(|&index| stays[index].day.clone())
                    .collect();
                for day in place.days.iter().filter(|day| held(day.as_str())) {
                    if days.insert(day.clone()) || partly.contains(day) {
                        waiting.insert(place.id.clone());
                    }
                }
                place.days = days.into_iter().collect();
                place.dormant = false;
                true
            }
            None => {
                place.dormant =
                    place.owner_touched() && place.days.iter().any(|day| held(day.as_str()));
                place.dormant
            }
        });
    // Centres follow the surviving stays, unless the move would leave one of
    // them out of reach or bring the place within reach of another, so a
    // place never walks away from the stays it rests on. Nor does it move
    // while more may come back: the ones not seen now have to be in its reach
    // when they do, above all at a place the owner hid.
    for index in 0..store.places.len() {
        if waiting.contains(&store.places[index].id) {
            continue;
        }
        let Some(group) = members.get(&store.places[index].id) else {
            continue;
        };
        let (latitude, longitude) = mean(stays, group);
        let strands = group.iter().any(|&member| {
            distance_m(
                latitude,
                longitude,
                stays[member].latitude,
                stays[member].longitude,
            ) > PLACE_RADIUS_M
        });
        let crowded = strands
            || store.places.iter().enumerate().any(|(other, place)| {
                other != index
                    && distance_m(place.latitude, place.longitude, latitude, longitude)
                        <= PLACE_SPACING_M
            });
        if !crowded {
            store.places[index].latitude = latitude;
            store.places[index].longitude = longitude;
        }
    }
    members
}

/// One stay at a place, however many reports it has.
#[derive(Debug, Clone, PartialEq)]
pub struct Joined {
    /// What the reports say together. It has no end while a device that
    /// reported arriving is still there.
    pub stay: StayRecord,
    /// The reports themselves.
    pub reports: Vec<StayRecord>,
}

/// One row of a place's page: a stay, or the photos of one day.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    pub stay: StayRecord,
    /// The first day whose page lists it.
    pub day: String,
    /// How many photos it stands for.
    pub photos: usize,
}

/// A place's stays, in time order, with its photos counted: one taken during a
/// stay goes with it, and the others of one day are one row, from the first to
/// the last.
pub fn with_photos_folded(stays: Vec<Joined>) -> Vec<Listed> {
    let (photos, mut rows): (Vec<Listed>, Vec<Listed>) = (stays.into_iter())
        .map(|Joined { stay, reports }| Listed {
            day: (reports.iter().map(crate::across::first_day).min())
                .unwrap_or_else(|| stay.day.clone()),
            photos: usize::from(stay.kind == "photo"),
            stay,
        })
        .partition(|row| row.stay.kind == "photo");
    // The stays by when they start: one a photo is in started before it.
    let mut starts: Vec<(i64, usize)> = (rows.iter().enumerate())
        .filter(|(_, row)| !row.stay.is_moment())
        .filter_map(|(index, row)| Some((row.stay.start?, index)))
        .collect();
    starts.sort_unstable();
    let mut days: BTreeMap<String, Listed> = BTreeMap::new();
    for photo in photos {
        let Some(taken) = photo.stay.start else {
            rows.push(photo);
            continue;
        };
        let before = &starts[..starts.partition_point(|&(start, _)| start <= taken)];
        let held = before.iter().rev().map(|&(_, index)| index).find(|&index| {
            let stay = &rows[index].stay;
            // With no end known, it is told only from the photo's own day.
            stay.end
                .map_or(stay.day == photo.stay.day, |end| taken <= end)
        });
        if let Some(index) = held {
            rows[index].photos += 1;
            continue;
        }
        match days.entry(photo.day.clone()) {
            Occupied(mut row) => {
                let row = row.get_mut();
                row.stay.start = row.stay.start.min(Some(taken));
                row.stay.end = row.stay.end.max(Some(taken));
                row.photos += 1;
            }
            Vacant(day) => {
                let row = day.insert(photo);
                row.stay.end = Some(taken);
            }
        }
    }
    rows.extend(days.into_values());
    rows.sort_by_key(|row| row.stay.start.or(row.stay.end));
    rows
}

/// Whether `stays`, from everywhere, put a device somewhere other than `place`
/// between two instants: what [`joined`] asks to tell a device that left from
/// one that went quiet. A stay too coarse to join the place isn't away from it
/// while its margin reaches. A device seen only in loose readings on its way
/// isn't known here to have left.
pub fn seen_away<'a>(
    stays: &'a [StayRecord],
    store: &'a PlaceStore,
    place: &'a Place,
) -> impl Fn(&str, i64, i64) -> bool + 'a {
    move |device, from, to| {
        let between = |time: Option<i64>| time.is_some_and(|time| from < time && time < to);
        stays.iter().any(|stay| {
            stay.device == device
                && (between(stay.start) || between(stay.end))
                && match store.place_for(stay.latitude, stay.longitude, stay.margin_m) {
                    Some(other) => other.id != place.id,
                    None => {
                        distance_m(
                            place.latitude,
                            place.longitude,
                            stay.latitude,
                            stay.longitude,
                        ) > PLACE_RADIUS_M + stay.margin_m
                    }
                }
        })
    }
}

/// The stays at one place, with every report of the same stay as one, by the
/// rule in [`crate::stops`]. In time order. `away` is [`seen_away`];
/// `since` says what became of the device of an arrival with no departure.
pub fn joined(
    stays: &[StayRecord],
    away: impl Fn(&str, i64, i64) -> bool,
    since: impl Fn(&StayRecord) -> Since,
) -> Vec<Joined> {
    let (moments, reported): (Vec<&StayRecord>, Vec<&StayRecord>) =
        stays.iter().partition(|stay| stay.is_moment());
    let reports: Vec<Report<'_>> = reported
        .iter()
        .map(|stay| Report {
            device: &stay.device,
            day: &stay.day,
            start: stay.start,
            end: stay.end,
            reported: stay.kind == "reported",
        })
        .collect();
    let mut joined: Vec<Joined> = moments
        .into_iter()
        .map(|stay| Joined {
            stay: stay.clone(),
            reports: vec![stay.clone()],
        })
        .collect();
    for stop in crate::stops::join(
        &reports,
        |_, _| true,
        |at, from, to| away(reports[at].device, from, to),
    ) {
        let members = || stop.groups.iter().flatten().map(|&index| reported[index]);
        // The report that knows when it ended is the day's it is kept under.
        let Some(last) = members().min_by_key(|stay| (Reverse(stay.end), stay.start)) else {
            continue;
        };
        let Some(closest) = members().min_by(|a, b| a.margin_m.total_cmp(&b.margin_m)) else {
            continue;
        };
        let mut end = last.end;
        for since in stop.open.iter().map(|&index| since(reported[index])) {
            match since {
                Since::There => {
                    end = None;
                    break;
                }
                Since::Left(at) => end = end.max(Some(at)),
                Since::Gone => {}
            }
        }
        joined.push(Joined {
            stay: StayRecord {
                start: members().filter_map(|stay| stay.start).min(),
                end,
                latitude: closest.latitude,
                longitude: closest.longitude,
                margin_m: closest.margin_m,
                kind: members()
                    .find(|stay| stay.kind == "reported")
                    .unwrap_or(last)
                    .kind
                    .clone(),
                ..last.clone()
            },
            reports: members().cloned().collect(),
        });
    }
    joined.sort_by_key(|joined| joined.stay.start.or(joined.stay.end));
    joined
}

/// The date an instant falls on, on the clock given.
fn date_of(at: i64, offset_seconds: impl Fn(i64) -> i64) -> Option<Date> {
    jiff::Timestamp::new(at + offset_seconds(at), 0)
        .ok()
        .map(|local| Offset::UTC.to_datetime(local).date())
}

/// The dates a stay counts for: every date it ran on, by the clock given, or
/// the date of the one end that's known. With neither, all that's known is the
/// day its report is kept under.
pub fn stay_dates(stay: &StayRecord, offset_seconds: impl Fn(i64) -> i64) -> BTreeSet<String> {
    // One that ends as a day begins was over by then.
    let last = |end: i64| stay.start.map_or(end - 1, |start| start.max(end - 1));
    if let Some((first, last)) = (stay.start.or(stay.end.map(last)))
        .zip(stay.end.map(last).or(stay.start))
        .and_then(|(first, last)| {
            date_of(first, &offset_seconds).zip(date_of(last, &offset_seconds))
        })
    {
        return first
            .series(jiff::Span::new().days(1))
            .take_while(|date| *date <= last)
            .map(solstone_core_time::day_key)
            .collect();
    }
    BTreeSet::from([stay.day.clone()])
}

/// What the record says about one place.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Description {
    /// The dates it was recorded on, by [`stay_dates`].
    pub days: BTreeSet<String>,
    /// Dates with at least two hours of stay between 22:00 and 06:00, in the
    /// clock given.
    pub night_dates: usize,
}

/// The dates a place was recorded on, and how many were nights.
pub fn describe(stays: &[&StayRecord], offset_seconds: impl Fn(i64) -> i64) -> Description {
    let mut days: BTreeSet<String> = BTreeSet::new();
    let mut nights: BTreeSet<String> = BTreeSet::new();
    for stay in stays {
        days.extend(stay_dates(stay, &offset_seconds));
        let (Some(start), Some(end)) = (stay.start, stay.end) else {
            continue;
        };
        // Walk the stay in local time and count its seconds inside each
        // night window (22:00 to 06:00), keyed by the night's evening date.
        let mut night_seconds: BTreeMap<i64, i64> = BTreeMap::new();
        let mut at = start;
        while at < end {
            let local = at + offset_seconds(at);
            let second_of_day = local.rem_euclid(86_400);
            let day_number = local.div_euclid(86_400);
            let (inside, until, night) = if second_of_day >= 22 * 3600 {
                (true, 86_400 - second_of_day, day_number)
            } else if second_of_day < 6 * 3600 {
                (true, 6 * 3600 - second_of_day, day_number - 1)
            } else {
                (false, 22 * 3600 - second_of_day, 0)
            };
            let step = until.min(end - at).max(1);
            if inside {
                *night_seconds.entry(night).or_default() += step;
            }
            at += step;
        }
        for (night, seconds) in night_seconds {
            if seconds >= 2 * 3600 {
                nights.insert(night.to_string());
            }
        }
    }
    Description {
        days,
        night_dates: nights.len(),
    }
}

/// Clean an owner's name: trimmed, one line, at most [`NAME_LIMIT`] characters.
pub fn clean_name(name: &str) -> Option<String> {
    let one_line: String = name
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();
    let trimmed = one_line.split_whitespace().collect::<Vec<_>>().join(" ");
    (!trimmed.is_empty()).then(|| trimmed.chars().take(NAME_LIMIT).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "full-tests")]
    use std::fs;
    #[cfg(feature = "full-tests")]
    use std::sync::mpsc;
    #[cfg(feature = "full-tests")]
    use std::thread;

    #[cfg(feature = "full-tests")]
    #[test]
    fn place_update_waits_for_the_admission_guard() {
        let journal = tempfile::tempdir().unwrap();
        let store = PlaceStore {
            version: 1,
            places: vec![Place {
                id: "place-1".to_owned(),
                latitude: 1.0,
                longitude: 2.0,
                name: Some("old".to_owned()),
                alias: None,
                hidden: false,
                days: Vec::new(),
                dormant: false,
            }],
        };
        store.write(journal.path()).unwrap();
        let before = fs::read(store_path(journal.path())).unwrap();
        let guard =
            solstone_core_journal_io::hold_daily_location_admission(journal.path()).unwrap();
        let path = journal.path().to_path_buf();
        let (sender, receiver) = mpsc::channel();
        let (ready_sender, ready) = mpsc::channel();
        let worker = thread::spawn(move || {
            ready_sender.send(()).unwrap();
            PlaceStore::update(&path, |store| {
                store.places[0].name = Some("new".to_owned());
            })
            .unwrap();
            sender.send(()).unwrap();
        });
        ready.recv().unwrap();
        assert!(matches!(
            receiver.recv_timeout(std::time::Duration::from_millis(100)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
        assert_eq!(fs::read(store_path(journal.path())).unwrap(), before);
        drop(guard);
        receiver.recv().unwrap();
        worker.join().unwrap();
        let after = fs::read_to_string(store_path(journal.path())).unwrap();
        assert!(after.contains("new"));
        assert!(!after.contains("old"));
    }

    const LAT: f64 = 39.7527;
    const LON: f64 = -105.0003;

    fn stay(day: &str, east_m: f64, margin_m: f64) -> StayRecord {
        StayRecord {
            day: day.to_owned(),
            start: Some(1_759_330_000),
            end: Some(1_759_333_600),
            latitude: LAT,
            longitude: LON + east_m / (111_195.0 * LAT.to_radians().cos()),
            margin_m,
            device: "phone".to_owned(),
            kind: "reported".to_owned(),
            offsets: None,
        }
    }

    #[test]
    fn import_choices_a_hidden_centre_follows_the_stays_that_support_it() {
        let mut store = PlaceStore::default();
        let mut stays = vec![stay("20261001", 0., 5.), stay("20261002", 0., 5.)];
        recompute(&mut store, &stays);
        store.places[0].hidden = true;
        let later = stay("20261007", 55., 5.);
        assert!(!store.hides(later.latitude, later.longitude));
        for day in ["20261003", "20261004", "20261005", "20261006"] {
            stays.push(stay(day, 30., 5.));
        }
        recompute(&mut store, &stays);
        stays.push(later);
        recompute(&mut store, &stays);
        assert!(stays.iter().all(|s| store.hides(s.latitude, s.longitude)));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn import_choices_overlapping_hides_keep_their_stays_after_deletion() {
        for metres in [40., 70.] {
            let root = tempfile::tempdir().unwrap();
            let mut store = PlaceStore::default();
            let mut incoming = PlaceStore::default();
            let pair = |east| [stay("20261001", east, 5.), stay("20261002", east, 5.)];
            recompute(&mut store, &pair(0.));
            recompute(&mut incoming, &pair(metres));
            store.places[0].hidden = true;
            incoming.places[0].hidden = true;
            store.write(root.path()).unwrap();
            let admission =
                solstone_core_journal_io::hold_daily_location_admission(root.path()).unwrap();
            PlaceStore::merge_archive_admitted(root.path(), incoming).unwrap();
            drop(admission);
            let mut merged = PlaceStore::read_strict(root.path()).unwrap();
            let centres = |s: &PlaceStore| s.places.iter().map(|p| p.longitude).collect::<Vec<_>>();
            let before = centres(&merged);
            assert_eq!(before.len(), 2);
            let stays = [
                stay("20261001", metres / 2., 5.),
                stay("20261002", -15., 5.),
                stay("20261003", metres + 15., 5.),
            ];
            for start in 0..3 {
                recompute(&mut merged, &stays[start..]);
                if start < 2 {
                    assert_eq!(centres(&merged), before);
                } else {
                    assert_eq!(merged.places.len(), 1);
                }
                assert!(
                    stays[start..]
                        .iter()
                        .all(|s| merged.hides(s.latitude, s.longitude))
                );
            }
        }
    }

    #[test]
    fn a_place_needs_two_dates() {
        let mut store = PlaceStore::default();
        recompute(
            &mut store,
            &[stay("20261001", 0.0, 25.0), stay("20261001", 5.0, 25.0)],
        );
        assert!(store.places.is_empty(), "one date is not a place");
        let members = recompute(
            &mut store,
            &[stay("20261001", 0.0, 25.0), stay("20261003", 10.0, 30.0)],
        );
        assert_eq!(store.places.len(), 1);
        assert_eq!(members[&store.places[0].id].len(), 2);
    }

    #[test]
    fn coarse_stays_never_make_or_join_a_place() {
        let mut store = PlaceStore::default();
        recompute(
            &mut store,
            &[stay("20261001", 0.0, 80.0), stay("20261002", 0.0, 90.0)],
        );
        assert!(store.places.is_empty());
    }

    #[test]
    fn an_identity_and_its_owner_name_survive_new_stays() {
        let mut store = PlaceStore::default();
        let mut stays = vec![stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)];
        recompute(&mut store, &stays);
        let id = store.places[0].id.clone();
        store.places[0].name = Some("the climbing gym".to_owned());
        stays.push(stay("20261005", 20.0, 25.0));
        let members = recompute(&mut store, &stays);
        assert_eq!(store.places.len(), 1);
        assert_eq!(store.places[0].id, id);
        assert_eq!(members[&id].len(), 3);
        assert_eq!(
            store.places[0].owner_name().as_deref(),
            Some("the climbing gym")
        );
    }

    #[test]
    fn a_named_place_whose_stays_are_in_the_trash_waits_and_comes_back_whole() {
        let mut store = PlaceStore::default();
        let stays = vec![stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)];
        recompute(&mut store, &stays);
        let id = store.places[0].id.clone();
        store.places[0].name = Some("the climbing gym".to_owned());
        store.places[0].hidden = true;
        // Every stay goes to the trash: the place waits, unseen.
        recompute_holding(&mut store, &[], &|day| day == "20261002", &BTreeSet::new());
        assert_eq!(store.places.len(), 1);
        assert!(store.places[0].dormant);
        assert!(
            store.hides(LAT, LON),
            "a hidden place keeps hiding while it waits"
        );
        // Recovered: the same place, with the owner's words.
        let members = recompute_holding(&mut store, &stays, &|_| false, &BTreeSet::new());
        assert_eq!(store.places[0].id, id);
        assert!(!store.places[0].dormant);
        assert_eq!(members[&id].len(), 2);
        assert_eq!(
            store.places[0].owner_name().as_deref(),
            Some("the climbing gym")
        );
    }

    #[test]
    fn a_named_place_trashed_a_day_at_a_time_keeps_every_day_it_may_need() {
        let mut store = PlaceStore::default();
        let d1 = stay("20261001", 0.0, 25.0);
        let d2 = stay("20261002", 0.0, 25.0);
        recompute(&mut store, &[d1.clone(), d2.clone()]);
        let id = store.places[0].id.clone();
        store.places[0].name = Some("the climbing gym".to_owned());
        // Day one's recording goes to the trash, then day two's.
        recompute_holding(
            &mut store,
            std::slice::from_ref(&d2),
            &|day| day == "20261001",
            &BTreeSet::new(),
        );
        recompute_holding(&mut store, &[], &|_| true, &BTreeSet::new());
        assert!(store.places[0].dormant);
        // Day two's is erased; day one's is recovered.
        recompute_holding(&mut store, &[], &|day| day == "20261001", &BTreeSet::new());
        assert_eq!(store.places.len(), 1);
        recompute_holding(&mut store, &[d1], &|_| false, &BTreeSet::new());
        assert_eq!(store.places[0].id, id);
        assert_eq!(
            store.places[0].owner_name().as_deref(),
            Some("the climbing gym")
        );
    }

    #[test]
    fn a_centre_waits_while_a_day_may_bring_a_stay_back() {
        let mut store = PlaceStore::default();
        let stays = [
            stay("20261001", 0.0, 25.0),
            stay("20261002", 45.0, 25.0),
            stay("20261003", 70.0, 25.0),
        ];
        recompute(&mut store, &stays);
        store.places[0].hidden = true;
        let centre = (store.places[0].latitude, store.places[0].longitude);
        // Two of its days can't be read: moved to the third, it would no longer
        // reach the first when that is back.
        recompute_holding(
            &mut store,
            &stays[2..],
            &|day| day != "20261003",
            &BTreeSet::new(),
        );
        let place = &store.places[0];
        assert_eq!((place.latitude, place.longitude), centre);
        let members = recompute(&mut store, &stays);
        assert_eq!(members[&store.places[0].id].len(), 3);
        assert!(
            stays
                .iter()
                .all(|stay| store.hides(stay.latitude, stay.longitude))
        );
        // A day that is held and still adds a stay doesn't stop it, and nor
        // does one that is gone.
        let centre = (store.places[0].latitude, store.places[0].longitude);
        recompute_holding(
            &mut store,
            &stays[1..],
            &|day| day == "20261002",
            &BTreeSet::new(),
        );
        let place = &store.places[0];
        assert_ne!((place.latitude, place.longitude), centre);
        // One read only in part does: more of it may come back.
        recompute(&mut store, &stays);
        let centre = (store.places[0].latitude, store.places[0].longitude);
        recompute_holding(
            &mut store,
            &stays[1..],
            &|day| day == "20261002",
            &BTreeSet::from(["20261002".to_owned()]),
        );
        let place = &store.places[0];
        assert_eq!((place.latitude, place.longitude), centre);
    }

    #[test]
    fn a_waiting_place_is_gone_once_nothing_of_its_days_is_held() {
        let mut store = PlaceStore::default();
        recompute(
            &mut store,
            &[stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)],
        );
        store.places[0].alias = Some(Alias::Home);
        recompute_holding(&mut store, &[], &|_| true, &BTreeSet::new());
        assert_eq!(store.places.len(), 1);
        // Erased: nothing holds its days any more.
        recompute_holding(&mut store, &[], &|_| false, &BTreeSet::new());
        assert!(store.places.is_empty());
    }

    #[test]
    fn a_place_the_owner_never_touched_does_not_wait() {
        let mut store = PlaceStore::default();
        recompute(
            &mut store,
            &[stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)],
        );
        recompute_holding(&mut store, &[], &|_| true, &BTreeSet::new());
        assert!(store.places.is_empty());
    }

    #[test]
    fn a_place_whose_stays_are_all_deleted_is_gone_with_its_name() {
        let mut store = PlaceStore::default();
        recompute(
            &mut store,
            &[stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)],
        );
        store.places[0].alias = Some(Alias::Home);
        recompute(&mut store, &[]);
        assert!(store.places.is_empty());
    }

    #[test]
    fn places_further_apart_than_the_radius_stay_separate() {
        let mut store = PlaceStore::default();
        recompute(
            &mut store,
            &[
                stay("20261001", 0.0, 25.0),
                stay("20261002", 0.0, 25.0),
                stay("20261001", 200.0, 25.0),
                stay("20261002", 200.0, 25.0),
            ],
        );
        assert_eq!(store.places.len(), 2);
    }

    #[test]
    fn places_keep_clear_of_each_other_so_a_stay_never_has_two() {
        let mut store = PlaceStore::default();
        let mut stays = vec![
            stay("20261001", 0.0, 25.0),
            stay("20261002", 0.0, 25.0),
            stay("20261001", 70.0, 25.0),
            stay("20261002", 70.0, 25.0),
        ];
        recompute(&mut store, &stays);
        assert_eq!(
            store.places.len(),
            1,
            "a second place 70 m away would crowd the first"
        );
        stays.push(stay("20261004", 35.0, 25.0));
        let members = recompute(&mut store, &stays);
        assert_eq!(members.values().map(Vec::len).sum::<usize>(), 3);
        // Far enough away, a second place forms.
        stays.push(stay("20261001", 300.0, 25.0));
        stays.push(stay("20261003", 300.0, 25.0));
        recompute(&mut store, &stays);
        assert_eq!(store.places.len(), 2);
    }

    #[test]
    fn a_place_never_walks_away_from_the_stays_it_rests_on() {
        let mut store = PlaceStore::default();
        let mut stays = vec![stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)];
        recompute(&mut store, &stays);
        for (index, east) in [45.0, 48.0, 49.0, 49.5].iter().enumerate() {
            stays.push(stay(&format!("2026101{index}"), *east, 25.0));
            recompute(&mut store, &stays);
        }
        let members = recompute(&mut store, &stays);
        let id = store.places[0].id.clone();
        assert!(
            members[&id].contains(&0) && members[&id].contains(&1),
            "the founding stays stay members"
        );
        // Deleting the later days leaves the place resting on its first two.
        stays.truncate(2);
        recompute(&mut store, &stays);
        assert_eq!(store.places.len(), 1);
        assert_eq!(store.places[0].id, id);
    }

    #[test]
    fn nights_count_two_hours_between_ten_and_six() {
        // 23:00 to 07:00 UTC with no offset: seven hours of night.
        let night = StayRecord {
            start: Some(23 * 3600),
            end: Some(31 * 3600),
            ..stay("19700101", 0.0, 25.0)
        };
        // 12:00 to 18:00: none.
        let day = StayRecord {
            start: Some(12 * 3600 + 86_400),
            end: Some(18 * 3600 + 86_400),
            ..stay("19700102", 0.0, 25.0)
        };
        let description = describe(&[&night, &day], |_| 0);
        assert_eq!(description.night_dates, 1);
        assert_eq!(
            description.days,
            BTreeSet::from(["19700101".to_owned(), "19700102".to_owned()])
        );
    }

    #[test]
    fn a_stay_counts_on_the_dates_it_ran_on() {
        // Kept under January 2, by a clock an hour behind.
        let dates = |start: Option<i64>, end: Option<i64>| -> Vec<String> {
            let hour = |at: i64| (at + 1) * 3600;
            let stay = StayRecord {
                start: start.map(hour),
                end: end.map(hour),
                ..stay("19700102", 0.0, 25.0)
            };
            stay_dates(&stay, |_| -3600).into_iter().collect()
        };
        // 20:00 to 23:00 the evening before, and to midnight itself.
        assert_eq!(dates(Some(20), Some(23)), ["19700101"]);
        assert_eq!(dates(Some(20), Some(24)), ["19700101"]);
        assert_eq!(dates(Some(20), Some(25)), ["19700101", "19700102"]);
        // With an end missing, the other says when.
        assert_eq!(dates(Some(20), None), ["19700101"]);
        assert_eq!(dates(None, Some(24)), ["19700101"]);
        // With neither, all that's known is the day it was kept.
        assert_eq!(dates(None, None), ["19700102"]);
    }

    #[test]
    fn a_coarse_stay_beside_a_place_is_not_away_from_it() {
        let mut store = PlaceStore::default();
        recompute(
            &mut store,
            &[stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)],
        );
        let away = |east_m: f64, margin_m: f64| {
            let stays = [stay("20261003", east_m, margin_m)];
            seen_away(&stays, &store, &store.places[0])("phone", 0, i64::MAX)
        };
        assert!(!away(24.0, 65.0));
        assert!(away(400.0, 65.0));
        assert!(away(400.0, 25.0));
    }

    #[test]
    fn owner_names_are_cleaned() {
        assert_eq!(
            clean_name("  my\nfavourite   café "),
            Some("my favourite café".to_owned())
        );
        assert_eq!(clean_name("   "), None);
        assert_eq!(
            clean_name(&"x".repeat(200)).map(|name| name.len()),
            Some(NAME_LIMIT)
        );
    }

    #[test]
    fn the_store_round_trips_under_its_lock() {
        let journal = tempfile::tempdir().unwrap();
        PlaceStore::update(journal.path(), |store| {
            recompute(
                store,
                &[stay("20261001", 0.0, 25.0), stay("20261002", 0.0, 25.0)],
            );
            store.places[0].hidden = true;
        })
        .unwrap();
        let read = PlaceStore::read(journal.path());
        assert_eq!(read.places.len(), 1);
        assert!(read.places[0].hidden);
    }

    #[test]
    #[cfg(unix)]
    fn a_journal_that_cant_be_reached_is_not_one_without_places() {
        let place = tempfile::tempdir().unwrap();
        let gone = place.path().join("not-here");
        assert!(PlaceStore::read_strict(&gone).unwrap().places.is_empty());
        let link = place.path().join("link");
        std::os::unix::fs::symlink(&gone, &link).unwrap();
        assert!(PlaceStore::read_strict(&link).is_err());
        // The same link, once its journal is there and has no places yet.
        std::fs::create_dir(&gone).unwrap();
        assert!(PlaceStore::read_strict(&link).unwrap().places.is_empty());
    }
}
