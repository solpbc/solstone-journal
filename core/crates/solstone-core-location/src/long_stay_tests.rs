// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A stay over several nights in the days' kept documents. Whatever changes, a
//! pass leaves every document as a page would read the day now: search drops a
//! day whose document says something else, and nobody is told.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::beside::DayBeside;
use crate::day::tests::{fix, iphone_header, tier, write};
use crate::day::{DayLocation, Entry};
use crate::places::PlaceStore;
use crate::projection::{
    ReconcileReport, Reconciler, document_path, read_build_record, record_path, render_day_document,
};
use crate::{read_journal_day, read_journal_days};

const PHONE: &str = "phone_location";
struct Journal {
    root: tempfile::TempDir,
    passes: Reconciler,
}

impl Journal {
    /// A journal in Denver's zone with a folder, and no location, for each day
    /// from October 1 to 6.
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        let journal = Self {
            root,
            passes: Reconciler::default(),
        };
        for day in 1..=6 {
            journal.folder(&format!("2026100{day}"));
        }
        journal
    }

    fn root(&self) -> &Path {
        self.root.path()
    }

    fn folder(&self, day: &str) {
        let segment = self.root().join("chronicle").join(day);
        fs::create_dir_all(segment.join("laptop/090000_300")).unwrap();
    }

    fn report(&self, day: &str, segment: &str, line: &str) {
        self.report_from(PHONE, day, segment, line);
    }

    fn report_from(&self, stream: &str, day: &str, segment: &str, line: &str) {
        let text = format!("{}\n{line}\n", iphone_header("full", "full"));
        write(self.root(), day, stream, segment, &text);
        solstone_core_journal_io::bump_stream_marker(self.root(), day).unwrap();
    }

    /// Two visits on dates before the weekend, which make a place.
    fn visit_twice(&self, at: (f64, f64)) {
        for (day, date) in [("20260901", "2026-09-01"), ("20260903", "2026-09-03")] {
            let (from, to) = (format!("{date}T16:00:00Z"), format!("{date}T17:00:00Z"));
            self.report(day, "100000_300", &visit(&from, Some(&to), 25, at));
        }
    }

    /// Have the phone keep a clock of its own for one report.
    fn set_clock(&self, day: &str, segment: &str, hours: i32) {
        let segment = Path::new("chronicle").join(day).join(PHONE).join(segment);
        let meta = format!(r#"{{"utc_offset_seconds":{}}}"#, hours * 3600);
        fs::write(self.root().join(segment).join("image_meta.json"), meta).unwrap();
        solstone_core_journal_io::bump_stream_marker(self.root(), day).unwrap();
    }

    fn hide_the_one_place(&self) {
        self.set_hidden(true);
    }

    fn set_hidden(&self, hidden: bool) {
        PlaceStore::update(self.root(), |store| {
            assert_eq!(store.places.len(), 1);
            store.places[0].hidden = hidden;
        })
        .unwrap();
    }

    fn day(&self, day: &str) -> DayLocation {
        read_journal_day(self.root(), day, &PlaceStore::read(self.root())).unwrap()
    }

    fn delete(&self, day: &str, segment: &str) {
        let folder = self.root().join("chronicle").join(day).join(PHONE);
        fs::remove_dir_all(folder.join(segment)).unwrap();
        solstone_core_journal_io::bump_stream_marker(self.root(), day).unwrap();
    }

    fn pass(&mut self) -> ReconcileReport {
        let report = crate::reconcile_journal(self.root.path(), &mut self.passes).unwrap();
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        report
    }

    /// One pass, and what it leaves on each day that has a document. Each is
    /// what a page reads of the day, by itself or with the others, and another
    /// pass finds nothing to do.
    fn settle(&mut self) -> BTreeMap<String, String> {
        self.pass();
        let store = PlaceStore::read_strict(self.root()).unwrap();
        let mut kept = BTreeMap::new();
        let mut days: Vec<String> = (fs::read_dir(self.root().join("chronicle")).unwrap())
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        days.sort_unstable();
        let together = read_journal_days(self.root(), &days, &store).unwrap();
        for (day, among) in days.into_iter().zip(together) {
            let document = fs::read_to_string(document_path(self.root(), &day)).ok();
            for view in [self.day(&day), among] {
                let live = (!view.is_empty()).then(|| render_day_document(&view, &store));
                assert_eq!(document, live, "{day}");
            }
            assert_eq!(
                document.is_some(),
                record_path(self.root(), &day).exists(),
                "{day}"
            );
            kept.extend(document.map(|text| (day, text)));
        }
        let again = self.pass();
        assert_eq!((again.written, again.removed), (0, 0));
        kept
    }
}

