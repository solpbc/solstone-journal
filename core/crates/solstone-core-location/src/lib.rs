// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Location in the journal: reading what the phones send, naming it at area
//! level from the bundled area tier, and the one writer of location-derived
//! files.
//!
//! Everything here runs on the journal. Naming is a lookup in a file that
//! ships byte-for-byte the same to every journal, so no service is asked
//! where anyone was.
//!
//! This crate owns two derived files per day (see [`projection`]):
//! `chronicle/<day>/location.md` and `chronicle/<day>/health/location.json`.
//! The captured `location.jsonl` in each segment is never written here.

pub mod accuracy;
mod across;
pub mod area;
pub mod asset;
pub mod beside;
pub mod body_day;
pub mod body_hidden;
pub mod body_records;
mod cache;
pub mod day;
mod day_display;
pub mod fingerprint;
pub mod glow;
pub mod h3_cell;
pub mod install;
pub mod lately;
pub mod old_imports;
pub mod pack;
mod place_days_basis;
pub mod places;
pub mod projection;
mod reconcile_io;
pub mod record;
pub mod segment_format;
pub mod stay;
pub mod stops;

#[cfg(test)]
mod long_stay_tests;
#[cfg(all(test, unix))]
mod unreadable_tests;

pub use fingerprint::daily_location_fingerprint;

use solstone_core_window_catalog::{ENGLISH, strings, text};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub use across::settled as settled_stays;
pub use area::{AreaName, AreaTier, Boundary, Bounds, TownPoint};
pub use asset::area_tier;
pub use beside::{Beside, DayBeside, left_behind, location_beside, place_at, place_at_in};
pub use day::{DayLocation, DeviceDirectory, Entry, SegmentContext, SourceRef};
pub use place_days_basis::PlaceDaysBasis;
pub use projection::{Reconciler, rebuild_day};

/// Device names from the journal itself: each segment's upload record, and the
/// description a paired client gave of itself.
pub struct JournalDirectory {
    journal: PathBuf,
    descriptions: BTreeMap<String, (Option<String>, Option<String>)>,
}

impl JournalDirectory {
    pub fn read(journal: &Path) -> Self {
        let descriptions = solstone_core_sol_link::read_descriptions(journal)
            .unwrap_or_default()
            .into_iter()
            .map(|(cid, description)| {
                let reported = description.reported.as_ref();
                let name = description
                    .owner_label
                    .clone()
                    .or_else(|| reported.and_then(|reported| reported.name.clone()))
                    .filter(|name| !name.trim().is_empty());
                let device_type = reported.and_then(|reported| reported.device_type.clone());
                (cid, (name, device_type))
            })
            .collect();
        Self {
            journal: journal.to_path_buf(),
            descriptions,
        }
    }
}

impl DeviceDirectory for JournalDirectory {
    fn segment_context(&self, segment_dir: &Path) -> SegmentContext {
        if let Ok(report) = solstone_core_callosum::read_device_ingest_events(segment_dir)
            && let Some(record) = report.records.last()
        {
            let zone = report
                .records
                .iter()
                .rev()
                .find_map(solstone_core_callosum::DeviceIngestEvent::reported_zone)
                .or_else(|| {
                    // An upload can name the device but leave the clock to the photo.
                    let meta = segment_dir.join(solstone_core_format::content::IMAGE_META_FILENAME);
                    if meta.is_file() {
                        solstone_core_callosum::read_reported_zone(&self.journal, segment_dir)
                    } else {
                        None
                    }
                });
            return SegmentContext {
                cid: Some(record.cid.clone()).filter(|cid| !cid.is_empty()),
                platform: record
                    .meta
                    .get("platform")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
                tz: zone.as_ref().and_then(|zone| zone.tz.clone()),
                utc_offset_seconds: zone.and_then(|zone| zone.utc_offset_seconds),
            };
        }
        let zone = solstone_core_callosum::read_reported_zone(&self.journal, segment_dir);
        SegmentContext {
            cid: None,
            platform: None,
            tz: zone.as_ref().and_then(|z| z.tz.clone()),
            utc_offset_seconds: zone.and_then(|z| z.utc_offset_seconds),
        }
    }

