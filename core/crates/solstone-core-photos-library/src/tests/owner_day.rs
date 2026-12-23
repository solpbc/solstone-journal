// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Paused older history follows the owner's day, not the computer's.

use super::*;
use jiff::{ZonedDateTime, civil::Date, tz::TimeZone};
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_format::photo_collection::{
    CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, DeliveryMode,
    FolderInterpretation, FolderOriginSignal, FolderPhotoCandidate, PhotoCollectionRef,
    RenditionIdentity, RenditionKind,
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

/// Accept one copy per day into custody from an Apple photo library.
fn library_photos(journal: &Path, days: &[Date]) -> Vec<PathBuf> {
    scan_start(
        journal,
        "phone",
        "Phone",
        "iphone",
        "authorized",
        days.len(),
        std_catalog(),
    )
    .unwrap();
    let rows = days
        .iter()
        .enumerate()
        .map(|(i, day)| {
            make_row(
                &format!("photo-{i}"),
                &captured(*day, 6 + i),
                &[SMART_CAPTURED_BY_ME],
            )
        })
        .collect();
    scan_batch(journal, "phone", 0, rows, None).unwrap();
    scan_finish(journal, "phone", None, None, None, None).unwrap();
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
    days.iter()
        .enumerate()
        .map(|(i, expected)| {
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
            raw_path(journal, &day, &stream, &segment, *expected)
        })
        .collect()
}

/// Accept one copy per day into custody from a watched folder.
fn folder_photos(journal: &Path, days: &[Date]) -> Vec<PathBuf> {
    let cid = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: "pictures".to_owned(),
    };
    let store = default_photo_receipt_store(journal);
    folder_scan_start(
        journal,
        cid,
        FolderScanStartRequest {
            folder_id: "pictures".to_owned(),
            scan_id: Some("scan".to_owned()),
            activate: true,
            display_name: Some("Pictures".to_owned()),
            device_name: Some("Laptop".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: days.len(),
            interpretation: Some(FolderInterpretation::Mixed),
            keep_originals: Some(false),
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    let candidates = days
        .iter()
        .enumerate()
        .map(|(i, day)| FolderPhotoCandidate {
            candidate_id: format!("photo-{i}"),
            item_id: format!("photo-{i}"),
            relative_path: format!("photo-{i}.jpg"),
            media_type: "photo".to_owned(),
            capture_time: CaptureTimeEvidence::ExactInstant {
                instant: captured(*day, 6 + i),
                recorded_offset_seconds: Some(0),
                precision: CaptureTimePrecision::Second,
                provenance: CaptureTimeProvenance::EmbeddedExif,
            },
            origin_signal: FolderOriginSignal::TrustedCameraFolder,
            file_bytes: Some(1024),
            revision: Some("first".to_owned()),
            ..FolderPhotoCandidate::default()
        })
        .collect();
    folder_scan_batch(journal, cid, "pictures", Some("scan"), 0, candidates, None).unwrap();
    folder_scan_finish(
        journal,
        cid,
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
        &collection,
        FolderConfigureRequest {
            range: Some(RangeSpec::Preset("all".to_owned())),
            ..Default::default()
        },
        store.as_ref(),
    )
    .unwrap();
    let wanted = lease_folder_wanted(journal, cid, "pictures", 10, Some(300), store.as_ref())
        .unwrap()
        .wanted;
    days.iter()
        .enumerate()
        .map(|(i, expected)| {
            let id = format!("photo-{i}");
            let revision = &wanted
                .iter()
                .find(|w| w.candidate_id == id)
                .unwrap()
                .wanted_revision;
            let coordinate = receive_collection_photo_copy(
                journal,
                &CollectionPhotoCopyRequest {
                    collection: &collection,
                    submitter_cid: cid,
                    device_name: Some("Laptop"),
                    candidate_id: &id,
                    submitter_local_id: Some(&id),
                    cloud_id: None,
                    wanted_revision: Some(revision),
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
            .coordinate;
            raw_path(
                journal,
                &coordinate.day,
                &coordinate.stream,
                &coordinate.segment,
                *expected,
            )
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
