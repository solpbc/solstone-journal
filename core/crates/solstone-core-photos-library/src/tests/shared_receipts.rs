// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end integration tests for shared photo receipts, originals,
//! collection Sense isolation, direct image import attachment, and
//! cross-source trash/recovery/fail-closed erase suppression.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{ColorType, DynamicImage, ImageBuffer, ImageEncoder, ImageFormat, Rgb};
use sha2::{Digest, Sha256};
use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT};
use solstone_core_format::photo_collection::{
    DeliveryMode, IdentityResolutionState, ORIGINAL_MAX_BYTES, PhotoCollectionRef,
    RenditionIdentity, RenditionKind,
};
use solstone_core_generate::{ClientError, GenerateRequest, GenerateResponse};
use solstone_core_import::import_trash::{Imports, import_things, kept_originals};
use solstone_core_import::made_from::MadeFromIt;
use solstone_core_import::publish::NativePublicationOperations;
use solstone_core_import::segment_trash::{listing as segment_trash_listing, trash_segment};
use solstone_core_import::trash_kinds::with_kinds;
use solstone_core_import_sources::image::{
    ImageImportOptions, ImageImportResult, WireClient, attach_direct_import_to_existing_photo,
    find_matching_live_photo_for_direct_import, import_image, install_and_publish_image,
    prepare_manual_image,
};
use solstone_core_import_sources::photo_faces::{
    DetectedPhotoFaces, PhotoFaceBatchResult, PhotoFaceDetector, PhotoFaceError,
};
use solstone_core_indexer_store::RetentionIndex;
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_segment::photo_observation::{
    PhotoObservationResolution, PhotoObservationState, PhotoTimeProvenance, read_photo_observation,
    resolve_photo_observation, write_photo_observation,
};
use solstone_core_segment::photo_receipt::{JournalPhotoReceiptStore, ReceiptAliasKey};
use solstone_core_segment::{PHOTOS_SOURCE, owner_deletion_state};

use super::*;
use crate::raw::{AFTER_COLLECTION_PUBLISH, CustodyMode, custody_present};

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn surface() -> Surface {
    Surface::Web {
        page: Page::Transcripts,
    }
}

fn trash_one_segment(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> solstone_core_trash::Item {
    let index = RetentionIndex::new(journal);
    let made = MadeFromIt::new();
    let rel = format!("chronicle/{day}/{stream}/{segment}");
    let (item, _) = trash_segment(
        journal,
        &index,
        &made,
        Unit::Segment {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: segment.to_owned(),
        },
        rel,
        Action::SegmentDelete,
        surface(),
    )
    .unwrap();
    item
}

fn direct_import_with_fallback(
    path: &Path,
    journal: &Path,
    import_id: &str,
    wire: &dyn WireClient,
) -> ImageImportResult {
    if let Some(attachment) =
        find_matching_live_photo_for_direct_import(journal, path, &ImageImportOptions::default())
            .unwrap()
        && let Some(attached) =
            attach_direct_import_to_existing_photo(&attachment, journal, import_id, None).unwrap()
    {
        return attached;
    }
    let zone = jiff::tz::TimeZone::UTC;
    let prepared = prepare_manual_image(path, wire, &zone, None, Some(import_id)).unwrap();
    install_and_publish_image(
        &prepared,
        journal,
        import_id,
        &NativePublicationOperations,
        None,
    )
    .unwrap()
}

fn trash_one_import(journal: &Path, import_id: &str) -> solstone_core_trash::Item {
    let index = RetentionIndex::new(journal);
    let made = MadeFromIt::new();
    let imports = Imports::new(&index, &made);
    imports
        .trash(journal, import_id, Action::ImportDelete, surface())
        .unwrap()
}

/// Build an EXIF-rotated (`Orientation = 6`, 90° CW) JPEG with raw dimensions `64x40`
/// (upright `40x64`) and EXIF `DateTimeOriginal = "2020:01:02 03:04:05"`.
fn exif_rotated_jpeg(seed: u8) -> Vec<u8> {
    let pixels = ImageBuffer::from_fn(64, 40, |x, y| {
        Rgb([
            (x as u8).wrapping_mul(3).wrapping_add(seed),
            (y as u8).wrapping_mul(5).wrapping_add(seed.wrapping_mul(7)),
            ((x + y) as u8).wrapping_mul(2).wrapping_add(seed),
        ])
    });
    let mut encoded = Vec::new();
    JpegEncoder::new_with_quality(&mut encoded, 90)
        .encode_image(&DynamicImage::ImageRgb8(pixels))
        .unwrap();
    assert_eq!(&encoded[..2], [0xff, 0xd8]);

    let dt = b"2020:01:02 03:04:05\0";
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"II");
    tiff.extend_from_slice(&42u16.to_le_bytes());
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&0x0112u16.to_le_bytes());
    tiff.extend_from_slice(&3u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&6u16.to_le_bytes());
    tiff.extend_from_slice(&0u16.to_le_bytes());
    tiff.extend_from_slice(&0x8769u16.to_le_bytes());
    tiff.extend_from_slice(&4u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&38u32.to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(tiff.len(), 38);
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x9003u16.to_le_bytes());
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&(dt.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&56u32.to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(tiff.len(), 56);
    tiff.extend_from_slice(dt);

    let mut payload = b"Exif\0\0".to_vec();
    payload.extend_from_slice(&tiff);
    let len = u16::try_from(payload.len() + 2).unwrap();
    let mut out = vec![0xff, 0xd8, 0xff, 0xe1];
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(&payload);
    out.extend_from_slice(&encoded[2..]);
    out
}

fn distinct_png(width: u32, height: u32, seed: u8) -> Vec<u8> {
    let pixels = ImageBuffer::from_fn(width, height, |x, y| {
        Rgb([
            (x as u8).wrapping_mul(4).wrapping_add(seed),
            (y as u8).wrapping_mul(6).wrapping_add(seed),
            seed.wrapping_mul(29).wrapping_add(11),
        ])
    });
    let mut out = Vec::new();
    PngEncoder::new(&mut out)
        .write_image(pixels.as_raw(), width, height, ColorType::Rgb8.into())
        .unwrap();
    out
}

fn folder_collection(cid: &str, id: &str) -> PhotoCollectionRef {
    PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: id.to_owned(),
    }
}

fn folder_item_alias(cid: &str, folder_id: &str, item_id: &str) -> ReceiptAliasKey {
    ReceiptAliasKey::FolderItem {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
        item_id: item_id.to_owned(),
    }
}

fn scoped_library_collection(id: &str) -> PhotoCollectionRef {
    PhotoCollectionRef::Library {
        collection_id: id.to_owned(),
        provider: "custom_lib".to_owned(),
    }
}

fn sample_metadata(captured_at: &str) -> CollectionPhotoMetadata {
    CollectionPhotoMetadata {
        captured_at: Some(captured_at.to_owned()),
        local_iso: Some(captured_at.to_owned()),
        timezone: Some("UTC".to_owned()),
        time_provenance: Some(PhotoTimeProvenance::Exif),
        caption: None,
        original_filename: Some("trail_photo.jpg".to_owned()),
        camera: Some("SolCam".to_owned()),
        latitude: None,
        longitude: None,
        horizontal_accuracy_m: None,
    }
}

struct CountingWire {
    calls: AtomicUsize,
    body: String,
}

impl CountingWire {
    fn kept() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            body: r#"{"description":"A sunny trail photo.","visible_text":null,"belonging_class":"lived_moment"}"#.to_owned(),
        }
    }

    fn noise() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            body: r#"{"description":"Blurry pocket shot.","visible_text":null,"belonging_class":"noise_or_accidental"}"#.to_owned(),
        }
    }

    fn count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl WireClient for CountingWire {
    fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(generated(&self.body))
    }
}

struct RecordingBatchDetector {
    encoder: Encoder,
    seen_batch_paths: Mutex<Vec<PathBuf>>,
    single_calls: AtomicUsize,
}

impl PhotoFaceDetector for RecordingBatchDetector {
    fn detect_photo(
        &self,
        path: &Path,
        _journal: Option<&Path>,
        _with_crops: bool,
    ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
        self.single_calls.fetch_add(1, Ordering::SeqCst);
        let img = image::open(path).map_err(|e| e.to_string())?;
        Ok(DetectedPhotoFaces {
            encoder: self.encoder.clone(),
            width: img.width(),
            height: img.height(),
            faces: Vec::new(),
        })
    }

    fn detect_photos_batch(
        &self,
        paths: &[PathBuf],
        _journal: Option<&Path>,
        _with_crops: bool,
    ) -> Result<Vec<PhotoFaceBatchResult>, PhotoFaceError> {
        self.seen_batch_paths
            .lock()
            .unwrap()
            .extend(paths.iter().cloned());
        Ok(paths
            .iter()
            .map(|p| {
                let res = image::open(p)
                    .map(|img| DetectedPhotoFaces {
                        encoder: self.encoder.clone(),
                        width: img.width(),
                        height: img.height(),
                        faces: Vec::new(),
                    })
                    .map_err(|e| PhotoFaceError::from(e.to_string()));
                (p.clone(), res)
            })
            .collect())
    }
}

fn empty_detector() -> StubDetector {
    StubDetector {
        encoder: Encoder {
            id: "opencv-sface-2021dec".to_owned(),
            sha256: "test-sface-sha256".to_owned(),
            width: faceprints::WIDTH,
        },
        faces: Vec::new(),
    }
}

fn count_live_photo_segments(journal: &Path) -> usize {
    let chronicle = journal.join("chronicle");
    if !chronicle.is_dir() {
        return 0;
    }
    let mut count = 0usize;
    for day_entry in fs::read_dir(&chronicle).unwrap().flatten() {
        for stream in [PHOTOS_SOURCE, "import.image"] {
            let sdir = day_entry.path().join(stream);
            if !sdir.is_dir() {
                continue;
            }
            for seg in fs::read_dir(&sdir).unwrap().flatten() {
                let p = seg.path();
                if p.is_dir()
                    && !seg.file_name().to_string_lossy().starts_with('.')
                    && matches!(
                        owner_deletion_state(&p),
                        Ok(solstone_core_segment::OwnerDeletionState::Live)
                    )
                    && (read_photo_observation(&p).is_some()
                        || p.join(LIBRARY_PHOTO_INPUT).is_file())
                {
                    count += 1;
                }
            }
        }
    }
    count
}

#[test]
fn folder_delivery_original_exif_rotated_jpeg_and_png_without_apple_library_or_while_apple_paused()
{
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let raw_store = JournalPhotoReceiptStore::new(journal);
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        br#"{"photos_library":{"enabled":false}}"#,
    )
    .unwrap();
    assert!(
        !photos_library_enabled(journal),
        "folder-only journal has Apple Photos disabled"
    );

    let encoder = seed_meeting_person(journal, "ent-alice", "Alice", 0);

    let rotated_jpg = exif_rotated_jpeg(11);
    let png_bytes = distinct_png(48, 32, 33);
    let col = folder_collection("cid-linux", "folder-hikes");

    let out_jpg = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-linux",
            device_name: Some("Linux Box"),
            candidate_id: "cand-rot-jpg",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("rev-1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: Some("personal"),
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &rotated_jpg,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-05T15:30:00Z"),
        store.as_ref(),
    )
    .expect("receive rotated original JPEG");

    let out_png = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-linux",
            device_name: Some("Linux Box"),
            candidate_id: "cand-png",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("rev-1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: Some("personal"),
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &png_bytes,
            submitted_filename: "photo_original.png",
        },
        &sample_metadata("2026-12-05T15:31:00Z"),
        store.as_ref(),
    )
    .expect("receive original PNG");

    let (coord_jpg, rcpt_jpg) = match out_jpg {
        CollectionPhotoReceiptOutcome::Received {
            coordinate,
            receipt_id,
            ..
        } => (coordinate, receipt_id),
        other => panic!("expected Received, got {other:?}"),
    };
    let (coord_png, rcpt_png) = match out_png {
        CollectionPhotoReceiptOutcome::Received {
            coordinate,
            receipt_id,
            ..
        } => (coordinate, receipt_id),
        other => panic!("expected Received, got {other:?}"),
    };

    let dir_jpg = journal
        .join("chronicle")
        .join(&coord_jpg.day)
        .join(PHOTOS_SOURCE)
        .join(&coord_jpg.segment);
    let dir_png = journal
        .join("chronicle")
        .join(&coord_png.day)
        .join(PHOTOS_SOURCE)
        .join(&coord_png.segment);

    let rec_jpg = PhotoReceipt::from(
        raw_store
            .lookup_raw_alias(&folder_item_alias(
                "cid-linux",
                "folder-hikes",
                "cand-rot-jpg",
            ))
            .unwrap()
            .unwrap(),
    );
    let rec_png = PhotoReceipt::from(
        raw_store
            .lookup_raw_alias(&folder_item_alias("cid-linux", "folder-hikes", "cand-png"))
            .unwrap()
            .unwrap(),
    );
    assert_eq!(rec_jpg.receipt_id.as_deref(), Some(rcpt_jpg.as_str()));
    assert_eq!(rec_png.receipt_id.as_deref(), Some(rcpt_png.as_str()));
    assert!(custody_present(journal, &rec_jpg, CustodyMode::VerifyStrict).unwrap());
    assert!(custody_present(journal, &rec_png, CustodyMode::VerifyStrict).unwrap());

    let preview_bytes = fs::read(dir_jpg.join(LIBRARY_PHOTO_RAW)).unwrap();
    assert!(!preview_bytes.windows(6).any(|w| w == b"Exif\0\0"));
    let preview_img =
        image::load_from_memory_with_format(&preview_bytes, ImageFormat::Jpeg).unwrap();
    assert_eq!((preview_img.width(), preview_img.height()), (40, 64));
    assert_eq!(
        fs::read(dir_jpg.join("library_photo_original.jpg")).unwrap(),
        rotated_jpg
    );
    assert_eq!(
        fs::read(dir_png.join("library_photo_original.png")).unwrap(),
        png_bytes
    );

    // Pause Apple Photos Library to prove collection Sense stays fully isolated!
    let _ = set_paused(journal, true);

    let batch_detector = RecordingBatchDetector {
        encoder,
        seen_batch_paths: Mutex::new(Vec::new()),
        single_calls: AtomicUsize::new(0),
    };
    let wire = CountingWire::kept();
    let batch_results = process_raw_photo_batch_with(
        journal,
        &[
            dir_jpg.join(LIBRARY_PHOTO_RAW),
            dir_png.join(LIBRARY_PHOTO_RAW),
        ],
        &wire,
        &batch_detector,
        &|| false,
    );
    assert_eq!(batch_results.len(), 2);
    assert!(batch_results[0].as_ref().copied().unwrap());
    assert!(batch_results[1].as_ref().copied().unwrap());

    let seen = batch_detector.seen_batch_paths.lock().unwrap().clone();
    assert_eq!(seen.len(), 2);
    assert!(
        seen.iter()
            .any(|p| p.ends_with("library_photo_original.jpg"))
    );
    assert!(
        seen.iter()
            .any(|p| p.ends_with("library_photo_original.png"))
    );
    assert_eq!(batch_detector.single_calls.load(Ordering::SeqCst), 0);

    assert_eq!(fs::read(dir_jpg.join("original.jpg")).unwrap(), rotated_jpg);
    assert_eq!(fs::read(dir_png.join("original.png")).unwrap(), png_bytes);
    assert!(!dir_jpg.join("library_photo_original.jpg").exists());
    assert!(!dir_png.join("library_photo_original.png").exists());
    assert!(!dir_jpg.join(LIBRARY_PHOTO_INPUT).exists());
    assert!(!dir_png.join(LIBRARY_PHOTO_INPUT).exists());
    assert!(custody_present(journal, &rec_jpg, CustodyMode::VerifyStrict).unwrap());
    assert!(custody_present(journal, &rec_png, CustodyMode::VerifyStrict).unwrap());

    let obs_jpg = read_photo_observation(&dir_jpg).expect("obs jpg");
    assert_eq!(obs_jpg.width, Some(64));
    assert_eq!(obs_jpg.height, Some(40));
    assert_eq!(obs_jpg.source.artifact_selector, "original.jpg");
    assert_eq!(obs_jpg.source.asset_id, None);
    assert!(
        obs_jpg
            .time
            .captured_at
            .as_deref()
            .is_some_and(|s| s.starts_with("2026-12-05T15:30:00")),
        "collection-resolved capture time must win over EXIF 2020: {:?}",
        obs_jpg.time.captured_at
    );
    assert_eq!(obs_jpg.time.provenance, PhotoTimeProvenance::Exif);
    let meta_jpg: serde_json::Value =
        serde_json::from_slice(&fs::read(dir_jpg.join("image_meta.json")).unwrap()).unwrap();
    assert!(meta_jpg.get("asset_id").is_none());
    assert!(
        meta_jpg
            .get("collection_hash")
            .and_then(|v| v.as_str())
            .is_some()
    );

    let obs_png = read_photo_observation(&dir_png).expect("obs png");
    assert_eq!(obs_png.source.artifact_selector, "original.png");
    assert_eq!(obs_png.width, Some(48));
    assert_eq!(obs_png.height, Some(32));

    // Retry/repair of a retryable collection photo succeeds while Apple Photos is paused!
    let mut retry_obs = obs_png.clone();
    retry_obs.state = PhotoObservationState::TransientFailure;
    retry_obs.retry_count = 1;
    write_photo_observation(&dir_png, &retry_obs).unwrap();
    let mut res_val: serde_json::Value =
        serde_json::from_slice(&fs::read(dir_png.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
    res_val["retry_after"] = serde_json::json!(1);
    fs::write(
        dir_png.join(LIBRARY_PHOTO_RESULT),
        serde_json::to_vec(&res_val).unwrap(),
    )
    .unwrap();
    let repaired = process_raw_photo_with(
        journal,
        &dir_png.join(LIBRARY_PHOTO_RAW),
        &wire,
        &empty_detector(),
        &|| false,
    )
    .expect("repair collection photo while Apple paused");
    assert!(repaired);
    let repaired_obs = read_photo_observation(&dir_png).unwrap();
    assert_eq!(repaired_obs.state, PhotoObservationState::Ready);
    let after_res: serde_json::Value =
        serde_json::from_slice(&fs::read(dir_png.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
    assert_eq!(
        after_res["artifact_selector"].as_str(),
        Some("original.png")
    );
}

#[test]
fn collection_cancel_and_left_out_unlink_originals_and_do_not_suppress_other_sources() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let col_a = folder_collection("cid-a", "folder-a");
    let col_b = folder_collection("cid-b", "folder-b");

    let img1 = distinct_jpeg(41);
    let out1 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: Some("Box A"),
            candidate_id: "c1",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img1,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T10:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let (coord1, rcpt1) = match out1 {
        CollectionPhotoReceiptOutcome::Received {
            coordinate,
            receipt_id,
            ..
        } => (coordinate, receipt_id),
        other => panic!("expected Received, got {other:?}"),
    };
    let dir1 = journal
        .join("chronicle")
        .join(&coord1.day)
        .join(PHOTOS_SOURCE)
        .join(&coord1.segment);
    assert!(dir1.join("library_photo_original.jpg").is_file());

    cancel_collection_revision(
        journal,
        &coord1,
        &rcpt1,
        &folder_item_alias("cid-a", "folder-a", "c1"),
        "source_off",
    )
    .unwrap();
    assert!(!dir1.join("library_photo_original.jpg").exists());
    assert!(!dir1.join(LIBRARY_PHOTO_RAW).exists());
    assert!(!dir1.join(LIBRARY_PHOTO_INPUT).exists());

    let out1_b = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_b,
            submitter_cid: "cid-b",
            device_name: Some("Box B"),
            candidate_id: "c1-b",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img1,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T10:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        out1_b,
        CollectionPhotoReceiptOutcome::Received { .. }
    ));

    let img2 = distinct_jpeg(42);
    let out2 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: Some("Box A"),
            candidate_id: "c2",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img2,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T10:05:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let coord2 = match out2 {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir2 = journal
        .join("chronicle")
        .join(&coord2.day)
        .join(PHOTOS_SOURCE)
        .join(&coord2.segment);
    let noise_wire = CountingWire::noise();
    assert!(
        process_raw_photo_with(
            journal,
            &dir2.join(LIBRARY_PHOTO_RAW),
            &noise_wire,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );
    assert!(!dir2.join("library_photo_original.jpg").exists());
    assert!(!dir2.join("original.jpg").exists());

    let out2_b = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_b,
            submitter_cid: "cid-b",
            device_name: Some("Box B"),
            candidate_id: "c2-b",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img2,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T10:05:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        out2_b,
        CollectionPhotoReceiptOutcome::Received { .. }
    ));
}