/// What `day` shows of the stay: the segments its entry rests on.
fn rests_on(day: &DayLocation) -> Vec<(&str, &str)> {
    assert_eq!(day.visits(), 1, "{day:?}");
    (day.entries.iter())
        .filter(|entry| matches!(entry, Entry::Visit { .. }))
        .flat_map(Entry::sources)
        .map(|source| (source.day.as_str(), source.segment.as_str()))
        .collect()
}

fn visit(arrival: &str, departure: Option<&str>, h_acc: u32, (lat, lon): (f64, f64)) -> String {
    let departure = departure.map_or("null".to_owned(), |time| format!("\"{time}\""));
    format!(
        r#"{{"arrival":"{arrival}","departure":{departure},"h_acc":{h_acc},"lat":{lat},"lon":{lon},"schema":"solstone.location.visit/1"}}"#
    )
}

/// Two spots 200 m apart that go by the names of two towns, and those names.
fn either_side_of_a_line() -> [((f64, f64), String); 2] {
    const LAT: f64 = 39.7527;
    let town = |lon: f64| tier().name_point(LAT, lon).town.unwrap().name;
    let (mut east, mut west) = (-105.0001, -105.2211);
    let name = town(east);
    assert_ne!(town(west), name);
    while east - west > 1e-6 {
        let middle = f64::midpoint(east, west);
        if town(middle) == name {
            east = middle;
        } else {
            west = middle;
        }
    }
    // 100 m of longitude here.
    [east + 0.00117, west - 0.00117].map(|lon| ((LAT, lon), town(lon)))
}

const HOME: (f64, f64) = (39.7527, -105.0001);

/// From 18:00 on October 2: the report made on arriving.
fn arrived(at: (f64, f64)) -> String {
    visit("2026-10-03T00:00:00Z", None, 25, at)
}

/// The report made on leaving, at 08:00 on October 5.
fn left(at: (f64, f64)) -> String {
    visit("2026-10-03T00:01:00Z", Some("2026-10-05T14:00:00Z"), 40, at)
}

