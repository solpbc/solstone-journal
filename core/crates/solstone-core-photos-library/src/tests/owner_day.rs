// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Paused older history follows the owner's day, not the computer's.

use super::*;
use jiff::{ZonedDateTime, civil::Date, tz::TimeZone};
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_format::photo_collection::{
    CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, DeliveryMode,
    FolderInterpretation, FolderOriginSignal, FolderPhotoCandidate, PhotoCollectionRef,
    PhotoSegmentCoordinate, RenditionIdentity, RenditionKind,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

const WEST: &str = "Pacific/Pago_Pago";
const EAST: &str = "Pacific/Kiritimati";

fn today(zone: &str) -> Date {
    jiff::Timestamp::now()
        .to_zoned_datetime(TimeZone::get(zone).unwrap())
        .date()
}

/// The two zones are 25 hours apart, so they never share a date and at least one
/// disagrees with the computer running the test.
fn zone_on_another_date() -> &'static str {
    let here = ZonedDateTime::now().date();
    [WEST, EAST]
        .into_iter()
        .find(|zone| today(zone) != here)
        .unwrap()
}

fn configure(journal: &Path, zone: &str, backfill_paused: serde_json::Value) {
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        serde_json::json!({
            "identity": { "timezone": zone },
            "photos_library": { "enabled": true },
            "folder_photos": { "enabled": true },
            "processing": { "backfill_paused": backfill_paused },
        })
        .to_string(),
    )
    .unwrap();
}

fn captured(day: Date, hour: usize) -> String {
    format!("{day}T{hour:02}:00:00Z")
}

fn raw_path(journal: &Path, day: &str, stream: &str, segment: &str, expected: Date) -> PathBuf {
    assert_eq!(day, expected.strftime("%Y%m%d").to_string());
    journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join(segment)
        .join(LIBRARY_PHOTO_RAW)
}

/// Scan an Apple photo library holding one photo per capture, and choose them all.
fn scan_library(journal: &Path, captures: &[String]) {
    scan_start(
        journal,
        "phone",
        "Phone",
        "iphone",
        "authorized",
        captures.len(),
        std_catalog(),
    )
    .unwrap();
    let rows = captures
        .iter()
        .enumerate()
        .map(|(i, at)| make_row(&format!("photo-{i}"), at, &[SMART_CAPTURED_BY_ME]))
        .collect();
    scan_batch(journal, "phone", 0, rows, None).unwrap();
    scan_finish(journal, "phone", None, None, None, None).unwrap();
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
}

/// Send photo `i` from the phone, and return where it was filed.
fn send_library(journal: &Path, i: usize, _asked: Option<&str>) -> PhotoSegmentCoordinate {
    let CopyIngestOutcome::Received {
        day,
        stream,
        segment,
        ..
    } = receive_photo_copy(
        journal,
        "phone",
        &format!("photo-{i}"),
        None,
        &distinct_jpeg(i as u8 + 1),
        None,
    )
    .unwrap()
    else {
        panic!("expected custody");
    };
    PhotoSegmentCoordinate {
        day,
        stream,
        segment,
    }
}

/// Accept one copy per day into custody from an Apple photo library.
fn library_photos(journal: &Path, days: &[Date]) -> Vec<PathBuf> {
    let captures: Vec<_> = days
        .iter()
        .enumerate()
        .map(|(i, day)| captured(*day, 6 + i))
        .collect();
    scan_library(journal, &captures);
    days.iter()
        .enumerate()
        .map(|(i, expected)| {
            let at = send_library(journal, i, None);
            raw_path(journal, &at.day, &at.stream, &at.segment, *expected)
        })
        .collect()
}

const LAPTOP: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn pictures() -> PhotoCollectionRef {
    PhotoCollectionRef::Folder {
        device_cid: LAPTOP.to_owned(),
        folder_id: "pictures".to_owned(),
    }
}

/// A library kept apart from the Apple one.
fn second_library() -> PhotoCollectionRef {
    PhotoCollectionRef::Library {
        collection_id: "android-cloud-b".to_owned(),
        provider: "android_media".to_owned(),
    }
}