#[test]
fn two_edits_stay_distinct_and_provider_transformed_never_joins_or_suppresses() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let raw_store = JournalPhotoReceiptStore::new(journal);
    let col_a = folder_collection("cid-a", "folder-edits-a");
    let col_b = folder_collection("cid-b", "folder-edits-b");
    let parent_sha = sha256_hex(&distinct_jpeg(99));

    let edit1_bytes = distinct_jpeg(51);
    let edit2_bytes = distinct_jpeg(52);
    let out_e1 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: None,
            candidate_id: "edit-crop-1",
            submitter_local_id: Some("same-file"),
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Edited,
                revision: Some("rev-crop".to_owned()),
                edit_id: Some("edit-crop-1".to_owned()),
                parent_original_sha256: Some(parent_sha.clone()),
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &edit1_bytes,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T11:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let out_e2 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: None,
            candidate_id: "edit-bw-2",
            submitter_local_id: Some("same-file"),
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Edited,
                revision: Some("rev-bw".to_owned()),
                edit_id: Some("edit-bw-2".to_owned()),
                parent_original_sha256: Some(parent_sha.clone()),
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &edit2_bytes,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T11:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let c_e1 = match out_e1 {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received for edit1, got {other:?}"),
    };
    let c_e2 = match out_e2 {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received for edit2, got {other:?}"),
    };
    assert_ne!(
        c_e1, c_e2,
        "two edits sharing submitter_local_id=\"same-file\" must stay distinct"
    );

    // Replaying each edit must idempotently match its own coordinate.
    let replay_e1 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: None,
            candidate_id: "edit-crop-1",
            submitter_local_id: Some("same-file"),
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Edited,
                revision: Some("rev-crop".to_owned()),
                edit_id: Some("edit-crop-1".to_owned()),
                parent_original_sha256: Some(parent_sha.clone()),
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &edit1_bytes,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T11:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        replay_e1,
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } if coordinate == c_e1
    ));
    let replay_e2 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: None,
            candidate_id: "edit-bw-2",
            submitter_local_id: Some("same-file"),
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Edited,
                revision: Some("rev-bw".to_owned()),
                edit_id: Some("edit-bw-2".to_owned()),
                parent_original_sha256: Some(parent_sha),
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &edit2_bytes,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T11:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        replay_e2,
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } if coordinate == c_e2
    ));

    let wire = CountingWire::kept();
    for c in [&c_e1, &c_e2] {
        let dir = journal
            .join("chronicle")
            .join(&c.day)
            .join(PHOTOS_SOURCE)
            .join(&c.segment);
        assert!(
            process_raw_photo_with(
                journal,
                &dir.join(LIBRARY_PHOTO_RAW),
                &wire,
                &empty_detector(),
                &|| false,
            )
            .unwrap()
        );
    }

    let xform_bytes = distinct_jpeg(53);
    let out_xf1 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: None,
            candidate_id: "xform-1",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::ProviderTransformed,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: Some("provider_export".to_owned()),
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &xform_bytes,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T11:10:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let c_xf1 = match out_xf1 {
        CollectionPhotoReceiptOutcome::Received {
            coordinate,
            digests,
            ..
        } => {
            assert_eq!(
                digests.resolution_state,
                IdentityResolutionState::UnresolvedTransformedPayload
            );
            assert!(digests.original.is_none());
            coordinate
        }
        other => panic!("expected Received for provider_transformed, got {other:?}"),
    };
    let dir_xf1 = journal
        .join("chronicle")
        .join(&c_xf1.day)
        .join(PHOTOS_SOURCE)
        .join(&c_xf1.segment);
    assert!(
        process_raw_photo_with(
            journal,
            &dir_xf1.join(LIBRARY_PHOTO_RAW),
            &wire,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );
    let rec_xf1 = PhotoReceipt::from(
        raw_store
            .lookup_raw_alias(&folder_item_alias("cid-a", "folder-edits-a", "xform-1"))
            .unwrap()
            .unwrap(),
    );
    assert!(custody_present(journal, &rec_xf1, CustodyMode::VerifyStrict).unwrap());

    let trash_item = trash_one_segment(journal, &c_xf1.day, PHOTOS_SOURCE, &c_xf1.segment);
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &trash_item.id, Action::Erase, surface())
    })
    .unwrap();

    let out_xf2 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_b,
            submitter_cid: "cid-b",
            device_name: None,
            candidate_id: "xform-2",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::ProviderTransformed,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: Some("provider_export".to_owned()),
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &xform_bytes,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T11:10:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        out_xf2,
        CollectionPhotoReceiptOutcome::Received { .. }
    ));
}

#[test]
fn restart_before_ack_is_idempotent_and_sense_handles_toctou_and_crash_orphan() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let col = folder_collection("cid-linux", "folder-restart");
    let img = distinct_jpeg(61);

    let req = CollectionCopyRequest {
        collection: &col,
        submitter_cid: "cid-linux",
        device_name: None,
        candidate_id: "cand-retry",
        submitter_local_id: None,
        cloud_id: None,
        wanted_revision: Some("r1"),
        delivery_mode: DeliveryMode::Original,
        rendition: RenditionIdentity {
            rendition_kind: RenditionKind::Original,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        },
        sender_original_sha256: None,
        facet: None,
        folder_event_link: None,
        conditional_face_check: false,
        bytes: &img,
        submitted_filename: "photo_original.jpg",
    };

    let first = receive_collection_photo(
        journal,
        &req,
        &sample_metadata("2026-12-06T12:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let (c1, r1, d1) = match first {
        CollectionPhotoReceiptOutcome::Received {
            coordinate,
            receipt_id,
            digests,
            ..
        } => (coordinate, receipt_id, digests),
        other => panic!("expected Received, got {other:?}"),
    };
    let retry = receive_collection_photo(
        journal,
        &req,
        &sample_metadata("2026-12-06T12:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    match retry {
        CollectionPhotoReceiptOutcome::AlreadyReceived {
            coordinate,
            receipt_id,
            digests,
            ..
        } => {
            assert_eq!(coordinate, c1);
            assert_eq!(receipt_id.as_deref(), Some(r1.as_str()));
            assert_eq!(digests, d1);
        }
        other => panic!("expected AlreadyReceived on restart retry, got {other:?}"),
    }
    assert_eq!(count_live_photo_segments(journal), 1);

    // TOCTOU barrier: Sense checks right after publish_durable_directory before receipt commit.
    let img_toctou = distinct_jpeg(62);
    let journal_arc = Arc::new(journal.to_path_buf());
    type SenseHandleSlot = Arc<Mutex<Option<std::thread::JoinHandle<Result<bool, String>>>>>;
    let sense_handle: SenseHandleSlot = Arc::new(Mutex::new(None));
    let sense_started = Arc::new(Barrier::new(2));

    let j_hook = Arc::clone(&journal_arc);
    let handle_hook = Arc::clone(&sense_handle);
    let started_hook = Arc::clone(&sense_started);
    AFTER_COLLECTION_PUBLISH.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(move |dir: &Path| {
            let raw_path = dir.join(LIBRARY_PHOTO_RAW);
            let j_thread = Arc::clone(&j_hook);
            let b_thread = Arc::clone(&started_hook);
            let h = std::thread::spawn(move || {
                b_thread.wait();
                let wire = CountingWire::kept();
                process_raw_photo_with(
                    j_thread.as_path(),
                    &raw_path,
                    &wire,
                    &empty_detector(),
                    &|| false,
                )
            });
            *handle_hook.lock().unwrap() = Some(h);
            started_hook.wait();
            std::thread::sleep(std::time::Duration::from_millis(40));
        }));
    });

    let out_toctou = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-linux",
            device_name: None,
            candidate_id: "cand-toctou",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_toctou,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T12:05:00Z"),
        store.as_ref(),
    )
    .unwrap();
    AFTER_COLLECTION_PUBLISH.with(|slot| *slot.borrow_mut() = None);
    let c_toctou = match out_toctou {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let sense_res = sense_handle
        .lock()
        .unwrap()
        .take()
        .expect("sense thread spawned")
        .join()
        .unwrap()
        .expect("sense succeeded without retiring fresh segment");
    assert!(sense_res, "Sense must keep the freshly committed photo");
    let dir_toctou = journal
        .join("chronicle")
        .join(&c_toctou.day)
        .join(PHOTOS_SOURCE)
        .join(&c_toctou.segment);
    assert!(read_photo_observation(&dir_toctou).is_some());

    // Simulated pre-receipt crash orphan: Sense cleanly retires it as CopyUnavailable.
    let img_orphan = distinct_jpeg(63);
    let out_orphan = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-linux",
            device_name: None,
            candidate_id: "cand-orphan",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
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
            bytes: &img_orphan,
            submitted_filename: "library_photo.jpg",
        },
        &sample_metadata("2026-12-06T12:10:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let c_orphan = match out_orphan {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let orphan_hash =
        folder_item_alias("cid-linux", "folder-restart", "cand-orphan").alias_key_hash();
    fs::remove_file(
        journal
            .join("config/photos/received")
            .join(&orphan_hash[..2])
            .join(format!("{orphan_hash}.json")),
    )
    .unwrap();
    let dir_orphan = journal
        .join("chronicle")
        .join(&c_orphan.day)
        .join(PHOTOS_SOURCE)
        .join(&c_orphan.segment);
    let ran = process_raw_photo_with(
        journal,
        &dir_orphan.join(LIBRARY_PHOTO_RAW),
        &NoWire,
        &empty_detector(),
        &|| false,
    )
    .unwrap();
    assert!(!ran);
    assert!(!dir_orphan.join(LIBRARY_PHOTO_INPUT).exists());
    assert!(!dir_orphan.join(LIBRARY_PHOTO_RAW).exists());
    let orphan_res: serde_json::Value =
        serde_json::from_slice(&fs::read(dir_orphan.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
    assert_eq!(orphan_res["status"].as_str(), Some("copy_unavailable"));

    // (d) Corrupting library_photo_original.jpg while leaving library_photo.jpg intact
    // fails both custody_present(VerifyStrict) and Sense verify_or_request_replacement!
    let img_corrupt = distinct_jpeg(64);
    let out_corrupt = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-linux",
            device_name: None,
            candidate_id: "cand-corrupt-orig",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_corrupt,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T12:15:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let c_corrupt = match out_corrupt {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir_corrupt = journal
        .join("chronicle")
        .join(&c_corrupt.day)
        .join(PHOTOS_SOURCE)
        .join(&c_corrupt.segment);
    let rec_corrupt = PhotoReceipt::from(
        JournalPhotoReceiptStore::new(journal)
            .lookup_raw_alias(&folder_item_alias(
                "cid-linux",
                "folder-restart",
                "cand-corrupt-orig",
            ))
            .unwrap()
            .unwrap(),
    );
    assert!(custody_present(journal, &rec_corrupt, CustodyMode::VerifyStrict).unwrap());
    fs::write(
        dir_corrupt.join("library_photo_original.jpg"),
        b"corrupted-original-bytes",
    )
    .unwrap();
    assert!(
        !matches!(
            custody_present(journal, &rec_corrupt, CustodyMode::VerifyStrict),
            Ok(true)
        ),
        "corrupted library_photo_original.jpg must fail VerifyStrict custody"
    );
    let corrupt_err = process_raw_photo_with(
        journal,
        &dir_corrupt.join(LIBRARY_PHOTO_RAW),
        &NoWire,
        &empty_detector(),
        &|| false,
    );
    assert!(
        corrupt_err.is_err(),
        "corrupted library_photo_original.jpg must fail Sense verify_or_request_replacement"
    );
    let corrupt_res: serde_json::Value =
        serde_json::from_slice(&fs::read(dir_corrupt.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
    assert_eq!(corrupt_res["status"].as_str(), Some("copy_unavailable"));
    assert!(!dir_corrupt.join("library_photo_original.jpg").exists());
}

#[test]
fn cross_collection_shared_local_id_isolation_and_invalid_original_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let raw_store = JournalPhotoReceiptStore::new(journal);

    let col = folder_collection("cid-shared", "folder-invalid");
    let fake_heic = b"\x00\x00\x00\x18ftypheic\x00\x00\x00\x00mif1heic";
    let err_heic = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-shared",
            device_name: None,
            candidate_id: "heic-1",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: fake_heic,
            submitted_filename: "photo_original.heic",
        },
        &sample_metadata("2026-12-06T13:00:00Z"),
        store.as_ref(),
    )
    .unwrap_err();
    assert!(matches!(err_heic, PhotoCopyError::Invalid(_)));

    let oversize = vec![0u8; (ORIGINAL_MAX_BYTES as usize) + 1];
    let err_big = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-shared",
            device_name: None,
            candidate_id: "big-1",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &oversize,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T13:00:00Z"),
        store.as_ref(),
    )
    .unwrap_err();
    assert!(matches!(err_big, PhotoCopyError::Invalid(_)));

    let img_folder = distinct_jpeg(71);
    let img_apple = distinct_jpeg(72);
    let apple_col = PhotoCollectionRef::default_apple_library();
    let out_f = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-shared",
            device_name: None,
            candidate_id: "SHARED-LOCAL-42",
            submitter_local_id: Some("SHARED-LOCAL-42"),
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_folder,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T13:10:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let out_a = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &apple_col,
            submitter_cid: "cid-shared",
            device_name: None,
            candidate_id: "SHARED-LOCAL-42",
            submitter_local_id: Some("SHARED-LOCAL-42"),
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_apple,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T13:10:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let cf = match out_f {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected folder Received, got {other:?}"),
    };
    let ca = match out_a {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected apple Received, got {other:?}"),
    };
    assert_ne!(cf, ca);

    let wire = CountingWire::kept();
    for c in [&cf, &ca] {
        let d = journal
            .join("chronicle")
            .join(&c.day)
            .join(PHOTOS_SOURCE)
            .join(&c.segment);
        assert!(
            process_raw_photo_with(
                journal,
                &d.join(LIBRARY_PHOTO_RAW),
                &wire,
                &empty_detector(),
                &|| false,
            )
            .unwrap()
        );
    }
    let dir_f = journal
        .join("chronicle")
        .join(&cf.day)
        .join(PHOTOS_SOURCE)
        .join(&cf.segment);
    let dir_a = journal
        .join("chronicle")
        .join(&ca.day)
        .join(PHOTOS_SOURCE)
        .join(&ca.segment);
    assert_eq!(
        read_photo_observation(&dir_f).unwrap().source.asset_id,
        None
    );
    assert_eq!(
        read_photo_observation(&dir_a)
            .unwrap()
            .source
            .asset_id
            .as_deref(),
        Some("SHARED-LOCAL-42")
    );

    let item = trash_one_segment(journal, &cf.day, PHOTOS_SOURCE, &cf.segment);
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &item.id, Action::Erase, surface())
    })
    .unwrap();
    assert!(read_photo_observation(&dir_a).is_some());
    assert!(
        !raw_store
            .lookup_raw_alias(&ReceiptAliasKey::LegacyLibraryAsset {
                local_id: "SHARED-LOCAL-42".to_owned(),
            })
            .unwrap()
            .unwrap()
            .owner_suppressed
    );
}