#[test]
fn a_stay_over_several_nights_is_written_on_every_day_it_covers() {
    let covered = ["20261002", "20261003", "20261004", "20261005"];
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(HOME));
    let open = journal.settle();
    assert_eq!(open.keys().collect::<Vec<_>>(), ["20261002"]);
    assert!(open["20261002"].contains("18:00"), "{open:?}");
    let fingerprint = |journal: &Journal, day: &str| {
        crate::daily_location_fingerprint(journal.root(), day).unwrap()
    };
    let before = fingerprint(&journal, "20261003");

    // The same process hears of the end three days later.
    journal.report("20261005", "080000_300", &left(HOME));
    let whole = journal.settle();
    assert_eq!(whole.keys().collect::<Vec<_>>(), covered);
    for (day, text) in &whole {
        assert!(text.contains("18:01") && text.contains("08:00"), "{text}");
        assert_eq!(text.matches("\n- ").count(), 1, "{day}: {text}");
    }
    assert_ne!(fingerprint(&journal, "20261003"), before);
    // Each day's record holds its own reports: what the places rest on hasn't
    // moved, and no day is read back as a report of the stay.
    let began = 1_790_985_600;
    let stays = |day: &str| {
        let record = read_build_record(journal.root(), day).unwrap();
        assert!(!record.across.is_empty(), "{day}");
        let ends = record.stays.iter().map(|stay| (stay.start, stay.end));
        ends.collect::<Vec<_>>()
    };
    assert_eq!(
        covered.map(stays),
        [
            vec![(Some(began), None)],
            vec![],
            vec![],
            vec![(Some(began + 60), Some(began + 223_200))]
        ]
    );
    // An activity on a day between has the place beside it.
    let noon = |day: &str| {
        DayBeside::read(journal.root(), day)
            .beside((43_200, 43_500), None)
            .is_some()
    };
    assert_eq!(
        ["20261001", "20261003", "20261006"].map(noon),
        [false, true, false]
    );
    // Days that aren't in a row are read alike.
    let days = ["20261002", "20261020"].map(str::to_owned);
    let views = read_journal_days(journal.root(), &days, &PlaceStore::default()).unwrap();
    let [first, later] = views.as_slice() else {
        panic!("{} days", views.len());
    };
    assert_eq!((first.visits(), later.visits()), (1, 0));
    let first = render_day_document(first, &PlaceStore::default());
    assert_eq!(first, whole["20261002"]);

    // A start with the documents in place writes nothing.
    journal.passes = Reconciler::default();
    let start = journal.pass();
    assert_eq!((start.written, start.removed), (0, 0));
    assert_eq!(journal.settle(), whole);
    // Nor does another pass hand the index anything.
    let drained =
        solstone_core_indexer_store::todo::drain(journal.root(), Default::default()).unwrap();
    assert_eq!(drained.failed, 0);
    journal.pass();
    let queued = solstone_core_indexer_store::todo::inspect(journal.root()).unwrap();
    assert!(queued.keys.is_empty(), "{:?}", queued.keys);

    // It was there an hour longer, by a second report.
    let longer = left(HOME).replace("T14:00:00Z", "T15:00:00Z");
    journal.report("20261005", "090000_300", &longer);
    for (day, text) in journal.settle() {
        assert!(text.contains("09:00"), "{day}: {text}");
        assert!(!text.contains("08:00"), "{day}: {text}");
    }
    journal.delete("20261005", "090000_300");
    assert_eq!(journal.settle(), whole);

    // Deleting the whole report leaves the arrival, and nothing on the days
    // that only it told of.
    journal.delete("20261005", "080000_300");
    assert_eq!(journal.settle(), open);
}

#[test]
fn a_day_the_journal_gets_later_has_the_stay_that_covered_it() {
    let mut journal = Journal::new();
    fs::remove_dir_all(journal.root().join("chronicle/20261003")).unwrap();
    journal.report("20261002", "180000_300", &arrived(HOME));
    journal.report("20261005", "080000_300", &left(HOME));
    assert!(!journal.settle().contains_key("20261003"));
    // It is given no folder of its own.
    assert!(!journal.root().join("chronicle/20261003").exists());
    journal.folder("20261003");
    assert!(journal.settle().contains_key("20261003"));
    // The day the whole report is kept under goes.
    fs::remove_dir_all(journal.root().join("chronicle/20261005")).unwrap();
    assert_eq!(journal.settle().keys().collect::<Vec<_>>(), ["20261002"]);
}

#[test]
fn a_pass_with_nothing_new_opens_no_build_record() {
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(HOME));
    journal.report("20261005", "080000_300", &left(HOME));
    let whole = journal.settle();
    let record = record_path(journal.root(), "20261003");
    fs::write(&record, "{").unwrap();
    journal.pass();
    assert_eq!(fs::read_to_string(&record).unwrap(), "{");
    // Once something is written, every day is looked at.
    journal.report(
        "20261006",
        "100000_300",
        &visit(
            "2026-10-06T15:00:00Z",
            Some("2026-10-06T16:00:00Z"),
            40,
            (39.9, -105.0),
        ),
    );
    let mut settled = journal.settle();
    assert!(settled.remove("20261006").is_some());
    assert_eq!(settled, whole);
}

#[test]
fn every_day_follows_the_stay_to_the_place_it_was_at() {
    let [(here, near), (there, far)] = either_side_of_a_line();
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(here));
    journal.report("20261005", "080000_300", &left(there));
    let all_say = |days: &BTreeMap<String, String>, name: &str, other: &str| {
        for day in ["20261002", "20261003", "20261004", "20261005"] {
            let text = &days[day];
            assert!(
                text.contains(name) && !text.contains(other),
                "{day}: {text}"
            );
        }
    };
    // The report made on arriving is the closer one.
    all_say(&journal.settle(), &near, &far);
    // Two more visits make the other spot a place, and the stay was at it.
    journal.visit_twice(there);
    all_say(&journal.settle(), &far, &near);
    // Hidden, neither its name nor the one the arrival gave is written.
    journal.hide_the_one_place();
    for (day, text) in journal.settle() {
        assert!(
            !text.contains(&near) && !text.contains(&far),
            "{day}: {text}"
        );
    }
    // Shown again, it is back on the days that have nothing else.
    journal.set_hidden(false);
    all_say(&journal.settle(), &far, &near);
}