/// Scan a second photo library holding one photo per capture, and choose them all.
fn scan_second_library(journal: &Path, captures: &[String]) {
    let library = second_library();
    library_collection_scan_start(
        journal,
        &library,
        LAPTOP,
        "Phone",
        "android",
        "authorized",
        captures.len(),
        std_catalog(),
        true,
        None,
        None,
        None,
    )
    .unwrap();
    let rows = captures
        .iter()
        .enumerate()
        .map(|(i, at)| make_row(&format!("photo-{i}"), at, &[SMART_CAPTURED_BY_ME]))
        .collect();
    library_collection_scan_batch(journal, &library, LAPTOP, 0, rows, None, None).unwrap();
    library_collection_scan_finish(journal, &library, LAPTOP, None, None, None, None, None)
        .unwrap();
    library_collection_choose_range(journal, &library, &RangeSpec::Preset("all".into())).unwrap();
}

/// Scan a watched folder holding one photo per capture, and choose them all.
fn scan_folder(journal: &Path, captures: &[String], recorded_offset_seconds: Option<i32>) {
    let store = default_photo_receipt_store(journal);
    folder_scan_start(
        journal,
        LAPTOP,
        FolderScanStartRequest {
            folder_id: "pictures".to_owned(),
            scan_id: Some("scan".to_owned()),
            activate: true,
            display_name: Some("Pictures".to_owned()),
            device_name: Some("Laptop".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: captures.len(),
            interpretation: Some(FolderInterpretation::Mixed),
            keep_originals: Some(false),
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    let candidates = captures
        .iter()
        .enumerate()
        .map(|(i, at)| FolderPhotoCandidate {
            candidate_id: format!("photo-{i}"),
            item_id: format!("photo-{i}"),
            relative_path: format!("photo-{i}.jpg"),
            media_type: "photo".to_owned(),
            capture_time: CaptureTimeEvidence::ExactInstant {
                instant: at.clone(),
                recorded_offset_seconds,
                precision: CaptureTimePrecision::Second,
                provenance: CaptureTimeProvenance::EmbeddedExif,
            },
            origin_signal: FolderOriginSignal::TrustedCameraFolder,
            file_bytes: Some(1024),
            revision: Some("first".to_owned()),
            ..FolderPhotoCandidate::default()
        })
        .collect();
    folder_scan_batch(
        journal,
        LAPTOP,
        "pictures",
        Some("scan"),
        0,
        candidates,
        None,
    )
    .unwrap();
    folder_scan_finish(
        journal,
        LAPTOP,
        "pictures",
        Some("scan"),
        None,
        None,
        Some("authorized"),
        Some(0),
        None,
        store.as_ref(),
    )
    .unwrap();
    folder_configure(
        journal,
        &pictures(),
        FolderConfigureRequest {
            range: Some(RangeSpec::Preset("all".to_owned())),
            ..Default::default()
        },
        store.as_ref(),
    )
    .unwrap();
}

/// A photo the journal asked for: its id and the revision its sender echoes.
type Asked = (String, Option<String>);

/// Ask the laptop for up to `limit` photos.
fn ask_folder(journal: &Path, limit: usize) -> Vec<Asked> {
    let store = default_photo_receipt_store(journal);
    lease_folder_wanted(
        journal,
        LAPTOP,
        "pictures",
        limit,
        Some(300),
        store.as_ref(),
    )
    .unwrap()
    .wanted
    .into_iter()
    .map(|w| (w.candidate_id, Some(w.wanted_revision)))
    .collect()
}

fn send_folder(journal: &Path, i: usize, asked: Option<&str>) -> PhotoSegmentCoordinate {
    send_collection(journal, &pictures(), i, asked)
}

/// Send photo `i` from the laptop, and return where it was filed.
fn send_collection(
    journal: &Path,
    collection: &PhotoCollectionRef,
    i: usize,
    asked: Option<&str>,
) -> PhotoSegmentCoordinate {
    let id = format!("photo-{i}");
    let store = default_photo_receipt_store(journal);
    receive_collection_photo_copy(
        journal,
        &CollectionPhotoCopyRequest {
            collection,
            submitter_cid: LAPTOP,
            device_name: Some("Laptop"),
            candidate_id: &id,
            submitter_local_id: Some(&id),
            cloud_id: None,
            wanted_revision: asked,
            delivery_mode: DeliveryMode::Preview512,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &distinct_jpeg(i as u8 + 1),
            submitted_filename: LIBRARY_PHOTO_RAW,
            overrides: None,
            owner_zone: None,
            now_ms: None,
        },
        store.as_ref(),
    )
    .unwrap()
    .coordinate
}

/// Accept one copy per day into custody from a watched folder.
fn folder_photos(journal: &Path, days: &[Date]) -> Vec<PathBuf> {
    let captures: Vec<_> = days
        .iter()
        .enumerate()
        .map(|(i, day)| captured(*day, 6 + i))
        .collect();
    scan_folder(journal, &captures, Some(0));
    let asked = ask_folder(journal, 10);
    days.iter()
        .enumerate()
        .map(|(i, expected)| {
            let id = format!("photo-{i}");
            let (_, revision) = asked.iter().find(|(asked, _)| *asked == id).unwrap();
            let at = send_folder(journal, i, revision.as_deref());
            raw_path(journal, &at.day, &at.stream, &at.segment, *expected)
        })
        .collect()
}

/// A detector whose encoder comes from another journal, so this one has no
/// people and each photo in a batch finishes before the next is read.
fn detector_without_people() -> StubDetector {
    let elsewhere = tempfile::tempdir().unwrap();
    StubDetector {
        encoder: seed_meeting_person(elsewhere.path(), "person", "Person", 1),
        faces: vec![],
    }
}

#[test]
fn paused_history_holds_only_days_that_are_over_for_the_owner() {
    let detector = detector_without_people();
    for accept in [library_photos, folder_photos] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        configure(journal, "UTC", false.into());
        let zone = zone_on_another_date();
        let day = today(zone);
        let photos = accept(
            journal,
            &[day.yesterday().unwrap(), day, day.tomorrow().unwrap()],
        );
        let read = |photo: &Path| {
            process_raw_photo_with(journal, photo, &SeqWire::new(vec![]), &detector, &|| false)
                .unwrap()
        };

        configure(journal, zone, true.into());
        assert!(!read(&photos[0]), "yesterday waits");
        assert!(photos[0].is_file());
        assert!(read(&photos[1]), "today is not history");
        assert!(read(&photos[2]), "a later date is not history");

        configure(journal, zone, false.into());
        assert!(read(&photos[0]), "yesterday finishes once history resumes");
    }
}

#[test]
fn an_unreadable_pause_setting_holds_nothing_in_the_reader() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    configure(journal, "UTC", false.into());
    let yesterday = today(WEST).yesterday().unwrap();
    let photos = library_photos(journal, &[yesterday]);
    configure(journal, WEST, "unreadable".into());
    assert_eq!(
        process_raw_photo_with(
            journal,
            &photos[0],
            &SeqWire::new(vec![]),
            &detector_without_people(),
            &|| false,
        ),
        Ok(true)
    );
}

#[test]
fn the_owners_midnight_during_a_batch_holds_the_photos_still_to_finish() {
    /// Moves the owner's date on while the second photo is being read.
    struct Midnight<'a> {
        journal: &'a Path,
        reads: AtomicUsize,
    }
    impl WireClient for Midnight<'_> {
        fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            if self.reads.fetch_add(1, Ordering::SeqCst) == 1 {
                configure(self.journal, EAST, true.into());
            }
            SeqWire::new(vec![]).execute(request)
        }
    }

    let detector = detector_without_people();
    for accept in [library_photos, folder_photos] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        configure(journal, "UTC", false.into());
        let day = today(WEST);
        let photos = accept(journal, &[day, day]);
        configure(journal, WEST, true.into());
        let wire = Midnight {
            journal,
            reads: AtomicUsize::new(0),
        };
        assert_eq!(
            process_raw_photo_batch_with(journal, &photos, &wire, &detector, &|| false),
            [Ok(true), Ok(false)]
        );
        assert!(photos[1].is_file());

        configure(journal, EAST, false.into());
        assert_eq!(
            process_raw_photo_with(
                journal,
                &photos[1],
                &SeqWire::new(vec![]),
                &detector,
                &|| false
            ),
            Ok(true)
        );
    }
}