    fn unread_context(&self, segment_dir: &Path) -> Option<PathBuf> {
        ["events.jsonl", "image_meta.json"]
            .map(|name| segment_dir.join(name))
            .into_iter()
            .find(|path| !projection::can_read(path))
    }

    fn describe(&self, cid: &str) -> (Option<String>, Option<String>) {
        self.descriptions.get(cid).cloned().unwrap_or((None, None))
    }
}

/// Read one day with the journal's own device names and the owner's zone. A
/// stay that runs over midnight is on every day it covers ([`across`]).
pub fn read_journal_day(
    journal: &Path,
    day: &str,
    store: &places::PlaceStore,
) -> Result<DayLocation, area::AreaTierError> {
    read_journal_day_with_packs(journal, day, store, accuracy::installed_packs(journal))
}

/// Read the day with the same packs that supply its download status.
pub fn read_journal_day_with_packs(
    journal: &Path,
    day: &str,
    store: &places::PlaceStore,
    packs: Option<std::sync::Arc<accuracy::Packs>>,
) -> Result<DayLocation, area::AreaTierError> {
    let views = read_views(journal, &[day.to_owned()], Some(store), true, packs)?;
    Ok(views.into_iter().next().unwrap_or_default())
}

/// [`read_journal_day`] for several days, each read once.
pub fn read_journal_days(
    journal: &Path,
    days: &[String],
    store: &places::PlaceStore,
) -> Result<Vec<DayLocation>, area::AreaTierError> {
    let packs = accuracy::installed_packs(journal);
    read_views(journal, days, Some(store), true, packs)
}

/// Read several days like [`read_journal_days`], skipping area and containment
/// naming on non-stay [`Entry::Readings`].
///
/// Only for callers that discard reading names (such as month and week place
/// grids that only inspect `Entry::Visit`, `Entry::Stay`, `Entry::Unreadable`,
/// `DayLocation.devices`, `!entries.is_empty()`, and `Entry::Readings.points`).
///
/// Degraded invariants on returned [`Entry::Readings`]:
/// 1. `area` is intentionally left [`AreaName::default()`].
/// 2. Omitting `area.label()` from the run-grouping key collapses adjacent
///    cross-area reading runs within the run-break window, which changes
///    `entries.len()`, `first`, `last`, `sources`, and hidden-place reach.
///
/// Never pass the output of this function to day-document renderers or
/// reading-list displays.
pub fn read_journal_days_with_unnamed_readings(
    journal: &Path,
    days: &[String],
    store: &places::PlaceStore,
) -> Result<Vec<DayLocation>, area::AreaTierError> {
    let packs = accuracy::installed_packs(journal);
    read_views(journal, days, Some(store), false, packs)
}

/// What the devices sent on each day and no more: a stay is only on the days
/// that hold a report of it, and readings are unnamed. For asking what a device
/// recorded last, never for showing a day.
pub(crate) fn read_days_as_reported(
    journal: &Path,
    days: &[String],
) -> Result<Vec<DayLocation>, area::AreaTierError> {
    let packs = accuracy::installed_packs(journal);
    read_views(journal, days, None, false, packs)
}

fn read_views(
    journal: &Path,
    days: &[String],
    store: Option<&places::PlaceStore>,
    name_readings: bool,
    packs: Option<std::sync::Arc<accuracy::Packs>>,
) -> Result<Vec<DayLocation>, area::AreaTierError> {
    let packs = packs.as_deref();
    let tier = area_tier()?;
    let directory = JournalDirectory::read(journal);
    let owner = solstone_core_journal_config::owner_zone(journal);
    let mut views = day::read_days_parallel(
        journal,
        days,
        tier,
        packs,
        &directory,
        &owner,
        name_readings,
    );
    if let Some(store) = store {
        across::show_on_every_day(
            &mut views,
            &across::Journal {
                store,
                owner: &owner,
                records: &projection::Records::new(journal),
                visits: &|day| day::read_day_visits(journal, day, tier, packs, &directory, &owner),
                name: &|point| day::name_stop(tier, packs, point),
            },
        );
    }
    Ok(views)
}