#[test]
fn concurrent_races_folder_library_and_direct_import_yield_single_observation() {
    // Subcase A: Folder A + Folder B + Scoped Library race concurrently on identical original.
    {
        let tmp = tempfile::tempdir().unwrap();
        let journal = Arc::new(tmp.path().to_path_buf());
        let img = Arc::new(distinct_jpeg(81));
        let barrier = Arc::new(Barrier::new(3));

        let sources = vec![
            (
                folder_collection("cid-a", "race-folder-a"),
                "cid-a",
                "cand-a",
            ),
            (
                folder_collection("cid-b", "race-folder-b"),
                "cid-b",
                "cand-b",
            ),
            (scoped_library_collection("race-lib-c"), "cid-c", "cand-c"),
        ];
        let mut handles = Vec::new();
        for (col, cid, cand) in sources {
            let j = Arc::clone(&journal);
            let bytes = Arc::clone(&img);
            let b = Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                let store = default_photo_receipt_store(j.as_path());
                b.wait();
                receive_collection_photo(
                    j.as_path(),
                    &CollectionCopyRequest {
                        collection: &col,
                        submitter_cid: cid,
                        device_name: None,
                        candidate_id: cand,
                        submitter_local_id: None,
                        cloud_id: None,
                        wanted_revision: Some("r1"),
                        delivery_mode: DeliveryMode::Original,
                        rendition: RenditionIdentity {
                            rendition_kind: RenditionKind::Original,
                            revision: None,
                            edit_id: None,
                            parent_original_sha256: None,
                            transform_reason: None,
                        },
                        sender_original_sha256: None,
                        facet: None,
                        folder_event_link: None,
                        conditional_face_check: false,
                        bytes: &bytes,
                        submitted_filename: "photo_original.jpg",
                    },
                    &sample_metadata("2026-12-06T14:00:00Z"),
                    store.as_ref(),
                )
                .unwrap()
            }));
        }

        let mut received = 0usize;
        let mut already = 0usize;
        let mut winner_coord = None;
        for h in handles {
            match h.join().unwrap() {
                CollectionPhotoReceiptOutcome::Received { coordinate, .. } => {
                    received += 1;
                    winner_coord = Some(coordinate);
                }
                CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } => {
                    already += 1;
                    if let Some(ref w) = winner_coord {
                        assert_eq!(coordinate, *w);
                    }
                }
                other => panic!("unexpected outcome: {other:?}"),
            }
        }
        assert_eq!(received, 1);
        assert_eq!(already, 2);
        assert_eq!(count_live_photo_segments(journal.as_path()), 1);

        let store = JournalPhotoReceiptStore::new(journal.as_path());
        let recs = store
            .lookup_segment_receipts(winner_coord.as_ref().unwrap())
            .unwrap();
        let orig_rec = recs
            .iter()
            .find(|r| r.verified_original_sha256() == Some(sha256_hex(&img).as_str()))
            .expect("orig shard");
        assert_eq!(orig_rec.source_refs.len(), 3);
    }

    // Subcase B: Direct Import -> Folder (Original) produces strictly 1 observation & 1 vision call.
    {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path();
        let img = distinct_jpeg(82);
        let src_path = journal.join("IMG_20261206_140500.jpg");
        fs::write(&src_path, &img).unwrap();

        let wire = CountingWire::kept();
        let imp = direct_import_with_fallback(&src_path, journal, "20261206_140500", &wire);
        assert_eq!(imp.created_segment.stream, "import.image");
        assert_eq!(wire.count(), 1);

        let store = default_photo_receipt_store(journal);
        let col = folder_collection("cid-1", "folder-after-import");
        let out = receive_collection_photo(
            journal,
            &CollectionCopyRequest {
                collection: &col,
                submitter_cid: "cid-1",
                device_name: None,
                candidate_id: "cand-after",
                submitter_local_id: None,
                cloud_id: None,
                wanted_revision: Some("r1"),
                delivery_mode: DeliveryMode::Original,
                rendition: RenditionIdentity {
                    rendition_kind: RenditionKind::Original,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                sender_original_sha256: None,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes: &img,
                submitted_filename: "photo_original.jpg",
            },
            &sample_metadata("2026-12-06T14:05:00Z"),
            store.as_ref(),
        )
        .unwrap();
        match out {
            CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } => {
                assert_eq!(coordinate.stream, "import.image");
                assert_eq!(coordinate.day, imp.created_segment.day);
                assert_eq!(coordinate.segment, imp.created_segment.segment);
            }
            other => panic!("expected AlreadyReceived linking to import.image, got {other:?}"),
        }
        assert_eq!(count_live_photo_segments(journal), 1);
        assert_eq!(wire.count(), 1);
    }

    // Subcase C: Folder (Original, pending Sense) + Direct Import attaches and prevents noise drop!
    {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path();
        let img = distinct_jpeg(83);
        let src_path = journal.join("upload_c.jpg");
        fs::write(&src_path, &img).unwrap();
        let store = default_photo_receipt_store(journal);
        let col = folder_collection("cid-1", "folder-pending-attach");

        let out = receive_collection_photo(
            journal,
            &CollectionCopyRequest {
                collection: &col,
                submitter_cid: "cid-1",
                device_name: None,
                candidate_id: "cand-pending",
                submitter_local_id: None,
                cloud_id: None,
                wanted_revision: Some("r1"),
                delivery_mode: DeliveryMode::Original,
                rendition: RenditionIdentity {
                    rendition_kind: RenditionKind::Original,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                sender_original_sha256: None,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes: &img,
                submitted_filename: "photo_original.jpg",
            },
            &sample_metadata("2026-12-06T14:10:00Z"),
            store.as_ref(),
        )
        .unwrap();
        let coord = match out {
            CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
            other => panic!("expected Received, got {other:?}"),
        };

        let imp = import_image(
            &src_path,
            journal,
            "20261206_141000",
            None,
            &NativePublicationOperations,
            &NoWire,
        )
        .unwrap();
        assert_eq!(imp.created_segment.stream, PHOTOS_SOURCE);
        assert_eq!(imp.created_segment.segment, coord.segment);

        let dir = journal
            .join("chronicle")
            .join(&coord.day)
            .join(PHOTOS_SOURCE)
            .join(&coord.segment);
        let noise_wire = CountingWire::noise();
        assert!(
            process_raw_photo_with(
                journal,
                &dir.join(LIBRARY_PHOTO_RAW),
                &noise_wire,
                &empty_detector(),
                &|| false,
            )
            .unwrap()
        );
        assert!(read_photo_observation(&dir).is_some());
        assert_eq!(count_live_photo_segments(journal), 1);
    }
}

#[test]
fn direct_import_attaches_to_live_photos_preview_with_pixel_verify_and_trash_isolation() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let raw_store = JournalPhotoReceiptStore::new(journal);
    let col = folder_collection("cid-1", "folder-preview");

    let orig_a = distinct_png(80, 60, 15);
    let orig_a_sha = sha256_hex(&orig_a);
    let decoded_a = image::load_from_memory(&orig_a).unwrap();
    let mut preview_a = Vec::new();
    JpegEncoder::new_with_quality(&mut preview_a, 85)
        .encode_image(&decoded_a)
        .unwrap();

    let orig_b = distinct_png(80, 60, 190);
    let orig_b_sha = sha256_hex(&orig_b);

    // 1. Land Photo A preview with truthful SenderReportedOriginal(sha(A)).
    let out_a = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-1",
            device_name: None,
            candidate_id: "cand-a",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Preview512,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: Some(&orig_a_sha),
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &preview_a,
            submitted_filename: "library_photo.jpg",
        },
        &sample_metadata("2026-12-06T15:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let coord_a = match out_a {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir_a = journal
        .join("chronicle")
        .join(&coord_a.day)
        .join(PHOTOS_SOURCE)
        .join(&coord_a.segment);
    let wire_sense = CountingWire::kept();
    assert!(
        process_raw_photo_with(
            journal,
            &dir_a.join(LIBRARY_PHOTO_RAW),
            &wire_sense,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );
    let obs_before = read_photo_observation(&dir_a).unwrap();
    let ref_before = obs_before.reference();

    // Direct import of Photo A attaches onto live `photos` preview with ZERO vision calls!
    let path_a = journal.join("orig_a.png");
    fs::write(&path_a, &orig_a).unwrap();
    let imp_a = import_image(
        &path_a,
        journal,
        "20261206_150100",
        None,
        &NativePublicationOperations,
        &NoWire,
    )
    .unwrap();
    assert_eq!(imp_a.created_segment.stream, PHOTOS_SOURCE);
    assert_eq!(imp_a.created_segment.day, coord_a.day);
    assert_eq!(imp_a.created_segment.segment, coord_a.segment);
    assert_eq!(
        fs::read(dir_a.join("retained_original.png")).unwrap(),
        orig_a
    );
    assert_eq!(fs::read(dir_a.join("original.jpg")).unwrap(), preview_a);

    assert!(matches!(
        resolve_photo_observation(journal, &ref_before),
        PhotoObservationResolution::Resolved(_)
    ));
    let obs_after = read_photo_observation(&dir_a).unwrap();
    assert_eq!(obs_after.source.artifact_selector, "original.jpg");
    assert_eq!(
        obs_after.source.retained_original_selector.as_deref(),
        Some("retained_original.png")
    );
    assert_eq!(
        obs_after.source.retained_original_sha256.as_deref(),
        Some(orig_a_sha.as_str())
    );
    let rec_a = PhotoReceipt::from(
        raw_store
            .lookup_raw_alias(&folder_item_alias("cid-1", "folder-preview", "cand-a"))
            .unwrap()
            .unwrap(),
    );
    assert!(custody_present(journal, &rec_a, CustodyMode::VerifyStrict).unwrap());
    assert!(custody_present(journal, &rec_a, CustodyMode::VerifyAndRebuildLedgerKeep).unwrap());

    // Even if an import record lists this `photos` segment, import_things places it in
    // `shared` (NOT `segments`), kept_originals never double-counts, segment_trash::listing
    // omits `photos` (no `needs: [imports/<id>]`), and erasing the import leaves `photos` intact!
    let imp_dir_d = journal.join("imports/20261206_150200");
    fs::create_dir_all(&imp_dir_d).unwrap();
    fs::write(
        imp_dir_d.join("import.json"),
        serde_json::to_vec(&serde_json::json!({
            "import_id": "20261206_150200",
            "source_type": "image",
            "status": "completed"
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        imp_dir_d.join("imported.json"),
        serde_json::to_vec(&serde_json::json!({
            "segments": [{"day": coord_a.day, "stream": PHOTOS_SOURCE, "segment": coord_a.segment}],
            "all_created_files": []
        }))
        .unwrap(),
    )
    .unwrap();
    let things_d = import_things(journal, "20261206_150200").expect("import_things");
    assert!(
        things_d.segments.is_empty(),
        "photos segment must not be owned by import_things.segments"
    );
    assert_eq!(things_d.shared.len(), 1);
    assert_eq!(kept_originals(journal, &things_d), 0);

    let rel_a = format!(
        "chronicle/{}/{}/{}",
        coord_a.day, PHOTOS_SOURCE, coord_a.segment
    );
    let seg_listing = segment_trash_listing(journal);
    assert!(
        !seg_listing.contains_key(&rel_a),
        "segment_trash::listing must exclude photos segments so no needs cascade forms"
    );

    // Trash the `photos` segment, then trash & erase `20261206_150200` -> trashed `photos` remains intact!
    let trashed_a = trash_one_segment(journal, &coord_a.day, PHOTOS_SOURCE, &coord_a.segment);
    assert!(trashed_a.needs.is_empty());
    let trashed_imp_d = trash_one_import(journal, "20261206_150200");
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &trashed_imp_d.id, Action::Erase, surface())
    })
    .unwrap();
    // Trashed photos segment must STILL be recoverable in Trash!
    with_kinds(journal, |kinds| {
        solstone_core_trash::attach(journal, kinds, &trashed_a.id, Action::Recover, surface())
    })
    .unwrap();
    assert!(matches!(
        owner_deletion_state(&dir_a),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ));
    assert!(
        !raw_store
            .lookup_raw_alias(&folder_item_alias("cid-1", "folder-preview", "cand-a"))
            .unwrap()
            .unwrap()
            .owner_suppressed
    );

    // 2. Negative twin: buggy sender attaches Photo B's hash onto Photo A's preview!
    let out_buggy = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-1",
            device_name: None,
            candidate_id: "cand-buggy-hash",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Preview512,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: Some(&orig_b_sha),
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &preview_a,
            submitted_filename: "library_photo.jpg",
        },
        &sample_metadata("2026-12-06T15:05:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let coord_buggy = match out_buggy {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir_buggy = journal
        .join("chronicle")
        .join(&coord_buggy.day)
        .join(PHOTOS_SOURCE)
        .join(&coord_buggy.segment);
    assert!(
        process_raw_photo_with(
            journal,
            &dir_buggy.join(LIBRARY_PHOTO_RAW),
            &wire_sense,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );

    let path_b = journal.join("IMG_20261206_150600.png");
    fs::write(&path_b, &orig_b).unwrap();
    let wire_b = CountingWire::kept();
    let imp_b = direct_import_with_fallback(&path_b, journal, "20261206_150600", &wire_b);
    assert_eq!(
        imp_b.created_segment.stream, "import.image",
        "mismatched pixel verification must NOT attach Photo B onto Photo A's preview"
    );
    assert_eq!(wire_b.count(), 1);
    assert!(!dir_buggy.join("retained_original.png").exists());
    let buggy_rec = raw_store
        .lookup_raw_alias(&folder_item_alias(
            "cid-1",
            "folder-preview",
            "cand-buggy-hash",
        ))
        .unwrap()
        .unwrap();
    assert!(
        buggy_rec.verified_original_sha256().is_none(),
        "buggy sender alias must NEVER be promoted to JournalVerifiedOriginal"
    );
}

#[test]
fn unified_trash_recover_fail_closed_erase_and_explicit_reimport_across_all_sources() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let col_a = folder_collection("cid-a", "folder-trash-a");
    let col_b = folder_collection("cid-b", "folder-trash-b");
    let col_c = folder_collection("cid-c", "folder-trash-c");
    let wire = CountingWire::kept();

    // 1. Folder A photo -> Trash -> Recover restores Live, then Trash -> Explicit Re-import -> Delayed Erase.
    let img_1 = distinct_jpeg(91);
    let out_1 = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: None,
            candidate_id: "cand-1",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_1,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T16:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let c1 = match out_1 {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir1 = journal
        .join("chronicle")
        .join(&c1.day)
        .join(PHOTOS_SOURCE)
        .join(&c1.segment);
    assert!(
        process_raw_photo_with(
            journal,
            &dir1.join(LIBRARY_PHOTO_RAW),
            &wire,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );

    let trashed1 = trash_one_segment(journal, &c1.day, PHOTOS_SOURCE, &c1.segment);
    let probe_trashed = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_b,
            submitter_cid: "cid-b",
            device_name: None,
            candidate_id: "cand-1b",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_1,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T16:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        probe_trashed,
        CollectionPhotoReceiptOutcome::SuppressedByOwner { .. }
    ));

    with_kinds(journal, |kinds| {
        solstone_core_trash::attach(journal, kinds, &trashed1.id, Action::Recover, surface())
    })
    .unwrap();
    let probe_recovered = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_b,
            submitter_cid: "cid-b",
            device_name: None,
            candidate_id: "cand-1b",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_1,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T16:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        probe_recovered,
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } if coordinate == c1
    ));

    let trashed1_again = trash_one_segment(journal, &c1.day, PHOTOS_SOURCE, &c1.segment);
    let reimp_path = journal.join("IMG_20261206_160500.jpg");
    fs::write(&reimp_path, &img_1).unwrap();
    let reimp = direct_import_with_fallback(&reimp_path, journal, "20261206_160500", &wire);
    assert_eq!(reimp.created_segment.stream, "import.image");

    // Delayed permanent erase of old trashed photos segment leaves new live import.image LIVE!
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &trashed1_again.id, Action::Erase, surface())
    })
    .unwrap();
    let retry_old_a = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_a,
            submitter_cid: "cid-a",
            device_name: None,
            candidate_id: "cand-1",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_1,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T16:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        retry_old_a,
        CollectionPhotoReceiptOutcome::SuppressedByOwner { .. }
    ));
    let fresh_c = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_c,
            submitter_cid: "cid-c",
            device_name: None,
            candidate_id: "cand-1c",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &img_1,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T16:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        fresh_c,
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. }
            if coordinate.stream == "import.image"
                && coordinate.segment == reimp.created_segment.segment
    ));

    // 2. Legacy inline `folder_<hash>` segment (`photo_<hash>.jpg`, zero prior receipts):
    let legacy_img = distinct_jpeg(92);
    let legacy_hash = sha256_hex(&legacy_img);
    let legacy_dir = journal.join("chronicle/20261204/folder_deadbeef0011/090000_0");
    fs::create_dir_all(&legacy_dir).unwrap();
    fs::write(
        legacy_dir.join(format!("photo_{}.jpg", &legacy_hash[..12])),
        &legacy_img,
    )
    .unwrap();
    let legacy_trashed = trash_one_segment(journal, "20261204", "folder_deadbeef0011", "090000_0");
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &legacy_trashed.id, Action::Erase, surface())
    })
    .unwrap();
    let after_legacy_erase = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_c,
            submitter_cid: "cid-c",
            device_name: None,
            candidate_id: "cand-legacy",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &legacy_img,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-04T09:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        after_legacy_erase,
        CollectionPhotoReceiptOutcome::SuppressedByOwner { .. }
    ));

    // 3. Pre-upgrade unindexed `import.image` already in Trash -> fails closed when corrupt,
    // keeps held files intact, then succeeds & suppresses once repaired!
    let pre_img = distinct_jpeg(93);
    let pre_seg = journal.join("chronicle/20261203/import.image/080000_0");
    fs::create_dir_all(&pre_seg).unwrap();
    fs::write(pre_seg.join("original.jpg"), &pre_img).unwrap();
    let imp_dir = journal.join("imports/20261203_080100");
    fs::create_dir_all(&imp_dir).unwrap();
    fs::write(
        imp_dir.join("import.json"),
        serde_json::to_vec(&serde_json::json!({
            "import_id": "20261203_080100",
            "source_type": "image",
            "status": "completed"
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        imp_dir.join("imported.json"),
        serde_json::to_vec(&serde_json::json!({
            "segments": [{"day": "20261203", "stream": "import.image", "segment": "080000_0"}],
            "all_created_files": []
        }))
        .unwrap(),
    )
    .unwrap();
    let trashed_pre = trash_one_import(journal, "20261203_080100");
    // Simulate a pre-upgrade item already in Trash with no receipt indexed yet:
    // remove the receipt written at detach time, then corrupt the ledger shard so
    // Imports::prepare_erase MUST fail closed and leave the held files intact!
    let pre_orig_hash = sha256_hex(format!("orig_sha256:{}", sha256_hex(&pre_img)).as_bytes());
    let corrupt_shard = journal
        .join("config/photos/received")
        .join(&pre_orig_hash[..2])
        .join(format!("{pre_orig_hash}.json"));
    fs::create_dir_all(corrupt_shard.parent().unwrap()).unwrap();
    fs::write(&corrupt_shard, b"{corrupt").unwrap();
    let held_orig = solstone_core_trash::held_file(
        journal,
        &trashed_pre.id,
        "chronicle/20261203/import.image/080000_0/original.jpg",
    )
    .unwrap();
    assert!(held_orig.is_file(), "held original exists in trash");
    let erase_err = with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &trashed_pre.id, Action::Erase, surface())
    });
    assert!(
        erase_err.is_err(),
        "corrupt ledger must fail closed on permanent erase"
    );
    assert!(
        held_orig.is_file(),
        "held files must remain intact when prepare_erase fails closed"
    );

    // Clear the corrupt shard (simulating pre-upgrade unindexed state), then erase:
    // Imports::prepare_erase must read held files and durably suppress rediscovery!
    fs::remove_file(&corrupt_shard).unwrap();
    let seg_coord_key = sha256_hex(b"seg:20261203\x00import.image\x00080000_0");
    let _ = fs::remove_file(
        journal
            .join("config/photos/received/idx/seg")
            .join(&seg_coord_key[..2])
            .join(format!("{seg_coord_key}.json")),
    );
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &trashed_pre.id, Action::Erase, surface())
    })
    .unwrap();
    assert!(!held_orig.exists());
    let after_pre_erase = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_c,
            submitter_cid: "cid-c",
            device_name: None,
            candidate_id: "cand-pre-imp",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &pre_img,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-03T08:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(matches!(
        after_pre_erase,
        CollectionPhotoReceiptOutcome::SuppressedByOwner { .. }
    ));
}

