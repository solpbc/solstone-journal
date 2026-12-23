// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A folder or file that can't be read is not a day without location. Nothing
//! the owner said about a place goes because of it, a page says when it isn't
//! the whole day, and what the owner deletes or hides leaves it all the same.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::body_day::tests::{reading, window};
use crate::day::tests::{directory, iphone_header, tier, write};
use crate::places::{Alias, Place, PlaceStore};
use crate::projection::{
    ReconcileReport, Reconciler, document_path, read_build_record, record_path,
};

const PHONE: &str = "phone_mobile-segment";
const OTHER: &str = "tablet_mobile-segment";
const SEGMENT: &str = "150000_300";
type Spot = (f64, f64);
const GYM: Spot = (39.7527, -105.0001);
const FLAT: Spot = (40.0150, -105.2705);
const CAFE: Spot = (39.7555, -105.2211);
/// Two dates for each place.
const GYM_DAYS: [&str; 2] = ["20261001", "20261002"];
const FLAT_DAYS: [&str; 2] = ["20261003", "20261004"];
const CAFE_DAYS: [&str; 2] = ["20261005", "20261006"];
const PART: &str = "- your journal couldn't read part of this day's location.\n";

/// Makes paths unreadable until dropped.
pub(crate) struct Locked(Vec<(PathBuf, u32)>);
impl Locked {
    pub(crate) fn new(paths: impl IntoIterator<Item = PathBuf>) -> Self {
        let lock = |path: PathBuf| {
            let mode = fs::metadata(&path).unwrap().permissions().mode();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
            assert!(
                fs::read_dir(&path).is_err() && fs::read(&path).is_err(),
                "{} still reads: run this without root",
                path.display()
            );
            (path, mode)
        };
        Self(paths.into_iter().map(lock).collect())
    }
}
impl Drop for Locked {
    fn drop(&mut self) {
        for (path, mode) in self.0.iter().rev() {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(*mode));
        }
    }
}

fn visit(day: &str, from: &str, to: Option<&str>, (lat, lon): Spot) -> String {
    let at = |time: &str| format!("\"{}-{}-{}T{time}:00Z\"", &day[..4], &day[4..6], &day[6..]);
    let to = to.map_or("null".to_owned(), at);
    format!(
        "{}\n{{\"arrival\":{},\"departure\":{to},\"h_acc\":20,\"lat\":{lat},\"lon\":{lon},\"schema\":\"solstone.location.visit/1\"}}\n",
        iphone_header("full", "light"),
        at(from),
    )
}

/// One journal and the one reconciler that keeps it, as in a running one.
struct Journal {
    dir: tempfile::TempDir,
    reconciler: Reconciler,
}