/// A photo source whose captures carry no place and no recorded offset.
struct Source {
    scan: fn(&Path, &[String]),
    ask: fn(&Path, usize) -> Vec<Asked>,
    send: fn(&Path, usize, Option<&str>) -> PhotoSegmentCoordinate,
}

const SOURCES: [Source; 3] = [
    Source {
        scan: scan_library,
        ask: |journal, limit| {
            lease_wanted(journal, "phone", limit, None)
                .unwrap()
                .wanted
                .into_iter()
                .map(|w| (w.asset_id, None))
                .collect()
        },
        send: send_library,
    },
    Source {
        scan: scan_second_library,
        ask: |journal, limit| {
            let store = default_photo_receipt_store(journal);
            lease_library_collection_wanted(
                journal,
                &second_library(),
                LAPTOP,
                limit,
                store.as_ref(),
            )
            .unwrap()
            .wanted
            .into_iter()
            .map(|w| (w.asset_id, None))
            .collect()
        },
        send: |journal, i, asked| send_collection(journal, &second_library(), i, asked),
    },
    Source {
        scan: |journal, captures| scan_folder(journal, captures, None),
        ask: ask_folder,
        send: send_folder,
    },
];

/// 8:30 in the evening in Denver, when it is already the next day in UTC.
fn evenings(count: i8) -> Vec<String> {
    (20..20 + count)
        .map(|day| format!("2026-11-{day}T03:30:00Z"))
        .collect()
}