/// One reconcile pass over the whole journal with its own device names.
pub fn reconcile_journal(
    journal: &Path,
    reconciler: &mut Reconciler,
) -> Result<projection::ReconcileReport, area::AreaTierError> {
    let mut stream_tokens = projection::StreamTokenCache::default();
    // First, because it needs no area tier and a missing one mustn't pause it.
    reconciler
        .body
        .reconcile_with_cache(journal, &mut stream_tokens);
    let tier = area_tier()?;
    let packs = accuracy::installed_packs(journal);
    Ok(reconciler.reconcile_with_cache(
        journal,
        tier,
        packs.as_deref(),
        &JournalDirectory::read(journal),
        &solstone_core_journal_config::owner_zone(journal),
        &mut stream_tokens,
    ))
}

/// Reconcile under one retained owner's mutation authority on this native frame.
pub fn reconcile_journal_owned(
    root: std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    reconciler: &mut Reconciler,
) -> std::io::Result<projection::ReconcileReport> {
    let _owner = reconcile_io::Scope::install(std::sync::Arc::clone(&root))?;
    let result =
        reconcile_journal(root.canonical_path(), reconciler).map_err(std::io::Error::other)?;
    reconcile_io::checkpoint()?;
    Ok(result)
}

/// Days that hold location, from their build records, with reading counts.
pub fn list_location_days(journal: &Path) -> Vec<(String, u64)> {
    location_days_where(journal, |_| true)
}

/// [`list_location_days`] for the days from `from` to `to`: no other day's
/// build record is opened.
pub fn list_location_days_between(journal: &Path, from: &str, to: &str) -> Vec<(String, u64)> {
    location_days_where(journal, |day| from <= day && day <= to)
}

/// The latest day that [`list_location_days`] would list, scanning chronicle
/// day directories newest-first and stopping on the first valid build record.
pub fn latest_location_day(journal: &Path) -> Option<String> {
    latest_location_day_with(journal, |day| projection::read_build_record(journal, day))
}

pub(crate) fn latest_location_day_with<R>(
    journal: &Path,
    mut read_record: impl FnMut(&str) -> Option<R>,
) -> Option<String> {
    let mut days: Vec<String> = solstone_core_journal_io::day_dirs(journal)
        .unwrap_or_default()
        .into_keys()
        .collect();
    days.sort_unstable_by(|a, b| b.cmp(a));
    days.into_iter().find(|day| read_record(day).is_some())
}

/// The years with a day on or before `through` that [`list_location_days`]
/// lists. Each year's records are read in day order only until one holds.
pub fn location_years(journal: &Path, through: &str) -> BTreeSet<String> {
    let mut days: Vec<String> = solstone_core_journal_io::day_dirs(journal)
        .unwrap_or_default()
        .into_keys()
        .filter(|day| day.as_str() <= through)
        .collect();
    days.sort_unstable();
    let mut years = BTreeSet::new();
    for day in days {
        let Some(year) = day.get(..4) else { continue };
        if !years.contains(year) && projection::read_build_record(journal, &day).is_some() {
            years.insert(year.to_owned());
        }
    }
    years
}

fn location_days_where(journal: &Path, keep: impl Fn(&str) -> bool) -> Vec<(String, u64)> {
    location_days_where_with(journal, keep, |day| {
        projection::read_build_record(journal, day)
    })
}