impl Journal {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("config")).unwrap();
        fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        Self {
            dir,
            reconciler: Reconciler::default(),
        }
    }

    /// Three places: one the owner named, one they hid, one left alone.
    fn settled() -> Self {
        let mut journal = Self::new();
        for (days, spot) in [(GYM_DAYS, GYM), (FLAT_DAYS, FLAT), (CAFE_DAYS, CAFE)] {
            for day in days {
                journal.record(day, PHONE, &visit(day, "21:02", Some("22:40"), spot));
            }
        }
        assert_eq!(journal.pass().written, 6);
        journal.change(GYM, |place| {
            place.name = Some("the climbing gym".to_owned())
        });
        journal.change(FLAT, |place| place.hidden = true);
        journal.whole_pass();
        journal
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn day(&self, day: &str) -> PathBuf {
        self.root().join("chronicle").join(day)
    }

    fn record(&self, day: &str, stream: &str, text: &str) {
        write(self.root(), day, stream, SEGMENT, text);
        solstone_core_journal_io::bump_stream_marker(self.root(), day).unwrap();
    }

    fn pass(&mut self) -> ReconcileReport {
        self.reconciler.reconcile(
            self.dir.path(),
            tier(),
            None,
            &directory(),
            &solstone_core_time::zone("America/Denver").unwrap(),
        )
    }

    fn whole_pass(&mut self) {
        let report = self.pass();
        assert!(
            report.failures.is_empty() && report.unread.is_empty(),
            "{report:?}"
        );
    }

    fn change(&self, (lat, lon): Spot, change: impl FnOnce(&mut Place)) {
        PlaceStore::update(self.root(), |store| {
            let near = |place: &&mut Place| {
                crate::pack::distance_m(place.latitude, place.longitude, lat, lon) < 50.0
            };
            change(store.places.iter_mut().find(near).expect("the place"));
        })
        .unwrap();
    }

    /// The next places pass takes it away.
    fn add_a_place_no_day_has(&self) {
        PlaceStore::update(self.root(), |store| {
            let mut place = store.places[0].clone();
            (place.id, place.name, place.alias, place.hidden) = ("none".into(), None, None, false);
            (place.latitude, place.days) = (0.0, Vec::new());
            store.places.push(place);
        })
        .unwrap();
    }

    fn places_untouched(&self) -> bool {
        self.places().places.iter().any(|place| place.id == "none")
    }

    fn places(&self) -> PlaceStore {
        PlaceStore::read_strict(self.root()).unwrap()
    }

    fn page(&self, day: &str) -> String {
        fs::read_to_string(document_path(self.root(), day)).unwrap()
    }

    /// Every page, record and place.
    fn saved(&self) -> (Vec<Option<String>>, PlaceStore) {
        let files = [GYM_DAYS, FLAT_DAYS, CAFE_DAYS]
            .concat()
            .into_iter()
            .flat_map(|day| {
                [
                    document_path(self.root(), day),
                    record_path(self.root(), day),
                ]
            })
            .map(|path| fs::read_to_string(path).ok())
            .collect();
        (files, self.places())
    }

    /// What the owner said about their places, and where each is.
    fn said(&self) -> Vec<(String, Option<String>, bool, f64, f64)> {
        (self.places().places.into_iter())
            .filter(Place::owner_touched)
            .map(|place| {
                let Place {
                    id, name, hidden, ..
                } = place;
                (id, name, hidden, place.latitude, place.longitude)
            })
            .collect()
    }
}

/// While `path` of every day of a named and a hidden place can't be read, the
/// owner names another place, which asks for every day to be written again.
fn nothing_said_is_lost(path: &str) {
    let mut control = Journal::settled();
    control.change(CAFE, |place| place.alias = Some(Alias::Work));
    control.whole_pass();

    let mut journal = Journal::settled();
    let said = journal.said();
    let days = [GYM_DAYS, FLAT_DAYS].concat();
    let hold = Locked::new(days.iter().map(|day| journal.day(day).join(path)));
    journal.change(CAFE, |place| place.alias = Some(Alias::Work));
    let report = journal.pass();
    assert!(report.failures.is_empty(), "{report:?}");
    assert_eq!(report.unread.len(), 4, "{report:?}");
    for day in CAFE_DAYS {
        assert!(
            journal.page(day).contains("at work"),
            "{}",
            journal.page(day)
        );
    }
    journal.pass();
    let during = journal.said();
    assert!(during.iter().any(|(_, name, ..)| name.is_none()));
    for was in &said {
        assert!(during.contains(was), "{was:?} not in {during:?}");
    }
    drop(hold);
    journal.whole_pass();
    assert_eq!(journal.saved(), control.saved());
    assert!(journal.places().places.iter().all(|place| !place.dormant));
}

#[test]
fn an_unreadable_stream_folder_loses_no_place() {
    nothing_said_is_lost(PHONE);
}

#[test]
fn an_unreadable_recording_folder_loses_no_place() {
    nothing_said_is_lost(&format!("{PHONE}/{SEGMENT}"));
}

#[test]
fn an_unreadable_location_file_loses_no_place() {
    nothing_said_is_lost(&format!("{PHONE}/{SEGMENT}/location.jsonl"));
}

#[test]
fn an_unreadable_day_folder_loses_no_place() {
    nothing_said_is_lost("");
}

#[test]
fn an_unreadable_health_folder_loses_no_place() {
    nothing_said_is_lost("health");
}