#[test]
fn an_arrival_is_unsaid_when_its_whole_report_puts_it_at_a_hidden_place() {
    let [(here, near), (hidden, _)] = either_side_of_a_line();
    let mut journal = Journal::new();
    for (day, from, to) in [
        ("20260901", "2026-09-01T16:00:00Z", "2026-09-01T17:00:00Z"),
        ("20261005", "2026-10-05T20:00:00Z", "2026-10-05T21:00:00Z"),
    ] {
        journal.report(day, "140000_300", &visit(from, Some(to), 40, hidden));
    }
    journal.settle();
    journal.hide_the_one_place();
    journal.report("20261002", "180000_300", &arrived(here));
    let before = journal.settle();
    assert!(before["20261002"].contains(&near), "{before:?}");
    // October 5 says what it did, so only its record tells that this moved.
    journal.report("20261005", "080000_300", &left(hidden));
    let after = journal.settle();
    assert_eq!(after["20261005"], before["20261005"]);
    assert!(!after["20261002"].contains(&near), "{after:?}");
}

/// A journal with a place the owner hid, that place, a spot near it, and the
/// two names no day may say.
fn beside_a_hidden_place() -> (Journal, (f64, f64), (f64, f64), [String; 2]) {
    let [(hidden, its), (there, other)] = either_side_of_a_line();
    let mut journal = Journal::new();
    journal.visit_twice(hidden);
    journal.settle();
    journal.hide_the_one_place();
    (journal, hidden, there, [its, other])
}

fn assert_unsaid(kept: &BTreeMap<String, String>, days: &[&str], names: &[String]) {
    for day in days {
        let text = &kept[*day];
        assert!(
            !names.iter().any(|name| text.contains(name)),
            "{day}: {text}"
        );
    }
}

const WEEKEND: [&str; 4] = ["20261002", "20261003", "20261004", "20261005"];

#[test]
fn a_day_after_midnight_can_hold_the_arrival_that_says_where() {
    let (mut journal, hidden, there, names) = beside_a_hidden_place();
    // It arrived at 23:58 on October 2, and the report is October 3's.
    let late = |line: String| {
        line.replace("2026-10-03T00:00:00Z", "2026-10-03T05:58:00Z")
            .replace("2026-10-03T00:01:00Z", "2026-10-03T05:59:00Z")
    };
    journal.report("20261003", "000100_300", &late(arrived(hidden)));
    journal.report("20261005", "080000_300", &late(left(there)));
    assert_unsaid(&journal.settle(), &WEEKEND, &names);
}

#[test]
fn one_night_reported_a_day_late_stays_where_the_owner_hid_it() {
    let (mut journal, hidden, there, names) = beside_a_hidden_place();
    // It left at 23:40 on October 3, and said so after midnight.
    let late = left(there).replace("2026-10-05T14:00:00Z", "2026-10-04T05:40:00Z");
    journal.report("20261002", "180000_300", &arrived(hidden));
    journal.report("20261004", "000500_300", &late);
    assert_unsaid(&journal.settle(), &WEEKEND[..3], &names);
}

#[test]
fn a_day_only_the_phones_clock_puts_a_stay_on_has_it() {
    let mut journal = Journal::new();
    // 23:30 on October 2 by the phone, and 00:30 on October 3 in Denver.
    let from_half_past = left(HOME).replace("2026-10-03T00:01:00Z", "2026-10-03T06:30:00Z");
    journal.report("20261005", "070000_300", &from_half_past);
    journal.set_clock("20261005", "070000_300", -7);
    let kept = journal.settle();
    assert_eq!(kept.keys().collect::<Vec<_>>(), WEEKEND);
    assert!(kept["20261003"].contains("23:30"), "{kept:?}");
    // The phone's clock is corrected, and only October 5 was sent again.
    journal.set_clock("20261005", "070000_300", -6);
    let kept = journal.settle();
    assert_eq!(kept.keys().collect::<Vec<_>>(), WEEKEND[1..]);
    assert!(kept["20261003"].contains("00:30"), "{kept:?}");
}