pub(crate) fn location_days_where_with(
    journal: &Path,
    keep: impl Fn(&str) -> bool,
    mut read_record: impl FnMut(&str) -> Option<projection::BuildRecord>,
) -> Vec<(String, u64)> {
    let mut days: Vec<(String, u64)> = solstone_core_journal_io::day_dirs(journal)
        .unwrap_or_default()
        .into_keys()
        .filter(|day| keep(day))
        .filter_map(|day| {
            let record = read_record(&day)?;
            Some((day, (record.readings + record.visits).max(1)))
        })
        .collect();
    days.sort();
    days
}

/// The installed or checkout path of the area tier, for diagnostics.
pub fn area_tier_path() -> Result<PathBuf, asset::AssetError> {
    asset::resolve_area_tier_path()
}

/// An instant as a date and a clock in the owner's zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerTime {
    /// `YYYYMMDD`.
    pub day: String,
    /// `HH:MM`.
    pub clock: String,
}

/// One stay at a place as the map app lists it.
#[derive(Debug, Clone)]
pub struct PlaceStay {
    /// The first day whose page lists it. For a stay past midnight it is the
    /// one it began on.
    pub day: String,
    pub start: Option<OwnerTime>,
    pub end: Option<OwnerTime>,
    /// Seconds between its two ends, when both are known.
    pub lasted: Option<i64>,
    /// [`places::StayRecord::kind`].
    pub kind: String,
    /// How many photos were taken during it, or are this row.
    pub photos: usize,
}

/// One place as the map app shows it: the owner's choices, the stays at it,
/// what the record says about it, and the words for where it is.
#[derive(Debug, Clone)]
pub struct PlaceView {
    pub place: places::Place,
    /// In time order, each stay once however many devices reported it.
    pub stays: Vec<PlaceStay>,
    pub description: places::Description,
    /// The area or containment words for where it is.
    pub area: AreaName,
    /// What the location-accuracy download says about the spot, if anything.
    pub words: Option<accuracy::StopWords>,
}

impl PlaceView {
    /// The name to show: the owner's, else the best words for the spot.
    pub fn label(&self) -> String {
        self.label_in(ENGLISH)
    }

    pub fn label_in(&self, locale: &str) -> String {
        if let Some(name) = self.place.owner_name_in(locale) {
            return name;
        }
        if let Some(words) = &self.words {
            if let Some(at) = &words.at {
                return strings(
                    locale,
                    "journal.window.map.area.label.at.place",
                    [("name", &at.name)],
                );
            }
            if let Some(near) = words.near.first() {
                return strings(
                    locale,
                    "journal.window.map.area.label.near.place",
                    [("name", &near.name)],
                );
            }
        }
        self.area
            .label_in(locale)
            .unwrap_or_else(|| text(locale, "journal.window.map.area.no.town"))
    }
}

/// Whole seconds since midnight on a wall clock.
pub(crate) fn seconds_into_day(time: jiff::civil::Time) -> u32 {
    let seconds =
        i32::from(time.hour()) * 3600 + i32::from(time.minute()) * 60 + i32::from(time.second());
    // Every field of a time of day is zero or more.
    seconds.unsigned_abs()
}

/// Every place in the journal with the stays it rests on, most recent first, as
/// of `now`.
pub fn read_places(
    journal: &Path,
    now: jiff::Timestamp,
) -> Result<Vec<PlaceView>, area::AreaTierError> {
    let tier = area_tier()?;
    let packs = accuracy::installed_packs(journal);
    let store = places::PlaceStore::read(journal);
    let stays = across::settled(projection::all_stays(journal), &store);
    let zone = solstone_core_journal_config::owner_zone(journal);
    let lately = lately::Lately::new(journal, now);
    let mut members = members_by_place(&store, &stays);
    // A place left with no stay once each is counted where it was isn't one,
    // unless the owner has said something about it.
    members.retain(|(place, members)| !members.is_empty() || place.owner_touched());
    let mut views: Vec<PlaceView> = in_spatial_order(members, |place, members| {
        let away = places::seen_away(&stays, &store, place);
        place_view(place, members, away, &lately, tier, packs.as_deref(), &zone)
    });
    views.sort_by(|a, b| {
        (b.description.days.last())
            .cmp(&a.description.days.last())
            .then_with(|| b.description.days.len().cmp(&a.description.days.len()))
    });
    Ok(views)
}