#[cfg(feature = "full-tests")]
#[test]
fn refused_trash_under_a_held_mutation_keeps_the_photo_live_and_unsuppressed() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let raw_store = JournalPhotoReceiptStore::new(journal);
    let col_c = folder_collection("cid-c", "folder-trash-c");
    let wire = CountingWire::kept();
    let live_img = distinct_jpeg(94);
    let out_live = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col_c,
            submitter_cid: "cid-c",
            device_name: None,
            candidate_id: "cand-live-refused",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &live_img,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T16:30:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let c_live = match out_live {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir_live = journal
        .join("chronicle")
        .join(&c_live.day)
        .join(PHOTOS_SOURCE)
        .join(&c_live.segment);
    assert!(
        process_raw_photo_with(
            journal,
            &dir_live.join(LIBRARY_PHOTO_RAW),
            &wire,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );
    // Hold SegmentMutation on dir_live so trash_chosen_photos hits SetResult::Refused!
    let refused_res = {
        let _mut_lock = solstone_core_segment::output_attempt::SegmentMutation::acquire(
            &dir_live,
            solstone_core_journal_io::locking::LockOptions::default(),
        )
        .unwrap();
        trash_chosen_photos(
            journal,
            &[TrashSegmentRef {
                day: c_live.day.clone(),
                stream: PHOTOS_SOURCE.to_owned(),
                segment: c_live.segment.clone(),
            }],
            None,
        )
        .unwrap()
    };
    assert_eq!(refused_res.moved, 0);
    assert_eq!(refused_res.failed, 1);
    assert!(matches!(
        owner_deletion_state(&dir_live),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ));
    assert!(
        !raw_store
            .lookup_raw_alias(&folder_item_alias(
                "cid-c",
                "folder-trash-c",
                "cand-live-refused"
            ))
            .unwrap()
            .unwrap()
            .owner_suppressed
    );
}

#[test]
fn fresh_eyes_regressions_filename_validation_thinking_off_attach_and_schema_v1_v2_equality() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let col = folder_collection("cid-reg", "folder-regressions");
    let preview = distinct_jpeg(95);
    let orig_png = distinct_png(64, 48, 96);

    // 1. Must-Fix #4: invalid submitted_filename values are rejected up front.
    for (mode, bad_name, bytes) in [
        (DeliveryMode::Preview512, "../evil.jpg", preview.as_slice()),
        (
            DeliveryMode::Preview512,
            "sub/library_photo.jpg",
            preview.as_slice(),
        ),
        (
            DeliveryMode::Preview512,
            "photo_original.jpg",
            preview.as_slice(),
        ),
        (
            DeliveryMode::Original,
            "photo_original.txt",
            orig_png.as_slice(),
        ),
        (
            DeliveryMode::Original,
            "evil/photo_original.png",
            orig_png.as_slice(),
        ),
        (DeliveryMode::Original, "", orig_png.as_slice()),
    ] {
        let rendition = RenditionIdentity {
            rendition_kind: match mode {
                DeliveryMode::Preview512 => RenditionKind::Preview,
                DeliveryMode::Original => RenditionKind::Original,
            },
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        };
        let err = receive_collection_photo(
            journal,
            &CollectionCopyRequest {
                collection: &col,
                submitter_cid: "cid-reg",
                device_name: None,
                candidate_id: "cand-bad-name",
                submitter_local_id: None,
                cloud_id: None,
                wanted_revision: Some("r1"),
                delivery_mode: mode,
                rendition,
                sender_original_sha256: None,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes,
                submitted_filename: bad_name,
            },
            &sample_metadata("2026-12-06T17:00:00Z"),
            store.as_ref(),
        )
        .unwrap_err();
        assert!(
            matches!(err, PhotoCopyError::Invalid(_)),
            "expected Invalid for ({mode:?}, {bad_name:?}), got {err:?}"
        );
    }

    // 2. Must-Fix #2: settled status=="kept" preview segment with due retry_after
    //    (e.g. ThinkingOff) MUST still enter Case B on direct import rather than
    //    misrouting into Case A and spawning a duplicate import.image segment.
    let orig_sha = sha256_hex(&orig_png);
    let decoded_orig = image::load_from_memory_with_format(&orig_png, ImageFormat::Png).unwrap();
    let mut preview_from_orig = Vec::new();
    JpegEncoder::new_with_quality(&mut preview_from_orig, 90)
        .encode_image(&decoded_orig)
        .unwrap();
    let out_prev = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-reg",
            device_name: None,
            candidate_id: "cand-thinking-off",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Preview512,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: Some(&orig_sha),
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &preview_from_orig,
            submitted_filename: "library_photo.jpg",
        },
        &sample_metadata("2026-12-06T17:10:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let coord_prev = match out_prev {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir_prev = journal
        .join("chronicle")
        .join(&coord_prev.day)
        .join(PHOTOS_SOURCE)
        .join(&coord_prev.segment);
    let wire = CountingWire::kept();
    assert!(
        process_raw_photo_with(
            journal,
            &dir_prev.join(LIBRARY_PHOTO_RAW),
            &wire,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );
    // Simulate a settled kept segment with a due retry_after timestamp so
    // library_photo_is_pending() is true while library_photo_is_raw_pending() is false.
    let result_path = dir_prev.join(LIBRARY_PHOTO_RESULT);
    let mut result_val: serde_json::Value =
        serde_json::from_slice(&fs::read(&result_path).unwrap()).unwrap();
    result_val["retry_after"] = serde_json::json!(1);
    fs::write(&result_path, serde_json::to_vec(&result_val).unwrap()).unwrap();
    assert!(solstone_core_segment::photo_observation::library_photo_is_pending(&dir_prev));
    assert!(!solstone_core_segment::photo_observation::library_photo_is_raw_pending(&dir_prev));

    let direct_path = tmp.path().join("thinking_off_original.png");
    fs::write(&direct_path, &orig_png).unwrap();
    let opts = ImageImportOptions {
        caption: Some("Owner note during thinking off".to_owned()),
        ..Default::default()
    };
    let found = find_matching_live_photo_for_direct_import(journal, &direct_path, &opts)
        .unwrap()
        .expect("must match settled preview with due retry_after");
    assert!(!found.target_is_pending);
    let attached =
        attach_direct_import_to_existing_photo(&found, journal, "imp-thinking-off", None)
            .unwrap()
            .expect("Case B must attach retained_original.png cleanly");
    assert_eq!(attached.created_segment.stream, PHOTOS_SOURCE);
    assert_eq!(attached.created_segment.segment, coord_prev.segment);
    assert!(dir_prev.join("retained_original.png").is_file());
    let obs_after = read_photo_observation(&dir_prev).unwrap();
    assert_eq!(
        obs_after.owner_caption.as_ref().map(|c| c.text.as_str()),
        Some("Owner note during thinking off")
    );

    // 3. Worth-Checking #5: Case A pending attach preserves owner caption in
    //    library_photo_input.json overrides so Sense carries it into observation.
    let pending_png = distinct_png(64, 48, 97);
    let out_pend = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-reg",
            device_name: None,
            candidate_id: "cand-pending-caption",
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: Some("r1"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &pending_png,
            submitted_filename: "photo_original.png",
        },
        &sample_metadata("2026-12-06T17:20:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let coord_pend = match out_pend {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received, got {other:?}"),
    };
    let dir_pend = journal
        .join("chronicle")
        .join(&coord_pend.day)
        .join(PHOTOS_SOURCE)
        .join(&coord_pend.segment);
    let pend_path = tmp.path().join("pending_caption.png");
    fs::write(&pend_path, &pending_png).unwrap();
    let pend_opts = ImageImportOptions {
        caption: Some("Caption attached while pending".to_owned()),
        ..Default::default()
    };
    let found_pend = find_matching_live_photo_for_direct_import(journal, &pend_path, &pend_opts)
        .unwrap()
        .expect("must match raw-pending original segment");
    assert!(found_pend.target_is_pending);
    let attached_pend =
        attach_direct_import_to_existing_photo(&found_pend, journal, "imp-pend-cap", None)
            .unwrap()
            .expect("Case A attach must succeed");
    assert_eq!(attached_pend.created_segment.segment, coord_pend.segment);
    // Now run Sense and confirm the caption carried through to photo_observation.json.
    assert!(
        process_raw_photo_with(
            journal,
            &dir_pend.join(LIBRARY_PHOTO_RAW),
            &wire,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );
    let obs_pend = read_photo_observation(&dir_pend).unwrap();
    assert_eq!(
        obs_pend.owner_caption.as_ref().map(|c| c.text.as_str()),
        Some("Caption attached while pending")
    );

    // 4. Must-Fix #5: schema: 1 vs schema: 2 PhotoReceipt passes same_receipt
    //    without false mismatch.
    let v1 = PhotoReceipt {
        schema: 1,
        day: coord_pend.day.clone(),
        stream: PHOTOS_SOURCE.to_owned(),
        segment: coord_pend.segment.clone(),
        received_at: "2026-12-06T17:20:00Z".to_owned(),
        receipt_id: Some("rcpt-schema".to_owned()),
        source_sha256: Some(orig_sha),
        source_bytes: Some(orig_png.len() as u64),
        owner_suppressed: false,
    };
    let mut v2 = v1.clone();
    v2.schema = 2;
    assert_ne!(v1, v2);
    assert!(v1.same_receipt(&v2));
    let mut suppressed = v2.clone();
    suppressed.owner_suppressed = true;
    assert!(!v1.same_receipt(&suppressed));
}

#[test]
fn same_local_id_edits_replay_and_prior_erase_suppression_via_raw_seam() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let col = folder_collection("cid-same", "folder-same-id");
    let wire = CountingWire::kept();

    // 1. Base original lands, settles, and is erased by owner -> later edits
    //    targeting the same submitter_local_id must return SuppressedByOwner.
    let base_bytes = distinct_jpeg(61);
    let out_base = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-same",
            device_name: None,
            candidate_id: "same-erased",
            submitter_local_id: Some("same-erased"),
            cloud_id: None,
            wanted_revision: Some("w-base"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &base_bytes,
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T12:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    let c_base = match out_base {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received for base original, got {other:?}"),
    };
    let dir_base = journal
        .join("chronicle")
        .join(&c_base.day)
        .join(PHOTOS_SOURCE)
        .join(&c_base.segment);
    assert!(
        process_raw_photo_with(
            journal,
            &dir_base.join(LIBRARY_PHOTO_RAW),
            &wire,
            &empty_detector(),
            &|| false,
        )
        .unwrap()
    );
    let trash_base = trash_one_segment(journal, &c_base.day, PHOTOS_SOURCE, &c_base.segment);
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &trash_base.id, Action::Erase, surface())
    })
    .unwrap();

    let edit_after_erase = receive_collection_photo(
        journal,
        &CollectionCopyRequest {
            collection: &col,
            submitter_cid: "cid-same",
            device_name: None,
            candidate_id: "same-erased",
            submitter_local_id: Some("same-erased"),
            cloud_id: None,
            wanted_revision: Some("w-edit"),
            delivery_mode: DeliveryMode::Original,
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Edited,
                revision: Some("rev-crop".to_owned()),
                edit_id: Some("edit-crop-1".to_owned()),
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: None,
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: &distinct_jpeg(62),
            submitted_filename: "photo_original.jpg",
        },
        &sample_metadata("2026-12-06T12:00:00Z"),
        store.as_ref(),
    )
    .unwrap();
    assert!(
        matches!(
            edit_after_erase,
            CollectionPhotoReceiptOutcome::SuppressedByOwner { .. }
        ),
        "prior erase of base FolderItem must suppress later same-ID edits, got {edit_after_erase:?}"
    );

    // 2. Live base original + two distinct edits sharing submitter_local_id="same-live":
    //    all three land at distinct coordinates, each replays to itself, and
    //    erasing edit 1 suppresses edit 1 replay without affecting edit 2.
    let live_base_bytes = distinct_jpeg(63);
    let live_e1_bytes = distinct_jpeg(64);
    let live_e2_bytes = distinct_jpeg(65);
    let send_live = |rendition: RenditionIdentity, bytes: &[u8]| {
        receive_collection_photo(
            journal,
            &CollectionCopyRequest {
                collection: &col,
                submitter_cid: "cid-same",
                device_name: None,
                candidate_id: "same-live",
                submitter_local_id: Some("same-live"),
                cloud_id: None,
                wanted_revision: Some("w-live"),
                delivery_mode: DeliveryMode::Original,
                rendition,
                sender_original_sha256: None,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes,
                submitted_filename: "photo_original.jpg",
            },
            &sample_metadata("2026-12-06T12:05:00Z"),
            store.as_ref(),
        )
        .unwrap()
    };
    let orig_rend = RenditionIdentity {
        rendition_kind: RenditionKind::Original,
        revision: None,
        edit_id: None,
        parent_original_sha256: None,
        transform_reason: None,
    };
    let e1_rend = RenditionIdentity {
        rendition_kind: RenditionKind::Edited,
        revision: Some("rev-crop".to_owned()),
        edit_id: Some("edit-crop-1".to_owned()),
        parent_original_sha256: None,
        transform_reason: None,
    };
    let e2_rend = RenditionIdentity {
        rendition_kind: RenditionKind::Edited,
        revision: Some("rev-bw".to_owned()),
        edit_id: Some("edit-bw-2".to_owned()),
        parent_original_sha256: None,
        transform_reason: None,
    };
    let c_orig = match send_live(orig_rend.clone(), &live_base_bytes) {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received for live base, got {other:?}"),
    };
    let c_e1 = match send_live(e1_rend.clone(), &live_e1_bytes) {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received for edit 1, got {other:?}"),
    };
    let c_e2 = match send_live(e2_rend.clone(), &live_e2_bytes) {
        CollectionPhotoReceiptOutcome::Received { coordinate, .. } => coordinate,
        other => panic!("expected Received for edit 2, got {other:?}"),
    };
    assert_ne!(c_orig, c_e1);
    assert_ne!(c_orig, c_e2);
    assert_ne!(c_e1, c_e2);

    // Replay each revision before settling.
    assert!(matches!(
        send_live(orig_rend, &live_base_bytes),
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } if coordinate == c_orig
    ));
    assert!(matches!(
        send_live(e1_rend.clone(), &live_e1_bytes),
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } if coordinate == c_e1
    ));
    assert!(matches!(
        send_live(e2_rend.clone(), &live_e2_bytes),
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } if coordinate == c_e2
    ));

    // Settle edit 1 & edit 2, erase edit 1, and verify edit 1 replay is suppressed
    // while edit 2 replay remains live at c_e2.
    for c in [&c_e1, &c_e2] {
        let dir = journal
            .join("chronicle")
            .join(&c.day)
            .join(PHOTOS_SOURCE)
            .join(&c.segment);
        assert!(
            process_raw_photo_with(
                journal,
                &dir.join(LIBRARY_PHOTO_RAW),
                &wire,
                &empty_detector(),
                &|| false,
            )
            .unwrap()
        );
    }
    let trash_e1 = trash_one_segment(journal, &c_e1.day, PHOTOS_SOURCE, &c_e1.segment);
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &trash_e1.id, Action::Erase, surface())
    })
    .unwrap();
    assert!(matches!(
        send_live(e1_rend, &live_e1_bytes),
        CollectionPhotoReceiptOutcome::SuppressedByOwner { .. }
    ));
    assert!(matches!(
        send_live(e2_rend, &live_e2_bytes),
        CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } if coordinate == c_e2
    ));

    // Privacy: zero raw item_id, folder_id, or device_cid strings under config/photos/received/.
    let received_root = journal.join("config/photos/received");
    for entry in walkdir(&received_root) {
        if entry.is_file() {
            let text = fs::read_to_string(&entry).unwrap_or_default();
            for forbidden in ["same-erased", "same-live", "folder-same-id", "cid-same"] {
                assert!(
                    !text.contains(forbidden),
                    "received shard {} leaked {forbidden}",
                    entry.display()
                );
            }
        }
    }
}