#[test]
fn an_unreadable_build_record_loses_no_place_and_is_written_again() {
    let mut journal = Journal::settled();
    let (said, before) = (journal.said(), journal.saved());
    let records = GYM_DAYS.map(|day| record_path(journal.root(), day));
    let _hold = Locked::new(records.clone());
    for restart in [false, true] {
        if restart {
            journal.reconciler = Reconciler::default();
        } else {
            // The places are worked out again, and nothing asks for the gym's days.
            journal.record(
                "20261007",
                OTHER,
                &visit("20261007", "15:02", Some("15:40"), CAFE),
            );
        }
        journal.whole_pass();
        assert!(said[..2].iter().all(|was| journal.said().contains(was)));
        journal.whole_pass();
        assert!(records.iter().all(|record| fs::read(record).is_ok()));
        // The gym's two pages and records come first.
        assert_eq!(journal.saved().0[..4], before.0[..4]);
        assert!(journal.places().places.iter().all(|place| !place.dormant));
        for record in &records {
            fs::set_permissions(record, fs::Permissions::from_mode(0o000)).unwrap();
        }
    }
}

/// The record stays shut in a folder that can't be listed, and the stream reads
/// again: what a day waits on is all of it.
#[test]
fn a_day_that_waits_on_two_things_is_built_again_when_one_reads() {
    let (mut journal, _) = two_streams();
    let day = GYM_DAYS[0];
    let health = journal.day(day).join("health");
    let mode = |mode| fs::set_permissions(&health, fs::Permissions::from_mode(mode)).unwrap();
    let _record = Locked::new([record_path(journal.root(), day)]);
    let phone = Locked::new([journal.day(day).join(PHONE)]);
    mode(0o300);
    assert!(fs::read_dir(&health).is_err(), "run without root");
    journal.reconciler = Reconciler::default();
    let first = journal.pass();
    let during = journal.page(day);
    let second = journal.pass();
    drop(phone);
    journal.pass();
    let page = journal.page(day);
    mode(0o755);
    assert_eq!(
        (first.unread.len(), second.unread.len()),
        (2, 0),
        "{first:?} {second:?}"
    );
    assert!(
        during.contains(PART) && !during.contains("the climbing gym"),
        "{during}"
    );
    assert!(
        page.contains("the climbing gym") && !page.contains(PART),
        "{page}"
    );
}

/// Two devices at one hidden place, a little apart. With one of them unread the
/// centre stays, so the visits that come back are still hidden.
#[test]
fn a_hidden_place_stays_where_it_is_while_part_of_its_days_cant_be_read() {
    let mut journal = Journal::new();
    let beside = (GYM.0 + 0.0004, GYM.1);
    for day in GYM_DAYS {
        journal.record(day, PHONE, &visit(day, "21:02", Some("22:40"), GYM));
        journal.record(day, OTHER, &visit(day, "15:02", Some("15:40"), beside));
    }
    journal.whole_pass();
    journal.change(GYM, |place| place.hidden = true);
    journal.whole_pass();
    let before = journal.saved();
    let hold = Locked::new(GYM_DAYS.map(|day| journal.day(day).join(PHONE)));
    for day in GYM_DAYS {
        solstone_core_journal_io::bump_stream_marker(journal.root(), day).unwrap();
    }
    assert_eq!(journal.pass().unread.len(), 2);
    let stays = |journal: &Journal| {
        read_build_record(journal.root(), GYM_DAYS[0])
            .unwrap()
            .stays
            .len()
    };
    assert_eq!((stays(&journal), journal.places()), (1, before.1.clone()));
    drop(hold);
    journal.whole_pass();
    assert_eq!((stays(&journal), journal.places()), (2, before.1));
}

#[test]
fn a_day_with_no_page_yet_that_cant_be_read_gets_none_and_loses_no_place() {
    for unread in [PHONE, "phone_mobile-segment/150000_300/location.jsonl"] {
        let mut journal = Journal::settled();
        let said = journal.said();
        for day in GYM_DAYS {
            fs::remove_file(document_path(journal.root(), day)).unwrap();
            fs::remove_file(record_path(journal.root(), day)).unwrap();
        }
        journal.reconciler = Reconciler::default();
        let hold = Locked::new(GYM_DAYS.map(|day| journal.day(day).join(unread)));
        assert_eq!(journal.pass().unread.len(), 2);
        assert_eq!(journal.said(), said, "{unread}");
        assert!(!document_path(journal.root(), GYM_DAYS[0]).exists());
        drop(hold);
        journal.whole_pass();
        assert_eq!(journal.said(), said);
        assert!(journal.page(GYM_DAYS[0]).contains("the climbing gym"));
    }
}