/// The one place [`read_places`] shows with `id`, as it shows it, or `None`.
/// Only that place's words are looked up.
pub fn read_place(
    journal: &Path,
    id: &str,
    now: jiff::Timestamp,
) -> Result<Option<PlaceView>, area::AreaTierError> {
    let tier = area_tier()?;
    let store = places::PlaceStore::read(journal);
    if !store
        .places
        .iter()
        .any(|place| place.id == id && !place.dormant)
    {
        return Ok(None);
    }
    let packs = accuracy::installed_packs(journal);
    let stays = across::settled(projection::all_stays(journal), &store);
    let zone = solstone_core_journal_config::owner_zone(journal);
    let lately = lately::Lately::new(journal, now);
    Ok(members_by_place(&store, &stays)
        .into_iter()
        .find(|(place, _)| place.id == id)
        .map(|(place, members)| {
            let away = places::seen_away(&stays, &store, place);
            place_view(place, members, away, &lately, tier, packs.as_deref(), &zone)
        }))
}

/// One place [`read_places`] shows, by the days of its stays in a range.
#[derive(Debug, Clone)]
pub struct PlaceDays {
    pub place: places::Place,
    /// [`PlaceView::label`], as [`read_places`] gives it.
    pub label: String,
    /// The days from `from` to `to` it has a stay on.
    pub days: BTreeSet<String>,
}

/// The places [`read_places`] shows that have a stay on a day from `from` to
/// `to`, with those days and the same label, in no set order. Only the build
/// records that can hold a stay of those days are opened
/// ([`projection::stays_through`]). With the
/// location-accuracy download installed, the words for a spot weigh every stay
/// it rests on, so every day's are read.
pub fn read_place_days_between(
    journal: &Path,
    from: &str,
    to: &str,
) -> Result<Vec<PlaceDays>, area::AreaTierError> {
    read_place_days_between_in(journal, from, to, ENGLISH)
}

/// [`read_place_days_between`] with generated place labels in `locale`.
pub fn read_place_days_between_in(
    journal: &Path,
    from: &str,
    to: &str,
    locale: &str,
) -> Result<Vec<PlaceDays>, area::AreaTierError> {
    let store = places::PlaceStore::read(journal);
    place_days_with_basis(journal, &store, from, to, locale).map(|(places, _)| places)
}

/// [`read_place_days_between_in`] by the places in `store`, as they were just
/// read, and what tells later whether they may still be shown.
pub fn place_days_with_basis(
    journal: &Path,
    store: &places::PlaceStore,
    from: &str,
    to: &str,
    locale: &str,
) -> Result<(Vec<PlaceDays>, PlaceDaysBasis), area::AreaTierError> {
    let tier = area_tier()?;
    let packs = accuracy::installed_packs(journal);
    let days = if packs.is_some() {
        projection::recorded_days(journal)
    } else {
        projection::days_through(journal, from, to)
    };
    let records = projection::stamped_stays(journal, &days);
    let mut basis = PlaceDaysBasis::new(store, &records);
    let stays = records
        .into_iter()
        .flat_map(|record| record.stays)
        .collect();
    let stays = across::settled(stays, store);
    let zone = solstone_core_journal_config::owner_zone(journal);
    let offset = owner_offset(&zone);
    let found: Vec<PlaceDays> =
        in_spatial_order(members_by_place(store, &stays), |place, members| {
            let days: BTreeSet<String> = members
                .iter()
                .flat_map(|stay| places::stay_dates(stay, &offset))
                .filter(|day| from <= day.as_str() && day.as_str() <= to)
                .collect();
            if days.is_empty() {
                return None;
            }
            let label = place_label_in(place, &members, tier, packs.as_deref(), locale);
            Some(PlaceDays {
                label,
                place: place.clone(),
                days,
            })
        })
        .into_iter()
        .flatten()
        .collect();
    basis.shows(
        (found.iter().map(|found| &found.place))
            .filter(|place| !store.hides(place.latitude, place.longitude))
            .map(|place| place.id.as_str()),
    );
    Ok((found, basis))
}