#[test]
fn an_evening_photo_with_no_place_lands_on_the_owners_day() {
    // Not every computer's zone list still has the second name.
    for zone in ["America/Denver", "US/Mountain"] {
        for source in SOURCES {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path();
            configure(journal, zone, false.into());
            (source.scan)(journal, &evenings(1));
            let asked = (source.ask)(journal, 1);
            let at = (source.send)(journal, 0, asked[0].1.as_deref());
            assert_eq!(at.day, "20261119", "{zone}");
            assert!(at.segment.starts_with("203000_"), "{at:?}");
        }
    }
}

#[test]
fn an_undated_photo_chosen_before_the_owners_day_was_known_takes_their_zone() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    configure(journal, "UTC", false.into());
    scan_library(journal, &[String::new()]);
    let chosen = |journal: &Path| {
        crate::holding::lookup_asset_for_copy(journal, "photo-0")
            .unwrap()
            .unwrap()
    };
    assert_eq!(chosen(journal).timezone.as_deref(), Some("UTC"));
    configure(journal, "America/Denver", false.into());
    let photo = chosen(journal);
    assert_eq!(photo.timezone.as_deref(), Some("America/Denver"));
    assert_eq!(photo.local_iso, None);
}

#[test]
fn a_photo_that_recorded_its_own_offset_keeps_that_day() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    configure(journal, "America/Denver", false.into());
    scan_folder(journal, &evenings(1), Some(0));
    let asked = ask_folder(journal, 1);
    let at = send_folder(journal, 0, asked[0].1.as_deref());
    assert_eq!(at.day, "20261120");
    assert!(at.segment.starts_with("033000_"), "{at:?}");
}

#[test]
fn photos_chosen_before_the_owners_day_was_known_arrive_once_and_land_on_it() {
    // A computer on UTC names its zone the second way.
    for (source, before) in SOURCES.iter().flat_map(|s| [(s, "UTC"), (s, "Etc/UTC")]) {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        configure(journal, before, false.into());
        (source.scan)(journal, &evenings(3));
        let asked = (source.ask)(journal, 2);
        assert_eq!(asked.len(), 2);
        let index = |id: &str| id.strip_prefix("photo-").unwrap().parse::<usize>().unwrap();
        let filed = (source.send)(journal, index(&asked[0].0), asked[0].1.as_deref());
        assert_eq!(filed.day, format!("202611{}", 20 + index(&asked[0].0)));
        configure(journal, "America/Denver", false.into());

        // One was already asked for and one wasn't. Both come once.
        let send = |(id, revision): &Asked| {
            let at = (source.send)(journal, index(id), revision.as_deref());
            assert_eq!(at.day, format!("202611{}", 19 + index(id)));
            assert!(at.segment.starts_with("203000_"), "{at:?}");
        };
        send(&asked[1]);
        let rest = (source.ask)(journal, 10);
        assert_eq!(rest.len(), 1, "{rest:?}");
        assert!(asked.iter().all(|(id, _)| *id != rest[0].0));
        send(&rest[0]);
        assert!((source.ask)(journal, 10).is_empty());

        // What was already filed stays where it was.
        assert!(
            journal
                .join("chronicle")
                .join(&filed.day)
                .join(&filed.stream)
                .join(&filed.segment)
                .join(LIBRARY_PHOTO_RAW)
                .is_file()
        );
    }
}