#[test]
fn a_day_whose_folder_cant_be_listed_is_left_as_it_is() {
    let (mut journal, whole) = two_streams();
    let day = GYM_DAYS[0];
    let folder = journal.day(day);
    let mode = |mode| {
        fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    };
    solstone_core_journal_io::bump_stream_marker(journal.root(), day).unwrap();
    // Its files still open by name, and its listing doesn't.
    mode(0o300);
    assert!(fs::read_dir(&folder).is_err(), "run without root");
    let report = journal.reconciler.reconcile(
        journal.dir.path(),
        tier(),
        None,
        &directory(),
        &solstone_core_time::zone("America/Denver").unwrap(),
    );
    let page = journal.page(day);
    mode(0o755);
    assert_eq!(report.unread.len(), 1, "{report:?}");
    assert_eq!(page, whole);
    journal.whole_pass();
    assert_eq!(journal.page(day), whole);
}

/// The gym's first day with a second device at the cafe that morning.
fn two_streams() -> (Journal, String) {
    let mut journal = Journal::settled();
    let day = GYM_DAYS[0];
    journal.record(day, OTHER, &visit(day, "15:02", Some("15:40"), CAFE));
    journal.whole_pass();
    let whole = journal.page(day);
    assert!(
        whole.contains("the climbing gym") && whole.contains("Golden"),
        "{whole}"
    );
    (journal, whole)
}

#[test]
fn a_day_read_in_part_says_so_and_is_whole_again_once_it_reads() {
    let (mut journal, whole) = two_streams();
    let day = GYM_DAYS[0];
    let phone = Locked::new([journal.day(day).join(PHONE)]);
    let other = Locked::new([journal.day(day).join(OTHER)]);
    solstone_core_journal_io::bump_stream_marker(journal.root(), day).unwrap();
    assert_eq!(journal.pass().unread.len(), 2);
    let page = journal.page(day);
    assert_eq!(page.split_once("\n\n").unwrap().1, PART);

    // One of the two reads: what it holds is back, and the page still says so.
    // The other was reported already.
    drop(other);
    assert!(journal.pass().unread.is_empty());
    let page = journal.page(day);
    let lines = page.split_once("\n\n").unwrap().1;
    assert!(lines.starts_with(PART), "{page}");
    assert!(page.contains("Golden") && !page.contains("gym"), "{page}");

    drop(phone);
    journal.whole_pass();
    assert_eq!(journal.page(day), whole);
}

#[test]
fn an_unread_folder_that_is_deleted_is_no_longer_waited_for() {
    let (mut journal, _) = two_streams();
    let day = GYM_DAYS[0];
    let hold = Locked::new([journal.day(day).join(PHONE)]);
    solstone_core_journal_io::bump_stream_marker(journal.root(), day).unwrap();
    journal.pass();
    assert!(journal.page(day).contains(PART));
    drop(hold);
    fs::remove_dir_all(journal.day(day).join(PHONE)).unwrap();
    journal.whole_pass();
    let page = journal.page(day);
    assert!(page.contains("Golden") && !page.contains(PART), "{page}");
}

#[test]
fn what_the_owner_deletes_hides_or_unnames_leaves_a_day_read_in_part() {
    let marker = "health/stream.updated";
    for unread in [OTHER, "health", marker] {
        for what in ["delete", "delete unseen", "hide", "unname"] {
            let (mut journal, _) = two_streams();
            let day = GYM_DAYS[0];
            let mut hold = Some(Locked::new([journal.day(day).join(unread)]));
            journal.pass();
            match what {
                "delete" | "delete unseen" => {
                    fs::remove_dir_all(journal.day(day).join(PHONE)).unwrap();
                    // With the marker shut, no deletion can move it.
                    let moved = solstone_core_journal_io::bump_stream_marker(journal.root(), day);
                    assert_eq!(moved.is_ok(), unread == OTHER);
                    if what == "delete unseen" {
                        // It reads again before the next pass, and that pass fails.
                        hold = None;
                        journal.add_a_place_no_day_has();
                        let folder = journal.day(day);
                        let mode = |mode| {
                            let mode = fs::Permissions::from_mode(mode);
                            fs::set_permissions(&folder, mode).unwrap();
                        };
                        mode(0o555);
                        let failed = [journal.pass(), journal.pass()];
                        mode(0o755);
                        for report in failed {
                            assert_eq!(report.failures.len(), 1, "{unread}: {report:?}");
                        }
                        assert!(journal.places_untouched());
                    }
                }
                "hide" => journal.change(GYM, |place| place.hidden = true),
                _ => journal.change(GYM, |place| place.name = None),
            }
            let report = journal.pass();
            assert!(report.failures.is_empty(), "{report:?}");
            let page = journal.page(day);
            assert!(
                !page.contains("the climbing gym"),
                "{unread} {what}: {page}"
            );
            assert_eq!(page.contains("Denver"), what == "unname", "{page}");
            if what.starts_with("delete") {
                let holds_gym = |journal: &Journal| {
                    let record = read_build_record(journal.root(), day);
                    record.is_some_and(|record| {
                        record.stays.iter().any(|stay| stay.latitude == GYM.0)
                    })
                };
                assert!(!holds_gym(&journal), "{unread}");
                // The marker never moved, so nothing but the wait says to look.
                drop(hold);
                journal.whole_pass();
                assert!(!holds_gym(&journal), "{unread}");
            }
        }
    }
}

