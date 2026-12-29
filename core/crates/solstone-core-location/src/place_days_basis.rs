// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a list of places and their days rests on, to tell later whether it may
//! still be shown.

use std::collections::BTreeSet;
use std::path::Path;

use solstone_core_journal_io::file_stamp::{FileStamp, Standing};
use solstone_core_journal_io::side_by_side::side_by_side;

use crate::places::{PlaceStore, StayRecord};
use crate::projection::{StampedStays, record_stamp, saved_record};

/// See [`PlaceDaysBasis::standing`].
#[derive(Debug)]
pub struct PlaceDaysBasis {
    /// Every owner's name for a place, and which places are hidden.
    names: String,
    /// The ids of the places listed that weren't hidden.
    shown: BTreeSet<String>,
    records: Vec<Record>,
}

#[derive(Debug)]
struct Record {
    day: String,
    stamp: Option<Option<FileStamp>>,
    stays: Vec<StayRecord>,
}

impl PlaceDaysBasis {
    pub(crate) fn new(store: &PlaceStore, records: &[StampedStays]) -> Self {
        Self {
            names: store.names_fingerprint(),
            shown: BTreeSet::new(),
            records: records
                .iter()
                .map(|record| Record {
                    day: record.day.clone(),
                    stamp: record.stamp,
                    stays: record.stays.clone(),
                })
                .collect(),
        }
    }