fn walkdir(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(root) else {
        return out;
    };
    for entry in rd.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walkdir(&path));
        } else {
            out.push(path);
        }
    }
    out
}

#[cfg(feature = "full-tests")]
mod takeout_delivery {
    use super::*;
    use crate::takeout::{TakeoutInventory, TakeoutPlan, TakeoutStill};
    use solstone_core_format::photo_collection::{
        CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, PhotoSegmentCoordinate,
    };

    fn plan(id: &str, edited: bool) -> TakeoutPlan {
        let dated = |instant: &str| TakeoutStill {
            capture_time: CaptureTimeEvidence::ExactInstant {
                instant: instant.into(),
                recorded_offset_seconds: Some(-3600),
                precision: CaptureTimePrecision::Second,
                provenance: CaptureTimeProvenance::Sidecar,
            },
            edited,
            ..Default::default()
        };
        let rows = [
            dated("2020-02-01T00:01:00Z"),
            TakeoutStill::default(),
            dated("2020-01-01T00:01:00Z"),
        ];
        let mut run = TakeoutInventory::new(rows.len());
        run.append(0, &rows).unwrap();
        run.seal(
            id.into(),
            "desktop".into(),
            &SelectionConfig::default(),
            "UTC",
            GeoResolver::shared(),
        )
        .unwrap()
    }

    fn copies(seed: u8) -> (String, Vec<u8>, Vec<u8>) {
        let original = distinct_png(80, 60, seed);
        let pixels = image::load_from_memory(&original).unwrap();
        let encode = |quality| {
            let mut jpeg = Vec::new();
            JpegEncoder::new_with_quality(&mut jpeg, quality)
                .encode_image(&pixels)
                .unwrap();
            jpeg
        };
        (sha256_hex(&original), encode(90), encode(91))
    }

    #[test]
    fn takeout_resume_binds_device_plan_and_delivery_without_republishing() {
        use crate::takeout::session::{Failure, Session};
        use base64::{Engine, engine::general_purpose::STANDARD};
        use serde_json::{Value, json};
        use solstone_core_import::import_trash::import_things;
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let token = "b".repeat(64);
        let start = |fingerprint: &str| {
            json!({"op":"start","total":3,"fingerprint":fingerprint.repeat(64),
            "local":{"input_kind":"archives","has_tgz":false,"duplicates":0,"unsupported":0,
            "unreadable":0,"metadata_errors":0,"trashed":0,"ambiguous":0}})
        };
        let apply = |session: &mut Session, sender: &str, resume: bool, action: Value| {
            let req = json!({"version":2, "run":resume.then_some(&token),"action":action,
                "review_id":(action["op"]!="start").then_some(&token)});
            session.apply(
                journal,
                sender,
                sender,
                serde_json::from_value(req).unwrap(),
                || Some(token.clone()),
            )
        };
        let approve = |s: &mut Session| {
            let view = s.dashboard(journal, &token).unwrap();
            let action = json!({"action":"confirm_import","run_id":view["run_id"]});
            s.decide(
                journal,
                serde_json::from_value(action).unwrap(),
                String::new(),
            )
            .unwrap();
        };
        let send = |s: &mut Session, action: Value| apply(s, "first", true, action);
        let dated = |instant: &str| TakeoutStill {
            capture_time: CaptureTimeEvidence::ExactInstant {
                instant: instant.into(),
                recorded_offset_seconds: Some(-3600),
                precision: CaptureTimePrecision::Second,
                provenance: CaptureTimeProvenance::Sidecar,
            },
            ..Default::default()
        };
        let batch = json!({"op":"batch","offset":0,"rows":[dated("2020-01-01T00:01:02Z"),TakeoutStill::default(),dated("2020-02-01T00:01:00Z")]});
        let seal = json!({"op":"seal"});
        let confirm = json!({"op":"claim"});
        let finish = json!({"op":"finish"});
        let deliver = |i: usize, seed: u8| {
            let (digest, jpeg, _) = copies(seed);
            json!({"op":"copy","ordinal":i,"original_sha256":digest,"jpeg":STANDARD.encode(jpeg)})
        };
        let mut s = Session::default();
        apply(&mut s, "first", false, start("a")).unwrap();
        assert_eq!(send(&mut s, seal.clone()), Err(Failure::Conflict));
        assert_eq!(
            apply(&mut s, "other", true, batch.clone()),
            Err(Failure::Expired)
        );
        send(&mut s, batch.clone()).unwrap();
        assert_eq!(send(&mut s, batch.clone()), Err(Failure::Conflict));
        let offer = send(&mut s, seal.clone()).unwrap();
        assert_eq!(offer["pending"], json!([0, 2]));
        assert_eq!(offer["days"], 2);
        assert_eq!(send(&mut s, deliver(0, 1)), Err(Failure::Conflict));
        assert!(!journal.join("imports").exists());
        assert_eq!(send(&mut s, confirm.clone()), Err(Failure::Conflict));
        approve(&mut s);
        let initial = send(&mut s, confirm.clone()).unwrap();
        assert_eq!(send(&mut s, confirm.clone()).unwrap(), initial);
        let id = initial["import_id"].as_str().unwrap();
        assert_eq!(send(&mut s, deliver(1, 2)), Err(Failure::Invalid));
        let ack = send(&mut s, deliver(0, 1)).unwrap();
        assert_eq!(ack["result"], "received");
        assert_eq!(send(&mut s, deliver(0, 1)).unwrap(), ack);
        assert!(send(&mut s, deliver(0, 3)).is_err());
        assert_eq!(send(&mut s, finish.clone()), Err(Failure::Conflict));
        send(&mut s, json!({"op":"cancel"})).unwrap();
        assert_eq!(count_live_photo_segments(journal), 1);
        let summary = import_things(journal, id).unwrap();
        assert_eq!(summary.source, "google_takeout");
        assert!(summary.segments.is_empty());
        assert_eq!(summary.shared.len(), 1);
        assert!(summary.shared[0].contains("20191231"));
        let resume = |sender: &str, fingerprint: &str| {
            let mut s = Session::default();
            let summary = (|| {
                apply(&mut s, sender, true, start(fingerprint))?;
                apply(&mut s, sender, true, batch.clone())?;
                apply(&mut s, sender, true, seal.clone())?;
                assert_eq!(send(&mut s, confirm.clone()), Err(Failure::Conflict));
                approve(&mut s);
                apply(&mut s, sender, true, confirm.clone())
            })();
            (s, summary)
        };
        assert!(resume("other", "a").1.is_err());
        assert!(resume("first", "c").1.is_err());
        let (mut s, summary) = resume("first", "a");
        let summary = summary.unwrap();
        assert_eq!(summary["import_id"], id);
        assert_eq!(summary["pending"], json!([2]));
        assert_eq!(summary["received"], 1);
        assert!(send(&mut s, deliver(0, 3)).is_err());
        let mut original = distinct_jpeg(8);
        original.resize(3 * 1024 * 1024, 0);
        let folder = folder_copy(
            journal,
            "camera",
            None,
            &original,
            Some("photo_original.jpg"),
        );
        let location = segment(journal, &coordinate(&folder));
        let preview = fs::read(location.join(LIBRARY_PHOTO_RAW)).unwrap();
        let request = json!({"op":"copy","ordinal":2,"original_sha256":sha256_hex(&original),"jpeg":STANDARD.encode(preview)});
        assert_eq!(send(&mut s, request.clone()), Err(Failure::Retry));
        settle(&location, journal, &CountingWire::kept());
        assert_eq!(send(&mut s, request).unwrap()["result"], "linked");
        drop(s);
        let (mut s, summary) = resume("first", "a");
        assert_eq!(summary.unwrap()["pending"], json!([]));
        let done = send(&mut s, finish).unwrap();
        assert_eq!(done["received"], 1);
        assert_eq!(done["linked"], 1);
        assert_eq!(done["complete"], true);
        assert_eq!(count_live_photo_segments(journal), 2);
        assert_eq!(resume("first", "a").1.unwrap(), done);
        let dir = journal.join("imports").join(id);
        fs::write(dir.join("selected-copies.jsonl"), b"{").unwrap();
        assert!(resume("first", "a").1.is_err());
        assert_eq!(import_things(journal, id).unwrap().unreadable, 1);
    }

    fn coordinate(out: &CollectionPhotoReceiptOutcome) -> PhotoSegmentCoordinate {
        match out {
            CollectionPhotoReceiptOutcome::Received { coordinate, .. }
            | CollectionPhotoReceiptOutcome::AlreadyReceived { coordinate, .. } => {
                coordinate.clone()
            }
            other => panic!("unexpected receipt {other:?}"),
        }
    }

    fn segment(journal: &Path, coord: &PhotoSegmentCoordinate) -> PathBuf {
        journal
            .join("chronicle")
            .join(&coord.day)
            .join(PHOTOS_SOURCE)
            .join(&coord.segment)
    }

    fn settle(dir: &Path, journal: &Path, wire: &CountingWire) {
        assert!(
            process_raw_photo_with(
                journal,
                &dir.join(LIBRARY_PHOTO_RAW),
                wire,
                &empty_detector(),
                &|| false
            )
            .unwrap()
        );
        assert!(!dir.join(LIBRARY_PHOTO_RAW).exists());
    }

    fn folder(
        journal: &Path,
        id: &str,
        sha: Option<&str>,
        jpeg: &[u8],
    ) -> CollectionPhotoReceiptOutcome {
        folder_copy(journal, id, sha, jpeg, None)
    }