#[test]
fn a_stay_rests_on_the_arrival_it_takes_its_spot_from() {
    let [(here, near), (there, far)] = either_side_of_a_line();
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(here));
    journal.report("20261005", "080000_300", &left(there));
    journal.settle();
    let both = [("20261002", "180000_300"), ("20261005", "080000_300")];
    for day in ["20261002", "20261003", "20261005"] {
        assert_eq!(rests_on(&journal.day(day)), both, "{day}");
    }
    // The arrival's recording goes, and October 2 hasn't been built again: its
    // record still tells of it, and nothing of it is shown.
    let arrival = "chronicle/20261002/phone_location/180000_300";
    fs::remove_dir_all(journal.root().join(arrival)).unwrap();
    for day in ["20261003", "20261005"] {
        let view = journal.day(day);
        assert_eq!(rests_on(&view), both[1..], "{day}");
        let text = render_day_document(&view, &PlaceStore::default());
        assert!(text.contains(&far) && !text.contains(&near), "{text}");
    }
}

#[test]
fn a_device_that_sent_nothing_gives_way_to_one_that_did() {
    const NOON: (u32, u32) = (43_200, 43_500);
    let (mut journal, away) = (Journal::new(), (39.7555, -105.2211));
    journal.report_from("tablet_location", "20261002", "180000_300", &arrived(HOME));
    journal.report_from("tablet_location", "20261005", "080000_300", &left(HOME));
    // On October 3 the phone was out, from 11:55 to 12:05.
    let readings: Vec<String> = (0..3)
        .map(|n| {
            let time = [
                "2026-10-03T17:55:00Z",
                "2026-10-03T18:00:00Z",
                "2026-10-03T18:05:00Z",
            ][n];
            fix(
                time,
                away.0 + 0.004 * f64::from(u32::try_from(n).unwrap()),
                away.1,
                10.0,
            )
        })
        .collect();
    journal.report("20261003", "115500_300", &readings.join("\n"));
    // A photo from elsewhere on October 4 is no device that went along.
    let instant = "2026-10-04T21:00:00Z";
    let photo = format!(
        "{}\n{}\n",
        r#"{"schema":"solstone.location.segment/1","kind":"location","source":"photo_exif","platform":"photo","accuracy":"full","fix_count":0,"gap":false}"#,
        visit(instant, Some(instant), 10, away)
    );
    write(journal.root(), "20261004", "photos", "150000_1", &photo);
    solstone_core_journal_io::bump_stream_marker(journal.root(), "20261004").unwrap();
    journal.settle();
    assert_eq!(journal.day("20261004").visits(), 2);
    let words = |day: &str, span: (u32, u32), stream: Option<&str>| {
        let beside = DayBeside::read(journal.root(), day).beside(span, stream);
        beside.map(|beside| beside.words)
    };
    let [out, home] = [away, HOME].map(|(lat, lon)| tier().name_point(lat, lon).label());
    assert_eq!(words("20261003", NOON, None), out);
    // Nothing says where the phone was in the evening, least of all the tablet.
    assert_eq!(words("20261003", (72_000, 72_300), None), None);
    // No other device sent anything on October 4, and what the tablet recorded
    // itself was where the tablet was.
    assert_eq!(words("20261004", NOON, None), home);
    assert_eq!(words("20261003", NOON, Some("tablet_location")), home);
    // A moment is asked of the day it falls on.
    let at = |instant: &str| {
        let instant = instant.parse::<jiff::Timestamp>().unwrap().as_second();
        crate::place_at(journal.root(), instant, &mut BTreeMap::new()).map(|beside| beside.words)
    };
    assert_eq!(at("2026-10-03T18:00:00Z"), out);
    assert_eq!(at("2026-10-04T02:00:00Z"), None);
    assert_eq!(at("2026-10-04T18:00:00Z"), home);
}