#[test]
fn an_unread_photo_keeps_its_place_and_is_not_taken_for_a_private_one() {
    const PHOTOS: &str = "photos";
    const RECEIPT: &str = "library_photo_result.json";
    for unread in ["", RECEIPT] {
        let mut journal = Journal::new();
        for day in GYM_DAYS {
            journal.record(day, PHOTOS, &visit(day, "21:02", Some("22:40"), GYM));
            let photo = journal.day(day).join(PHOTOS).join(SEGMENT);
            fs::write(photo.join(RECEIPT), r#"{"status":"kept"}"#).unwrap();
        }
        journal.whole_pass();
        journal.change(GYM, |place| {
            place.name = Some("the climbing gym".to_owned())
        });
        journal.whole_pass();
        let (whole, places) = (journal.page(GYM_DAYS[0]), journal.places());
        assert!(whole.contains("the climbing gym"), "{whole}");
        let hold = Locked::new(
            GYM_DAYS.map(|day| journal.day(day).join(PHOTOS).join(SEGMENT).join(unread)),
        );
        for day in GYM_DAYS {
            solstone_core_journal_io::bump_stream_marker(journal.root(), day).unwrap();
        }
        assert_eq!(journal.pass().unread.len(), 2);
        assert!(journal.page(GYM_DAYS[0]).contains(PART));
        assert_eq!(journal.places().places[0].name, places.places[0].name);
        drop(hold);
        journal.whole_pass();
        assert_eq!(journal.page(GYM_DAYS[0]), whole);
        assert_eq!(journal.places(), places);
    }
}

#[test]
fn a_recording_whose_upload_record_cant_be_read_is_left_out_until_it_can() {
    let journal = Journal::settled();
    let (root, day) = (journal.root(), GYM_DAYS[0]);
    let events = journal
        .day(day)
        .join(PHONE)
        .join(SEGMENT)
        .join("events.jsonl");
    fs::write(&events, "").unwrap();
    let read = || crate::read_journal_day(root, day, &PlaceStore::read(root)).unwrap();
    let whole = read();
    assert_eq!((whole.visits(), whole.unread.len()), (1, 0));
    let hold = Locked::new([events.clone()]);
    let part = read();
    assert_eq!((part.visits(), &part.unread), (0, &vec![events]));
    drop(hold);
    assert_eq!(read(), whole);
    // On Linux, also one that opens and then fails to read.
    if cfg!(target_os = "linux") {
        fs::remove_file(&part.unread[0]).unwrap();
        symlink("/proc/self/mem", &part.unread[0]).unwrap();
        assert_eq!(read(), part);
    }
}

/// The names waiting for the index.
pub(crate) fn queued(root: &Path) -> Vec<String> {
    solstone_core_indexer_store::todo::inspect(root)
        .unwrap()
        .keys
}

#[test]
fn a_folder_that_stays_unreadable_costs_no_more_rebuilds() {
    let (mut journal, _) = two_streams();
    let day = GYM_DAYS[0];
    let mut unread = vec![journal.day(day).join(PHONE)];
    // On Linux, also a file that opens and then fails to read.
    if cfg!(target_os = "linux") {
        let file = journal
            .day(day)
            .join(OTHER)
            .join(SEGMENT)
            .join("location.jsonl");
        fs::remove_file(&file).unwrap();
        symlink("/proc/self/mem", &file).unwrap();
        assert!(fs::File::open(&file).is_ok() && fs::read(&file).is_err());
        unread.push(file);
    }
    let _hold = Locked::new([journal.day(day).join(PHONE)]);
    solstone_core_journal_io::bump_stream_marker(journal.root(), day).unwrap();
    assert_eq!(journal.pass().unread.len(), unread.len());
    solstone_core_indexer_store::todo::drain(journal.root(), Default::default()).unwrap();
    assert!(queued(journal.root()).is_empty());
    // A places pass would take this place away, and a rebuild this page.
    journal.add_a_place_no_day_has();
    let page = document_path(journal.root(), day);
    fs::write(&page, "as it was").unwrap();
    for _ in 0..2 {
        let report = journal.pass();
        assert_eq!((report.written, report.unread.len()), (0, 0), "{report:?}");
        assert!(queued(journal.root()).is_empty());
        assert_eq!(fs::read_to_string(&page).unwrap(), "as it was");
        assert!(journal.places_untouched());
    }
}

#[test]
fn a_day_that_cant_be_read_asks_for_no_more_work_each_pass() {
    let record = "health/location.json";
    for shut in ["", "health", "health/stream.updated", record] {
        let (mut journal, _) = two_streams();
        let day = journal.day(GYM_DAYS[0]);
        let drain = |journal: &Journal| {
            solstone_core_indexer_store::todo::drain(journal.root(), Default::default()).unwrap();
        };
        drain(&journal);
        let _hold = Locked::new([day.join(shut)]);
        // A record that can't be read, in a folder that lists and takes no file.
        let health = day.join("health");
        let mode = |mode| fs::set_permissions(&health, fs::Permissions::from_mode(mode)).unwrap();
        if shut == record {
            mode(0o555);
        }
        journal.reconciler = Reconciler::default();
        journal.pass();
        journal.pass();
        drain(&journal);
        journal.add_a_place_no_day_has();
        for _ in 0..2 {
            let report = journal.pass();
            assert_eq!((report.written, report.unread.len()), (0, 0), "{report:?}");
            // What couldn't be saved is tried again, page and all.
            assert_eq!(
                report.failures.len(),
                usize::from(shut == record),
                "{report:?}"
            );
            assert!(
                shut == record || queued(journal.root()).is_empty(),
                "{shut}"
            );
            assert!(journal.places_untouched(), "{shut}");
        }
        if shut == record {
            mode(0o755);
        }
    }
}

#[test]
fn days_that_arent_there_keep_the_places_that_rest_on_them() {
    let gone = |journal: &Journal| {
        fs::rename(
            journal.root().join("chronicle"),
            journal.root().join("elsewhere"),
        )
        .unwrap();
    };
    let absent = |journal: &Journal| gone(journal);
    let empty = |journal: &Journal| {
        gone(journal);
        fs::create_dir(journal.root().join("chronicle")).unwrap();
    };
    let today_made_since = |journal: &Journal| {
        gone(journal);
        fs::create_dir_all(journal.day("20261222").join("health")).unwrap();
    };
    let not_connected = |journal: &Journal| {
        gone(journal);
        symlink(
            journal.root().join("drive"),
            journal.root().join("chronicle"),
        )
        .unwrap();
    };
    type Away<'a> = &'a dyn Fn(&Journal);
    let states: [(&str, Away<'_>); 4] = [
        ("absent", &absent),
        ("empty", &empty),
        ("today made since", &today_made_since),
        ("not connected", &not_connected),
    ];
    for (state, away) in states {
        for restart in [false, true] {
            let mut journal = Journal::settled();
            let (said, before) = (journal.said(), journal.saved());
            away(&journal);
            if restart {
                journal.reconciler = Reconciler::default();
            }
            journal.whole_pass();
            journal.whole_pass();
            assert_eq!(journal.said(), said, "{state}, restart {restart}");
            let chronicle = journal.root().join("chronicle");
            if fs::symlink_metadata(&chronicle).is_ok_and(|found| found.is_symlink()) {
                fs::remove_file(&chronicle).unwrap();
            } else if chronicle.exists() {
                fs::remove_dir_all(&chronicle).unwrap();
            }
            fs::rename(journal.root().join("elsewhere"), chronicle).unwrap();
            journal.whole_pass();
            let after = journal.saved();
            assert_eq!(after.0, before.0, "{state}, restart {restart}");
            assert_eq!(after.1.places.len(), 3);
            for place in &before.1.places {
                assert!(after.1.places.contains(place), "{state}: {place:?}");
            }
        }
    }
}

#[test]
fn one_day_on_a_drive_that_isnt_connected_keeps_its_place() {
    let mut journal = Journal::settled();
    let said = journal.said();
    for day in GYM_DAYS {
        let away = journal.root().join(format!("drive-{day}"));
        fs::rename(journal.day(day), &away).unwrap();
        symlink(journal.root().join("unplugged"), journal.day(day)).unwrap();
    }
    journal.change(CAFE, |place| place.alias = Some(Alias::Work));
    journal.pass();
    assert!(said.iter().all(|was| journal.said().contains(was)));
}

#[test]
fn a_chronicle_that_cant_be_listed_changes_nothing_and_is_reported() {
    for restart in [false, true] {
        let mut journal = Journal::settled();
        let before = journal.saved();
        let hold = Locked::new([journal.root().join("chronicle")]);
        if restart {
            journal.reconciler = Reconciler::default();
        }
        assert_eq!(journal.pass().failures.len(), 1);
        assert_eq!(journal.places(), before.1, "restart {restart}");
        drop(hold);
        journal.whole_pass();
        assert_eq!(journal.saved(), before);
    }
}

#[test]
fn a_damaged_build_record_is_written_again() {
    let mut journal = Journal::settled();
    let before = journal.saved();
    fs::write(record_path(journal.root(), GYM_DAYS[0]), "{damaged").unwrap();
    journal.reconciler = Reconciler::default();
    journal.whole_pass();
    assert_eq!(journal.saved(), before);
}

#[test]
fn a_visit_waits_for_a_next_day_that_cant_be_read() {
    let mut journal = Journal::new();
    let [first, next] = GYM_DAYS;
    journal.record(first, PHONE, &visit(first, "21:02", None, GYM));
    let complete = visit(first, "21:03", Some("22:40"), GYM);
    journal.record(next, PHONE, &complete);
    let hold = Locked::new([journal.day(next).join(PHONE)]);
    journal.pass();
    let page = journal.page(first);
    assert!(
        page.contains(PART) && page.contains("no departure reported"),
        "{page}"
    );
    assert!(!document_path(journal.root(), next).exists());
    drop(hold);
    journal.whole_pass();
    let page = journal.page(first);
    assert!(page.contains("left") && !page.contains(PART), "{page}");
}

#[test]
fn a_change_to_a_place_store_that_cant_be_read_is_refused() {
    let journal = Journal::settled();
    let path = crate::places::store_path(journal.root());
    let empty = |store: &mut PlaceStore| store.places.clear();
    let bytes = fs::read(&path).unwrap();
    let hold = Locked::new([path.clone()]);
    assert!(PlaceStore::update(journal.root(), empty).is_err());
    drop(hold);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    fs::write(&path, "{damaged").unwrap();
    assert!(PlaceStore::update(journal.root(), empty).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"{damaged");
}

/// The embedded host refuses every write of a pass after one that failed.
#[test]
fn an_owned_pass_still_writes_the_days_that_read() {
    for unread in [PHONE, "", "health", "health/location.json"] {
        let journal = Journal::settled();
        let day = GYM_DAYS[0];
        // The body pages are made first in the same pass.
        let heart = reading("r1", "2026-10-01 09:05:00 -0600", "61");
        window(journal.root(), day, "090000_3600", &[heart]);
        let _hold = Locked::new([journal.day(day).join(unread)]);
        journal.change(CAFE, |place| place.alias = Some(Alias::Work));
        let root = Arc::new(solstone_core_journal_io::JournalRoot::open(journal.root()).unwrap());
        let mut reconciler = Reconciler::default();
        let report = crate::reconcile_journal_owned(root, &mut reconciler)
            .unwrap_or_else(|error| panic!("{unread:?}: {error}"));
        assert!(report.failures.is_empty(), "{unread}: {report:?}");
        // A record alone is written again; the others wait.
        assert_eq!(
            report.unread.is_empty(),
            unread.ends_with("json"),
            "{unread}: {report:?}"
        );
        for day in CAFE_DAYS {
            assert!(journal.page(day).contains("at work"), "{unread}");
        }
        assert!(journal.said().iter().any(|(_, name, ..)| name.is_some()));
    }
}