    fn folder_copy(
        journal: &Path,
        id: &str,
        sha: Option<&str>,
        jpeg: &[u8],
        original: Option<&str>,
    ) -> CollectionPhotoReceiptOutcome {
        receive_collection_photo(
            journal,
            &CollectionCopyRequest {
                collection: &folder_collection("cid", "test-folder"),
                submitter_cid: "cid",
                device_name: None,
                candidate_id: id,
                submitter_local_id: None,
                cloud_id: None,
                wanted_revision: None,
                delivery_mode: if original.is_some() {
                    DeliveryMode::Original
                } else {
                    DeliveryMode::Preview512
                },
                rendition: RenditionIdentity {
                    rendition_kind: if original.is_some() {
                        RenditionKind::Original
                    } else {
                        RenditionKind::Preview
                    },
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                sender_original_sha256: sha,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes: jpeg,
                submitted_filename: original.unwrap_or(LIBRARY_PHOTO_RAW),
            },
            &sample_metadata("2020-01-31T23:01:00Z"),
            &JournalPhotoReceiptStore::new(journal),
        )
        .unwrap()
    }

    #[test]
    fn only_sealed_choices_reach_sense_on_their_capture_day() {
        for noise in [true, false] {
            let tmp = tempfile::tempdir().unwrap();
            let j = tmp.path();
            let mut run = plan("20261211_000001", false);
            let (sha, jpeg, other) = copies(5);
            for ordinal in [1, 3] {
                assert!(matches!(
                    run.receive(j, ordinal, &sha, &jpeg),
                    Err(PhotoCopyError::NotWanted(_))
                ));
            }
            assert!(run.receive(j, 0, "bad", &jpeg).is_err());
            assert!(run.receive(j, 0, &sha, b"invalid").is_err());
            assert!(
                run.receive(j, 0, &sha, &vec![0; 2 * 1024 * 1024 + 1])
                    .is_err()
            );
            assert_eq!(count_live_photo_segments(j), 0);
            let out = run.receive(j, 0, &sha, &jpeg).unwrap();
            assert_eq!(run.pending().collect::<Vec<_>>(), [2]);
            assert!(run.receive(j, 0, &sha, &other).is_err());
            assert!(run.receive(j, 0, &sha256_hex(&other), &jpeg).is_err());
            let coord = coordinate(&out);
            assert_eq!(coord.day, "20200131");
            let dir = segment(j, &coord);
            assert!(dir.join(LIBRARY_PHOTO_RAW).is_file());
            assert!(!j.join(COLLECTIONS_DIR_REL).exists());
            assert!(read_photo_observation(&dir).is_none());
            let wire = if noise {
                CountingWire::noise()
            } else {
                CountingWire::kept()
            };
            settle(&dir, j, &wire);
            assert_eq!(wire.count(), 1);
            assert_eq!(read_photo_observation(&dir).is_some(), !noise);
            assert_eq!(run.receive(j, 0, &sha, &jpeg).unwrap(), out);
            assert!(!dir.join(LIBRARY_PHOTO_RAW).exists());
            if noise {
                assert!(matches!(
                    folder(j, "copy", Some(&sha), &other),
                    CollectionPhotoReceiptOutcome::Received { .. }
                ));
            }
        }
    }

    #[test]
    fn takeout_matches_reduced_copy_to_live_original_only() {
        for (bytes, name) in [
            (distinct_png(80, 60, 17), "photo_original.png"),
            (exif_rotated_jpeg(17), "photo_original.jpg"),
        ] {
            for matching in [true, false] {
                let tmp = tempfile::tempdir().unwrap();
                let j = tmp.path();
                let folder = folder_copy(j, "camera", None, &bytes, Some(name));
                let location = segment(j, &coordinate(&folder));
                let preview = if matching {
                    fs::read(location.join(LIBRARY_PHOTO_RAW)).unwrap()
                } else {
                    distinct_jpeg(201)
                };
                settle(&location, j, &CountingWire::kept());
                let next = plan("20261211_000002", false)
                    .receive(j, 0, &sha256_hex(&bytes), &preview)
                    .unwrap();
                assert_eq!(coordinate(&next) == coordinate(&folder), matching, "{name}");
            }
        }
    }

    #[test]
    fn corroborates_across_encoders_in_either_order_without_upgrading_trust() {
        for folder_first in [true, false] {
            let tmp = tempfile::tempdir().unwrap();
            let j = tmp.path();
            let (sha, a, b) = copies(10);
            assert_ne!(a, b);
            let mut run = plan("20261211_000002", false);
            let first = if folder_first {
                folder(j, "first", Some(&sha), &a)
            } else {
                run.receive(j, 0, &sha, &b).unwrap()
            };
            let coord = coordinate(&first);
            if folder_first {
                assert!(matches!(
                    run.receive(j, 0, &sha, &b),
                    Err(PhotoCopyError::Retry(_))
                ));
            }
            let wire = CountingWire::kept();
            settle(&segment(j, &coord), j, &wire);
            let second = if folder_first {
                run.receive(j, 0, &sha, &b).unwrap()
            } else {
                folder(j, "first", Some(&sha), &a)
            };
            assert_eq!(coordinate(&second), coord);
            assert_eq!(count_live_photo_segments(j), 1);
            let store = JournalPhotoReceiptStore::new(j);
            let rec = store
                .lookup_raw_alias(&folder_item_alias("cid", "test-folder", "first"))
                .unwrap()
                .unwrap();
            assert!(rec.verified_original_sha256().is_none());
            assert_eq!(rec.source_refs.len(), 2);
            let mut repeat = plan("20261211_000003", false);
            assert_eq!(coordinate(&repeat.receive(j, 0, &sha, &b).unwrap()), coord);
            assert_eq!(count_live_photo_segments(j), 1);
        }
    }

    #[test]
    fn folder_withdrawal_before_settlement_releases_an_independent_import() {
        let tmp = tempfile::tempdir().unwrap();
        let j = tmp.path();
        let (sha, a, b) = copies(10);
        let mut run = plan("20261211_000002", false);
        let CollectionPhotoReceiptOutcome::Received {
            coordinate: target,
            receipt_id,
            ..
        } = folder(j, "first", Some(&sha), &a)
        else {
            panic!()
        };
        assert!(matches!(
            run.receive(j, 0, &sha, &b),
            Err(PhotoCopyError::Retry(_))
        ));
        cancel_collection_revision(
            j,
            &target,
            &receipt_id,
            &folder_item_alias("cid", "test-folder", "first"),
            "turned_off",
        )
        .unwrap();
        let out = run.receive(j, 0, &sha, &b).unwrap();
        let dir = segment(j, &coordinate(&out));
        settle(&dir, j, &CountingWire::kept());
        assert_eq!(count_live_photo_segments(j), 1);
    }

    #[test]
    fn neither_advisory_hash_nor_picture_alone_can_join() {
        let (sha, a, b) = copies(10);
        let (other, wrong, _) = copies(160);
        for (digest, pixels, edit) in [
            (Some(&sha), &wrong, false),
            (Some(&other), &b, false),
            (None, &b, false),
            (Some(&sha), &b, true),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let j = tmp.path();
            let first = folder(j, "first", digest.map(String::as_str), pixels);
            settle(&segment(j, &coordinate(&first)), j, &CountingWire::kept());
            let mut run = plan("20261211_000002", edit);
            assert_ne!(
                coordinate(&run.receive(j, 0, &sha, &a).unwrap()),
                coordinate(&first)
            );
            assert_eq!(count_live_photo_segments(j), 2);
        }
    }

    #[test]
    fn two_distinct_live_matches_are_ambiguous() {
        let tmp = tempfile::tempdir().unwrap();
        let j = tmp.path();
        let (sha, a, b) = copies(10);
        for name in ["first", "second"] {
            let out = folder(j, name, Some(&sha), &a);
            settle(&segment(j, &coordinate(&out)), j, &CountingWire::kept());
        }
        assert_eq!(count_live_photo_segments(j), 2);
        let out = plan("20261211_000002", false)
            .receive(j, 0, &sha, &b)
            .unwrap();
        assert!(matches!(
            out,
            CollectionPhotoReceiptOutcome::Received { .. }
        ));
        assert_eq!(count_live_photo_segments(j), 3);
    }

    #[test]
    fn apple_alias_resolves_in_both_orders_and_during_delayed_settlement() {
        for order in 0..3 {
            let tmp = tempfile::tempdir().unwrap();
            let j = tmp.path();
            let (sha, a, b) = copies(10);
            let mut run = plan("20261211_000002", false);
            let wire = CountingWire::kept();
            let takeout = |plan: &mut TakeoutPlan| {
                let out = plan.receive(j, 0, &sha, &b).unwrap();
                if matches!(out, CollectionPhotoReceiptOutcome::Received { .. }) {
                    settle(&segment(j, &coordinate(&out)), j, &wire);
                }
                coordinate(&out)
            };
            let asset = sha256_hex(&a);
            receipt::set_up(
                j,
                vec![receipt::kept(&asset, "2020-01-31T23:01:00Z")],
                RangeSpec::Preset("all".into()),
            );
            let apple = || {
                receive_photo_copy_with_advisory_original(
                    j,
                    "phone",
                    &asset,
                    None,
                    &a,
                    None,
                    Some(&sha),
                )
                .unwrap()
            };
            let mut winner = None;
            if order == 0 {
                winner = Some(takeout(&mut run));
            }
            let CopyIngestOutcome::Received {
                day, segment: slot, ..
            } = apple()
            else {
                panic!()
            };
            if order == 1 {
                winner = Some(takeout(&mut run));
            }
            let dir = j.join("chronicle").join(day).join(PHOTOS_SOURCE).join(slot);
            settle(&dir, j, &wire);
            let coord = winner.unwrap_or_else(|| takeout(&mut run));
            assert_eq!(count_live_photo_segments(j), 1);
            let linked = JournalPhotoReceiptStore::new(j)
                .lookup_raw_alias(&ReceiptAliasKey::LegacyLibraryAsset {
                    local_id: asset.clone(),
                })
                .unwrap()
                .unwrap();
            assert_eq!(linked.coordinate(), coord);
            assert!(linked.verified_original_sha256().is_none());
            assert!(matches!(
                apple(),
                CopyIngestOutcome::AlreadyReceived { .. }
                    | CopyIngestOutcome::Received {
                        duplicate: true,
                        ..
                    }
            ));
            assert_eq!(count_live_photo_segments(j), 1);
        }
    }

    #[test]
    fn manual_attachment_still_means_an_individual_choice() {
        let tmp = tempfile::tempdir().unwrap();
        let j = tmp.path();
        let (sha, jpeg, _) = copies(10);
        let out = plan("20261211_000002", false)
            .receive(j, 0, &sha, &jpeg)
            .unwrap();
        let coord = coordinate(&out);
        let dir = segment(j, &coord);
        settle(&dir, j, &CountingWire::kept());
        let store = JournalPhotoReceiptStore::new(j);
        let receipt = PhotoReceipt::from(store.lookup_segment_receipts(&coord).unwrap().remove(0));
        assert!(!crate::raw::has_explicit_import_attachment(j, &receipt).unwrap());
        let path = j.join("individual.png");
        fs::write(&path, distinct_png(80, 60, 10)).unwrap();
        let result = import_image(
            &path,
            j,
            "20261211_000003",
            None,
            &NativePublicationOperations,
            &NoWire,
        )
        .unwrap();
        assert_eq!(result.created_segment.segment, coord.segment);
        assert!(crate::raw::has_explicit_import_attachment(j, &receipt).unwrap());
        assert_eq!(count_live_photo_segments(j), 1);
    }

    #[test]
    fn exported_edit_links_only_to_the_same_edit_before_and_after_sense() {
        let tmp = tempfile::tempdir().unwrap();
        let j = tmp.path();
        let (sha, a, b) = copies(10);
        let (different, wrong, _) = copies(160);
        let send = |id, edited, digest: &str, bytes: &[u8]| {
            coordinate(&plan(id, edited).receive(j, 0, digest, bytes).unwrap())
        };
        let first = send("20261211_000001", true, &sha, &a);
        assert_eq!(first, send("20261211_000002", true, &sha, &b));
        settle(&segment(j, &first), j, &CountingWire::kept());
        assert_eq!(first, send("20261211_000003", true, &sha, &b));
        assert_eq!(count_live_photo_segments(j), 1);
        let store = JournalPhotoReceiptStore::new(j);
        for n in 1..=3 {
            let rec = store
                .lookup_raw_alias(&ReceiptAliasKey::ImportRecord {
                    import_id: format!("20261211_00000{n}"),
                    member_path: "0".to_owned(),
                })
                .unwrap()
                .unwrap();
            assert_eq!(rec.coordinate(), first);
            assert!(rec.verified_original_sha256().is_none());
            assert_eq!(rec.source_refs.len(), 3);
        }
        assert_ne!(first, send("20261211_000004", false, &sha, &a));
        assert_ne!(first, send("20261211_000005", true, &different, &a));
        assert_ne!(first, send("20261211_000006", true, &sha, &wrong));
        assert_eq!(count_live_photo_segments(j), 4);
    }

    #[test]
    fn manual_import_cannot_upgrade_an_exported_edit_to_original() {
        let tmp = tempfile::tempdir().unwrap();
        let j = tmp.path();
        let (sha, jpeg, _) = copies(10);
        let out = plan("20261211_000002", true)
            .receive(j, 0, &sha, &jpeg)
            .unwrap();
        let first = coordinate(&out);
        settle(&segment(j, &first), j, &CountingWire::kept());
        let path = j.join("individual.png");
        fs::write(&path, distinct_png(80, 60, 10)).unwrap();
        let result =
            direct_import_with_fallback(&path, j, "20261211_000003", &CountingWire::kept());
        assert_ne!(result.created_segment.segment, first.segment);
        let store = JournalPhotoReceiptStore::new(j);
        let record = store.lookup_segment_receipts(&first).unwrap().remove(0);
        assert!(record.verified_original_sha256().is_none());
        assert!(
            !crate::raw::has_explicit_import_attachment(j, &PhotoReceipt::from(record)).unwrap()
        );
    }

    #[test]
    fn concurrent_runs_share_one_live_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let j = tmp.path();
        let (sha, a, b) = copies(10);
        let barrier = Barrier::new(2);
        let send = |id, bytes: &[u8]| {
            let mut run = plan(id, false);
            barrier.wait();
            coordinate(&run.receive(j, 0, &sha, bytes).unwrap())
        };
        std::thread::scope(|scope| {
            let other = scope.spawn(|| send("20261211_000002", &a));
            assert_eq!(send("20261211_000003", &b), other.join().unwrap());
        });
        assert_eq!(count_live_photo_segments(j), 1);
    }
}

#[test]
fn folder_pending_original_survives_direct_upload_or_requests_replacement() {
    for action in [
        "remove", "off", "corrupt", "missing", "retained", "manifest", "identity", "metadata",
        "nested", "broken",
    ] {
        exercise_folder_copy(action);
    }
}

#[test]
fn folder_copy_reverse_order() {
    for action in ["reverse", "reverse-remove"] {
        exercise_folder_copy(action);
    }
}

#[test]
fn folder_copy_shared_between_pending_folders() {
    exercise_folder_copy("shared");
}

#[test]
fn folder_copy_noise_delta() {
    exercise_folder_copy("noise-delta");
}

#[test]
fn folder_copy_noise_full() {
    exercise_folder_copy("noise-full");
}

#[test]
fn attached_direct_copy_recovers_preview_after_off() {
    exercise_folder_copy("off-corrupt");
    exercise_folder_copy("off-missing");
    exercise_folder_copy("off-path");
}
#[test]
fn attached_direct_copy_survives_redelivery_before_off() {
    exercise_folder_copy("off-redelivery");
    exercise_folder_copy("off-reactivate");
}

#[test]
fn changed_folder_reactivation_preserves_both_pictures() {
    exercise_folder_copy("off-edit-preview");
    exercise_folder_copy("off-edit-original");
}
#[test]
fn attached_direct_copy_repairs_same_length_source_damage() {
    exercise_folder_copy("off-source");
}
#[test]
fn attached_direct_copy_retries_after_off() {
    exercise_folder_copy("off-retry");
}