/// Resolve only the display label for a place, skipping stay descriptions,
/// wall-clock formatting, and location-pack/area lookups whenever the owner
/// already named the place (or when a pack match supplies `at`/`near`).
fn place_label_in(
    place: &places::Place,
    members: &[places::StayRecord],
    tier: &AreaTier,
    packs: Option<&accuracy::Packs>,
    locale: &str,
) -> String {
    if let Some(name) = place.owner_name_in(locale) {
        return name;
    }
    let mut pack_within = None;
    if let Some((within, found)) = packs.and_then(|packs| {
        packs.stop(
            place.latitude,
            place.longitude,
            Some(
                members
                    .iter()
                    .map(|stay| {
                        pack::distance_m(
                            place.latitude,
                            place.longitude,
                            stay.latitude,
                            stay.longitude,
                        ) + stay.margin_m
                    })
                    .fold(accuracy::MARGIN_FLOOR_M, f64::max),
            ),
        )
    }) {
        if let Some(at) = &found.at {
            return strings(
                locale,
                "journal.window.map.area.label.at.place",
                [("name", &at.name)],
            );
        }
        if let Some(near) = found.near.first() {
            return strings(
                locale,
                "journal.window.map.area.label.near.place",
                [("name", &near.name)],
            );
        }
        pack_within = within;
    }
    let mut area = tier.name_point(place.latitude, place.longitude);
    if pack_within.is_some() {
        area.within = pack_within;
    }
    area.label_in(locale)
        .unwrap_or_else(|| text(locale, "journal.window.map.area.no.town"))
}

/// `f` over each place and its stays, run in an order that keeps neighbouring
/// places together, with the results in the order given. Neighbours share the
/// location-pack blocks their words are found in, so looking them up one after
/// another finds those blocks still decoded instead of reading them again.
fn in_spatial_order<'a, T, R>(
    items: Vec<(&'a places::Place, T)>,
    mut f: impl FnMut(&'a places::Place, T) -> R,
) -> Vec<R> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_cached_key(|&index| {
        let place = items[index].0;
        spatial_key(place.latitude, place.longitude)
    });
    let mut items: Vec<Option<(&'a places::Place, T)>> = items.into_iter().map(Some).collect();
    let mut results: Vec<Option<R>> = items.iter().map(|_| None).collect();
    for index in order {
        if let Some((place, value)) = items[index].take() {
            results[index] = Some(f(place, value));
        }
    }
    results.into_iter().flatten().collect()
}

/// A point's place on a Z-order curve: points near each other mostly sort
/// near each other.
fn spatial_key(latitude: f64, longitude: f64) -> u64 {
    let scale = |value: f64, low: f64, span: f64| {
        // Clamped to [0, 1] first, so the product fits a u32.
        (((value - low) / span).clamp(0.0, 1.0) * f64::from(u32::MAX)) as u32
    };
    let x = scale(longitude, -180.0, 360.0);
    let y = scale(latitude, -90.0, 180.0);
    (0..32).fold(0u64, |key, bit| {
        key | (u64::from((x >> bit) & 1) << (2 * bit))
            | (u64::from((y >> bit) & 1) << (2 * bit + 1))
    })
}

/// Each shown place, in the store's order, with the stays it rests on in
/// day order. Each stay belongs to at most one place.
fn members_by_place<'a>(
    store: &'a places::PlaceStore,
    stays: &[places::StayRecord],
) -> Vec<(&'a places::Place, Vec<places::StayRecord>)> {
    let mut by_place: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (index, stay) in stays.iter().enumerate() {
        if let Some(place) = store.place_for(stay.latitude, stay.longitude, stay.margin_m) {
            by_place.entry(place.id.as_str()).or_default().push(index);
        }
    }
    store
        .places
        .iter()
        // A dormant place's stays are in the trash: it isn't shown.
        .filter(|place| !place.dormant)
        .map(|place| {
            let members: Vec<places::StayRecord> = by_place
                .get(place.id.as_str())
                .map(|indexes| indexes.iter().map(|&index| stays[index].clone()).collect())
                .unwrap_or_default();
            (place, members)
        })
        .collect()
}