    pub(crate) fn shows<'a>(&mut self, places: impl Iterator<Item = &'a str>) {
        self.shown = places.map(str::to_owned).collect();
    }

    /// Whether every place listed that wasn't hidden may still be shown,
    /// whoever changed the journal since. [`Standing::Withdrawn`] once
    ///
    /// - the owner named, renamed or hid a place, or showed one again;
    /// - a place listed is gone, waits for its stays to come back from the
    ///   trash, or is in reach of a hidden one;
    /// - a day no longer tells of a place it told of;
    /// - or any of that can't be read.
    #[must_use]
    pub fn standing(&self, journal: &Path) -> Standing {
        let Ok(store) = PlaceStore::read_strict(journal) else {
            return Standing::Withdrawn;
        };
        // Two places can have one id. That one of them was hidden since then is
        // seen by the fingerprint, which counts each.
        let may_be_shown = |id: &String| {
            (store.places.iter()).any(|place| {
                place.id == *id && !place.dormant && !store.hides(place.latitude, place.longitude)
            })
        };
        if store.names_fingerprint() != self.names || !self.shown.iter().all(may_be_shown) {
            return Standing::Withdrawn;
        }
        let place_of = |stay: &StayRecord| {
            store
                .place_for(stay.latitude, stay.longitude, stay.margin_m)
                .map(|place| place.id.as_str())
        };
        let stamps = side_by_side(&self.records, |record| record_stamp(journal, &record.day));
        let mut standing = Standing::Same;
        for (record, stamp) in self.records.iter().zip(stamps) {
            if stamp.is_some() && stamp == record.stamp {
                continue;
            }
            standing = Standing::Changed;
            let now = match saved_record(journal, &record.day) {
                Ok(now) => now,
                // It told of nothing before either: nothing can be gone.
                Err(_) if record.stays.is_empty() => continue,
                Err(_) => return Standing::Withdrawn,
            };
            let told: BTreeSet<&str> = (now.iter())
                .flat_map(|record| &record.stays)
                .filter_map(place_of)
                .collect();
            let gone = |stay: &StayRecord| {
                place_of(stay).is_some_and(|id| self.shown.contains(id) && !told.contains(id))
            };
            if record.stays.iter().any(gone) {
                return Standing::Withdrawn;
            }
        }
        standing
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::day::tests::{iphone_header, write};
    use crate::places::store_path;
    use crate::projection::{Reconciler, record_path};
    use crate::{ENGLISH, place_days_with_basis, reconcile_journal};

    const DENVER: f64 = 39.7527;
    const NORTH: f64 = 39.7727;

    fn visit(root: &Path, day: &str, latitude: f64) {
        visit_at(root, day, latitude, -105.0001, 20);
    }

    fn visit_at(root: &Path, day: &str, latitude: f64, longitude: f64, accuracy: u32) {
        let iso = format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..]);
        let visit = format!(
            r#"{{"arrival":"{iso}T18:02:00Z","departure":"{iso}T20:40:00Z","h_acc":{accuracy},"lat":{latitude},"lon":{longitude},"schema":"solstone.location.visit/1"}}"#
        );
        let lines = format!("{}\n{visit}\n", iphone_header("full", "full"));
        write(root, day, "phone_location", "150000_300", &lines);
    }

    fn reconcile(root: &Path) {
        reconcile_journal(root, &mut Reconciler::default()).unwrap();
    }

    #[test]
    fn map_and_year_name_the_same_place_across_years() {
        use crate::places::Alias::Home;
        use solstone_core_window_catalog::{strings, text};

        let venues = &["venues.slpk"][..];
        let both = &["venues.slpk", "containment.slpk"][..];
        let boundaries = &["containment.slpk"][..];
        for (lat, lon, files, name, alias) in [
            (DENVER, -105.0003, both, Some("home"), Some(Home)),
            (DENVER, -105.0003, both, None, Some(Home)),
            (DENVER, -105.0003, both, None, None),
            (DENVER, -105.0003, venues, None, None),
            (DENVER, -105.0003, &[], None, None),
            (NORTH, -105.0001, boundaries, None, None),
            (30.0, -40.0, boundaries, None, None),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            fs::create_dir(root.join("config")).unwrap();
            fs::write(
                root.join("config/journal.json"),
                r#"{"identity":{"timezone":"UTC"}}"#,
            )
            .unwrap();
            // At the plaza the older visit is 40 m west. Its wider margin
            // reaches several venues from the centre. The recent one alone
            // reaches none.
            visit_at(root, "20240301", lat, lon - 0.000468, 50);
            visit_at(root, "20251001", lat, lon, 20);
            reconcile(root);
            if !files.is_empty() {
                crate::day::tests::install_accuracy(root, files);
            }
            PlaceStore::update(root, |store| {
                store.places[0].name = name.map(str::to_owned);
                store.places[0].alias = alias;
            })
            .unwrap();
            let store = PlaceStore::read_strict(root).unwrap();
            let now = "2025-11-01T00:00:00Z".parse().unwrap();
            let map = crate::read_places(root, now).unwrap().pop().unwrap();
            assert_eq!(map.stays.len(), 2);
            if files == both || files == venues {
                let words = map.words.as_ref().unwrap();
                assert!((69.0..71.0).contains(&words.margin_m));
                assert!(words.near.len() >= 2);
                assert_eq!(words.at.is_some(), files == both);
            } else {
                assert!(map.words.is_none());
            }
            assert_eq!(map.area.within.is_some(), files == both || lat == NORTH);
            for locale in [ENGLISH, "fr"] {
                let expected = match (name, alias, files) {
                    (Some(name), _, _) => name.to_owned(),
                    (_, Some(Home), _) => text(locale, "journal.window.map.option.label.home"),
                    (_, _, ["venues.slpk", _]) => strings(
                        locale,
                        "journal.window.map.area.label.at.place",
                        [("name", "Invented Plaza")],
                    ),
                    (_, _, ["venues.slpk"]) => strings(
                        locale,
                        "journal.window.map.area.label.near.place",
                        [("name", "Invented Diner")],
                    ),
                    _ if lat == 30.0 => text(locale, "journal.window.map.area.no.town"),
                    _ => map.area.label_in(locale).unwrap(),
                };
                let (year, basis) =
                    place_days_with_basis(root, &store, "20251001", "20251001", locale).unwrap();
                assert_eq!(map.label_in(locale), expected);
                assert_eq!(year[0].label, expected);
                assert_eq!(year[0].days, BTreeSet::from(["20251001".to_owned()]));
                assert_eq!(basis.standing(root), Standing::Same);
            }
        }
    }

    /// Two days at each of two places, which is what makes them places,
    /// listed; then whatever `change` does; then how the list stands.
    fn standing_after(change: impl FnOnce(&Path)) -> Standing {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        visit(root, "20251001", DENVER);
        visit(root, "20251002", DENVER);
        visit(root, "20251003", NORTH);
        visit(root, "20251004", NORTH);
        reconcile(root);
        let store = PlaceStore::read_strict(root).unwrap();
        let (places, basis) =
            place_days_with_basis(root, &store, "20250000", "20259999", ENGLISH).unwrap();
        assert_eq!(places.len(), 2);
        assert_eq!(basis.standing(root), Standing::Same);
        change(root);
        basis.standing(root)
    }

    fn edit_north(root: &Path, edit: impl Fn(&mut crate::places::Place)) {
        PlaceStore::update(root, |store| {
            let north = |place: &&mut crate::places::Place| (place.latitude - NORTH).abs() < 0.001;
            edit(store.places.iter_mut().find(north).unwrap());
        })
        .unwrap();
    }

    #[test]
    fn a_list_no_longer_stands_once_the_owner_takes_a_place_away() {
        type Change = fn(&Path);
        let changes: [(&str, Change); 6] = [
            ("a place is hidden", |root| {
                edit_north(root, |place| place.hidden = true);
            }),
            ("a place is named", |root| {
                edit_north(root, |place| place.name = Some("Blue Door".to_owned()));
            }),
            ("a place is gone", |root| {
                PlaceStore::update(root, |store| store.places.truncate(1)).unwrap();
            }),
            ("a day's recordings are deleted", |root| {
                fs::remove_dir_all(root.join("chronicle/20251003/phone_location")).unwrap();
                solstone_core_journal_io::bump_stream_marker(root, "20251003").unwrap();
                reconcile(root);
            }),
            ("a day's record is gone", |root| {
                fs::remove_file(record_path(root, "20251003")).unwrap();
            }),
            ("the places can't be read", |root| {
                fs::write(store_path(root), "{").unwrap();
            }),
        ];
        for (what, change) in changes {
            assert_eq!(standing_after(change), Standing::Withdrawn, "{what}");
        }
    }

    #[test]
    fn a_list_still_stands_when_a_day_tells_of_more() {
        let standing = standing_after(|root| {
            let path = record_path(root, "20251003");
            let mut record: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            let stays = record["stays"].as_array_mut().unwrap();
            let mut more = stays[0].clone();
            more["latitude"] = DENVER.into();
            stays.push(more);
            fs::write(&path, record.to_string()).unwrap();
        });
        assert_eq!(standing, Standing::Changed);
    }

    #[test]
    fn a_place_that_shares_its_id_with_another_is_judged_by_itself() {
        type Edit = fn(&mut crate::places::Place);
        let edits: [(&str, Edit); 3] = [
            ("nothing", |_| {}),
            ("hidden", |place| place.hidden = true),
            ("dormant", |place| place.dormant = true),
        ];
        for (what, edit) in edits {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            visit(root, "20251001", DENVER);
            visit(root, "20251002", DENVER);
            visit(root, "20251003", NORTH);
            visit(root, "20251004", NORTH);
            reconcile(root);
            PlaceStore::update(root, |store| {
                store.places[1].id = store.places[0].id.clone();
                edit(&mut store.places[0]);
            })
            .unwrap();
            let store = PlaceStore::read_strict(root).unwrap();
            let (_, basis) =
                place_days_with_basis(root, &store, "20250000", "20259999", ENGLISH).unwrap();
            assert_eq!(basis.shown.len(), 1, "{what}");
            assert_eq!(basis.standing(root), Standing::Same, "{what}");
            PlaceStore::update(root, |store| store.places[1].hidden = true).unwrap();
            assert_eq!(basis.standing(root), Standing::Withdrawn, "{what}");
        }
    }

    #[test]
    fn a_day_that_could_not_be_read_then_or_now_takes_nothing_away() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        visit(root, "20251003", NORTH);
        visit(root, "20251004", NORTH);
        reconcile(root);
        fs::create_dir_all(record_path(root, "20251005")).unwrap();
        let store = PlaceStore::read_strict(root).unwrap();
        let (places, basis) =
            place_days_with_basis(root, &store, "20250000", "20259999", ENGLISH).unwrap();
        assert_eq!(places.len(), 1);
        assert_eq!(basis.standing(root), Standing::Changed);
    }

    #[test]
    fn a_place_hidden_when_it_was_listed_ends_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        visit(root, "20251003", NORTH);
        visit(root, "20251004", NORTH);
        reconcile(root);
        edit_north(root, |place| place.hidden = true);
        let store = PlaceStore::read_strict(root).unwrap();
        let (_, basis) =
            place_days_with_basis(root, &store, "20250000", "20259999", ENGLISH).unwrap();
        assert_eq!(basis.standing(root), Standing::Same);
        edit_north(root, |place| place.hidden = false);
        assert_eq!(basis.standing(root), Standing::Withdrawn);
    }
}