fn exercise_folder_copy(action: &str) {
    use super::gone_recovery::{folder_item, init_folder_journal, scan_and_configure_folder};
    use crate::collections::lease_folder_wanted_at;
    let tmp = init_folder_journal();
    let journal = tmp.path();
    let cid = "sha256:folder-owner";
    let folder_id = "camera";
    let col = folder_collection(cid, folder_id);
    let store = default_photo_receipt_store(journal);
    scan_and_configure_folder(
        journal,
        cid,
        folder_id,
        "initial",
        vec![folder_item("a", "a.jpg", "2026-12-01T10:00:00Z", "one")],
        true,
    );
    let configure = |collection: &PhotoCollectionRef, off| {
        folder_configure(
            journal,
            collection,
            FolderConfigureRequest {
                display_name: None,
                interpretation: None,
                keep_originals: Some(true),
                range: Some(RangeSpec::Preset("all".into())),
                widen_range: None,
                initial_range: None,
                paused: None,
                turn_off: off,
                keep_candidate_ids: vec![],
                drop_candidate_ids: vec![],
                facet: None,
            },
            store.as_ref(),
        )
        .unwrap()
    };
    configure(&col, false);
    let lease = |folder_id: &str| {
        lease_folder_wanted_at(
            journal,
            cid,
            folder_id,
            10,
            None,
            jiff::Timestamp::now(),
            store.as_ref(),
        )
        .unwrap()
        .wanted
    };
    let img = distinct_jpeg(86);
    let first = lease(folder_id).pop().unwrap();
    let deliver_original =
        |collection: &PhotoCollectionRef, cand_id: &str, wrev: &str, bytes: &[u8]| {
            receive_collection_photo_copy(
                journal,
                &CollectionPhotoCopyRequest {
                    collection,
                    submitter_cid: cid,
                    candidate_id: cand_id,
                    submitter_local_id: Some(cand_id),
                    cloud_id: None,
                    wanted_revision: Some(wrev),
                    delivery_mode: DeliveryMode::Original,
                    rendition: RenditionIdentity {
                        rendition_kind: RenditionKind::Original,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                    submitted_filename: "photo_original.jpg",
                    bytes,
                    sender_original_sha256: None,
                    overrides: None,
                    owner_zone: None,
                    now_ms: None,
                    device_name: Some("Linux"),
                    facet: None,
                    folder_event_link: None,
                    conditional_face_check: false,
                },
                store.as_ref(),
            )
        };

    let remove = || {
        folder_scan_changes(
            journal,
            cid,
            folder_id,
            vec![],
            vec!["a".into()],
            Some(true),
            None,
            None,
            None,
            store.as_ref(),
        )
        .unwrap()
    };
    if action.starts_with("reverse") {
        let src = journal.join("initial.jpg");
        fs::write(&src, &img).unwrap();
        let wire = CountingWire::kept();
        let created =
            direct_import_with_fallback(&src, journal, "20261206_141000", &wire).created_segment;
        fs::remove_file(src).unwrap();
        let linked = deliver_original(&col, "a", &first.wanted_revision, &img).unwrap();
        assert_eq!(linked.coordinate.stream, "import.image");
        assert_eq!(linked.coordinate.segment, created.segment);
        assert!(linked.duplicate && linked.settled);
        if action == "reverse" {
            configure(&col, true);
        } else {
            remove();
            assert!(lease(folder_id).is_empty());
        }
        let direct = journal
            .join("chronicle")
            .join(created.day)
            .join(created.stream)
            .join(created.segment);
        let obs = read_photo_observation(&direct).unwrap();
        assert_eq!(
            fs::read(direct.join(obs.source.artifact_selector)).unwrap(),
            img
        );
        assert_eq!(wire.count(), 1);
        return;
    }
    let received = deliver_original(&col, "a", &first.wanted_revision, &img).unwrap();
    let coord = received.coordinate;
    let dir = journal
        .join("chronicle")
        .join(&coord.day)
        .join(PHOTOS_SOURCE)
        .join(&coord.segment);
    let raw = dir.join(LIBRARY_PHOTO_RAW);
    let run = |raw: &Path| {
        process_raw_photo_with(
            journal,
            raw,
            &CountingWire::kept(),
            &empty_detector(),
            &|| false,
        )
    };
    if action == "shared" || action.starts_with("noise") {
        let second = folder_collection(cid, "second");
        let (collection, folder, bytes) = if action == "shared" {
            scan_and_configure_folder(
                journal,
                cid,
                "second",
                "initial",
                vec![folder_item("a", "a.jpg", "2026-12-01T10:00:00Z", "one")],
                true,
            );
            configure(&second, false);
            let offer = lease("second").pop().unwrap();
            let linked = deliver_original(&second, "a", &offer.wanted_revision, &img).unwrap();
            assert_eq!(linked.coordinate, coord);
            remove();
            let status = crate::collections::folder_collection_status_at(
                journal,
                &second,
                store.as_ref(),
                jiff::Timestamp::now(),
            )
            .unwrap();
            assert!(
                !serde_json::to_string(&status)
                    .unwrap()
                    .contains("read_as_noise")
            );
            (&second, "second", img.clone())
        } else {
            assert!(
                process_raw_photo_with(
                    journal,
                    &raw,
                    &CountingWire::noise(),
                    &empty_detector(),
                    &|| false
                )
                .unwrap()
            );
            assert!(lease(folder_id).is_empty());
            let changed = vec![folder_item("a", "a.jpg", "2026-12-01T10:00:00Z", "two")];
            if action == "noise-full" {
                scan_and_configure_folder(journal, cid, folder_id, "rescan", changed, false);
                configure(&col, false);
            } else {
                folder_scan_changes(
                    journal,
                    cid,
                    folder_id,
                    changed,
                    vec![],
                    Some(true),
                    None,
                    None,
                    None,
                    store.as_ref(),
                )
                .unwrap();
            }
            (&col, folder_id, distinct_jpeg(87))
        };
        let offer = lease(folder).pop().expect("eligible replacement");
        let linked = deliver_original(collection, "a", &offer.wanted_revision, &bytes).unwrap();
        let target = journal
            .join("chronicle")
            .join(linked.coordinate.day)
            .join(linked.coordinate.stream)
            .join(linked.coordinate.segment);
        assert!(run(&target.join(LIBRARY_PHOTO_RAW)).unwrap());
        let obs = read_photo_observation(&target).unwrap();
        assert_eq!(
            fs::read(target.join(obs.source.artifact_selector)).unwrap(),
            bytes
        );
        assert!(lease(folder).is_empty());
        assert_eq!(count_live_photo_segments(journal), 1);
    } else if matches!(
        action,
        "manifest" | "identity" | "metadata" | "nested" | "broken"
    ) {
        let src = journal.join("direct.jpg");
        fs::write(&src, &img).unwrap();
        let found = find_matching_live_photo_for_direct_import(
            journal,
            &src,
            &ImageImportOptions::default(),
        )
        .unwrap()
        .unwrap();
        let path = dir.join(LIBRARY_PHOTO_INPUT);
        let mut input: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        match action {
            "nested" => input["metadata"]["decision"] = "invalid".into(),
            "broken" => fs::write(
                dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
                b"broken",
            )
            .unwrap(),
            "identity" => input["receipt"]["receipt_id"] = "another".into(),
            "metadata" => input["metadata"] = serde_json::Value::Null,
            _ => input["retained_source_bytes"] = serde_json::Value::Null,
        }
        fs::write(&path, input.to_string()).unwrap();
        let import_id = "20261206_141000";
        assert!(
            attach_direct_import_to_existing_photo(&found, journal, import_id, None)
                .unwrap()
                .is_none()
        );
        let result = direct_import_with_fallback(&src, journal, import_id, &CountingWire::kept());
        fs::remove_file(src).unwrap();
        let created = result.created_segment;
        use solstone_core_segment::photo_receipt::{
            OriginalDigest, OriginalDigestTrust, PhotoReceiptLookup, PhotoReceiptMatch,
        };
        let alias = ReceiptAliasKey::ImportRecord {
            import_id: import_id.into(),
            member_path: "direct.jpg".into(),
        };
        let linked = JournalPhotoReceiptStore::new(journal)
            .lookup_raw_alias(&alias)
            .unwrap()
            .unwrap();
        assert_eq!(linked.stream, "import.image");
        assert_eq!(linked.segment, created.segment);
        let matched = store
            .lookup_photo_receipt(
                &PhotoReceiptLookup {
                    aliases: vec![],
                    original_digest: Some(OriginalDigest {
                        sha256: sha256_hex(&img),
                        bytes: Some(img.len() as u64),
                        trust: OriginalDigestTrust::JournalVerifiedOriginal,
                    }),
                    preview_sha256: None,
                },
                &|_| true,
            )
            .unwrap();
        assert!(
            matches!(matched,PhotoReceiptMatch::Live{record,..} if record.coordinate()==linked.coordinate())
        );
        let direct = journal
            .join("chronicle")
            .join(created.day)
            .join(created.stream)
            .join(created.segment);
        assert_ne!(direct, dir);
        let obs = read_photo_observation(&direct).unwrap();
        assert_eq!(
            fs::read(direct.join(obs.source.artifact_selector)).unwrap(),
            img
        );
    } else if action == "remove" || action.starts_with("off") {
        let src = journal.join("photo.jpg");
        fs::write(&src, &img).unwrap();
        let result = import_image(
            &src,
            journal,
            "20261206_141000",
            None,
            &NativePublicationOperations,
            &NoWire,
        )
        .unwrap();
        assert_eq!(result.created_segment.segment, coord.segment);
        fs::remove_file(&src).unwrap();
        if matches!(action, "off-redelivery" | "off-source") {
            let revision = if action == "off-redelivery" {
                fs::remove_file(&raw).unwrap();
                assert!(lease(folder_id).is_empty());
                first.wanted_revision.clone()
            } else {
                let input: serde_json::Value =
                    serde_json::from_slice(&fs::read(dir.join(LIBRARY_PHOTO_INPUT)).unwrap())
                        .unwrap();
                let file = dir.join(input["retained_source_file"].as_str().unwrap());
                fs::write(file, vec![3; img.len()]).unwrap();
                assert!(run(&raw).is_err());
                assert_eq!(
                    fs::read(dir.join(LIBRARY_PHOTO_RESULT)).unwrap(),
                    solstone_core_journal_io::copy_excludes::PENDING_LIBRARY_PHOTO_TAG.as_bytes()
                );
                lease(folder_id)
                    .pop()
                    .expect("replace the damaged original")
                    .wanted_revision
            };
            let duplicate = deliver_original(&col, "a", &revision, &img).unwrap();
            assert_eq!(duplicate.coordinate, coord);
            assert!(duplicate.duplicate);
        }
        if action.starts_with("off") {
            configure(&col, true);
        } else {
            folder_scan_changes(
                journal,
                cid,
                folder_id,
                vec![],
                vec!["a".into()],
                Some(true),
                None,
                None,
                None,
                store.as_ref(),
            )
            .unwrap();
        }
        assert!(solstone_core_segment::photo_observation::library_photo_is_pending(&dir));
        match action {
            "off-reactivate" | "off-edit-preview" | "off-edit-original" => {
                let edited = action.starts_with("off-edit");
                let original = action == "off-edit-original";
                let incoming = if edited {
                    distinct_jpeg(143)
                } else {
                    img.clone()
                };
                fs::remove_file(&raw).unwrap();
                scan_and_configure_folder(
                    journal,
                    cid,
                    folder_id,
                    "reactivated",
                    vec![folder_item(
                        "a",
                        "a.jpg",
                        "2026-12-01T10:00:00Z",
                        if edited { "two" } else { "one" },
                    )],
                    true,
                );
                if original {
                    configure(&col, false);
                }
                let w = lease(folder_id).pop().expect("missing processing copy");
                let redelivered = if original {
                    deliver_original(&col, "a", &w.wanted_revision, &incoming).unwrap()
                } else {
                    receive_collection_photo_copy(
                        journal,
                        &CollectionPhotoCopyRequest {
                            collection: &col,
                            submitter_cid: cid,
                            candidate_id: "a",
                            submitter_local_id: Some("a"),
                            cloud_id: None,
                            wanted_revision: Some(&w.wanted_revision),
                            delivery_mode: DeliveryMode::Preview512,
                            rendition: RenditionIdentity {
                                rendition_kind: RenditionKind::Preview,
                                revision: None,
                                edit_id: None,
                                parent_original_sha256: None,
                                transform_reason: None,
                            },
                            submitted_filename: LIBRARY_PHOTO_RAW,
                            bytes: &incoming,
                            sender_original_sha256: None,
                            overrides: None,
                            owner_zone: None,
                            now_ms: None,
                            device_name: Some("Linux"),
                            facet: None,
                            folder_event_link: None,
                            conditional_face_check: false,
                        },
                        store.as_ref(),
                    )
                    .unwrap()
                };
                assert_eq!(redelivered.payload_sha256, sha256_hex(&incoming));
                if edited {
                    assert_eq!(
                        redelivered.written_filename,
                        if original {
                            "library_photo_original.jpg"
                        } else {
                            LIBRARY_PHOTO_RAW
                        }
                    );
                    assert_ne!(redelivered.coordinate, coord);
                    let target = journal
                        .join("chronicle")
                        .join(&redelivered.coordinate.day)
                        .join(PHOTOS_SOURCE)
                        .join(&redelivered.coordinate.segment);
                    assert!(run(&target.join(LIBRARY_PHOTO_RAW)).unwrap());
                    let obs = read_photo_observation(&target).unwrap();
                    assert_eq!(
                        fs::read(target.join(obs.source.artifact_selector)).unwrap(),
                        incoming
                    );
                } else {
                    assert_eq!(redelivered.coordinate, coord);
                }
            }
            "off-path" => {
                let input =
                    serde_json::from_slice(&fs::read(dir.join(LIBRARY_PHOTO_INPUT)).unwrap())
                        .unwrap();
                let preview = fs::read(&raw).unwrap();
                fs::remove_file(&raw).unwrap();
                for wrong in [journal.join(LIBRARY_PHOTO_RAW), dir.join("other.jpg")] {
                    assert!(crate::raw::restore_direct_preview(journal, &wrong, &input).is_err());
                    assert!(!wrong.exists());
                    assert!(!raw.exists());
                }
                let equivalent = dir
                    .join("..")
                    .join(dir.file_name().unwrap())
                    .join(LIBRARY_PHOTO_RAW);
                crate::raw::restore_direct_preview(journal, &equivalent, &input).unwrap();
                assert_eq!(fs::read(&raw).unwrap(), preview);
            }
            "off-missing" => fs::remove_file(&raw).unwrap(),
            "off-corrupt" => fs::write(&raw, b"damaged").unwrap(),
            "off-retry" => {
                use solstone_core_generate::{RefusalReason, RefusedResponse};
                let wire = SeqWire::new(vec![Ok(GenerateResponse::Refused(RefusedResponse {
                    id: None,
                    reason: RefusalReason::AttestationStale,
                    reason_code: None,
                    retryable: true,
                    blocking: false,
                    reset_at_ms: None,
                    provider: None,
                    detail: "incomplete-json: unexpected eof".into(),
                }))]);
                assert!(
                    process_raw_photo_with(journal, &raw, &wire, &empty_detector(), &|| false)
                        .unwrap()
                );
                let result = dir.join(LIBRARY_PHOTO_RESULT);
                let mut retry: serde_json::Value =
                    serde_json::from_slice(&fs::read(&result).unwrap()).unwrap();
                assert!(retry["retry_after"].is_number());
                retry["retry_after"] = 1.into();
                fs::write(result, retry.to_string()).unwrap();
            }
            _ => {}
        }
        let wire = CountingWire::kept();
        assert!(
            process_raw_photo_with(journal, &raw, &wire, &empty_detector(), &|| false).unwrap()
        );
        assert_eq!(wire.count(), 1);
        let obs = read_photo_observation(&dir).unwrap();
        assert_eq!(
            fs::read(dir.join(obs.source.artifact_selector)).unwrap(),
            img
        );
        assert_eq!(
            count_live_photo_segments(journal),
            if action.starts_with("off-edit") { 2 } else { 1 }
        );
    } else {
        if action == "corrupt" {
            fs::write(&raw, b"damaged").unwrap();
            assert!(run(&raw).is_err());
        } else if action == "missing" {
            fs::remove_file(&raw).unwrap();
        } else {
            let input: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join(LIBRARY_PHOTO_INPUT)).unwrap()).unwrap();
            fs::remove_file(dir.join(input["retained_source_file"].as_str().unwrap())).unwrap();
        }
        let retry = lease(folder_id)
            .pop()
            .unwrap_or_else(|| panic!("replacement lease after {action}"));
        let replacement = deliver_original(&col, "a", &retry.wanted_revision, &img).unwrap();
        let target = journal
            .join("chronicle")
            .join(replacement.coordinate.day)
            .join(PHOTOS_SOURCE)
            .join(replacement.coordinate.segment);
        assert!(run(&target.join(LIBRARY_PHOTO_RAW)).unwrap());
        assert!(lease(folder_id).is_empty());
    }
}

#[test]
fn managed_removal_recognizes_only_consistent_prescan_links() {
    use crate::collections::{
        FolderActivityLinkUpdate, collection_root, record_folder_event_links, remove_collections,
    };
    let tmp = super::gone_recovery::init_folder_journal();
    let root = tmp.path();
    let cid = "sha256:folder-owner";
    let folder = folder_collection(cid, "camera");
    record_folder_event_links(
        root,
        cid,
        "camera",
        &[FolderActivityLinkUpdate {
            relative_path: "one.jpg".into(),
            previous_path: None,
            removed: false,
            event_day: "20261218".into(),
            event_segment: "120000_300".into(),
        }],
        default_photo_receipt_store(root).as_ref(),
    )
    .unwrap();
    let dir = collection_root(root, &folder);
    let path = dir.join("event_links.json");
    let data = fs::read(&path).unwrap();
    assert!(!dir.join("state.json").exists());
    fs::write(dir.join("unknown"), b"other").unwrap();
    assert!(remove_collections(root, cid, true).is_err());
    fs::remove_file(dir.join("unknown")).unwrap();
    fs::write(&path, b"broken").unwrap();
    assert!(remove_collections(root, cid, true).is_err());
    for (name, segment) in [("../two.jpg", "120000_300"), ("two.jpg", "bogus")] {
        let mut links: serde_json::Value = serde_json::from_slice(&data).unwrap();
        let mut extra = links["links"]["one.jpg"].clone();
        extra["relative_path"] = name.into();
        extra["event_segment"] = segment.into();
        links["links"][name] = extra;
        fs::write(&path, links.to_string()).unwrap();
        assert!(remove_collections(root, cid, true).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), links.to_string());
    }
    fs::write(&path, &data).unwrap();
    assert_eq!(remove_collections(root, "other", true).unwrap(), 0);
    assert_eq!(fs::read(&path).unwrap(), data);
    assert_eq!(remove_collections(root, cid, true).unwrap(), 1);
    assert!(!dir.exists());
    assert!(
        dir.with_file_name(format!(
            ".{}.turned_off.json",
            dir.file_name().unwrap().to_str().unwrap()
        ))
        .is_file()
    );
    assert_eq!(remove_collections(root, cid, true).unwrap(), 0);
}