/// Seconds between UTC and the owner's clock at an instant.
pub fn owner_offset(zone: &jiff::tz::TimeZone) -> impl Fn(i64) -> i64 {
    |at| jiff::Timestamp::new(at, 0).map_or(0, |utc| i64::from(zone.to_offset(utc).seconds()))
}

fn place_view(
    place: &places::Place,
    members: Vec<places::StayRecord>,
    away: impl Fn(&str, i64, i64) -> bool,
    lately: &lately::Lately<'_>,
    tier: &AreaTier,
    packs: Option<&accuracy::Packs>,
    zone: &jiff::tz::TimeZone,
) -> PlaceView {
    let offset = owner_offset(zone);
    let description = places::describe(&members.iter().collect::<Vec<_>>(), &offset);
    let owner_time = |at: Option<i64>| {
        let local = jiff::Timestamp::new(at?, 0)
            .ok()?
            .to_zoned_datetime(zone.clone());
        Some(OwnerTime {
            day: solstone_core_time::day_key(local.date()),
            clock: local.strftime("%H:%M").to_string(),
        })
    };
    let since = |stay: &places::StayRecord| {
        let spot = day::Point {
            latitude: stay.latitude,
            longitude: stay.longitude,
            accuracy_m: Some(stay.margin_m),
        };
        stay.start.map_or(lately::Since::Gone, |start| {
            lately.since(&stay.device, &spot, start)
        })
    };
    let stays = places::with_photos_folded(places::joined(&members, away, since))
        .into_iter()
        .map(|places::Listed { stay, day, photos }| PlaceStay {
            start: owner_time(stay.start),
            end: owner_time(stay.end),
            lasted: stay.start.zip(stay.end).map(|(start, end)| end - start),
            day,
            kind: stay.kind,
            photos,
        })
        .collect();
    let mut area = tier.name_point(place.latitude, place.longitude);
    let mut words = None;
    if let Some((within, found)) = packs.and_then(|packs| {
        packs.stop(
            place.latitude,
            place.longitude,
            // A circle from the centre that holds every stay with its
            // own margin, so "at" holds for each of them.
            Some(
                members
                    .iter()
                    .map(|stay| {
                        pack::distance_m(
                            place.latitude,
                            place.longitude,
                            stay.latitude,
                            stay.longitude,
                        ) + stay.margin_m
                    })
                    .fold(accuracy::MARGIN_FLOOR_M, f64::max),
            ),
        )
    }) {
        area.within = within;
        words = Some(found).filter(|found| !found.is_empty());
    }
    PlaceView {
        place: place.clone(),
        stays,
        description,
        area,
        words,
    }
}

#[cfg(test)]
mod scan_tests {
    use super::*;
    use std::fs;