#[test]
fn a_day_that_could_not_be_written_is_written_by_the_next_pass() {
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(HOME));
    journal.settle();
    // A folder is in the document's way.
    let blocked = document_path(journal.root(), "20261003");
    fs::create_dir_all(blocked.join("x")).unwrap();
    journal.report("20261005", "080000_300", &left(HOME));
    let report = crate::reconcile_journal(journal.root.path(), &mut journal.passes).unwrap();
    assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
    assert!(report.failures[0].starts_with("20261003"));
    fs::remove_dir_all(&blocked).unwrap();
    assert_eq!(journal.settle().len(), 4);
}

#[test]
fn every_day_follows_places_that_could_only_be_written_later() {
    let [(here, near), (there, far)] = either_side_of_a_line();
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(here));
    journal.report("20261005", "080000_300", &left(there));
    journal.settle();
    // Two more visits make a place, and a folder is where its lock goes.
    let lock = crate::places::store_path(journal.root()).with_file_name("places.json.lock");
    let _ = fs::remove_file(&lock);
    fs::create_dir_all(&lock).unwrap();
    journal.visit_twice(there);
    let report = crate::reconcile_journal(journal.root.path(), &mut journal.passes).unwrap();
    assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
    assert!(report.failures[0].starts_with("places: "));
    fs::remove_dir(&lock).unwrap();
    // No day changes, and the stay was at the new place on all of its days.
    let kept = journal.settle();
    for day in ["20261002", "20261003", "20261004", "20261005"] {
        let text = &kept[day];
        assert!(
            text.contains(&far) && !text.contains(&near),
            "{day}: {text}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_day_written_while_the_stay_could_not_be_read_is_written_again() {
    use std::os::unix::fs::PermissionsExt;
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(HOME));
    journal.report("20261005", "080000_300", &left(HOME));
    let whole = journal.settle();
    let folder = journal.root().join("chronicle/20261005").join(PHONE);
    let lock = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    lock(0o000);
    let locked = fs::read_dir(&folder).is_err();
    solstone_core_journal_io::bump_stream_marker(journal.root(), "20261003").unwrap();
    let report = crate::reconcile_journal(journal.root.path(), &mut journal.passes).unwrap();
    let during = fs::read_to_string(document_path(journal.root(), "20261003")).unwrap();
    lock(0o755);
    assert!(locked, "run without root");
    assert!(!report.unread.is_empty());
    assert_ne!(during, whole["20261003"]);
    // It opens again, and no marker moves.
    assert_eq!(journal.settle(), whole);
}

#[cfg(unix)]
#[test]
fn an_arrival_that_cannot_be_read_still_hides_the_stay() {
    use std::os::unix::fs::PermissionsExt;
    let (mut journal, hidden, there, names) = beside_a_hidden_place();
    journal.report("20261002", "180000_300", &arrived(hidden));
    journal.report("20261005", "080000_300", &left(there));
    let whole = journal.settle();
    assert_unsaid(&whole, &WEEKEND, &names);
    let folder = journal.root().join("chronicle/20261002").join(PHONE);
    let lock = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    lock(0o000);
    let locked = fs::read_dir(&folder).is_err();
    // October 2 isn't built again, so its record still says where that was.
    solstone_core_journal_io::bump_stream_marker(journal.root(), "20261004").unwrap();
    let report = crate::reconcile_journal(journal.root.path(), &mut journal.passes).unwrap();
    let during = fs::read_to_string(document_path(journal.root(), "20261004")).unwrap();
    lock(0o755);
    assert!(locked, "run without root");
    assert!(!report.unread.is_empty());
    assert!(!names.iter().any(|name| during.contains(name)), "{during}");
    assert_eq!(journal.settle(), whole);
}

#[test]
fn an_ordinary_night_is_where_its_whole_report_says() {
    let [(here, _), (there, far)] = either_side_of_a_line();
    let mut journal = Journal::new();
    journal.report("20261002", "180000_300", &arrived(here));
    journal.settle();
    let morning = left(there).replace("2026-10-05T14:00:00Z", "2026-10-03T14:00:00Z");
    journal.report("20261003", "080000_300", &morning);
    // Read before October 2 is built again, while its record tells of an arrival.
    let read = render_day_document(&journal.day("20261003"), &PlaceStore::default());
    let kept = journal.settle();
    assert_eq!(read, kept["20261003"]);
    assert!(kept.values().all(|text| text.contains(&far)), "{kept:?}");
}