#[test]
fn erase_inline_folder_rechecks_receipts_without_an_index() {
    use solstone_core_segment::photo_receipt::{
        OriginalDigest, OriginalDigestTrust, PhotoSegmentCoordinate, verified_original_shard_hash,
    };
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let stream = "desk_folder_deadbeef0011";
    let rel = format!("chronicle/20261205/{stream}/130000_300");
    let dir = root.join(&rel);
    fs::create_dir_all(dir.join("talents")).unwrap();
    fs::write(
        dir.join("talents/folder_activity.json"),
        br#"{"v":1,"folder_id":"camera","folder_name":"Camera","events":[]}"#,
    )
    .unwrap();
    let img = exif_rotated_jpeg(12);
    fs::write(dir.join("photo_1.jpg"), &img).unwrap();
    let item = trash_one_segment(root, "20261205", stream, "130000_300");
    let coord = PhotoSegmentCoordinate {
        day: "20261205".into(),
        stream: stream.into(),
        segment: "130000_300".into(),
    };
    let receipts = root.join("config/photos/received");
    fs::remove_dir_all(receipts.join("idx/seg")).unwrap();
    let store = JournalPhotoReceiptStore::new(root);
    let records = store.lookup_segment_receipts(&coord).unwrap();
    assert!(records.iter().any(|r| r.owner_suppressed));
    let key = verified_original_shard_hash(&OriginalDigest {
        sha256: sha256_hex(&img),
        bytes: Some(img.len() as u64),
        trust: OriginalDigestTrust::JournalVerifiedOriginal,
    })
    .unwrap();
    let primary = receipts.join(&key[..2]).join(format!("{key}.json"));
    let before = fs::read(&primary).unwrap();
    fs::write(&primary, b"{").unwrap();
    let erase = || {
        with_kinds(root, |kinds| {
            solstone_core_trash::erase(root, kinds, &item.id, Action::Erase, surface())
        })
    };
    assert!(erase().is_err());
    assert_eq!(
        fs::read(
            solstone_core_trash::held_file(root, &item.id, &rel)
                .unwrap()
                .join("photo_1.jpg")
        )
        .unwrap(),
        img
    );
    fs::write(primary, before).unwrap();
    erase().unwrap();
    assert!(
        store
            .lookup_segment_receipts(&coord)
            .unwrap()
            .iter()
            .any(|r| r.owner_suppressed)
    );
}

#[test]
fn erase_audio_with_retained_original_still_suppresses_photo() {
    use solstone_core_segment::photo_receipt::PhotoSegmentCoordinate;
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let dir = journal.join("chronicle/20261205/recorder/130000_300");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("audio.flac"), b"audio").unwrap();
    let bytes = exif_rotated_jpeg(30);
    fs::write(dir.join("retained_original.jpg"), &bytes).unwrap();
    let item = trash_one_segment(journal, "20261205", "recorder", "130000_300");
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &item.id, Action::Erase, surface())
    })
    .unwrap();
    let coord = PhotoSegmentCoordinate {
        day: "20261205".into(),
        stream: "recorder".into(),
        segment: "130000_300".into(),
    };
    let found = JournalPhotoReceiptStore::new(journal)
        .lookup_segment_receipts(&coord)
        .unwrap();
    assert!(
        found.iter().any(|r| r.owner_suppressed
            && r.verified_original_sha256() == Some(sha256_hex(&bytes).as_str()))
    );
}

#[test]
fn erase_audio_ignores_damage_to_an_unrelated_photo() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let rel = "chronicle/20261205/recorder/130000_300";
    let dir = journal.join(rel);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("audio.flac"), b"audio").unwrap();
    let item = trash_one_segment(journal, "20261205", "recorder", "130000_300");
    let shard = journal.join(format!("config/photos/received/aa/{}.json", "a".repeat(64)));
    fs::create_dir_all(shard.parent().unwrap()).unwrap();
    fs::write(&shard, b"{").unwrap();
    let held = solstone_core_trash::held_file(journal, &item.id, rel).unwrap();
    assert!(held.join("audio.flac").is_file());
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &item.id, Action::Erase, surface())
    })
    .unwrap();
    assert!(!held.exists());
    assert_eq!(fs::read(shard).unwrap(), b"{");
}

#[test]
fn erase_same_second_import_keeps_the_next_photos_links() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let store = default_photo_receipt_store(journal);
    let publish = |id: &str, bytes: &[u8]| {
        let path = journal.join(format!("{id}.jpg"));
        fs::write(&path, bytes).unwrap();
        let seg =
            direct_import_with_fallback(&path, journal, id, &CountingWire::kept()).created_segment;
        let imp = journal.join("imports").join(id);
        fs::create_dir_all(&imp).unwrap();
        fs::write(
            imp.join("import.json"),
            serde_json::json!({"import_id":id,"source_type":"image","status":"completed"})
                .to_string(),
        )
        .unwrap();
        fs::write(imp.join("imported.json"),serde_json::json!({"segments":[{"day":seg.day,"stream":seg.stream,"segment":seg.segment}],"all_created_files":[]}).to_string()).unwrap();
        (seg.day, seg.segment)
    };
    let deliver = |id: &str, bytes: &[u8]| {
        receive_collection_photo(
            journal,
            &CollectionCopyRequest {
                collection: &folder_collection("cid-c", id),
                submitter_cid: "cid-c",
                device_name: None,
                candidate_id: "cand-1c",
                submitter_local_id: None,
                cloud_id: None,
                wanted_revision: Some("r1"),
                delivery_mode: DeliveryMode::Original,
                rendition: RenditionIdentity {
                    rendition_kind: RenditionKind::Original,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                sender_original_sha256: None,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes,
                submitted_filename: "photo_original.jpg",
            },
            &sample_metadata("2026-12-06T16:00:00Z"),
            store.as_ref(),
        )
        .unwrap()
    };
    let first = exif_rotated_jpeg(25);
    let second = exif_rotated_jpeg(55);
    let a = publish("20261203_080100", &first);
    let old = trash_one_import(journal, "20261203_080100");
    // A stop after moving the files can leave an unmarked space. Hide
    // both the tombstone and receipt index so only Trash knows the claim.
    let place = journal
        .join("chronicle")
        .join(&a.0)
        .join("import.image")
        .join(&a.1);
    let marker = journal.join("saved-marker");
    fs::rename(&place, &marker).unwrap();
    let receipts = journal.join("config/photos/received");
    let saved = journal.join("first-receipts");
    fs::rename(&receipts, &saved).unwrap();
    let b = publish("20261203_080101", &second);
    assert_ne!(a, b);
    // Simulate a recording written by an older journal over this claim.
    // Neither Trash nor its receipt suppression may take the replacement.
    let b_dir = journal
        .join("chronicle")
        .join(&b.0)
        .join("import.image")
        .join(&b.1);
    fs::rename(&b_dir, &place).unwrap();
    let file_b = place.join(
        read_photo_observation(&place)
            .unwrap()
            .source
            .artifact_selector,
    );
    let bytes = fs::read(&file_b).unwrap();
    let refused = trash_segment(
        journal,
        &RetentionIndex::new(journal),
        &MadeFromIt::new(),
        Unit::Segment {
            day: a.0.clone(),
            stream: "import.image".into(),
            segment: a.1.clone(),
        },
        format!("chronicle/{}/import.image/{}", a.0, a.1),
        Action::SegmentDelete,
        surface(),
    );
    assert!(matches!(
        refused,
        Err(solstone_core_trash::TrashError::Held(_))
    ));
    assert_eq!(fs::read(&file_b).unwrap(), bytes);
    assert_eq!(
        solstone_core_trash::ids(journal).unwrap(),
        vec![old.id.clone()]
    );
    fs::rename(&place, &b_dir).unwrap();
    fs::rename(&marker, &place).unwrap();
    fn merge_receipts(saved: &Path, live: &Path) {
        fs::create_dir_all(live).unwrap();
        for entry in fs::read_dir(saved).unwrap() {
            let entry = entry.unwrap();
            let dest = live.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                merge_receipts(&entry.path(), &dest);
            } else {
                fs::rename(entry.path(), dest).unwrap();
            }
        }
    }
    merge_receipts(&saved, &receipts);
    assert_eq!(a.0, b.0);
    assert_ne!(a, b, "two different originals at one capture second");
    let check = |id: &str| {
        assert!(
            matches!(deliver(id,&second),CollectionPhotoReceiptOutcome::AlreadyReceived{coordinate,..} if coordinate.stream=="import.image" && coordinate.segment==b.1)
        )
    };
    check("before");
    let work = journal.join("facets/work");
    fs::create_dir_all(work.join("activities")).unwrap();
    fs::write(
        work.join("facet.json"),
        r#"{"name":"work","description":"Work"}"#,
    )
    .unwrap();
    let file = work.join("activities/20261204.jsonl");
    let correction = |seg: &(String, String)| serde_json::json!({"key":{"day":seg.0,"stream":"import.image","segment":seg.1,"artifact_selector":"original.jpg"},"action":"removed","timestamp":"2026-12-04T10:00:00Z"});
    let row = serde_json::json!({"id":"one","media_corrections":[correction(&a),correction(&b)]});
    fs::write(&file, format!("{row}\n")).unwrap();
    let marker = place.join("tombstone.json");
    let original = fs::read(&marker).unwrap();
    let mut wrong: serde_json::Value = serde_json::from_slice(&original).unwrap();
    wrong["cid"] = "someone-else".into();
    fs::write(&marker, wrong.to_string()).unwrap();
    assert!(
        with_kinds(journal, |kinds| {
            solstone_core_trash::erase(journal, kinds, &old.id, Action::Erase, surface())
        })
        .is_err()
    );
    assert_eq!(
        solstone_core_trash::item(journal, &old.id)
            .unwrap()
            .unwrap()
            .state,
        solstone_core_trash::State::Trashed
    );
    assert!(
        with_kinds(journal, |kinds| {
            solstone_core_trash::attach(journal, kinds, &old.id, Action::Recover, surface())
        })
        .is_err()
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), format!("{row}\n"));
    fs::write(marker, original).unwrap();
    with_kinds(journal, |kinds| {
        solstone_core_trash::erase(journal, kinds, &old.id, Action::Erase, surface())
    })
    .unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(
        saved["media_corrections"],
        serde_json::json!([correction(&b)])
    );
    check("after");
    assert!(matches!(
        deliver("old", &first),
        CollectionPhotoReceiptOutcome::SuppressedByOwner { .. }
    ));
    let newer = trash_one_import(journal, "20261203_080101");
    with_kinds(journal, |kinds| {
        solstone_core_trash::attach(journal, kinds, &newer.id, Action::Recover, surface())
    })
    .unwrap();
    check("restored");
    let c = publish("20261203_080102", &exif_rotated_jpeg(95));
    assert_ne!(c, a);
    let reimport = publish("20261203_080103", &first);
    assert!(
        matches!(deliver("again",&first),CollectionPhotoReceiptOutcome::AlreadyReceived{coordinate,..} if coordinate.segment==reimport.1)
    );
}

#[test]
fn folder_face_miss_leaves_progress_and_can_be_kept_later() {
    use super::gone_recovery::{folder_item, init_folder_journal, scan_and_configure_folder};
    use crate::collections::{folder_collection_status_at, lease_folder_wanted_at};
    use solstone_core_format::photo_collection::{FolderInterpretation, FolderOriginSignal};

    let tmp = init_folder_journal();
    let journal = tmp.path();
    let _encoder = seed_meeting_person(journal, "ent-alice", "Alice", 3);
    fs::write(
        journal.join("config/journal.json"),
        r#"{"folder_photos":{"enabled":true},"faces":{"enabled":true,"photo_match_enabled":true}}"#,
    )
    .unwrap();
    let cid = "sha256:folder-owner";
    let folder_id = "mixed";
    let col = folder_collection(cid, folder_id);
    let store = default_photo_receipt_store(journal);
    let own = folder_item("a", "a.jpg", "2026-12-01T10:00:00Z", "one");
    let mut other = folder_item("b", "b.jpg", "2026-12-01T10:30:00Z", "one");
    other.origin_signal = FolderOriginSignal::None;
    scan_and_configure_folder(journal, cid, folder_id, "initial", vec![own, other], false);
    let configure = |interpretation| {
        folder_configure(
            journal,
            &col,
            FolderConfigureRequest {
                interpretation: Some(interpretation),
                keep_originals: Some(true),
                range: Some(RangeSpec::Preset("all".into())),
                ..Default::default()
            },
            store.as_ref(),
        )
        .unwrap()
    };
    let now = jiff::Timestamp::now();
    let lease =
        || lease_folder_wanted_at(journal, cid, folder_id, 10, None, now, store.as_ref()).unwrap();
    configure(FolderInterpretation::Mixed);
    let page = lease();
    let staged = page.wanted.iter().find(|w| w.candidate_id == "b").unwrap();
    assert_eq!(staged.reason_kind, "others_face_check");
    let img = distinct_jpeg(86);
    let deliver_original =
        |collection: &PhotoCollectionRef, cand_id: &str, wrev: &str, bytes: &[u8]| {
            receive_collection_photo_copy(
                journal,
                &CollectionPhotoCopyRequest {
                    collection,
                    submitter_cid: cid,
                    candidate_id: cand_id,
                    submitter_local_id: Some(cand_id),
                    cloud_id: None,
                    wanted_revision: Some(wrev),
                    delivery_mode: DeliveryMode::Original,
                    rendition: RenditionIdentity {
                        rendition_kind: RenditionKind::Original,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                    submitted_filename: "photo_original.jpg",
                    bytes,
                    sender_original_sha256: None,
                    overrides: None,
                    owner_zone: None,
                    now_ms: None,
                    device_name: Some("Linux"),
                    facet: None,
                    folder_event_link: None,
                    conditional_face_check: false,
                },
                store.as_ref(),
            )
        };

    let first = deliver_original(&col, "b", &staged.wanted_revision, &img).unwrap();
    let raw = journal
        .join("chronicle")
        .join(&first.coordinate.day)
        .join(PHOTOS_SOURCE)
        .join(&first.coordinate.segment)
        .join(LIBRARY_PHOTO_RAW);
    process_raw_photo_with(
        journal,
        &raw,
        &CountingWire::kept(),
        &empty_detector(),
        &|| false,
    )
    .unwrap();
    crate::collections::folder_update_status(
        journal,
        cid,
        crate::collections::FolderStatusUpdateRequest {
            folder_id: folder_id.into(),
            waiting_count: Some(2),
            ..Default::default()
        },
        store.as_ref(),
    )
    .unwrap();
    let status = folder_collection_status_at(journal, &col, store.as_ref(), now).unwrap();
    assert_eq!(status.device_attention[0].waiting_on_device, 1);
    assert_eq!(status.counts.waiting_on_device, 1);
    assert_eq!(status.counts.selected, 1);
    assert_eq!(status.counts.available, 1);
    assert_eq!(status.counts.left_out, 1);
    assert_eq!(status.counts.left_out_reasons["saved_and_shared"], 1);
    assert_eq!(lease().remaining, 1);

    // Pre-upgrade misses only carry the revision in delivered_revisions.
    let path = crate::collections::collection_root(journal, &col).join("wanted/state.json");
    let saved = fs::read(&path).unwrap();
    let mut legacy: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(legacy["delivered_revisions"]["b"], "one");
    legacy["delivered_revisions"]["b"] = "earlier".into();
    fs::write(&path, legacy.to_string()).unwrap();
    let edited = folder_collection_status_at(journal, &col, store.as_ref(), now).unwrap();
    assert_eq!(edited.counts.waiting_on_device, 2);
    assert!(lease().wanted.iter().any(|w| w.candidate_id == "b"));
    fs::write(&path, saved).unwrap();

    configure(FolderInterpretation::PersonalPhotoCollection);
    let reopened = lease();
    let keep = reopened
        .wanted
        .iter()
        .find(|w| w.candidate_id == "b")
        .unwrap();
    assert_eq!(keep.reason_kind, "keep");
    let second = deliver_original(&col, "b", &keep.wanted_revision, &img).unwrap();
    assert!(!second.duplicate);
    assert_ne!(first.coordinate, second.coordinate);
    assert!(lease().wanted.is_empty());
}