    fn write_build_record(root: &Path, day: &str, body: &str) {
        let path = root
            .join("chronicle")
            .join(day)
            .join("health/location.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, body).unwrap();
    }

    fn valid_v1_record(readings: u64, visits: u64) -> String {
        format!(
            r#"{{"version":1,"source":"s","area_tier":"t","document":1,"readings":{readings},"visits":{visits},"devices":1}}"#
        )
    }

    #[test]
    fn latest_location_day_matches_list_location_days_and_short_circuits_descending() {
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(latest_location_day(empty.path()), None);
        assert_eq!(
            list_location_days(empty.path())
                .last()
                .map(|(d, _)| d.clone()),
            None
        );

        // Corrupt JSON + wrong-version build records -> None.
        let bad = tempfile::tempdir().unwrap();
        write_build_record(bad.path(), "20261001", "{not json");
        write_build_record(
            bad.path(),
            "20261002",
            r#"{"version":99,"source":"s","area_tier":"t","document":1,"readings":5,"visits":0,"devices":1}"#,
        );
        assert_eq!(latest_location_day(bad.path()), None);
        assert_eq!(
            list_location_days(bad.path())
                .last()
                .map(|(d, _)| d.clone()),
            None
        );

        // Valid v1 record with readings == 0, visits == 0 still counts.
        let zero = tempfile::tempdir().unwrap();
        write_build_record(zero.path(), "20261003", &valid_v1_record(0, 0));
        assert_eq!(
            latest_location_day(zero.path()).as_deref(),
            Some("20261003")
        );
        assert_eq!(
            list_location_days(zero.path())
                .last()
                .map(|(d, _)| d.clone()),
            latest_location_day(zero.path())
        );

        // 5 day dirs: 20261001 valid, 20261002 missing, 20261003 wrong version,
        // 20261004 valid (0 readings/0 visits), 20261005 corrupt.
        let mixed = tempfile::tempdir().unwrap();
        for day in ["20261001", "20261002", "20261003", "20261004", "20261005"] {
            fs::create_dir_all(mixed.path().join("chronicle").join(day)).unwrap();
        }
        write_build_record(mixed.path(), "20261001", &valid_v1_record(10, 1));
        write_build_record(
            mixed.path(),
            "20261003",
            r#"{"version":2,"source":"s","area_tier":"t","document":1,"readings":1,"visits":0,"devices":1}"#,
        );
        write_build_record(mixed.path(), "20261004", &valid_v1_record(0, 0));
        write_build_record(mixed.path(), "20261005", "{broken");

        let mut probed = Vec::new();
        let found = latest_location_day_with(mixed.path(), |day| {
            probed.push(day.to_owned());
            projection::read_build_record(mixed.path(), day)
        });
        assert_eq!(found.as_deref(), Some("20261004"));
        assert_eq!(probed, vec!["20261005", "20261004"]);
        assert_eq!(
            latest_location_day(mixed.path()),
            list_location_days(mixed.path())
                .last()
                .map(|(d, _)| d.clone())
        );

        // When newest day (20261005) is valid, probes exactly 1 day.
        write_build_record(mixed.path(), "20261005", &valid_v1_record(2, 0));
        let mut probed_newest = Vec::new();
        let found_newest = latest_location_day_with(mixed.path(), |day| {
            probed_newest.push(day.to_owned());
            projection::read_build_record(mixed.path(), day)
        });
        assert_eq!(found_newest.as_deref(), Some("20261005"));
        assert_eq!(probed_newest, vec!["20261005"]);
    }

    #[test]
    fn location_days_where_probes_zero_days_outside_bounds() {
        let root = tempfile::tempdir().unwrap();
        for day in [
            "20260915", "20260930", "20261001", "20261015", "20261031", "20261101", "20261120",
        ] {
            write_build_record(root.path(), day, &valid_v1_record(3, 1));
        }

        let mut probed = Vec::new();
        let days = location_days_where_with(
            root.path(),
            |day| ("20261000"..="20261099").contains(&day),
            |day| {
                probed.push(day.to_owned());
                projection::read_build_record(root.path(), day)
            },
        );
        probed.sort();
        assert_eq!(probed, vec!["20261001", "20261015", "20261031"]);
        assert_eq!(
            days,
            vec![
                ("20261001".to_owned(), 4),
                ("20261015".to_owned(), 4),
                ("20261031".to_owned(), 4),
            ]
        );
    }
}
