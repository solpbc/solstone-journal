// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Photos Library source (phase 1): metadata-only holding area, deterministic
//! Rules v2 selection, lease-based wanted list, Keep & Read pipeline into Part A
//! `photo_observation.json`, and durable owner-trashed suppression.

pub mod apple_adapter;
pub mod collections;
mod evidence;
pub mod folder_adapter;
pub mod geo;
pub mod holding;
pub mod keep;
mod raw;
pub use raw::{
    CollectionCopyRequest, CollectionPhotoMetadata, CollectionPhotoReceiptOutcome, PhotoCopyError,
    cancel_collection_revision, persisted_default_apple_photo_digests, process_raw_photo,
    process_raw_photo_batch, process_raw_photo_batch_with, process_raw_photo_batch_with_admission,
    process_raw_photo_with, receive_collection_photo, receive_photo_copy,
    receive_photo_copy_with_advisory_original,
};
pub mod received;
pub mod selection;
pub mod takeout;
pub mod types;

pub use apple_adapter::{
    DeviceScanSlice, MergedAssetAlias, MergedLibrarySelection, SmartAlbumContractError,
    SmartAlbumContractOptions, adapt_library_rows_with_options, resolve_smart_album_mode,
    select_library_rows, select_library_rows_with_options, select_multi_device_library_rows,
    validate_smart_album_contract,
};
pub use collections::{
    COLLECTION_CONFLICTING_RANGE, COLLECTION_NO_CHOSEN_RANGE, COLLECTION_NO_INTERPRETATION,
    COLLECTION_NOT_SET_UP, COLLECTION_SCAN_INCOMPLETE, COLLECTION_TURNED_OFF,
    COLLECTION_UNSUPPORTED_INITIAL_RANGE, COLLECTIONS_DIR_REL, CollectionPhotoCopyOutcome,
    CollectionPhotoCopyRequest, CollectionWantedResponse, FolderActivityLinkUpdate,
    FolderConfigureRequest, FolderPhotoAvailabilityBreakdown, FolderPhotoDashboardDetails,
    FolderPhotoReviewableCounts, FolderReviewCandidate, FolderScanStartRequest,
    FolderStatusUpdateRequest, MAX_FOLDER_BATCH_CANDIDATES, collection_root,
    collection_storage_key, compute_wanted_revision, folder_collection_dashboard_snapshot,
    folder_collection_dashboard_snapshot_at, folder_collection_status, folder_collection_status_at,
    folder_configure, folder_configure_at, folder_pending_pixels_remaining,
    folder_photos_attention_keys, folder_photos_collection_keys, folder_photos_enabled,
    folder_photos_needs_attention, folder_scan_batch, folder_scan_changes, folder_scan_finish,
    folder_scan_start, folder_update_status, is_default_apple_library, lease_folder_wanted,
    lease_folder_wanted_at, lease_library_collection_wanted, library_collection_choose_range,
    library_collection_scan_batch, library_collection_scan_changes, library_collection_scan_finish,
    library_collection_scan_start, library_collection_update_status,
    list_folder_collection_snapshots, list_folder_collection_statuses,
    list_folder_review_candidates, mark_folder_non_copy, mark_library_collection_non_copy,
    receive_collection_photo_copy, record_folder_event_links, record_has_live_or_pending_custody,
    remove_unpaired_device_collections, resolve_folder_item_id,
};
pub use folder_adapter::{adapt_folder_candidates, select_folder_candidates};
pub use holding::{
    DEVICE_CONNECTED_WINDOW_SECS, HIGHER_FIDELITY_SCAN_ACTIVE, HOLDING_DIR_REL,
    NON_OWNER_CATALOG_REQUIRED, PHOTOS_NO_CHOSEN_RANGE, PHOTOS_NOT_SET_UP, PHOTOS_SCAN_INCOMPLETE,
    PHOTOS_TURNED_OFF, PhotosCatalogState, PhotosCatalogStatus, SCAN_BUSY, SCAN_RESTART,
    can_run_others_face_check, capable_device_kinds, choose_range, choose_range_with_live_seen,
    dashboard_state, dashboard_state_at, dashboard_state_with_live_seen, device_scan_dir,
    device_scan_key, holding_root, is_precondition_error, is_smart_album_contract_error,
    lease_wanted, list_landed_photos, mark_wanted_non_copy, mark_wanted_non_copy_with_cloud,
    photos_catalog_status, photos_library_enabled, photos_needs_attention, rebuild_from_plain_json,
    rebuild_sqlite_index, record_capable_device, remove_capable_device,
    remove_unpaired_holding_device, scan_batch, scan_batch_for_attempt, scan_changes,
    scan_changes_with_client, scan_finish, scan_finish_for_attempt, scan_start,
    scan_start_with_activation, scan_start_with_client, set_paused, set_paused_with_live_seen,
    sqlite_cache_path, turn_off, turn_off_with_live_seen, update_device_status, widen_range,
    widen_range_with_live_seen,
};
#[cfg(test)]
use keep::ingest_photo_copy_with;
pub use keep::{
    CopyIngestOutcome, CopyMetadataOverride, TrashPhotosResult, TrashSegmentRef,
    trash_chosen_photos,
};
#[cfg(test)]
use raw::settled_photo_copy;
pub use received::{
    PhotoReceipt, ReceivedLedgerSnapshot, default_photo_receipt_store, is_segment_live,
    lookup_received, read_only_photo_receipt_store, record_received,
    record_suppression_for_segment,
};
pub use selection::{
    CandidateCaptureTime, PhotoDecision, PhotoSelectionOutput, SelectionCandidate, UndatedPolicy,
    select_candidates,
};

#[cfg(windows)]
type Cleanup<'a> = &'a solstone_core_journal_io::windows_sync_dir::CleanupRoot<'a>;
#[cfg(not(windows))]
type Cleanup<'a> = &'a ();

// A dangling link or failed stat is not evidence of completed cleanup.
fn cleanup_entry(path: &std::path::Path, directory: bool) -> Result<bool, String> {
    match std::fs::symlink_metadata(path) {
        #[cfg(windows)]
        Ok(meta) if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0 => {
            Err("linked photos metadata".into())
        }
        Ok(meta) if (directory && meta.is_dir()) || (!directory && meta.is_file()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.to_string()),
        Ok(_) => Err("unexpected photos metadata type".into()),
    }
}

fn sync_cleanup_dir(journal: &std::path::Path, relative: &str) -> Result<(), String> {
    if cleanup_entry(&journal.join(relative), true)? {
        solstone_core_journal_io::sync_dir(journal, relative).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
/// Finish device metadata cleanup after authorization retirement and writer drain.
pub fn revoke_device(
    journal: &std::path::Path,
    cid: &str,
    #[cfg(windows)] cleanup: Cleanup<'_>,
) -> Result<(), String> {
    #[cfg(not(windows))]
    let cleanup = &();
    #[cfg(windows)]
    cleanup.check()?;
    for dir in [
        "config",
        "config/photos",
        HOLDING_DIR_REL,
        COLLECTIONS_DIR_REL,
    ] {
        cleanup_entry(&journal.join(dir), true)?;
    }
    cleanup_entry(&journal.join("config/photos/capable_devices.json"), false)?;
    remove_capable_device(journal, cid)?;
    sync_cleanup_dir(journal, "config/photos")?;
    #[cfg(windows)]
    cleanup.confirm(&journal.join("config/photos/capable_devices.json"))?;
    holding::remove_holding_device(journal, cid, Some(cleanup))?;
    collections::remove_collections(journal, cid, Some(cleanup))?;
    sync_cleanup_dir(journal, COLLECTIONS_DIR_REL)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Mutex;

    use image::{DynamicImage, ImageBuffer, Rgb, codecs::jpeg::JpegEncoder};
    use solstone_core_entity::faceprints::{
        self, Encoder, Face, FaceKey, Metadata, Source, photo_match,
    };
    use solstone_core_format::content::{ContentResolution, classify};
    use solstone_core_generate::{
        ClientError, GenerateRequest, GenerateResponse, GeneratedResponse,
    };
    use solstone_core_import::publish::NativePublicationOperations;
    use solstone_core_import_sources::image::WireClient;
    use solstone_core_import_sources::photo_faces::{
        DetectedPhotoFaces, PhotoFaceDetector, PhotoFaceError,
    };
    use solstone_core_segment::photo_observation::{
        BelongingClass, PhotoObservationResolution, PhotoObservationState, read_photo_observation,
        resolve_photo_observation,
    };
    use solstone_core_segment::{PHOTOS_SOURCE, is_syncing_source_stream};

    use super::*;
    use crate::geo::GeoResolver;

    #[cfg(windows)]
    fn revoke_device(journal: &Path, cid: &str) -> Result<(), String> {
        let root =
            solstone_core_journal_io::windows_sync_dir::CleanupRoot::open(journal, &|| true)?;
        super::revoke_device(journal, cid, &root)
    }

    #[cfg(feature = "full-tests")]
    mod contention;
    mod delta_generation;
    mod gone_recovery;
    mod mac_multi_device;
    mod photo_collections;
    mod receipt;
    mod shared_receipts;
    use crate::types::{
        ALBUM_CLOUD_SHARED, ALBUM_REGULAR, AssetAlbumRef, AssetExtended, AssetLocation,
        DecisionKind, OwnerCorrections, RangeSpec, SMART_CAPTURED_BY_ME, SMART_HIDDEN,
        SMART_RECENTLY_SAVED, SMART_RECENTS, SMART_SCREENSHOTS, ScanAssetRow, SelectionConfig,
        SmartAlbumCatalogEntry,
    };

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn strict_revocation_retries_unfinished_scans_and_corrupt_collection_state() {
        let directory = tempfile::tempdir().unwrap();
        let journal = directory.path();
        let removed = "sha256:removed";
        let other = "sha256:other";
        update_device_status(
            journal,
            other,
            Some("Tablet"),
            Some("ipad"),
            Some("authorized"),
            None,
            None,
            None,
        )
        .unwrap();
        scan_start(
            journal,
            removed,
            "Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let root = holding_root(journal);
        let state = root.join("state.json");
        let read = |path: &Path| {
            serde_json::from_slice::<serde_json::Value>(&fs::read(path).unwrap()).unwrap()
        };
        assert_eq!(read(&state)["scan_owner"]["cid"], removed);
        let next = root
            .join("scan/devices")
            .join(format!("{}.next", device_scan_key(removed)));
        fs::write(&next, b"x").unwrap();
        assert!(revoke_device(journal, removed).is_err());
        fs::remove_file(next).unwrap();
        // Simulate an earlier publication that saved devices but lost the
        // holding state update. No device row can drive the retry.
        let devices = root.join("devices.json");
        let mut saved = read(&devices);
        saved["devices"].as_object_mut().unwrap().remove(removed);
        fs::write(&devices, saved.to_string()).unwrap();
        let collection = journal.join("config/photos-collections/other");
        fs::create_dir_all(&collection).unwrap();
        let broken = collection.join("state.json");
        fs::write(&broken, b"{").unwrap();
        assert!(revoke_device(journal, removed).is_err());
        assert_eq!(fs::read(&broken).unwrap(), b"{");
        assert!(read(&state).get("scan_owner").is_none());
        assert_eq!(read(&state)["scan_active"], false);
        fs::remove_file(broken).unwrap();
        revoke_device(journal, removed).unwrap();
        assert!(read(&devices)["devices"].get(other).is_some());
        assert!(read(&devices)["devices"].get(removed).is_none());
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn strict_revocation_repairs_selection_and_keeps_folder_retry_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid = "sha256:aaa1111111111111111111111111111111111111111111111111111111111111";
        update_device_status(
            root,
            cid,
            Some("phone"),
            Some("iphone"),
            Some("authorized"),
            None,
            None,
            None,
        )
        .unwrap();
        let selection = holding_root(root).join("selection/decisions.json");
        fs::create_dir_all(&selection).unwrap();
        assert!(revoke_device(root, cid).is_err());
        let bytes = fs::read_to_string(holding_root(root).join("devices.json")).unwrap();
        assert!(!bytes.contains(cid));
        fs::remove_dir(&selection).unwrap();
        revoke_device(root, cid).unwrap();
        assert!(selection.is_file());
        // No devices row or last-valid pointer. Even an orphaned scan must
        // leave durable evidence for a retry after the directory is gone.
        let orphan = "sha256:orphan";
        let scan = holding_root(root)
            .join("scan/devices")
            .join(device_scan_key(orphan));
        fs::create_dir_all(&scan).unwrap();
        fs::remove_file(&selection).unwrap();
        fs::create_dir(&selection).unwrap();
        assert!(revoke_device(root, orphan).is_err());
        assert!(!scan.exists());
        let state = fs::read_to_string(holding_root(root).join("state.json")).unwrap();
        assert!(state.contains(orphan));
        fs::remove_dir(&selection).unwrap();
        revoke_device(root, orphan).unwrap();
        assert!(selection.is_file());

        let col = folder_scan_start(
            root,
            cid,
            FolderScanStartRequest {
                folder_id: "camera-roll".to_owned(),
                scan_id: Some("test-a".to_owned()),
                activate: true,
                display_name: None,
                device_name: None,
                device_kind: None,
                access_state: "authorized".to_owned(),
                total_items: 0,
                interpretation: None,
                keep_originals: None,
                facet: None,
                recognized_export: None,
            },
        )
        .unwrap();
        let source = collections::collection_root(root, &col);
        let marker = source.with_file_name(format!(
            ".{}.turned_off.json",
            collections::collection_storage_key(&col)
        ));
        let batch = source.join("scan/batch-000000.json");
        fs::create_dir_all(batch.parent().unwrap()).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&selection, &batch).unwrap();
        #[cfg(windows)]
        fs::write(&batch, b"{").unwrap();
        assert!(revoke_device(root, cid).is_err());
        assert!(source.join("state.json").is_file());
        fs::remove_file(batch).unwrap();
        fs::create_dir(&marker).unwrap();
        assert!(revoke_device(root, cid).is_err());
        assert!(source.join("state.json").is_file());
        fs::remove_dir(&marker).unwrap();
        revoke_device(root, cid).unwrap();
        assert!(marker.is_file());
        assert!(!source.exists());
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn strict_revocation_checks_collection_identity_and_releases_only_owned_work() {
        use serde_json::{Value, json};
        use solstone_core_format::photo_collection::PhotoCollectionRef;
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let col = PhotoCollectionRef::Library {
            collection_id: "android-cloud-b".to_owned(),
            provider: "android_media".to_owned(),
        };
        let cid = "sha256:removed";
        library_collection_scan_start(
            journal,
            &col,
            cid,
            "Pixel",
            "android",
            "authorized",
            1,
            std_catalog(),
            true,
            Some("scan-1"),
            None,
            None,
        )
        .unwrap();
        let path = collection_root(journal, &col);
        let moved = path.with_file_name("different");
        fs::rename(&path, &moved).unwrap();
        assert!(revoke_device(journal, cid).is_err());
        fs::rename(&moved, &path).unwrap();
        let state = path.join("state.json");
        let read = |p: &Path| serde_json::from_slice::<Value>(&fs::read(p).unwrap()).unwrap();
        assert_eq!(read(&state)["scan_owner"]["cid"], cid);
        let wanted = path.join("wanted/state.json");
        let lease = |owner: &str| json!({"kind":"leased","cid":owner,"wanted_revision":"rev","delivery_mode":"preview_512","leased_at":"now","expires_at":"later"});
        let keep = lease("other");
        fs::write(&wanted,json!({"schema":1,"items":{"a":lease(cid),"b":keep},"delivered_revisions":{"done":"v"}}).to_string()).unwrap();
        for _ in 0..2 {
            revoke_device(journal, cid).unwrap();
        }
        assert_eq!(read(&state)["scan_active"], false);
        assert!(read(&state).get("scan_owner").is_none());
        assert_eq!(read(&wanted)["items"], json!({"b":keep}));
        assert_eq!(read(&wanted)["delivered_revisions"], json!({"done":"v"}));
        assert!(
            read(&path.join("devices.json"))["devices"]
                .get(cid)
                .is_none()
        );
    }

    fn std_catalog() -> Vec<SmartAlbumCatalogEntry> {
        vec![
            SmartAlbumCatalogEntry {
                id: "sa-cbm".to_owned(),
                subtype: SMART_CAPTURED_BY_ME,
                title: Some("Captured by Me".to_owned()),
                count: 10,
            },
            SmartAlbumCatalogEntry {
                id: "sa-saved".to_owned(),
                subtype: SMART_RECENTLY_SAVED,
                title: Some("Recently Saved".to_owned()),
                count: 3,
            },
            SmartAlbumCatalogEntry {
                id: "sa-recents".to_owned(),
                subtype: SMART_RECENTS,
                title: Some("Recents".to_owned()),
                count: 15,
            },
        ]
    }

    fn make_row(id: &str, captured_at: &str, smart_subtypes: &[i64]) -> ScanAssetRow {
        ScanAssetRow {
            id: id.to_owned(),
            captured_at: Some(captured_at.to_owned()),
            media_type: "photo".to_owned(),
            albums: smart_subtypes
                .iter()
                .map(|&st| AssetAlbumRef {
                    id: format!("sa-{st}"),
                    kind: "smart".to_owned(),
                    subtype: st,
                    title: None,
                })
                .collect(),
            ..ScanAssetRow::default()
        }
    }

    fn distinct_jpeg(seed: u8) -> Vec<u8> {
        let pixels = ImageBuffer::from_fn(64, 48, |x, y| {
            Rgb([
                (x as u8).wrapping_add(seed),
                (y as u8).wrapping_mul(3).wrapping_add(seed),
                seed.wrapping_mul(17),
            ])
        });
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut out, 85)
            .encode_image(&DynamicImage::ImageRgb8(pixels))
            .unwrap();
        out
    }

    fn generated(text: &str) -> GenerateResponse {
        GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text: text.to_owned(),
            model: "test".to_owned(),
            usage: serde_json::json!({}),
            finish_reason: "stop".to_owned(),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        }))
    }

    struct SeqWire(Mutex<Vec<Result<GenerateResponse, ClientError>>>);

    impl SeqWire {
        fn new(responses: Vec<Result<GenerateResponse, ClientError>>) -> Self {
            Self(Mutex::new(responses))
        }
    }

    impl WireClient for SeqWire {
        fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            let mut guard = self.0.lock().unwrap();
            if guard.is_empty() {
                Ok(generated(
                    r#"{"description":"A sunny trail photo.","visible_text":null,"belonging_class":"lived_moment"}"#,
                ))
            } else {
                guard.remove(0)
            }
        }
    }

    struct StubDetector {
        encoder: Encoder,
        faces: Vec<photo_match::PhotoFaceCandidate>,
    }

    impl PhotoFaceDetector for StubDetector {
        fn detect_photo(
            &self,
            _image_path: &Path,
            _journal: Option<&Path>,
            _with_crops: bool,
        ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
            Ok(DetectedPhotoFaces {
                encoder: self.encoder.clone(),
                width: 512,
                height: 384,
                faces: self.faces.clone(),
            })
        }
    }

    struct BatchOnlyDetector {
        inner: StubDetector,
        groups: Mutex<Vec<usize>>,
    }

    impl PhotoFaceDetector for BatchOnlyDetector {
        fn detect_photo(
            &self,
            _: &Path,
            _: Option<&Path>,
            _: bool,
        ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
            panic!("a batched read loaded a single-photo helper");
        }

        fn detect_photos_batch(
            &self,
            paths: &[std::path::PathBuf],
            journal: Option<&Path>,
            crops: bool,
        ) -> Result<
            Vec<solstone_core_import_sources::photo_faces::PhotoFaceBatchResult>,
            PhotoFaceError,
        > {
            self.groups.lock().unwrap().push(paths.len());
            Ok(paths
                .iter()
                .map(|path| (path.clone(), self.inner.detect_photo(path, journal, crops)))
                .collect())
        }
    }

    struct NoWire;
    impl WireClient for NoWire {
        fn execute(&self, _: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            panic!("vision ran for an already settled or invalid input");
        }
    }
    fn unit_vec(dim: usize) -> Vec<f32> {
        let mut v = vec![0.0_f32; faceprints::WIDTH];
        v[dim] = 1.0;
        v
    }

    fn seed_meeting_person(journal: &Path, entity_id: &str, name: &str, dim: usize) -> Encoder {
        seed_person(journal, entity_id, name, dim, 3, "test-sface-sha256")
    }

    /// A person with `faces` meeting faces on as many days, under the encoder `sha256`.
    fn seed_person(
        journal: &Path,
        entity_id: &str,
        name: &str,
        dim: usize,
        faces_count: usize,
        sha256: &str,
    ) -> Encoder {
        let ent_dir = journal.join("entities").join(entity_id);
        fs::create_dir_all(&ent_dir).unwrap();
        fs::write(
            ent_dir.join("entity.json"),
            serde_json::to_vec(&serde_json::json!({
                "id": entity_id,
                "name": name,
                "type": "Person",
            }))
            .unwrap(),
        )
        .unwrap();

        let encoder = Encoder {
            id: "opencv-sface-2021dec".to_owned(),
            sha256: sha256.to_owned(),
            width: faceprints::WIDTH,
        };
        let mut faces = Vec::new();
        for i in 0..faces_count {
            let mut emb = unit_vec(dim);
            emb[20 + i] = 0.42;
            let norm = emb.iter().map(|x| x * x).sum::<f32>().sqrt();
            for x in &mut emb {
                *x /= norm;
            }
            let day = format!("202611{:02}", 10 + i);
            let seg_dir = journal
                .join("chronicle")
                .join(&day)
                .join("screen")
                .join("100000_300");
            fs::create_dir_all(&seg_dir).unwrap();
            let prefix = faceprints::accumulation::source_prefix("screen.webm");
            let crops_dir = seg_dir.join(format!("{prefix}-crops"));
            fs::create_dir_all(&crops_dir).unwrap();
            let crop_rel = format!("{prefix}-crops/0-{i}.jpg");
            fs::write(seg_dir.join(&crop_rel), distinct_jpeg(40 + i as u8)).unwrap();
            faces.push(Face {
                metadata: Metadata {
                    schema_version: 1,
                    key: FaceKey {
                        day: day.clone(),
                        stream: "screen".to_owned(),
                        stream_layout: "named".to_owned(),
                        segment_key: "100000_300".to_owned(),
                        source_name: "screen.webm".to_owned(),
                        frame_id: i as u64,
                        face_idx: 0,
                    },
                    activities: std::collections::BTreeSet::from([format!(
                        "[\"work\",\"{day}\",\"act-{i}\"]"
                    )]),
                    source: Source::Anchored,
                    label_text: Some(name.to_owned()),
                    quality: 0.90,
                    det_score: 0.95,
                    face_w: 80.0,
                    category: "meeting".to_owned(),
                    crop: Some(crop_rel),
                    added_at: "2026-11-15T00:00:00Z".to_owned(),
                    rejected: false,
                },
                embedding: emb,
            });
        }
        let mut desired = std::collections::BTreeMap::new();
        desired.insert(entity_id.to_owned(), faces);
        // One activity per person, so seeding another person keeps this one's faces.
        faceprints::reconcile(
            journal,
            &format!("[\"work\",\"20261110\",\"act-{entity_id}\"]"),
            &encoder,
            &desired,
        )
        .unwrap();
        encoder
    }

    #[test]
    fn feature_flag_is_on_by_default_and_honors_explicit_false() {
        let dir = tempfile::tempdir().unwrap();
        assert!(photos_library_enabled(dir.path()));
        fs::create_dir_all(dir.path().join("config")).unwrap();
        fs::write(dir.path().join("config/journal.json"), r#"{}"#).unwrap();
        assert!(photos_library_enabled(dir.path()));
        fs::write(
            dir.path().join("config/journal.json"),
            r#"{"photos_library":{"enabled":false}}"#,
        )
        .unwrap();
        assert!(!photos_library_enabled(dir.path()));
        fs::write(
            dir.path().join("config/journal.json"),
            r#"{"photos_library":{"enabled":"true"}}"#,
        )
        .unwrap();
        assert!(!photos_library_enabled(dir.path()));
        fs::write(
            dir.path().join("config/journal.json"),
            r#"{"photos_library":{"enabled":true}}"#,
        )
        .unwrap();
        assert!(photos_library_enabled(dir.path()));
    }

    #[test]
    fn smart_album_contract_fails_loudly_on_subtype_drift() {
        let mut bad_catalog = std_catalog();
        bad_catalog.retain(|c| c.subtype != SMART_CAPTURED_BY_ME);
        let rows = vec![make_row("p1", "2026-11-19T12:00:00Z", &[SMART_RECENTS])];
        let err = validate_smart_album_contract(&rows, Some(&bad_catalog)).unwrap_err();
        assert!(err.0.contains("1000000220"));

        // Title drift under wrong subtype number also fails loudly.
        let mut drifted = make_row("p2", "2026-11-19T12:01:00Z", &[]);
        drifted.albums.push(AssetAlbumRef {
            id: "sa-999".to_owned(),
            kind: "smart".to_owned(),
            subtype: 1_000_000_999,
            title: Some("Captured by Me".to_owned()),
        });
        assert!(validate_smart_album_contract(&[drifted], None).is_err());
    }

    #[test]
    fn rules_v2_owner_marks_hidden_collapse_moments_and_others_rung() {
        let mut rows = Vec::new();
        // Hidden photo with every owner mark MUST stay out.
        let mut hidden = make_row(
            "hidden-1",
            "2026-11-19T10:00:00Z",
            &[SMART_CAPTURED_BY_ME, SMART_HIDDEN],
        );
        hidden.hidden = true;
        hidden.favorite = true;
        hidden.edited = true;
        rows.push(hidden);

        // Screenshot stays out even if favorited.
        let mut ss = make_row(
            "ss-1",
            "2026-11-19T10:01:00Z",
            &[SMART_CAPTURED_BY_ME, SMART_SCREENSHOTS],
        );
        ss.screenshot = true;
        ss.favorite = true;
        rows.push(ss);

        // Video stays out.
        let mut vid = make_row("vid-1", "2026-11-19T10:02:00Z", &[SMART_CAPTURED_BY_ME]);
        vid.media_type = "video".to_owned();
        rows.push(vid);

        // Close shots within 10s (both edited-only): v2 collapses edited-only inside <=10s!
        let mut c1 = make_row("c1", "2026-11-19T12:00:00Z", &[SMART_CAPTURED_BY_ME]);
        c1.edited = true;
        let mut c2 = make_row("c2", "2026-11-19T12:00:04Z", &[SMART_CAPTURED_BY_ME]);
        c2.edited = true;
        rows.push(c1);
        rows.push(c2);

        // Saved photo with regular user album beats Rule 1.
        let mut saved_marked = make_row(
            "saved-marked",
            "2026-11-19T12:15:00Z",
            &[SMART_RECENTLY_SAVED],
        );
        saved_marked.albums.push(AssetAlbumRef {
            id: "user-trip".to_owned(),
            kind: "user".to_owned(),
            subtype: ALBUM_REGULAR,
            title: Some("Trip".to_owned()),
        });
        rows.push(saved_marked);

        // Unmarked saved photo 30 min after own moment -> StageOthersFaceCheck!
        let saved_near = make_row(
            "saved-near",
            "2026-11-19T12:30:00Z",
            &[SMART_RECENTLY_SAVED],
        );
        rows.push(saved_near);

        // Unmarked saved photo 10 hours after own moment -> LeftOut (never staged for faces!).
        let saved_far = make_row("saved-far", "2026-11-19T22:30:00Z", &[SMART_RECENTLY_SAVED]);
        rows.push(saved_far);

        // Unmarked cloud-shared photo 10 min after own moment -> StageOthersFaceCheck!
        let mut shared_near = make_row("shared-near", "2026-11-19T12:10:00Z", &[SMART_RECENTS]);
        shared_near.albums.push(AssetAlbumRef {
            id: "shared-1".to_owned(),
            kind: "user".to_owned(),
            subtype: ALBUM_CLOUD_SHARED,
            title: Some("Family".to_owned()),
        });
        rows.push(shared_near);

        let out = select_library_rows(
            &rows,
            &SelectionConfig::v2(),
            &OwnerCorrections::default(),
            Some(&std_catalog()),
            GeoResolver::shared(),
        )
        .unwrap();

        let by_id: std::collections::BTreeMap<&str, &crate::types::AssetDecision> =
            out.decisions.iter().map(|d| (d.id.as_str(), d)).collect();
        assert_eq!(by_id["hidden-1"].decision, DecisionKind::LeftOut);
        assert_eq!(by_id["hidden-1"].reason, "hidden");
        // Hidden assets must NEVER appear in left_out list.
        assert!(!out.left_out.iter().any(|l| l.id == "hidden-1"));
        assert_eq!(by_id["ss-1"].decision, DecisionKind::LeftOut);
        assert_eq!(by_id["vid-1"].decision, DecisionKind::LeftOut);

        // Edited-only close pair collapsed to 1 kept + 1 collapsed.
        let c_kept = [by_id["c1"].decision, by_id["c2"].decision]
            .iter()
            .filter(|d| **d == DecisionKind::Keep)
            .count();
        assert_eq!(c_kept, 1);
        assert_eq!(by_id["saved-marked"].decision, DecisionKind::Keep);
        assert!(by_id["saved-marked"].admitted_via_owner_mark);
        assert_eq!(
            by_id["saved-near"].decision,
            DecisionKind::StageOthersFaceCheck
        );
        assert_eq!(
            by_id["shared-near"].decision,
            DecisionKind::StageOthersFaceCheck
        );
        assert_eq!(by_id["saved-far"].decision, DecisionKind::LeftOut);
    }

    #[test]
    fn rejected_and_interrupted_photo_copies_leave_owner_controls_intact() {
        struct InterruptRead<'a> {
            journal: &'a Path,
            turn_off: bool,
        }
        impl WireClient for InterruptRead<'_> {
            fn execute(&self, _: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                if self.turn_off {
                    turn_off(self.journal).unwrap();
                } else {
                    set_paused(self.journal, true).unwrap();
                }
                Ok(generated(
                    r#"{"description":"A garden.","visible_text":null,"belonging_class":"lived_moment"}"#,
                ))
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let detector = StubDetector {
            encoder: seed_meeting_person(journal, "person", "Person", 1),
            faces: vec![],
        };
        scan_start(
            journal,
            "device",
            "Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let row = make_row("garden", "2026-11-19T18:00:00Z", &[SMART_CAPTURED_BY_ME]);
        scan_batch(journal, "device", 0, vec![row], Some(1)).unwrap();
        scan_finish(journal, "device", Some(1), None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

        let attempt = |asset, wire: &dyn WireClient| {
            ingest_photo_copy_with(
                journal,
                "device",
                asset,
                None,
                &distinct_jpeg(3),
                None,
                wire,
                &detector,
                &NativePublicationOperations,
            )
        };
        let wire = SeqWire::new(vec![]);
        assert_eq!(
            lease_wanted(journal, "device", 1, None)
                .unwrap()
                .wanted
                .len(),
            1
        );
        assert!(attempt("unknown", &wire).is_err());

        assert!(
            attempt(
                "garden",
                &InterruptRead {
                    journal,
                    turn_off: false
                }
            )
            .is_err()
        );
        assert_eq!(dashboard_state(journal).unwrap().state, "paused");
        assert_eq!(
            mark_wanted_non_copy(journal, "device", "garden", "gone").unwrap(),
            "deferred"
        );
        assert!(lookup_received(journal, "garden", None).unwrap().is_none());

        set_paused(journal, false).unwrap();
        assert!(
            attempt(
                "garden",
                &InterruptRead {
                    journal,
                    turn_off: true
                }
            )
            .is_err()
        );
        assert!(lookup_received(journal, "garden", None).unwrap().is_none());
        assert!(attempt("garden", &wire).is_err());
        assert!(
            lease_wanted(journal, "device", 20, None)
                .unwrap()
                .wanted
                .is_empty()
        );
        assert!(scan_batch(journal, "device", 1, vec![], None).is_err());
        assert!(scan_finish(journal, "device", None, None, None, None).is_err());
        update_device_status(journal, "device", None, None, None, None, None, Some(true)).unwrap();
        assert_eq!(dashboard_state(journal).unwrap().state, "off");
        assert!(!holding_root(journal).exists());
    }

    #[test]
    fn full_scans_keep_each_devices_batches_together_across_restart_and_takeover() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let start = |device, id| {
            scan_start_with_activation(
                journal,
                device,
                "Device",
                "iphone",
                "authorized",
                1,
                std_catalog(),
                true,
                id,
            )
        };
        let batch = |device, id, key| {
            let row = make_row(key, "2026-11-19T18:00:00Z", &[SMART_CAPTURED_BY_ME]);
            scan_batch_for_attempt(journal, device, 0, vec![row], Some(1), id)
        };
        let finish =
            |device, id| scan_finish_for_attempt(journal, device, Some(1), None, None, None, id);
        let delta = || {
            scan_changes(
                journal,
                "ipad",
                vec![],
                vec!["phone-photo".into()],
                Some(vec![]),
                None,
                None,
            )
        };
        let rows = || {
            holding::load_scan_rows(journal)
                .unwrap()
                .into_iter()
                .map(|r| r.id)
                .collect::<Vec<_>>()
        };
        let state_path = holding_root(journal).join("state.json");

        start("phone", Some("first")).unwrap();
        batch("phone", Some("first"), "phone-photo").unwrap();
        assert_eq!(start("ipad", Some("other")).unwrap_err(), SCAN_BUSY);
        assert_eq!(
            batch("ipad", Some("first"), "wrong").unwrap_err(),
            SCAN_RESTART
        );
        assert_eq!(finish("ipad", Some("first")).unwrap_err(), SCAN_RESTART);
        assert_eq!(delta().unwrap_err(), SCAN_BUSY);
        assert_eq!(rebuild_from_plain_json(journal).unwrap_err(), SCAN_BUSY);
        start("phone", Some("first")).unwrap(); // replayed start keeps acknowledged rows
        assert_eq!(rows(), ["phone-photo"]);

        start("phone", Some("second")).unwrap();
        assert_eq!(
            batch("phone", Some("first"), "late").unwrap_err(),
            SCAN_RESTART
        );
        assert_eq!(finish("phone", Some("first")).unwrap_err(), SCAN_RESTART);
        batch("phone", Some("second"), "interrupted").unwrap();
        let mut state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        state["scan_owner"]["last_batch_at"] = "2020-01-01T00:00:00Z".into();
        fs::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(delta().unwrap_err(), SCAN_RESTART);
        start("ipad", Some("other")).unwrap();
        assert_eq!(
            batch("phone", Some("second"), "late").unwrap_err(),
            SCAN_RESTART
        );
        assert_eq!(finish("phone", Some("second")).unwrap_err(), SCAN_RESTART);
        batch("ipad", Some("other"), "tablet-photo").unwrap();
        finish("ipad", Some("other")).unwrap();
        assert_eq!(rows(), ["tablet-photo"]);
        assert_eq!(
            batch("ipad", Some("other"), "late").unwrap_err(),
            SCAN_RESTART
        );

        // Older journals may have staged rows but no scanner identity.
        start("phone", None).unwrap();
        let mut state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        state.as_object_mut().unwrap().remove("scan_owner");
        fs::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(delta().unwrap_err(), SCAN_RESTART);
        assert_eq!(finish("phone", None).unwrap_err(), SCAN_RESTART);
        start("ipad", None).unwrap();
        batch("ipad", None, "legacy-photo").unwrap();
        finish("ipad", None).unwrap();
        assert_eq!(rows(), ["legacy-photo"]);
    }

    #[test]
    fn wanted_leases_rotate_past_failed_exports_and_icloud_waits() {
        use crate::holding::{WantedAssetStatus, load_wanted_state, save_wanted_state};

        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let rows: Vec<_> = (0..6)
            .map(|i| ScanAssetRow {
                favorite: true,
                cloud_id: Some(format!("cloud-asset-{i}")),
                ..make_row(
                    &format!("asset-{i}"),
                    &format!("2026-11-19T18:0{i}:00Z"),
                    &[SMART_CAPTURED_BY_ME],
                )
            })
            .collect();
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            rows.len(),
            std_catalog(),
        )
        .unwrap();
        scan_batch(journal, "phone", 0, rows, Some(6)).unwrap();
        scan_finish(journal, "phone", Some(6), None, Some("authorized"), Some(0)).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();
        let ids = |reply: &crate::types::WantedResponse| {
            reply
                .wanted
                .iter()
                .map(|w| w.asset_id.clone())
                .collect::<Vec<_>>()
        };

        // One JPEG export fails silently, one must wait for iCloud.
        let first = lease_wanted(journal, "phone", 2, None).unwrap();
        assert_eq!(ids(&first), ["asset-5", "asset-4"]);
        let mut item_json = serde_json::to_value(&first.wanted[0]).unwrap();
        assert_eq!(item_json["can_report_gone"], true);
        item_json.as_object_mut().unwrap().remove("can_report_gone");
        assert!(
            !serde_json::from_value::<crate::types::WantedItem>(item_json)
                .unwrap()
                .can_report_gone
        );
        mark_wanted_non_copy(journal, "phone", "asset-4", "icloud_waiting").unwrap();
        let second = lease_wanted(journal, "phone", 2, None).unwrap();
        assert_eq!(ids(&second), ["asset-3", "asset-2"]);
        let third = lease_wanted(journal, "phone", 2, None).unwrap();
        assert_eq!(ids(&third), ["asset-1", "asset-0"]);
        let waiting = lease_wanted(journal, "phone", 2, None).unwrap();
        assert!(waiting.wanted.is_empty());
        assert_eq!(waiting.remaining, 6);

        // A peer can supply the iCloud item now via an opaque `cloud:<sha256>` handle
        // (never exposing the phone's bare local identifier) and cannot steal any live lease.
        let peer = lease_wanted(journal, "tablet", 2, None).unwrap();
        assert_eq!(peer.wanted.len(), 1);
        assert_eq!(peer.wanted[0].cloud_id.as_deref(), Some("cloud-asset-4"));
        assert!(peer.wanted[0].asset_id.starts_with("cloud:"));
        assert!(!peer.wanted[0].can_report_gone);
        assert_eq!(peer.remaining, 5);
        assert_eq!(
            mark_wanted_non_copy(journal, "phone", "asset-4", "icloud_waiting").unwrap(),
            "deferred"
        );
        // Omitted or mismatched cloud_id on a peer non-copy report stays deferred without mutating.
        assert_eq!(
            mark_wanted_non_copy(journal, "tablet", "asset-4", "gone").unwrap(),
            "deferred"
        );
        assert_eq!(
            mark_wanted_non_copy_with_cloud(
                journal,
                "tablet",
                &peer.wanted[0].asset_id,
                Some("cloud-asset-4"),
                "gone",
            )
            .unwrap(),
            "deferred"
        );
        assert_eq!(
            dashboard_state(journal).unwrap().progress.waiting_on_phone,
            6
        );

        // The oldest attempts get another turn after expiry even when newer captures recur.
        let mut state = load_wanted_state(journal).unwrap();
        for (i, id) in ["asset-1", "asset-3", "asset-4"].iter().enumerate() {
            let at = format!("2020-01-01T00:0{i}:00Z");
            state.assets.insert(
                (*id).to_owned(),
                WantedAssetStatus::IcloudWaiting {
                    cid: "phone".to_owned(),
                    at,
                },
            );
        }
        state.assets.insert(
            "asset-5".to_owned(),
            WantedAssetStatus::Leased {
                cid: "phone".to_owned(),
                leased_at: "2019-01-01T00:00:00Z".to_owned(),
                expires_at: "2019-01-01T00:05:00Z".to_owned(),
            },
        );
        save_wanted_state(journal, &state).unwrap();
        let expired = lease_wanted(journal, "phone", 2, None).unwrap();
        assert_eq!(ids(&expired), ["asset-5", "asset-1"]);
        assert_eq!(expired.remaining, 4);
    }

    #[test]
    fn custody_survives_reply_loss_and_pause_before_sense_releases_each_photo() {
        use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW};
        use solstone_core_segment::photo_observation::{
            library_photo_has_outcome, library_photo_is_private,
        };
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let encoder = seed_meeting_person(journal, "person", "Person", 1);
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(journal.join("config/journal.json"), r#"{"photos_library":{"enabled":true},"faces":{"enabled":true,"photo_match_enabled":true}}"#).unwrap();
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let mut a = make_row("one", "2026-12-01T12:00:00Z", &[SMART_CAPTURED_BY_ME]);
        a.favorite = true;
        a.cloud_id = Some("cloud-one".into());
        let mut b = a.clone();
        b.id = "two".into();
        b.cloud_id = None;
        let mut c = b.clone();
        c.id = "three".into();
        c.cloud_id = Some("cloud-three".into());
        c.captured_at = Some("2026-12-01T13:00:00Z".into());
        scan_batch(journal, "phone", 0, vec![a, b, c], None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        assert_eq!(
            lease_wanted(journal, "phone", 3, None)
                .unwrap()
                .wanted
                .len(),
            3
        );
        let jpeg = distinct_jpeg(1);
        let mut paths = Vec::new();
        for asset in ["one", "two", "three"] {
            let CopyIngestOutcome::Received {
                day,
                segment,
                duplicate: false,
                ..
            } = receive_photo_copy(journal, "phone", asset, None, &jpeg, None).unwrap()
            else {
                panic!("expected custody");
            };
            let dir = journal
                .join("chronicle")
                .join(&day)
                .join(PHOTOS_SOURCE)
                .join(&segment);
            assert!(library_photo_is_private(&dir));
            assert!(!library_photo_has_outcome(&dir));
            assert!(
                settled_photo_copy(journal, &day, &segment)
                    .unwrap()
                    .is_none()
            );
            assert!(dir.join("events.jsonl").is_file());
            assert!(dir.join(LIBRARY_PHOTO_INPUT).is_file());
            assert_eq!(fs::read(dir.join(LIBRARY_PHOTO_RAW)).unwrap(), jpeg);
            assert!(!dir.join("original.jpg").exists());
            assert!(!dir.join("photo_observation.json").exists());
            paths.push(dir.join(LIBRARY_PHOTO_RAW));
        }
        assert_ne!(paths[0], paths[1]);
        let CopyIngestOutcome::Received {
            day,
            segment,
            duplicate: true,
            ..
        } = receive_photo_copy(
            journal,
            "ipad",
            "different-local-id",
            Some("cloud-one"),
            &distinct_jpeg(2),
            None,
        )
        .unwrap()
        else {
            panic!("expected existing custody");
        };
        assert_eq!(
            paths[0],
            journal
                .join("chronicle")
                .join(day)
                .join(PHOTOS_SOURCE)
                .join(segment)
                .join(LIBRARY_PHOTO_RAW)
        );
        let before = dashboard_state(journal).unwrap().progress;
        assert_eq!(
            (
                before.transferred,
                before.arrived,
                before.pending_analysis,
                before.in_journal,
                before.waiting_on_phone
            ),
            (3, 0, 3, 0, 0)
        );
        assert!(
            list_landed_photos(journal, None, None, None)
                .unwrap()
                .items
                .is_empty()
        );
        let detector = BatchOnlyDetector {
            inner: StubDetector {
                encoder,
                faces: vec![],
            },
            groups: Mutex::default(),
        };
        let wire = SeqWire::new(vec![
            Ok(generated(
                r#"{"description":"A field","belonging_class":"lived_moment"}"#,
            )),
            Ok(generated(
                r#"{"description":"A wall","belonging_class":"lived_moment"}"#,
            )),
            Ok(generated(
                r#"{"description":"Black pocket","belonging_class":"noise_or_accidental"}"#,
            )),
        ]);
        set_paused(journal, true).unwrap();
        assert!(!process_raw_photo_with(journal, &paths[0], &wire, &detector, &|| false).unwrap());
        assert_eq!(wire.0.lock().unwrap().len(), 3);
        set_paused(journal, false).unwrap();
        let mixed = paths[2].with_file_name("audio.webm");
        fs::write(&mixed, b"independent").unwrap();
        // A live arrival withdraws a background batch between reads. Exactly
        // one reading persists; the next admission reuses it and batches the
        // still-eligible faces, without a repeated call.
        let yielded = process_raw_photo_batch_with_admission(
            journal,
            &paths,
            &wire,
            &detector,
            &|| false,
            &|| wire.0.lock().unwrap().len() == 3,
        );
        assert_eq!(yielded, vec![Ok(false); 3]);
        assert_eq!(wire.0.lock().unwrap().len(), 2);
        assert!(detector.groups.lock().unwrap().is_empty());
        let results = process_raw_photo_batch_with(journal, &paths, &wire, &detector, &|| false);
        assert_eq!(results, vec![Ok(true), Ok(true), Ok(true)]);
        assert_eq!(wire.0.lock().unwrap().len(), 0);
        assert_eq!(*detector.groups.lock().unwrap(), vec![2]);
        let negative = paths[2].parent().unwrap();
        let previous = solstone_core_callosum::read_device_ingest_events(negative)
            .unwrap()
            .records;
        fs::remove_file(negative.join("events.jsonl")).unwrap();
        assert!(matches!(
            receive_photo_copy(
                journal,
                "ipad",
                "alias-three",
                Some("cloud-three"),
                &jpeg,
                None
            )
            .unwrap(),
            CopyIngestOutcome::Received {
                duplicate: true,
                ..
            }
        ));
        assert_eq!(
            solstone_core_callosum::read_device_ingest_events(negative)
                .unwrap()
                .records,
            previous
        );
        assert!(matches!(
            receive_photo_copy(
                journal,
                "ipad",
                "alias-three",
                Some("cloud-three"),
                &jpeg,
                None
            )
            .unwrap(),
            CopyIngestOutcome::Received {
                duplicate: true,
                ..
            }
        ));
        assert_eq!(
            solstone_core_callosum::read_device_ingest_events(negative)
                .unwrap()
                .records,
            previous
        );
        assert!(process_raw_photo_with(journal, &paths[0], &NoWire, &detector, &|| false).unwrap());
        assert!(library_photo_is_private(paths[2].parent().unwrap()));
        assert_eq!(fs::read(mixed).unwrap(), b"independent");
        for path in &paths {
            assert!(!path.exists());
            assert!(!path.with_file_name(LIBRARY_PHOTO_INPUT).exists());
            assert!(library_photo_has_outcome(path.parent().unwrap()));
        }
        let after = dashboard_state(journal).unwrap().progress;
        assert_eq!(
            (after.transferred, after.pending_analysis, after.in_journal),
            (3, 0, 2)
        );
        let obs1 = read_photo_observation(paths[0].parent().unwrap()).unwrap();
        let obs2 = read_photo_observation(paths[1].parent().unwrap()).unwrap();
        assert_eq!(obs1.time.captured_at, obs2.time.captured_at);
        assert_ne!(obs1.source.asset_id, obs2.source.asset_id);
    }

    #[test]
    fn only_the_empty_photoshop_iptc_container_is_accepted_on_library_jpegs() {
        use solstone_core_import_sources::image::reduced_library_jpeg_is_raster_only;
        fn tagged(jpeg: &[u8], payload: &[u8]) -> Vec<u8> {
            let mut out = Vec::from(&jpeg[..2]);
            out.extend_from_slice(&[0xff, 0xed]);
            out.extend_from_slice(&u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
            out.extend_from_slice(payload);
            out.extend_from_slice(&jpeg[2..]);
            out
        }
        fn resource(id: u16, data: &[u8]) -> Vec<u8> {
            let mut out = b"8BIM".to_vec();
            out.extend_from_slice(&id.to_be_bytes());
            out.extend_from_slice(&[0, 0]);
            out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
            out.extend_from_slice(data);
            if data.len() % 2 == 1 {
                out.push(0);
            }
            out
        }
        let jpeg = distinct_jpeg(3);
        let prefix = b"Photoshop 3.0\0";
        let digest = resource(
            0x0425,
            &[
                0xd4, 0x1d, 0x8c, 0xd9, 0x8f, 0x00, 0xb2, 0x04, 0xe9, 0x80, 0x09, 0x98, 0xec, 0xf8,
                0x42, 0x7e,
            ],
        );
        let empty = [prefix.as_slice(), &resource(0x0404, &[]), &digest].concat();
        assert!(reduced_library_jpeg_is_raster_only(&tagged(&jpeg, &empty)));
        let caption = [prefix.as_slice(), &resource(0x0404, b"caption"), &digest].concat();
        assert!(!reduced_library_jpeg_is_raster_only(&tagged(
            &jpeg, &caption
        )));
        let extra = [empty.as_slice(), &resource(0x0408, b"other")].concat();
        assert!(!reduced_library_jpeg_is_raster_only(&tagged(&jpeg, &extra)));
        assert!(!reduced_library_jpeg_is_raster_only(&tagged(
            &jpeg,
            &empty[..empty.len() - 1]
        )));
    }

    #[test]
    fn source_revision_reconciles_learned_cloud_identity_and_withdrawn_metadata() {
        use solstone_core_format::content::LIBRARY_PHOTO_RAW;
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let mut a = make_row("a", "2026-12-01T12:00:00Z", &[SMART_CAPTURED_BY_ME]);
        a.favorite = true;
        a.location = Some(AssetLocation {
            latitude: 12.,
            longitude: 4.,
            horizontal_accuracy_m: None,
            altitude: None,
        });
        a.extended = Some(AssetExtended {
            caption: Some("an obsolete caption".into()),
            ..Default::default()
        });
        scan_batch(journal, "phone", 0, vec![a.clone()], None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        lease_wanted(journal, "phone", 1, None).unwrap();
        let jpeg = distinct_jpeg(4);
        let mut tagged = jpeg[..2].to_vec();
        tagged.extend_from_slice(b"\xff\xe1\x00\x0aExif\0\0xx");
        tagged.extend_from_slice(&jpeg[2..]);
        assert!(matches!(
            receive_photo_copy(journal, "phone", "a", None, &tagged, None),
            Err(PhotoCopyError::Invalid(_))
        ));
        assert!(matches!(
            receive_photo_copy(journal, "phone", "a", None, &jpeg[..jpeg.len() - 2], None),
            Err(PhotoCopyError::Invalid(_))
        ));
        let CopyIngestOutcome::Received {
            day,
            segment,
            receipt_id,
            ..
        } = receive_photo_copy(journal, "phone", "a", None, &jpeg, None).unwrap()
        else {
            panic!("missing receipt")
        };
        let dir = journal
            .join("chronicle")
            .join(day)
            .join(PHOTOS_SOURCE)
            .join(segment);
        let original_input =
            fs::read(dir.join(solstone_core_format::content::LIBRARY_PHOTO_INPUT)).unwrap();
        let original_wanted = crate::holding::load_wanted_state(journal).unwrap();
        a.location = None;
        a.extended = None;
        a.cloud_id = Some("learned".into());
        let mut b = a.clone();
        b.id = "b".into();
        scan_changes(
            journal,
            "phone",
            vec![a.clone(), b.clone()],
            Vec::new(),
            None,
            None,
            None,
        )
        .unwrap();
        assert!(
            lease_wanted(journal, "tablet", 2, None)
                .unwrap()
                .wanted
                .is_empty()
        );
        let replay = || {
            receive_photo_copy(
                journal,
                "tablet",
                "b",
                Some("learned"),
                &distinct_jpeg(9),
                None,
            )
            .unwrap()
        };
        assert!(
            matches!(replay(),CopyIngestOutcome::Received{receipt_id:ref r,duplicate:true,..} if r==&receipt_id)
        );
        let detector = StubDetector {
            encoder: seed_meeting_person(journal, "p", "Person", 3),
            faces: vec![],
        };
        assert!(
            process_raw_photo_with(
                journal,
                &dir.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![]),
                &detector,
                &|| false
            )
            .unwrap()
        );
        let obs = read_photo_observation(&dir).unwrap();
        assert!(obs.owner_caption.is_none());
        assert!(!dir.join("location.jsonl").exists());
        assert!(
            matches!(replay(),CopyIngestOutcome::Received{receipt_id:ref r,duplicate:true,settled:Some(_),..} if r==&receipt_id)
        );
        // Recreate the post-verdict/pre-ledger crash and then learn a new alias.
        fs::remove_dir_all(journal.join("config/photos/received")).unwrap();
        fs::write(
            dir.join(solstone_core_format::content::LIBRARY_PHOTO_INPUT),
            original_input,
        )
        .unwrap();
        crate::holding::save_wanted_state(journal, &original_wanted).unwrap();
        a.cloud_id = Some("learned-after-verdict".into());
        b.cloud_id = a.cloud_id.clone();
        scan_changes(
            journal,
            "phone",
            vec![a.clone(), b.clone()],
            Vec::new(),
            None,
            None,
            None,
        )
        .unwrap();
        assert!(
            matches!(receive_photo_copy(journal,"tablet","b",Some("learned-after-verdict"),&jpeg,None).unwrap(),
            CopyIngestOutcome::Received{duplicate:true,ref receipt_id,settled:Some(_),..} if !receipt_id.is_empty())
        );
        // A stale cloud ledger survives loss of the first kept JPEG. The
        // replacement arrives while the local asset temporarily lacks its cloud ID.
        fs::write(dir.join("original.jpg"), b"truncated").unwrap();
        a.cloud_id = None;
        scan_changes(
            journal,
            "phone",
            vec![a.clone()],
            vec![b.id.clone()],
            None,
            None,
            None,
        )
        .unwrap();
        let retry = lease_wanted(journal, "phone", 2, None).unwrap();
        assert_eq!(retry.wanted.len(), 1);
        assert_eq!(retry.wanted[0].asset_id, a.id);
        let CopyIngestOutcome::Received {
            day,
            segment,
            receipt_id: replacement,
            duplicate: false,
            ..
        } = receive_photo_copy(journal, "phone", "a", None, &jpeg, None).unwrap()
        else {
            panic!("missing replacement")
        };
        assert_ne!(replacement, receipt_id);
        let newer = journal
            .join("chronicle")
            .join(day)
            .join(PHOTOS_SOURCE)
            .join(segment);
        assert!(
            process_raw_photo_with(
                journal,
                &newer.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![]),
                &detector,
                &|| false
            )
            .unwrap()
        );
        a.cloud_id = b.cloud_id.clone();
        scan_changes(journal, "phone", vec![a, b], Vec::new(), None, None, None).unwrap();
        assert!(
            lease_wanted(journal, "tablet", 2, None)
                .unwrap()
                .wanted
                .is_empty()
        );
        assert!(
            matches!(receive_photo_copy(journal,"tablet","b",Some("learned-after-verdict"),&jpeg,None).unwrap(),
            CopyIngestOutcome::Received{duplicate:true,receipt_id,settled:Some(_),..} if receipt_id == replacement)
        );
        assert_eq!(
            list_landed_photos(journal, None, None, None)
                .unwrap()
                .items
                .len(),
            1
        );
    }

    #[test]
    fn stray_coordinate_and_malformed_kept_proof_release_only_the_affected_lease() {
        use solstone_core_format::content::{LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT};
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            3,
            std_catalog(),
        )
        .unwrap();
        let mut a = make_row("a", "2026-12-01T13:00:00Z", &[SMART_CAPTURED_BY_ME]);
        a.favorite = true;
        let mut b = a.clone();
        b.id = "b".into();
        let mut c = a.clone();
        c.id = "c".into();
        scan_batch(journal, "phone", 0, vec![a, b], None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        assert_eq!(
            lease_wanted(journal, "phone", 2, None)
                .unwrap()
                .wanted
                .len(),
            2
        );
        let jpeg = distinct_jpeg(2);
        let receive = |asset: &str| {
            let CopyIngestOutcome::Received {
                day,
                segment,
                duplicate: false,
                ..
            } = receive_photo_copy(journal, "phone", asset, None, &jpeg, None).unwrap()
            else {
                panic!("missing custody")
            };
            journal
                .join("chronicle")
                .join(day)
                .join(PHOTOS_SOURCE)
                .join(segment)
        };
        let absent = receive("a");
        let landed = receive("b");
        let detector = StubDetector {
            encoder: seed_meeting_person(journal, "p", "Person", 0),
            faces: vec![],
        };
        assert!(
            process_raw_photo_with(
                journal,
                &landed.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![]),
                &detector,
                &|| false
            )
            .unwrap()
        );
        assert!(matches!(
            crate::holding::load_wanted_state(journal)
                .unwrap()
                .assets
                .get("b"),
            Some(crate::holding::WantedAssetStatus::Landed { .. })
        ));
        fs::remove_dir_all(&absent).unwrap();
        fs::write(&absent, b"unrelated file").unwrap();
        let marker = landed.join(LIBRARY_PHOTO_RESULT);
        fs::write(&marker, b"{partial").unwrap();
        // Adding C changes selection and triggers reconciliation of A before
        // the lease walk encounters B's damaged verdict.
        scan_changes(journal, "phone", vec![c], Vec::new(), None, None, None).unwrap();
        let leases = lease_wanted(journal, "phone", 3, None).unwrap().wanted;
        let mut ids: Vec<_> = leases.iter().map(|lease| lease.asset_id.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["a", "b", "c"]);
        assert_ne!(receive("a"), absent);
        assert_ne!(receive("b"), landed);
        assert_eq!(fs::read(absent).unwrap(), b"unrelated file");
        assert_eq!(fs::read(marker).unwrap(), b"{partial");
    }

    #[test]
    fn receipt_recovery_handles_restore_corruption_and_partial_cleanup() {
        use solstone_core_format::content::{
            LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ, LIBRARY_PHOTO_RESULT,
        };

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            2,
            std_catalog(),
        )
        .unwrap();
        let mut one = make_row("one", "2026-12-01T13:00:00Z", &[SMART_CAPTURED_BY_ME]);
        one.favorite = true;
        let mut two = one.clone();
        two.id = "two".into();
        scan_batch(journal, "phone", 0, vec![one, two], None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        let jpeg = distinct_jpeg(2);
        let get = |asset: &str| {
            let CopyIngestOutcome::Received { day, segment, .. } =
                receive_photo_copy(journal, "phone", asset, None, &jpeg, None).unwrap()
            else {
                panic!("missing receipt")
            };
            journal
                .join("chronicle")
                .join(day)
                .join(PHOTOS_SOURCE)
                .join(segment)
        };
        let first = lease_wanted(journal, "phone", 1, None)
            .unwrap()
            .wanted
            .remove(0)
            .asset_id;
        let dir = get(&first);
        let second = lease_wanted(journal, "phone", 1, None)
            .unwrap()
            .wanted
            .remove(0)
            .asset_id;
        // B already owns a lease when a restore drops A's segment. A's
        // reservation must not let B settle at A's temporarily vacant path.
        let missing = journal.join("temporarily-removed-A");
        fs::rename(&dir, &missing).unwrap();
        let second_before_restore = get(&second);
        assert_ne!(dir, second_before_restore);
        // An independently restored directory may nevertheless occupy that
        // coordinate. Cleaning A must leave its other identity untouched.
        fs::create_dir_all(&dir).unwrap();
        fs::copy(
            second_before_restore.join(LIBRARY_PHOTO_INPUT),
            dir.join(LIBRARY_PHOTO_INPUT),
        )
        .unwrap();
        fs::write(dir.join("audio.webm"), b"independent").unwrap();
        let again = lease_wanted(journal, "phone", 1, None).unwrap();
        assert_eq!(again.wanted[0].asset_id, first);
        assert_eq!(fs::read(dir.join("audio.webm")).unwrap(), b"independent");
        assert!(dir.join(LIBRARY_PHOTO_INPUT).is_file());
        let dir = get(&first);
        let raw = dir.join(LIBRARY_PHOTO_RAW);
        let detector = StubDetector {
            encoder: seed_meeting_person(journal, "p", "Person", 0),
            faces: vec![],
        };
        fs::write(&raw, distinct_jpeg(8)).unwrap();
        assert!(process_raw_photo_with(journal, &raw, &NoWire, &detector, &|| false).is_err());
        assert!(!dir.join("original.jpg").exists());
        assert_eq!(
            lease_wanted(journal, "phone", 1, None).unwrap().wanted[0].asset_id,
            first
        );
        let dir = get(&first);
        let raw = dir.join(LIBRARY_PHOTO_RAW);
        // A backed-up wanted reservation and pending marker alone owe another phone copy.
        fs::remove_file(dir.join(LIBRARY_PHOTO_INPUT)).unwrap();
        fs::remove_file(&raw).unwrap();
        assert_eq!(
            lease_wanted(journal, "phone", 1, None).unwrap().wanted[0].asset_id,
            first
        );
        let old_dir = get(&first);
        let day_root = old_dir.parent().unwrap();
        fs::remove_dir_all(day_root).unwrap();
        assert_eq!(
            lease_wanted(journal, "phone", 2, None)
                .unwrap()
                .wanted
                .len(),
            2
        );
        fs::create_dir_all(day_root).unwrap();
        // The unacknowledged restored reservations obtain new source-owned coordinates.
        let dir2 = get(&second);
        let new_dir = get(&first);
        fs::write(new_dir.join("audio.webm"), b"unrelated").unwrap();
        // Simulate loss after the durable disposition, before deletion of the last raw copy.
        let input: serde_json::Value =
            serde_json::from_slice(&fs::read(new_dir.join(LIBRARY_PHOTO_INPUT)).unwrap()).unwrap();
        fs::write(new_dir.join(LIBRARY_PHOTO_RESULT),serde_json::to_vec(&serde_json::json!({"status":"left_out","reason":"noise","receipt_id":input["receipt"]["receipt_id"]})).unwrap()).unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &new_dir.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false
            )
            .unwrap()
        );
        assert_eq!(fs::read(new_dir.join("audio.webm")).unwrap(), b"unrelated");
        assert!(!new_dir.join(LIBRARY_PHOTO_RAW).exists());
        // Source-off between installing a positively qualified original and committing its result.
        fs::write(
            dir2.join(LIBRARY_PHOTO_READ),
            r#"{"publishing":true,"reading":{"ThinkingOff":{"reason":"owner hold"}}}"#,
        )
        .unwrap();
        fs::write(dir2.join("original.jpg"), &jpeg).unwrap();
        fs::write(dir2.join("audio.webm"), b"other").unwrap();
        turn_off(journal).unwrap();
        assert!(!dir2.join("original.jpg").exists());
        assert!(!dir2.join(LIBRARY_PHOTO_INPUT).exists());
        assert!(dir2.join("audio.webm").exists());
        assert!(!holding_root(journal).exists());
    }

    #[test]
    fn full_lifecycle_sqlite_rebuild_two_devices_others_face_noise_trash_and_turn_off_suppression()
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        // Seed Alice meeting faceprint + enable faces.enabled (keep photo_match_enabled OFF).
        let encoder = seed_meeting_person(journal, "ent-alice", "Alice", 3);
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"photos_library":{"enabled":true},"faces":{"enabled":true}}"#,
        )
        .unwrap();

        // 1. Scan metadata only (include a hidden asset to verify server-side refusal).
        scan_start(
            journal,
            "dev-iphone-1",
            "Test iPhone",
            "iphone",
            "authorized",
            5,
            std_catalog(),
        )
        .unwrap();
        let mut p1 = make_row(
            "asset-own-1",
            "2026-11-19T18:00:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        p1.cloud_id = Some("cloud-own-1".to_owned());
        p1.location = Some(AssetLocation {
            latitude: 40.0150,
            longitude: -105.2705,
            horizontal_accuracy_m: Some(12.0),
            altitude: None,
        });
        p1.extended = Some(AssetExtended {
            caption: Some("Afternoon walk".to_owned()),
            original_filename: Some("IMG_1001.HEIC".to_owned()),
            ..AssetExtended::default()
        });
        let p_noise = make_row(
            "asset-noise-1",
            "2026-11-19T18:10:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        let p_gone = make_row(
            "asset-gone-1",
            "2026-11-19T18:20:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        let p_others_yes = make_row(
            "asset-others-yes",
            "2026-11-19T18:30:00Z",
            &[SMART_RECENTLY_SAVED],
        );
        let p_others_no = make_row(
            "asset-others-no",
            "2026-11-19T18:35:00Z",
            &[SMART_RECENTLY_SAVED],
        );
        let mut p_hidden = make_row(
            "asset-hidden",
            "2026-11-19T18:05:00Z",
            &[SMART_CAPTURED_BY_ME, SMART_HIDDEN],
        );
        p_hidden.hidden = true;

        scan_batch(
            journal,
            "dev-iphone-1",
            0,
            vec![p1, p_noise, p_gone, p_others_yes, p_others_no, p_hidden],
            Some(5),
        )
        .unwrap();
        let summary_before = scan_finish(
            journal,
            "dev-iphone-1",
            Some(5),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        // Hidden asset was dropped before storage.
        assert_eq!(summary_before.total_assets, 5);
        assert_eq!(summary_before.kept, 3);
        assert_eq!(summary_before.staged_others_face_check, 2);

        // Holding area files are NEVER indexed or offered to agents.
        assert_eq!(
            classify("config/photos-library/selection/decisions.json"),
            ContentResolution::Unrecognized
        );

        // 2. Delete SQLite cache and rebuild -> identical decisions_sha256!
        let db = sqlite_cache_path(journal);
        assert!(db.is_file());
        fs::remove_file(&db).unwrap();
        assert!(!db.is_file());
        let rebuilt = rebuild_from_plain_json(journal).unwrap();
        assert_eq!(
            rebuilt.summary.decisions_sha256,
            summary_before.decisions_sha256
        );
        assert!(db.is_file());

        // 3. Before owner chooses range: ZERO wanted items!
        let state_before = dashboard_state(journal).unwrap();
        assert_eq!(state_before.state, "setting_up");
        assert_eq!(state_before.substate, "choose");
        assert!(
            lease_wanted(journal, "dev-iphone-1", 20, None)
                .unwrap()
                .wanted
                .is_empty()
        );

        // 4. Owner chooses "all" -> wanted list publishes newest-first & leases per device!
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();
        let leased_1 = lease_wanted(journal, "dev-iphone-1", 3, Some(300)).unwrap();
        assert_eq!(leased_1.wanted.len(), 3);
        // Second device does NOT get items actively leased by device 1.
        let leased_2 = lease_wanted(journal, "dev-ipad-2", 10, Some(300)).unwrap();
        for item in &leased_2.wanted {
            assert!(!leased_1.wanted.iter().any(|a| a.asset_id == item.asset_id));
        }

        // 5. Deliver asset-own-1 -> lands in syncing `photos` stream with GPS sighting & observation!
        let wire = SeqWire::new(vec![
            Ok(generated(
                r#"{"description":"Trees along a sunny creek path.","visible_text":"TRAIL 4","belonging_class":"lived_moment"}"#,
            )),
            Ok(generated(
                r#"{"description":"Blurry dark inside of a pocket.","visible_text":null,"belonging_class":"noise_or_accidental"}"#,
            )),
            Ok(generated(
                r#"{"description":"Alice smiling at an outdoor cafe.","visible_text":null,"belonging_class":"lived_moment"}"#,
            )),
        ]);
        let no_face_detector = StubDetector {
            encoder: encoder.clone(),
            faces: vec![],
        };
        let alice_detector = StubDetector {
            encoder: encoder.clone(),
            faces: vec![photo_match::PhotoFaceCandidate {
                face_idx: 0,
                bbox: [100.0, 90.0, 88.0, 88.0],
                det_score: 0.96,
                sharpness: 350.0,
                quality: 0.90,
                embedding: unit_vec(3),
                crop_jpeg: Some(distinct_jpeg(77)),
            }],
        };

        let out1 = ingest_photo_copy_with(
            journal,
            "dev-ipad-2",
            "asset-own-1",
            Some("cloud-own-1"),
            &distinct_jpeg(1),
            None,
            &wire,
            &no_face_detector,
            &NativePublicationOperations,
        )
        .unwrap();
        let (day1, stream1, seg1) = match out1 {
            CopyIngestOutcome::Landed {
                day,
                stream,
                segment,
            } => (day, stream, segment),
            other => panic!("expected Landed, got {other:?}"),
        };
        assert_eq!(stream1, PHOTOS_SOURCE);
        assert!(is_syncing_source_stream(journal, &stream1));
        let seg1_dir = journal
            .join("chronicle")
            .join(&day1)
            .join(&stream1)
            .join(&seg1);
        assert!(seg1_dir.join("location.jsonl").is_file());
        let obs1 = read_photo_observation(&seg1_dir).unwrap();
        assert_eq!(obs1.state, PhotoObservationState::Ready);
        assert_eq!(obs1.time.time_source, "capture");
        assert_eq!(obs1.belonging_class, Some(BelongingClass::LivedMoment));
        assert_eq!(
            obs1.owner_caption.as_ref().map(|c| c.text.as_str()),
            Some("Afternoon walk")
        );
        assert_eq!(
            obs1.visible_text.as_ref().map(|v| v.text.as_str()),
            Some("TRAIL 4")
        );
        assert!(matches!(
            resolve_photo_observation(journal, &obs1.reference()),
            PhotoObservationResolution::Resolved(_)
        ));

        // Second device sending the same library photo via cloud_id produces NO second copy!
        let dup = ingest_photo_copy_with(
            journal,
            "dev-iphone-1",
            "different-iphone-local-id",
            Some("cloud-own-1"),
            &distinct_jpeg(2),
            None,
            &wire,
            &no_face_detector,
            &NativePublicationOperations,
        )
        .unwrap();
        assert!(matches!(dup, CopyIngestOutcome::AlreadyReceived { .. }));

        // 6. Noise copy is NOT kept and joins left-out noise counts!
        //    (Submitted by scanning owner `dev-iphone-1` because `asset-noise-1` is local-only.)
        let noise_out = ingest_photo_copy_with(
            journal,
            "dev-iphone-1",
            "asset-noise-1",
            None,
            &distinct_jpeg(3),
            None,
            &wire,
            &no_face_detector,
            &NativePublicationOperations,
        )
        .unwrap();
        assert_eq!(
            noise_out,
            CopyIngestOutcome::LeftOut {
                reason: "noise".to_owned()
            }
        );

        // 7. Others'-photos rung: no face match -> discarded without chronicle write;
        //    calibrated Alice face match -> kept!
        let others_no_out = ingest_photo_copy_with(
            journal,
            "dev-iphone-1",
            "asset-others-no",
            None,
            &distinct_jpeg(4),
            None,
            &wire,
            &no_face_detector,
            &NativePublicationOperations,
        )
        .unwrap();
        assert_eq!(
            others_no_out,
            CopyIngestOutcome::LeftOut {
                reason: "others_no_face_match".to_owned()
            }
        );
        let others_yes_out = ingest_photo_copy_with(
            journal,
            "dev-iphone-1",
            "asset-others-yes",
            None,
            &distinct_jpeg(5),
            None,
            &wire,
            &alice_detector,
            &NativePublicationOperations,
        )
        .unwrap();
        assert!(matches!(others_yes_out, CopyIngestOutcome::Landed { .. }));

        // 8. Removed asset reported "gone" leaves wanted list cleanly.
        assert_eq!(
            mark_wanted_non_copy(journal, "dev-iphone-1", "asset-gone-1", "gone").unwrap(),
            "gone"
        );
        assert!(
            lease_wanted(journal, "dev-iphone-1", 20, None)
                .unwrap()
                .wanted
                .is_empty()
        );

        // 9. List landed photos & trash asset-own-1 via chosen-set trash.
        let page = list_landed_photos(journal, None, None, None).unwrap();
        assert_eq!(page.items.len(), 2);
        let trashed = trash_chosen_photos(
            journal,
            &[TrashSegmentRef {
                day: day1.clone(),
                stream: stream1.clone(),
                segment: seg1.clone(),
            }],
            None,
        )
        .unwrap();
        assert_eq!(trashed.moved, 1);
        assert_eq!(
            resolve_photo_observation(journal, &obs1.reference()),
            PhotoObservationResolution::NotFound
        );

        // 10. Turn off photos -> holding area completely deleted, landed photo #2 stays!
        let off_state = turn_off(journal).unwrap();
        assert!(!holding_root(journal).exists());
        assert_eq!(off_state.state, "off");
        assert_eq!(off_state.progress.in_journal, 1);

        // 11. Turn back on and rescan the EXACT same library -> trashed asset-own-1
        //     is NEVER asked for again!
        scan_start(
            journal,
            "dev-iphone-1",
            "Test iPhone",
            "iphone",
            "authorized",
            2,
            std_catalog(),
        )
        .unwrap();
        let mut p1_again = make_row(
            "asset-own-1",
            "2026-11-19T18:00:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        p1_again.cloud_id = Some("cloud-own-1".to_owned());
        let p_brand_new = make_row(
            "asset-brand-new",
            "2026-11-20T12:00:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        scan_batch(
            journal,
            "dev-iphone-1",
            0,
            vec![p1_again, p_brand_new],
            Some(2),
        )
        .unwrap();
        scan_finish(
            journal,
            "dev-iphone-1",
            Some(2),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();
        let after_rescan = lease_wanted(journal, "dev-iphone-1", 20, None).unwrap();
        assert_eq!(after_rescan.wanted.len(), 1);
        assert_eq!(after_rescan.wanted[0].asset_id, "asset-brand-new");
    }

    #[test]
    fn turn_off_before_any_photo_lands_persists_off_state_and_blocks_changes_until_rescan() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        scan_start(
            journal,
            "dev-iphone-1",
            "Test Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let p1 = make_row(
            "asset-own-1",
            "2026-11-19T18:00:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        scan_batch(journal, "dev-iphone-1", 0, vec![p1], Some(1)).unwrap();
        scan_finish(
            journal,
            "dev-iphone-1",
            Some(1),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();

        // Turn off directly from the choose screen (zero photos landed, no received/ dir).
        let off = turn_off(journal).unwrap();
        assert!(!holding_root(journal).exists());
        assert_eq!(off.state, "off");
        assert_eq!(off.substate, "off");
        assert_eq!(off.progress.in_journal, 0);

        // Incremental scan_changes cannot resurrect the holding area while turned off.
        assert!(scan_changes(journal, "dev-iphone-1", vec![], vec![], None, None, None).is_err());
        assert_eq!(dashboard_state(journal).unwrap().state, "off");

        assert!(
            scan_start_with_activation(
                journal,
                "dev-iphone-1",
                "Test Phone",
                "iphone",
                "authorized",
                1,
                std_catalog(),
                false,
                None
            )
            .is_err()
        );
        assert!(!holding_root(journal).exists());

        // Re-enabling via an explicit scan_start clears the off marker cleanly.
        scan_start(
            journal,
            "dev-iphone-1",
            "Test Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        assert_eq!(dashboard_state(journal).unwrap().state, "setting_up");
    }

    #[test]
    fn fresh_photos_and_retries_are_offered_past_the_former_processing_cap() {
        use sha2::{Digest, Sha256};

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        // One source photo makes the nearby saved photos conditional.
        seed_meeting_person(journal, "alice", "Alice", 3);
        let mut rows = vec![ScanAssetRow {
            cloud_id: Some("cloud-own".to_owned()),
            ..make_row("own", "2026-11-19T18:00:00Z", &[SMART_CAPTURED_BY_ME])
        }];
        for n in 0..67 {
            rows.push(ScanAssetRow {
                cloud_id: Some(format!("cloud-other-{n:02}")),
                ..make_row(
                    &format!("other-{n:02}"),
                    &format!("2026-11-19T18:{:02}:{:02}Z", 10 + n / 60, n % 60),
                    &[SMART_RECENTLY_SAVED],
                )
            });
        }
        receipt::set_up(journal, rows, RangeSpec::Preset("all".into()));
        let jpeg = distinct_jpeg(3);
        let receive = |cid: &str, item: &types::WantedItem| {
            assert!(matches!(
                receive_photo_copy(
                    journal,
                    cid,
                    &item.asset_id,
                    item.cloud_id.as_deref(),
                    &jpeg,
                    None
                )
                .unwrap(),
                CopyIngestOutcome::Received {
                    duplicate: false,
                    ..
                }
            ));
        };
        let wait = |cid: &str, item: &types::WantedItem| {
            assert_eq!(
                mark_wanted_non_copy_with_cloud(
                    journal,
                    cid,
                    &item.asset_id,
                    item.cloud_id.as_deref(),
                    "icloud_waiting"
                )
                .unwrap(),
                "icloud_waiting"
            );
        };
        let pending = || dashboard_state(journal).unwrap().progress.pending_analysis;

        // Fill the former cap once. Two conditional copies await a retry and
        // the oldest conditional and the ordinary photo are still fresh.
        let first = lease_wanted(journal, "phone", 66, None).unwrap();
        assert_eq!(first.wanted.len(), 66);
        assert!(!first.backpressured);
        for (i, item) in first.wanted.iter().enumerate() {
            assert_eq!(item.reason_kind, "others_face_check");
            if i < 64 {
                receive("phone", item);
            } else {
                wait("phone", item);
            }
        }
        assert_eq!(pending(), 64);

        let page = |cid: &str, expected: &[&str]| {
            let reply = lease_wanted(journal, cid, 20, None).unwrap();
            assert_eq!(reply.remaining, 0);
            assert!(!reply.backpressured);
            let mut clouds = Vec::new();
            for item in &reply.wanted {
                let cloud = item.cloud_id.as_deref().unwrap();
                let digest = Sha256::digest(format!("cloud:{cloud}"));
                assert_eq!(item.asset_id, format!("cloud:{digest:x}"));
                assert!(!item.can_report_gone);
                clouds.push(cloud);
            }
            clouds.sort_unstable();
            assert_eq!(clouds, expected);
            reply.wanted
        };
        let waiting = |cid: &str, items: &[types::WantedItem]| {
            for item in items {
                wait(cid, item);
            }
            let same_peer = lease_wanted(journal, cid, 20, None).unwrap();
            assert!(same_peer.wanted.is_empty());
            assert_eq!(same_peer.remaining, items.len());
        };

        // Fresh copies come first, then mixed retries, then only conditional retries.
        let fresh = page(
            "tablet",
            &[
                "cloud-other-00",
                "cloud-other-01",
                "cloud-other-02",
                "cloud-own",
            ],
        );
        assert_eq!(fresh[0].cloud_id.as_deref(), Some("cloud-other-00"));
        assert_eq!(fresh[0].reason_kind, "others_face_check");
        assert_eq!(fresh[1].cloud_id.as_deref(), Some("cloud-own"));
        receive("tablet", &fresh[0]);
        assert_eq!(pending(), 65);
        waiting("tablet", &fresh[1..]);

        let mut mixed = page("laptop", &["cloud-other-01", "cloud-other-02", "cloud-own"]);
        let ordinary = mixed
            .iter()
            .position(|item| item.reason_kind == "keep")
            .unwrap();
        let own = mixed.remove(ordinary);
        assert_eq!(own.cloud_id.as_deref(), Some("cloud-own"));
        receive("laptop", &own);
        assert_eq!(pending(), 66);
        waiting("laptop", &mixed);

        for item in page("desktop", &["cloud-other-01", "cloud-other-02"]) {
            assert_eq!(item.reason_kind, "others_face_check");
            receive("desktop", &item);
        }
        assert_eq!(pending(), 68);
        assert!(page("desktop", &[]).is_empty());
    }

    #[test]
    fn others_face_check_respects_photo_match_enabled_and_counts_pending_as_waiting() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let _encoder = seed_meeting_person(journal, "ent-alice", "Alice", 3);

        // With faces.enabled=true and photo_match_enabled=false, selection face queries stay OFF.
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"faces":{"enabled":true,"photo_match_enabled":false}}"#,
        )
        .unwrap();
        assert!(!can_run_others_face_check(journal));

        scan_start(
            journal,
            "dev-iphone-1",
            "Test Phone",
            "iphone",
            "authorized",
            2,
            std_catalog(),
        )
        .unwrap();
        let own = make_row(
            "asset-own-1",
            "2026-11-19T18:00:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        let other_pending = make_row(
            "asset-others-pending",
            "2026-11-19T18:20:00Z",
            &[SMART_RECENTLY_SAVED],
        );
        scan_batch(
            journal,
            "dev-iphone-1",
            0,
            vec![own, other_pending],
            Some(2),
        )
        .unwrap();
        scan_finish(
            journal,
            "dev-iphone-1",
            Some(2),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        // While photo_match_enabled is false, only asset-own-1 is leased (NOT StageOthersFaceCheck).
        let wanted_off = lease_wanted(journal, "dev-iphone-1", 10, Some(300)).unwrap();
        assert_eq!(wanted_off.wanted.len(), 1);
        assert_eq!(wanted_off.wanted[0].asset_id, "asset-own-1");
        let st_off = dashboard_state(journal).unwrap();
        assert!(!st_off.profile_pics_enabled);
        assert_eq!(st_off.progress.waiting_on_phone, 1);
        assert_eq!(
            st_off.left_out.reasons.get("saved_and_shared").copied(),
            Some(1)
        );

        // Turn photo_match_enabled ON (default when omitted): StageOthersFaceCheck is leased AND
        // counts toward waiting_on_phone rather than left_out saved_and_shared / others_no_face_match.
        fs::write(journal.join("config/journal.json"), r#"{}"#).unwrap();
        assert!(can_run_others_face_check(journal));
        let wanted_on = lease_wanted(journal, "dev-iphone-1", 10, Some(300)).unwrap();
        assert!(
            wanted_on
                .wanted
                .iter()
                .any(|w| w.asset_id == "asset-others-pending"
                    && w.reason_kind == "others_face_check")
        );
        let st_pending = dashboard_state(journal).unwrap();
        assert!(st_pending.profile_pics_enabled);
        assert_eq!(st_pending.progress.chosen_total, 2);
        assert_eq!(st_pending.progress.waiting_on_phone, 2);
        assert_eq!(st_pending.left_out.total, 0);
        assert!(!st_pending.left_out.reasons.contains_key("saved_and_shared"));
        let CopyIngestOutcome::Received { day, segment, .. } = receive_photo_copy(
            journal,
            "dev-iphone-1",
            "asset-others-pending",
            None,
            &distinct_jpeg(5),
            None,
        )
        .unwrap() else {
            panic!("expected raw admission")
        };
        let pending = journal
            .join("chronicle")
            .join(day)
            .join(PHOTOS_SOURCE)
            .join(segment);
        fs::write(
            journal.join("config/journal.json"),
            r#"{"faces":{"enabled":true,"photo_match_enabled":false}}"#,
        )
        .unwrap();
        lease_wanted(journal, "dev-iphone-1", 10, None).unwrap();
        assert!(
            !pending
                .join(solstone_core_format::content::LIBRARY_PHOTO_RAW)
                .exists()
        );
        assert_eq!(
            dashboard_state(journal).unwrap().progress.pending_analysis,
            0
        );
        assert!(!pending.join("photo_observation.json").exists());
    }

    #[test]
    fn device_connected_reflects_freshness_window_live_seen_and_unpairing() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        scan_start(
            journal,
            "sha256:dev-1",
            "Test Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();

        let now = jiff::Timestamp::now();
        let fresh = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(fresh.devices.len(), 1);
        assert!(fresh.devices[0].connected);

        // After >= DEVICE_CONNECTED_WINDOW_SECS with no report, connected becomes false.
        let later = now
            .checked_add(jiff::SignedDuration::from_secs(
                DEVICE_CONNECTED_WINDOW_SECS + 5,
            ))
            .unwrap();
        let stale = dashboard_state_at(journal, None, later).unwrap();
        assert!(!stale.devices[0].connected);

        // Fresh in-process live_seen keeps connected true even if no photos route fired recently.
        let mut live = std::collections::BTreeMap::new();
        live.insert(
            "sha256:dev-1".to_owned(),
            solstone_core_time::utc_rfc3339(later),
        );
        let live_state = dashboard_state_at(journal, Some(&live), later).unwrap();
        assert!(live_state.devices[0].connected);

        // Unpairing (absent from link/authorized_clients.json) forces connected false immediately.
        fs::create_dir_all(journal.join("link")).unwrap();
        fs::write(journal.join("link/authorized_clients.json"), b"[]").unwrap();
        let unpaired = dashboard_state_at(journal, Some(&live), later).unwrap();
        assert!(!unpaired.devices[0].connected);
    }

    #[test]
    fn catalog_and_dashboard_stay_read_only_across_empty_legacy_unpaired_and_disabled_journals() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        // Seed an entity faceprints directory so any accidental face-index lock
        // acquisition on an unconfigured visit would write under health/locks/ or entities/.
        let entity_dir = journal.join("entities/alice");
        fs::create_dir_all(&entity_dir).unwrap();
        fs::write(entity_dir.join("faceprints.npz"), b"synthetic-npz").unwrap();

        fn snapshot_paths(root: &Path) -> Vec<std::path::PathBuf> {
            fn walk(base: &Path, cur: &Path, out: &mut Vec<std::path::PathBuf>) {
                let mut entries: Vec<_> = fs::read_dir(cur).unwrap().map(|e| e.unwrap()).collect();
                entries.sort_by_key(|e| e.file_name());
                for entry in entries {
                    let path = entry.path();
                    out.push(path.strip_prefix(base).unwrap().to_path_buf());
                    if entry.file_type().unwrap().is_dir() {
                        walk(base, &path, out);
                    }
                }
            }
            let mut out = Vec::new();
            walk(root, root, &mut out);
            out
        }

        // 1. Fresh empty journal: enabled, catalog available, dashboard ready_to_set_up, zero writes.
        let before_empty = snapshot_paths(journal);
        assert!(photos_library_enabled(journal));
        assert_eq!(
            photos_catalog_status(journal).state,
            PhotosCatalogState::Available
        );
        let empty_state = dashboard_state(journal).unwrap();
        assert_eq!(empty_state.state, "ready_to_set_up");
        assert_eq!(empty_state.substate, "never_set_up");
        assert!(empty_state.capable_device_kinds.is_empty());
        assert!(!empty_state.profile_pics_enabled);
        let wire = serde_json::to_value(&empty_state).unwrap();
        assert_eq!(wire["capable_device_kinds"], serde_json::json!([]));
        assert_eq!(snapshot_paths(journal), before_empty);

        // Mutations on an unconfigured journal fail closed without creating holding or lock files.
        for err in [
            choose_range(journal, &RangeSpec::Preset("1y".into())).unwrap_err(),
            widen_range(journal, &RangeSpec::Preset("all".into())).unwrap_err(),
            set_paused(journal, true).unwrap_err(),
            set_paused(journal, false).unwrap_err(),
            turn_off(journal).unwrap_err(),
        ] {
            assert_eq!(err, PHOTOS_NOT_SET_UP);
            assert!(is_precondition_error(&err));
        }
        assert_eq!(snapshot_paths(journal), before_empty);

        // 2. Paired legacy client (never checked in) -> still empty capable_device_kinds.
        fs::create_dir_all(journal.join("link")).unwrap();
        fs::write(
            journal.join("link/authorized_clients.json"),
            r#"[{"kind":"cert","fingerprint":"sha256:old-iphone","device_label":"Old Phone","paired_at":"2026-11-01T00:00:00Z","instance_id":"old-1"}]"#,
        )
        .unwrap();
        let legacy_state = dashboard_state(journal).unwrap();
        assert_eq!(legacy_state.state, "ready_to_set_up");
        assert!(legacy_state.capable_device_kinds.is_empty());
        assert_eq!(
            photos_catalog_status(journal).state,
            PhotosCatalogState::Available
        );

        // Non-Apple check-in does not fabricate a capable device kind or holding dir.
        update_device_status(
            journal,
            "sha256:old-iphone",
            Some("Test Linux"),
            Some("linux"),
            Some("not_determined"),
            Some(0),
            Some(false),
            Some(false),
        )
        .unwrap();
        assert!(capable_device_kinds(journal).is_empty());
        assert!(!holding_root(journal).exists());

        // 3. Capable iPad checks in with source_enabled=false -> capable_device_kinds reports ipad
        //    without creating holding_root or raising attention.
        fs::write(
            journal.join("link/authorized_clients.json"),
            r#"[
                {"kind":"cert","fingerprint":"sha256:old-iphone","device_label":"Old Phone","paired_at":"2026-11-01T00:00:00Z","instance_id":"old-1"},
                {"kind":"cert","fingerprint":"sha256:new-ipad","device_label":"New iPad","paired_at":"2026-11-25T00:00:00Z","instance_id":"new-1"}
            ]"#,
        )
        .unwrap();
        update_device_status(
            journal,
            "sha256:new-ipad",
            Some("New iPad"),
            Some("ipad"),
            Some("denied"),
            Some(0),
            Some(false),
            Some(false),
        )
        .unwrap();
        assert!(!holding_root(journal).exists());
        let st = dashboard_state(journal).unwrap();
        assert_eq!(st.state, "ready_to_set_up");
        assert!(st.attention_reason.is_none());
        assert_eq!(st.capable_device_kinds, vec!["ipad".to_owned()]);

        // 4. Unpairing the capable device clears capable_device_kinds while keeping catalog/dashboard open.
        remove_capable_device(journal, "sha256:new-ipad").unwrap();
        let unpaired = dashboard_state(journal).unwrap();
        assert_eq!(unpaired.state, "ready_to_set_up");
        assert!(unpaired.capable_device_kinds.is_empty());
        assert_eq!(
            photos_catalog_status(journal).state,
            PhotosCatalogState::Available
        );

        // 5. Explicit photos_library.enabled: false reports Off in catalog and false for attention.
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"photos_library":{"enabled":false}}"#,
        )
        .unwrap();
        assert!(!photos_library_enabled(journal));
        assert!(!photos_needs_attention(journal));
        assert_eq!(
            photos_catalog_status(journal).state,
            PhotosCatalogState::Off
        );
    }

    #[test]
    fn first_library_scan_counts_only_live_photos_with_library_history() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let day = "20261201";
        let seed_photo = |segment: &str| {
            let dir = journal
                .join("chronicle")
                .join(day)
                .join("photos")
                .join(segment);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("photo_observation.json"), b"{}").unwrap();
            dir
        };
        let write_receipt = |segment: &str, namespaces: &[&str]| {
            let mut record = serde_json::json!({
                "day": day, "stream": "photos", "segment": segment,
                "received_at": "2026-12-01T12:00:00Z"
            });
            let hash = super::received::id_hash(namespaces.first().unwrap_or(&"asset"), segment);
            if !namespaces.is_empty() {
                record["schema"] = 2.into();
                record["source_refs"] = namespaces
                    .iter()
                    .map(|namespace| {
                        serde_json::json!({
                            "alias_namespace": namespace,
                            "alias_hash": super::received::id_hash(namespace, segment),
                            "coordinate": {"day": day, "stream": "photos", "segment": segment}
                        })
                    })
                    .collect();
            }
            let shard = journal.join("config/photos/received").join(&hash[..2]);
            fs::create_dir_all(&shard).unwrap();
            fs::write(shard.join(format!("{hash}.json")), record.to_string()).unwrap();
        };
        let folder = seed_photo("120000_0");
        fs::write(
            folder.join("image_meta.json"),
            br#"{"collection_kind":"folder"}"#,
        )
        .unwrap();
        write_receipt("120000_0", &["folder_item"]);
        seed_photo("121000_0");
        write_receipt("121000_0", &["import"]);
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            3,
            std_catalog(),
        )
        .unwrap();

        // Even a damaged sibling shard cannot hide the readable source evidence.
        fs::write(journal.join("config/photos/received/00"), b"").unwrap();
        let first = dashboard_state(journal).unwrap();
        assert_eq!(first.state, "setting_up");
        assert_eq!(first.substate, "scanning");
        assert_eq!(first.progress.in_journal, 0);

        write_receipt("120000_0", &["folder_item", "cloud"]);
        assert_eq!(dashboard_state(journal).unwrap().progress.in_journal, 1);
        seed_photo("122000_0");
        write_receipt("122000_0", &[]);
        assert_eq!(dashboard_state(journal).unwrap().progress.in_journal, 2);
    }

    #[test]
    fn mutation_guards_enforce_scan_and_choice_preconditions_including_rescan_window() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        // Mid-initial-scan (scan_active=true, scan_complete=false): choose/widen/pause refuse,
        // while turn_off succeeds once holding_root exists.
        scan_start(
            journal,
            "dev-1",
            "Test Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        assert_eq!(
            choose_range(journal, &RangeSpec::Preset("1y".into())).unwrap_err(),
            PHOTOS_SCAN_INCOMPLETE
        );
        assert_eq!(
            widen_range(journal, &RangeSpec::Preset("all".into())).unwrap_err(),
            PHOTOS_SCAN_INCOMPLETE
        );
        assert_eq!(
            set_paused(journal, true).unwrap_err(),
            PHOTOS_NO_CHOSEN_RANGE
        );
        assert_eq!(
            set_paused(journal, false).unwrap_err(),
            PHOTOS_NO_CHOSEN_RANGE
        );

        // Finish scan (scan_complete=true, chosen_range=None): widen/pause refuse, choose succeeds.
        let p1 = make_row(
            "asset-guard-1",
            "2026-11-19T18:00:00Z",
            &[SMART_CAPTURED_BY_ME],
        );
        scan_batch(journal, "dev-1", 0, vec![p1], Some(1)).unwrap();
        scan_finish(journal, "dev-1", Some(1), None, Some("authorized"), Some(0)).unwrap();
        assert_eq!(
            widen_range(journal, &RangeSpec::Preset("all".into())).unwrap_err(),
            PHOTOS_NO_CHOSEN_RANGE
        );
        assert_eq!(
            set_paused(journal, true).unwrap_err(),
            PHOTOS_NO_CHOSEN_RANGE
        );
        choose_range(journal, &RangeSpec::Preset("30d".into())).unwrap();

        // Active rescan (scan_active=true while scan_complete stays true): choose/widen refuse.
        scan_start(
            journal,
            "dev-1",
            "Test Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        assert_eq!(
            choose_range(journal, &RangeSpec::Preset("1y".into())).unwrap_err(),
            PHOTOS_SCAN_INCOMPLETE
        );
        assert_eq!(
            widen_range(journal, &RangeSpec::Preset("all".into())).unwrap_err(),
            PHOTOS_SCAN_INCOMPLETE
        );
        // turn_off still succeeds during an active scan/rescan.
        let off = turn_off(journal).unwrap();
        assert_eq!(off.state, "off");
        assert_eq!(turn_off(journal).unwrap_err(), PHOTOS_TURNED_OFF);
    }

    #[test]
    fn a_lost_cache_still_lands_a_copy_a_noop_delta_writes_nothing_and_a_bad_receipt_fails_closed()
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let device = "sha256:small-device";
        let catalog = std_catalog();
        scan_start(
            journal,
            device,
            "Small Phone",
            "iphone",
            "authorized",
            2,
            catalog.clone(),
        )
        .unwrap();
        let rows: Vec<ScanAssetRow> = ["2026-11-19T18:00:00Z", "2026-11-12T18:00:00Z"]
            .iter()
            .enumerate()
            .map(|(i, at)| {
                let mut row = make_row(&format!("own-{i}"), at, &[SMART_CAPTURED_BY_ME]);
                row.cloud_id = Some(format!("cloud-own-{i}"));
                row
            })
            .collect();
        let unchanged = rows[0].clone();
        scan_batch(journal, device, 0, rows, Some(2)).unwrap();
        let summary =
            scan_finish(journal, device, Some(2), None, Some("authorized"), Some(0)).unwrap();
        assert_eq!(summary.kept, 2);
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        // With the SQLite cache gone, a copy falls back to the plain JSON,
        // rebuilds the cache and still lands.
        let db_path = sqlite_cache_path(journal);
        fs::remove_file(&db_path).unwrap();
        let no_faces = StubDetector {
            encoder: Encoder {
                id: "opencv-sface-2021dec".to_owned(),
                sha256: "test-sface-sha256".to_owned(),
                width: faceprints::WIDTH,
            },
            faces: vec![],
        };
        let landed = ingest_photo_copy_with(
            journal,
            device,
            "own-0",
            Some("cloud-own-0"),
            &distinct_jpeg(10),
            None,
            &SeqWire::new(Vec::new()),
            &no_faces,
            &NativePublicationOperations,
        )
        .unwrap();
        assert!(
            matches!(landed, CopyIngestOutcome::Landed { .. }),
            "{landed:?}"
        );
        assert!(db_path.is_file());

        // A delta that changes nothing leaves the decisions file alone.
        let dec_path = holding_root(journal).join("selection/decisions.json");
        let marked = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        fs::File::options()
            .write(true)
            .open(&dec_path)
            .unwrap()
            .set_modified(marked)
            .unwrap();
        let noop = scan_changes(
            journal,
            device,
            vec![unchanged],
            vec![],
            Some(catalog),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert_eq!(noop.decisions_sha256, summary.decisions_sha256);
        assert_eq!(
            fs::metadata(&dec_path).unwrap().modified().unwrap(),
            marked,
            "a no-op scan_changes must not rewrite decisions.json"
        );

        // A matched receipt that can't be read fails the lease closed.
        let hash = received::id_hash("asset", "own-0");
        fs::write(
            journal
                .join("config/photos/received")
                .join(&hash[..2])
                .join(format!("{hash}.json")),
            b"{not valid json",
        )
        .unwrap();
        let refused = lease_wanted(journal, device, 20, Some(300))
            .expect_err("a corrupt received receipt must fail lease_wanted closed");
        assert!(refused.contains("photos received ledger"), "{refused}");
    }

    // A scale and timing test over a 40,000-asset library, so it runs in the
    // full gate.
    #[cfg(feature = "full-tests")]
    #[test]
    fn large_synthetic_40k_library_choose_all_state_wanted_copy_and_noop_delta_stay_fast() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        // These budgets catch an order-of-magnitude regression (a per-asset read
        // or a quadratic pass), not a slower host. On a quiet 16-core host the five
        // dashboard polls take about 0.4 to 0.55 s and the copy 0.2 to 0.75 s, and
        // the other calls stay under 0.15 s. A loaded CI shard has taken 2.0 s for
        // the five polls.
        const SCALE_BUDGET: std::time::Duration = std::time::Duration::from_secs(10);

        // Build a purely synthetic 40,000-asset library matching real large-library
        // populations: ~24k eligible own stills, ~14k kept all-time (~1,700 in last
        // year), ~3,800 others' photos corroborated near own moments, ~12.2k left out.
        // Relative to the real clock: choosing a range measures "1y" from now.
        let now = jiff::Timestamp::now();
        let catalog = vec![
            SmartAlbumCatalogEntry {
                id: "sa-cbm".to_owned(),
                subtype: SMART_CAPTURED_BY_ME,
                title: Some("Captured by Me".to_owned()),
                count: 24_000,
            },
            SmartAlbumCatalogEntry {
                id: "sa-saved".to_owned(),
                subtype: SMART_RECENTLY_SAVED,
                title: Some("Recently Saved".to_owned()),
                count: 6_800,
            },
            SmartAlbumCatalogEntry {
                id: "sa-recents".to_owned(),
                subtype: SMART_RECENTS,
                title: Some("Recents".to_owned()),
                count: 40_000,
            },
        ];

        scan_start(
            journal,
            "sha256:synthetic-scale-device",
            "Scale Phone",
            "iphone",
            "authorized",
            40_000,
            catalog.clone(),
        )
        .unwrap();

        let mut rows: Vec<ScanAssetRow> = Vec::with_capacity(40_000);
        let mut anchor_ts: Vec<i64> = Vec::with_capacity(14_000);

        // 1,700 own anchors across the last year (spaced 5 hours apart) +
        // 12,300 earlier own anchors across prior years (spaced 9 hours apart).
        for i in 0..14_000usize {
            let offset_secs = if i < 1_700 {
                (i as i64 + 1) * 5 * 3600
            } else {
                1_700 * 5 * 3600 + ((i - 1_700 + 1) as i64) * 9 * 3600
            };
            let ts = now.as_second() - offset_secs;
            anchor_ts.push(ts);
            let iso = solstone_core_time::utc_rfc3339(jiff::Timestamp::from_second(ts).unwrap());
            let mut row = make_row(&format!("syn-own-{i:05}"), &iso, &[SMART_CAPTURED_BY_ME]);
            row.cloud_id = Some(format!("syn-cloud-own-{i:05}"));
            if i == 0 || i == 1 {
                row.location = Some(AssetLocation {
                    latitude: 40.015,
                    longitude: -105.2705,
                    horizontal_accuracy_m: Some(8.0),
                    altitude: None,
                });
                row.extended = Some(AssetExtended {
                    caption: Some(format!("Synthetic anchor {i}")),
                    original_filename: Some(format!("SYN_{i:04}.JPG")),
                    camera: Some("SyntheticCam".to_owned()),
                    ..AssetExtended::default()
                });
            }
            rows.push(row);
        }

        // 10,000 near-duplicate own stills (+3 s from first 10k anchors) -> collapsed.
        for (i, &base_ts) in anchor_ts.iter().take(10_000).enumerate() {
            let iso =
                solstone_core_time::utc_rfc3339(jiff::Timestamp::from_second(base_ts + 3).unwrap());
            rows.push(make_row(
                &format!("syn-dup-{i:05}"),
                &iso,
                &[SMART_CAPTURED_BY_ME],
            ));
        }

        // 3,800 others' photos corroborated +20 min from own anchors -> StageOthersFaceCheck.
        for (i, &base_ts) in anchor_ts.iter().take(3_800).enumerate() {
            let iso = solstone_core_time::utc_rfc3339(
                jiff::Timestamp::from_second(base_ts + 1_200).unwrap(),
            );
            let mut row = make_row(&format!("syn-oth-{i:05}"), &iso, &[SMART_RECENTLY_SAVED]);
            row.cloud_id = Some(format!("syn-cloud-oth-{i:05}"));
            rows.push(row);
        }

        // 6,000 videos + 3,200 screenshots + 3,000 uncorroborated saved photos = 12,200 left out.
        let old_base = jiff::Timestamp::from_second(1_200_000_000)
            .unwrap()
            .as_second(); // 2008
        for i in 0..6_000usize {
            let iso = solstone_core_time::utc_rfc3339(
                jiff::Timestamp::from_second(old_base + (i as i64) * 300).unwrap(),
            );
            let mut row = make_row(&format!("syn-vid-{i:05}"), &iso, &[SMART_CAPTURED_BY_ME]);
            row.media_type = "video".to_owned();
            row.duration = Some(12.0);
            rows.push(row);
        }
        for i in 0..3_200usize {
            let iso = solstone_core_time::utc_rfc3339(
                jiff::Timestamp::from_second(old_base + 2_000_000 + (i as i64) * 300).unwrap(),
            );
            let mut row = make_row(&format!("syn-scr-{i:05}"), &iso, &[SMART_SCREENSHOTS]);
            row.screenshot = true;
            rows.push(row);
        }
        for i in 0..3_000usize {
            let iso = solstone_core_time::utc_rfc3339(
                jiff::Timestamp::from_second(old_base + 4_000_000 + (i as i64) * 300).unwrap(),
            );
            rows.push(make_row(
                &format!("syn-sav-{i:05}"),
                &iso,
                &[SMART_RECENTLY_SAVED],
            ));
        }
        assert_eq!(rows.len(), 40_000);

        let sample_unchanged = rows[0].clone();
        for (idx, chunk) in rows.chunks(1_000).enumerate() {
            scan_batch(
                journal,
                "sha256:synthetic-scale-device",
                idx as u32,
                chunk.to_vec(),
                Some((idx + 1) * 1_000),
            )
            .unwrap();
        }
        let summary = scan_finish(
            journal,
            "sha256:synthetic-scale-device",
            Some(40_000),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert_eq!(summary.total_assets, 40_000);
        assert_eq!(summary.eligible_own_stills, 24_000);
        assert_eq!(summary.kept, 14_000);
        assert_eq!(summary.staged_others_face_check, 3_800);
        assert_eq!(summary.left_out, 22_200);

        // O(1) badge check stays instant and accurate without reading decisions.json.
        let badge_t0 = std::time::Instant::now();
        assert!(!photos_needs_attention(journal));
        assert!(
            badge_t0.elapsed() < std::time::Duration::from_millis(200),
            "photos_needs_attention took {:?}",
            badge_t0.elapsed()
        );

        // Choose "all" and verify range counts + bringing_in transition stay responsive.
        let choose_t0 = std::time::Instant::now();
        let chosen = choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();
        assert!(
            choose_t0.elapsed() < SCALE_BUDGET,
            "choose_range(\"all\") at 40k scale took {:?}",
            choose_t0.elapsed()
        );
        assert_eq!(chosen.state, "on");
        assert_eq!(chosen.substate, "bringing_in");
        assert_eq!(chosen.choice.range.as_deref(), Some("all"));
        assert_eq!(chosen.ranges["all"].photos, 14_000);
        assert!(chosen.ranges["1y"].photos >= 1_600 && chosen.ranges["1y"].photos <= 1_800);
        assert_eq!(chosen.progress.chosen_total, 14_000);
        assert_eq!(chosen.progress.waiting_on_phone, 14_000);

        // Repeated dashboard_state polls stay fast (cached decisions + snapshot received ledger).
        let state_t0 = std::time::Instant::now();
        for _ in 0..5 {
            let st = dashboard_state_at(journal, None, now).unwrap();
            assert_eq!(st.progress.waiting_on_phone, 14_000);
        }
        assert!(
            state_t0.elapsed() < SCALE_BUDGET,
            "5x dashboard_state_at at 40k scale took {:?}",
            state_t0.elapsed()
        );

        // Leasing a wanted batch of 20 stays fast and returns newest-first.
        let lease_t0 = std::time::Instant::now();
        let leased = lease_wanted(journal, "sha256:synthetic-scale-device", 20, Some(300)).unwrap();
        assert!(
            lease_t0.elapsed() < SCALE_BUDGET,
            "lease_wanted at 40k scale took {:?}",
            lease_t0.elapsed()
        );
        assert_eq!(leased.wanted.len(), 20);
        assert_eq!(leased.wanted[0].asset_id, "syn-own-00000");
        assert_eq!(leased.remaining, 13_980);

        // Deliver photo 0 via O(1) SQLite v2 lookup (verifying caption + GPS preserved).
        let wire = SeqWire::new(vec![
            Ok(generated(
                r#"{"description":"Sunny ridge trail.","visible_text":null,"belonging_class":"lived_moment"}"#,
            )),
            Ok(generated(
                r#"{"description":"Mountain creek.","visible_text":null,"belonging_class":"lived_moment"}"#,
            )),
        ]);
        let encoder = Encoder {
            id: "opencv-sface-2021dec".to_owned(),
            sha256: "test-sface-sha256".to_owned(),
            width: faceprints::WIDTH,
        };
        let no_faces = StubDetector {
            encoder,
            faces: vec![],
        };
        let copy_t0 = std::time::Instant::now();
        let out0 = ingest_photo_copy_with(
            journal,
            "sha256:synthetic-scale-device",
            "syn-own-00000",
            Some("syn-cloud-own-00000"),
            &distinct_jpeg(10),
            None,
            &wire,
            &no_faces,
            &NativePublicationOperations,
        )
        .unwrap();
        assert!(
            copy_t0.elapsed() < SCALE_BUDGET,
            "ingest_photo_copy via SQLite v2 at 40k scale took {:?}",
            copy_t0.elapsed()
        );
        let (day0, stream0, seg0) = match out0 {
            CopyIngestOutcome::Landed {
                day,
                stream,
                segment,
            } => (day, stream, segment),
            other => panic!("expected Landed, got {other:?}"),
        };
        let seg0_dir = journal
            .join("chronicle")
            .join(&day0)
            .join(&stream0)
            .join(&seg0);
        assert!(seg0_dir.join("location.jsonl").is_file());
        let obs0 = read_photo_observation(&seg0_dir).unwrap();
        assert_eq!(
            obs0.owner_caption.as_ref().map(|c| c.text.as_str()),
            Some("Synthetic anchor 0")
        );

        // Delete SQLite cache (simulating pre-v2 upgrade or cache deletion): ingest falls back
        // to plain JSON once, rebuilds SQLite v2, and lands photo 1 with full metadata intact.
        let db_path = sqlite_cache_path(journal);
        fs::remove_file(&db_path).unwrap();
        assert!(!db_path.is_file());
        let out1 = ingest_photo_copy_with(
            journal,
            "sha256:synthetic-scale-device",
            "syn-own-00001",
            Some("syn-cloud-own-00001"),
            &distinct_jpeg(11),
            None,
            &wire,
            &no_faces,
            &NativePublicationOperations,
        )
        .unwrap();
        assert!(matches!(out1, CopyIngestOutcome::Landed { .. }));
        assert!(
            db_path.is_file(),
            "SQLite v2 cache should auto-rebuild on fallback"
        );

        // No-op scan_changes (same row + same smart albums) skips full 40k rewrite & rebuild!
        let dec_path = holding_root(journal).join("selection/decisions.json");
        let dec_mtime_before = fs::metadata(&dec_path).unwrap().modified().unwrap();
        let noop_summary = scan_changes(
            journal,
            "sha256:synthetic-scale-device",
            vec![sample_unchanged],
            vec![],
            Some(catalog),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert_eq!(noop_summary.decisions_sha256, summary.decisions_sha256);
        assert_eq!(
            fs::metadata(&dec_path).unwrap().modified().unwrap(),
            dec_mtime_before,
            "no-op scan_changes must not rewrite decisions.json"
        );

        // Verify post-ingest dashboard progress reflects the 2 landed photos.
        let after = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(after.progress.arrived, 2);
        assert_eq!(after.progress.in_journal, 2);
        assert_eq!(after.progress.waiting_on_phone, 13_998);

        // Parity check: deleting SQLite and rebuilding from plain JSON yields identical digest.
        fs::remove_file(&db_path).unwrap();
        let rebuilt = rebuild_from_plain_json(journal).unwrap();
        assert_eq!(rebuilt.summary.decisions_sha256, summary.decisions_sha256);

        // Time raw custody separately with Sense deliberately held. The remaining
        // leases from the original batch are distinct selected synthetic assets.
        let probe = distinct_jpeg(12);
        let mut elapsed = Vec::new();
        for item in &leased.wanted[2..] {
            let start = std::time::Instant::now();
            assert!(matches!(
                receive_photo_copy(
                    journal,
                    "sha256:synthetic-scale-device",
                    &item.asset_id,
                    item.cloud_id.as_deref(),
                    &probe,
                    None
                )
                .unwrap(),
                CopyIngestOutcome::Received {
                    duplicate: false,
                    ..
                }
            ));
            elapsed.push(start.elapsed());
        }
        elapsed.sort_unstable();
        let progress = dashboard_state_at(journal, None, now).unwrap().progress;
        assert_eq!(progress.pending_analysis, elapsed.len());
        eprintln!(
            "40k catalog, {} raw receipts with Sense held: median {:?}, p95 {:?}, {} JPEG bytes queued",
            elapsed.len(),
            elapsed[(elapsed.len() - 1) / 2],
            elapsed[(elapsed.len() * 95).div_ceil(100) - 1],
            elapsed.len() * probe.len()
        );
        // Fail-closed check: corrupting a matched receipt in config/photos/received/ must fail lease_wanted.
        let corrupt_hash = received::id_hash("asset", "syn-own-00000");
        let corrupt_path = journal
            .join("config/photos/received")
            .join(&corrupt_hash[..2])
            .join(format!("{corrupt_hash}.json"));
        fs::write(&corrupt_path, b"{not valid json").unwrap();
        let lease_err = lease_wanted(journal, "sha256:synthetic-scale-device", 20, Some(300))
            .expect_err("corrupt received receipt must fail lease_wanted closed");
        assert!(lease_err.contains("photos received ledger"));
    }

    #[test]
    fn kept_library_photo_retries_are_bounded_preserve_thinking_off_and_fence_retirement() {
        use solstone_core_format::content::{
            LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT, PHOTO_OBSERVATION_FILENAME,
        };
        use solstone_core_generate::{GenerateResponse, RefusalReason, RefusedResponse};
        use solstone_core_segment::photo_observation::{
            PhotoObservationState, library_photo_has_outcome, library_photo_is_pending,
            read_photo_observation, write_photo_observation,
        };
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct CountingFailDetector(AtomicUsize);
        impl PhotoFaceDetector for CountingFailDetector {
            fn detect_photo(
                &self,
                _image_path: &Path,
                _journal: Option<&Path>,
                _with_crops: bool,
            ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
                self.0.fetch_add(1, Ordering::SeqCst);
                Err("face detector unavailable".into())
            }
        }
        struct BusyDetector(AtomicUsize);
        impl PhotoFaceDetector for BusyDetector {
            fn detect_photo(
                &self,
                _image_path: &Path,
                _journal: Option<&Path>,
                _with_crops: bool,
            ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
                self.0.fetch_add(1, Ordering::SeqCst);
                Err(PhotoFaceError::Busy)
            }
        }
        struct CountingWire<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync> {
            calls: AtomicUsize,
            f: F,
        }
        impl<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync> WireClient
            for CountingWire<F>
        {
            fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                (self.f)()
            }
        }

        let transient = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::AttestationStale,
                reason_code: None,
                retryable: true,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "incomplete-json: unexpected eof".into(),
            }))
        };
        let thinking_off = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::NoEngineConfigured,
                reason_code: None,
                retryable: false,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "no-engine-configured".into(),
            }))
        };
        let ready = |desc: &str| {
            Ok(generated(&format!(
                r#"{{"description":"{desc}","visible_text":null,"belonging_class":"lived_moment"}}"#
            )))
        };

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let _encoder = seed_meeting_person(journal, "ent-alice", "Alice", 3);
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"photos_library":{"enabled":true},"faces":{"enabled":true,"photo_match_enabled":true}}"#,
        )
        .unwrap();

        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let asset_specs: Vec<(&str, &str)> = vec![
            ("exhaust", "2026-11-01T10:00:00Z"),
            ("upgraded", "2026-11-02T10:00:00Z"),
            ("thinking-off", "2026-11-03T10:00:00Z"),
            ("thinking-off-upgraded", "2026-11-03T11:00:00Z"),
            ("missing-pixels", "2026-11-04T10:00:00Z"),
            ("corrupt-pixels", "2026-11-04T11:00:00Z"),
            ("replaced-same-rev", "2026-11-04T12:00:00Z"),
            ("replaced-new-rev", "2026-11-04T13:00:00Z"),
            ("retire-midflight", "2026-11-05T10:00:00Z"),
            ("retire-postlock", "2026-11-05T11:00:00Z"),
            ("recover-in-budget", "2026-11-06T10:00:00Z"),
            ("busy-only", "2026-11-07T10:00:00Z"),
            ("busy-with-transient", "2026-11-07T11:00:00Z"),
        ];
        let rows: Vec<_> = asset_specs
            .iter()
            .enumerate()
            .map(|(idx, (id, ts))| {
                let mut row = make_row(id, ts, &[SMART_CAPTURED_BY_ME]);
                row.favorite = true;
                row.cloud_id = Some(format!("cloud-{idx}"));
                row
            })
            .collect();
        scan_batch(journal, "phone", 0, rows, None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        assert_eq!(
            lease_wanted(journal, "phone", asset_specs.len(), None)
                .unwrap()
                .wanted
                .len(),
            asset_specs.len()
        );

        let land_kept =
            |asset: &str, seed: u8, initial_resp: Result<GenerateResponse, ClientError>| {
                let jpeg = distinct_jpeg(seed);
                let CopyIngestOutcome::Received {
                    day,
                    segment,
                    duplicate: false,
                    ..
                } = receive_photo_copy(journal, "phone", asset, None, &jpeg, None).unwrap()
                else {
                    panic!("missing receipt for {asset}");
                };
                let dir = journal
                    .join("chronicle")
                    .join(&day)
                    .join(PHOTOS_SOURCE)
                    .join(&segment);
                let fail_det = CountingFailDetector(AtomicUsize::new(0));
                assert!(
                    process_raw_photo_with(
                        journal,
                        &dir.join(LIBRARY_PHOTO_RAW),
                        &SeqWire::new(vec![initial_resp]),
                        &fail_det,
                        &|| false,
                    )
                    .unwrap()
                );
                (day, dir)
            };

        let make_due = |dir: &Path, retry_faces: Option<bool>| -> serde_json::Value {
            let mut val: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
            val["retry_after"] = serde_json::json!(1);
            if let Some(rf) = retry_faces {
                val["retry_faces"] = serde_json::json!(rf);
            }
            fs::write(
                dir.join(LIBRARY_PHOTO_RESULT),
                serde_json::to_vec(&val).unwrap(),
            )
            .unwrap();
            val
        };

        let assert_meta_preserved = |before: &serde_json::Value, after: &serde_json::Value| {
            for field in [
                "receipt_id",
                "ingest_cid",
                "original_file",
                "input_received_at",
            ] {
                assert_eq!(
                    after[field], before[field],
                    "metadata field {field} must stay intact"
                );
            }
        };

        // 1. Bounded failure exhaustion (starting with retry_faces: true and failing detector).
        let (_, dir1) = land_kept("exhaust", 1, transient());
        let initial_meta1: serde_json::Value =
            serde_json::from_slice(&fs::read(dir1.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(initial_meta1["retry_faces"], true);
        assert!(initial_meta1["retry_after"].as_i64().is_some());
        for attempt in 1..=6u32 {
            make_due(&dir1, None);
            let fail_det = CountingFailDetector(AtomicUsize::new(0));
            assert!(
                process_raw_photo_with(
                    journal,
                    &dir1.join(LIBRARY_PHOTO_RAW),
                    &SeqWire::new(vec![transient()]),
                    &fail_det,
                    &|| false,
                )
                .unwrap()
            );
            let after: serde_json::Value =
                serde_json::from_slice(&fs::read(dir1.join(LIBRARY_PHOTO_RESULT)).unwrap())
                    .unwrap();
            assert_eq!(after["status"], "kept");
            assert_meta_preserved(&initial_meta1, &after);
            let obs = read_photo_observation(&dir1).unwrap();
            if attempt < 6 {
                assert_eq!(obs.state, PhotoObservationState::TransientFailure);
            } else {
                assert_eq!(obs.state, PhotoObservationState::AnalysisUnavailable);
            }
            assert_eq!(obs.retry_count, attempt);
            if attempt < 6 {
                assert!(after.get("retry_after").and_then(|v| v.as_i64()).is_some());
                assert_eq!(after["retry_faces"], true);
            } else {
                assert!(
                    after.get("retry_after").is_none(),
                    "retry_after must clear at cap"
                );
                assert_eq!(
                    after["retry_faces"], false,
                    "retry_faces must flip true -> false"
                );
                assert!(!library_photo_is_pending(&dir1));
                assert!(library_photo_has_outcome(&dir1));
            }
        }

        // 2. Upgraded already-exhausted photo (retry_count >= 6, stale retry_after, retry_faces: true):
        //    clears in one pass with ZERO wire calls and ZERO face-detector calls, leaving transcript untouched.
        let (_, dir2) = land_kept("upgraded", 2, transient());
        let mut obs2 = read_photo_observation(&dir2).unwrap();
        obs2.retry_count = 9;
        write_photo_observation(&dir2, &obs2).unwrap();
        let before2 = make_due(&dir2, Some(true));
        let tx2 = dir2.join("image_transcript.md");
        let tx2_before = fs::read(&tx2).unwrap();
        let wire2 = CountingWire {
            calls: AtomicUsize::new(0),
            f: transient,
        };
        let det2 = CountingFailDetector(AtomicUsize::new(0));
        assert!(
            process_raw_photo_with(
                journal,
                &dir2.join(LIBRARY_PHOTO_RAW),
                &wire2,
                &det2,
                &|| false
            )
            .unwrap()
        );
        assert_eq!(wire2.calls.load(Ordering::SeqCst), 0);
        assert_eq!(det2.0.load(Ordering::SeqCst), 0);
        assert_eq!(fs::read(&tx2).unwrap(), tx2_before);
        let after2: serde_json::Value =
            serde_json::from_slice(&fs::read(dir2.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(after2["status"], "kept");
        assert!(after2.get("retry_after").is_none());
        assert_eq!(after2["retry_faces"], false);
        assert_meta_preserved(&before2, &after2);
        let obs2_after = read_photo_observation(&dir2).unwrap();
        assert_eq!(obs2_after.state, PhotoObservationState::AnalysisUnavailable);
        assert_eq!(obs2_after.retry_count, 9);
        assert!(!library_photo_is_pending(&dir2));
        assert!(library_photo_has_outcome(&dir2));

        // 3a. ThinkingOff preservation with seeded face index & photo_faces_active == true:
        //     retry_faces: false -> 0 detector calls, retry_count stays 0, ~64m retry_after;
        //     then turning Thinking on (Ready) recovers transcript and clears retry_after.
        let (_, dir3a) = land_kept("thinking-off", 3, thinking_off());
        for _ in 0..3 {
            make_due(&dir3a, Some(false));
            let det3a = CountingFailDetector(AtomicUsize::new(0));
            let before_ts = jiff::Timestamp::now().as_second();
            assert!(
                process_raw_photo_with(
                    journal,
                    &dir3a.join(LIBRARY_PHOTO_RAW),
                    &SeqWire::new(vec![thinking_off()]),
                    &det3a,
                    &|| false,
                )
                .unwrap()
            );
            assert_eq!(det3a.0.load(Ordering::SeqCst), 0);
            let obs = read_photo_observation(&dir3a).unwrap();
            assert_eq!(obs.state, PhotoObservationState::ThinkingOff);
            assert!(!obs.faces_checked);
            assert_eq!(obs.retry_count, 0);
            let res: serde_json::Value =
                serde_json::from_slice(&fs::read(dir3a.join(LIBRARY_PHOTO_RESULT)).unwrap())
                    .unwrap();
            let next_at = res["retry_after"]
                .as_i64()
                .expect("ThinkingOff keeps retry_after");
            assert!(
                next_at >= before_ts + 3_800,
                "calm 64m backoff expected, got {next_at}"
            );
            assert_eq!(res["retry_faces"], false);
        }
        // Later recovery when Thinking turns on.
        make_due(&dir3a, Some(false));
        assert!(
            process_raw_photo_with(
                journal,
                &dir3a.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![ready("Snowy pines after Thinking enabled.")]),
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        assert!(
            fs::read_to_string(dir3a.join("image_transcript.md"))
                .unwrap()
                .contains("Snowy pines after Thinking enabled")
        );
        let after3a: serde_json::Value =
            serde_json::from_slice(&fs::read(dir3a.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert!(after3a.get("retry_after").is_none());

        // 3b. Upgraded ThinkingOff photo with retry_count == 6 and retry_faces: true:
        //     does not invoke face detector, does not increment retry_count, clears retry_faces,
        //     and retains ~64m retry_after.
        let (_, dir3b) = land_kept("thinking-off-upgraded", 4, thinking_off());
        let mut obs3b = read_photo_observation(&dir3b).unwrap();
        obs3b.retry_count = 6;
        write_photo_observation(&dir3b, &obs3b).unwrap();
        make_due(&dir3b, Some(true));
        let det3b = CountingFailDetector(AtomicUsize::new(0));
        let before_ts = jiff::Timestamp::now().as_second();
        assert!(
            process_raw_photo_with(
                journal,
                &dir3b.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![thinking_off()]),
                &det3b,
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(det3b.0.load(Ordering::SeqCst), 0);
        let obs3b_after = read_photo_observation(&dir3b).unwrap();
        assert_eq!(obs3b_after.retry_count, 6);
        assert!(!obs3b_after.faces_checked);
        let res3b: serde_json::Value =
            serde_json::from_slice(&fs::read(dir3b.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(res3b["retry_faces"], false);
        assert!(res3b["retry_after"].as_i64().unwrap() >= before_ts + 3_800);

        // 4a. Missing pixels (retried: false) clears retry_after & retry_faces.
        let (_, dir4a) = land_kept("missing-pixels", 5, transient());
        let before4a = make_due(&dir4a, Some(true));
        fs::remove_file(dir4a.join("original.jpg")).unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &dir4a.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![transient()]),
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        let after4a: serde_json::Value =
            serde_json::from_slice(&fs::read(dir4a.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert!(after4a.get("retry_after").is_none());
        assert_eq!(after4a["retry_faces"], false);
        assert_meta_preserved(&before4a, &after4a);

        // 4b. Undecodable/corrupt pixels clears retry_after & retry_faces.
        let (_, dir4b) = land_kept("corrupt-pixels", 6, transient());
        let before4b = make_due(&dir4b, Some(true));
        fs::write(dir4b.join("original.jpg"), b"not-a-valid-jpeg").unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &dir4b.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![transient()]),
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        let after4b: serde_json::Value =
            serde_json::from_slice(&fs::read(dir4b.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert!(after4b.get("retry_after").is_none());
        assert_eq!(after4b["retry_faces"], false);
        assert_meta_preserved(&before4b, &after4b);

        // 4c. Replaced pixels with unchanged observation_revision clears retry_after & retry_faces.
        let (_, dir4c) = land_kept("replaced-same-rev", 7, transient());
        let before4c = make_due(&dir4c, Some(true));
        fs::write(dir4c.join("original.jpg"), distinct_jpeg(77)).unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &dir4c.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![transient()]),
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        let after4c: serde_json::Value =
            serde_json::from_slice(&fs::read(dir4c.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert!(after4c.get("retry_after").is_none());
        assert_eq!(after4c["retry_faces"], false);
        assert_meta_preserved(&before4c, &after4c);

        // 4d. Negative twin: mid-flight pixel replace + observation_revision advance + fresh retry_after
        //     must return Ok(false) and preserve the new revision's retry_after.
        let (_, dir4d) = land_kept("replaced-new-rev", 8, transient());
        make_due(&dir4d, Some(false));
        let replace_dir = dir4d.clone();
        let wire4d = CountingWire {
            calls: AtomicUsize::new(0),
            f: move || {
                fs::write(replace_dir.join("original.jpg"), distinct_jpeg(88)).unwrap();
                let mut newer = read_photo_observation(&replace_dir).unwrap();
                newer.observation_revision += 1;
                write_photo_observation(&replace_dir, &newer).unwrap();
                let mut res: serde_json::Value = serde_json::from_slice(
                    &fs::read(replace_dir.join(LIBRARY_PHOTO_RESULT)).unwrap(),
                )
                .unwrap();
                res["retry_after"] = serde_json::json!(9_999_999_999i64);
                fs::write(
                    replace_dir.join(LIBRARY_PHOTO_RESULT),
                    serde_json::to_vec(&res).unwrap(),
                )
                .unwrap();
                transient()
            },
        };
        assert!(
            !process_raw_photo_with(
                journal,
                &dir4d.join(LIBRARY_PHOTO_RAW),
                &wire4d,
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        let after4d: serde_json::Value =
            serde_json::from_slice(&fs::read(dir4d.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(after4d["retry_after"], 9_999_999_999i64);

        // 5a. Mid-flight concurrent copy_unavailable retirement leaves verdict, transcript,
        //     observation, and stream.updated completely untouched and returns Ok(false).
        let (day5a, dir5a) = land_kept("retire-midflight", 9, transient());
        make_due(&dir5a, Some(false));
        let marker5a = journal
            .join("chronicle")
            .join(&day5a)
            .join("health/stream.updated");
        if marker5a.is_file() {
            fs::remove_file(&marker5a).unwrap();
        }
        let tx5a_before = fs::read(dir5a.join("image_transcript.md")).unwrap();
        let obs5a_before = fs::read(dir5a.join(PHOTO_OBSERVATION_FILENAME)).unwrap();
        let retire_dir5a = dir5a.clone();
        let wire5a = CountingWire {
            calls: AtomicUsize::new(0),
            f: move || {
                fs::write(
                    retire_dir5a.join(LIBRARY_PHOTO_RESULT),
                    br#"{"status":"copy_unavailable"}"#,
                )
                .unwrap();
                ready("Must not publish after mid-flight retirement.")
            },
        };
        assert!(
            !process_raw_photo_with(
                journal,
                &dir5a.join(LIBRARY_PHOTO_RAW),
                &wire5a,
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        let after5a: serde_json::Value =
            serde_json::from_slice(&fs::read(dir5a.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(after5a["status"], "copy_unavailable");
        assert_eq!(
            fs::read(dir5a.join("image_transcript.md")).unwrap(),
            tx5a_before
        );
        assert_eq!(
            fs::read(dir5a.join(PHOTO_OBSERVATION_FILENAME)).unwrap(),
            obs5a_before
        );
        assert!(!marker5a.exists());

        // 5b. Pre-existing copy_unavailable verdict returns Ok(false) (never Ok(true)).
        let (_, dir5b) = land_kept("retire-postlock", 10, transient());
        fs::write(
            dir5b.join(LIBRARY_PHOTO_RESULT),
            br#"{"status":"copy_unavailable"}"#,
        )
        .unwrap();
        assert!(
            !process_raw_photo_with(
                journal,
                &dir5b.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![ready("unreachable")]),
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );

        // 6. In-budget recovery updates transcript, bumps stream.updated, and clears retry_after.
        let (day6, dir6) = land_kept("recover-in-budget", 11, transient());
        make_due(&dir6, Some(false));
        let marker6 = journal
            .join("chronicle")
            .join(&day6)
            .join("health/stream.updated");
        if marker6.is_file() {
            fs::remove_file(&marker6).unwrap();
        }
        assert!(
            process_raw_photo_with(
                journal,
                &dir6.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![ready("Recovered lakeside sunset.")]),
                &CountingFailDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        assert!(
            fs::read_to_string(dir6.join("image_transcript.md"))
                .unwrap()
                .contains("Recovered lakeside sunset")
        );
        assert!(marker6.is_file());
        let after6: serde_json::Value =
            serde_json::from_slice(&fs::read(dir6.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert!(after6.get("retry_after").is_none());

        // 7. A face model busy with live work spends no retry budget: repeated
        //    busy-only repairs keep retry_count at 0 and stay due on the first
        //    backoff step, with no vision call for an already ready reading.
        let (_, dir7) = land_kept("busy-only", 12, ready("Picnic by the lake."));
        assert_eq!(read_photo_observation(&dir7).unwrap().retry_count, 0);
        for _ in 0..3 {
            make_due(&dir7, None);
            let busy = BusyDetector(AtomicUsize::new(0));
            let before_ts = jiff::Timestamp::now().as_second();
            assert!(
                process_raw_photo_with(
                    journal,
                    &dir7.join(LIBRARY_PHOTO_RAW),
                    &NoWire,
                    &busy,
                    &|| false,
                )
                .unwrap()
            );
            let after_ts = jiff::Timestamp::now().as_second();
            assert_eq!(busy.0.load(Ordering::SeqCst), 1);
            let obs = read_photo_observation(&dir7).unwrap();
            assert_eq!(obs.state, PhotoObservationState::Ready);
            assert!(!obs.faces_checked);
            assert_eq!(obs.retry_count, 0);
            let res: serde_json::Value =
                serde_json::from_slice(&fs::read(dir7.join(LIBRARY_PHOTO_RESULT)).unwrap())
                    .unwrap();
            assert_eq!(res["retry_faces"], true);
            let next_at = res["retry_after"].as_i64().expect("busy stays due");
            assert!((before_ts + 60..=after_ts + 60).contains(&next_at));
        }

        // 8. A transient vision failure in the same attempt still counts once.
        let (_, dir8) = land_kept("busy-with-transient", 13, transient());
        assert_eq!(read_photo_observation(&dir8).unwrap().retry_count, 0);
        make_due(&dir8, None);
        assert!(
            process_raw_photo_with(
                journal,
                &dir8.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![transient()]),
                &BusyDetector(AtomicUsize::new(0)),
                &|| false,
            )
            .unwrap()
        );
        let obs8 = read_photo_observation(&dir8).unwrap();
        assert_eq!(obs8.state, PhotoObservationState::TransientFailure);
        assert_eq!(obs8.retry_count, 1);
    }

    #[test]
    fn a_conditional_photo_runs_its_face_helper_once_across_every_decision() {
        use solstone_core_format::content::LIBRARY_PHOTO_RAW;
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct CountingDetector {
            inner: StubDetector,
            calls: AtomicUsize,
        }
        impl PhotoFaceDetector for CountingDetector {
            fn detect_photo(
                &self,
                image_path: &Path,
                journal: Option<&Path>,
                with_crops: bool,
            ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                self.inner.detect_photo(image_path, journal, with_crops)
            }
        }

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let encoder = seed_meeting_person(journal, "ent-alice", "Alice", 3);
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"photos_library":{"enabled":true},"faces":{"enabled":true,"photo_match_enabled":true}}"#,
        )
        .unwrap();
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            2,
            std_catalog(),
        )
        .unwrap();
        let own = make_row("own", "2026-11-19T18:00:00Z", &[SMART_CAPTURED_BY_ME]);
        let others = make_row("others", "2026-11-19T18:30:00Z", &[SMART_RECENTLY_SAVED]);
        scan_batch(journal, "phone", 0, vec![own, others], None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        let leased = lease_wanted(journal, "phone", 2, None).unwrap();
        assert!(
            leased
                .wanted
                .iter()
                .any(|item| item.asset_id == "others" && item.reason_kind == "others_face_check")
        );

        let CopyIngestOutcome::Received {
            day,
            segment,
            duplicate: false,
            ..
        } = receive_photo_copy(journal, "phone", "others", None, &distinct_jpeg(5), None).unwrap()
        else {
            panic!("missing receipt for the conditional photo");
        };
        let dir = journal
            .join("chronicle")
            .join(&day)
            .join(PHOTOS_SOURCE)
            .join(&segment);
        let detector = CountingDetector {
            inner: StubDetector {
                encoder,
                faces: vec![photo_match::PhotoFaceCandidate {
                    face_idx: 0,
                    bbox: [100.0, 90.0, 88.0, 88.0],
                    det_score: 0.96,
                    sharpness: 350.0,
                    quality: 0.90,
                    embedding: unit_vec(3),
                    crop_jpeg: Some(distinct_jpeg(77)),
                }],
            },
            calls: AtomicUsize::new(0),
        };
        assert!(
            process_raw_photo_with(
                journal,
                &dir.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(Vec::new()),
                &detector,
                &|| false,
            )
            .unwrap()
        );
        let obs = read_photo_observation(&dir).unwrap();
        assert!(obs.faces_checked);
        assert_eq!(obs.faces.len(), 1);
        assert_eq!(detector.calls.load(Ordering::SeqCst), 1);
    }

    fn ios26_catalog() -> Vec<SmartAlbumCatalogEntry> {
        let mut catalog = std_catalog();
        catalog.retain(|entry| entry.subtype != SMART_CAPTURED_BY_ME);
        catalog
    }

    #[test]
    fn sole_device_contract_failure_preserves_prior_batches_and_flags_attention() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        scan_start(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        scan_batch(
            journal,
            "sha256:dev27",
            0,
            vec![make_row(
                "own-1",
                "2026-12-01T12:00:00Z",
                &[SMART_CAPTURED_BY_ME],
            )],
            Some(1),
        )
        .unwrap();
        scan_finish(
            journal,
            "sha256:dev27",
            Some(1),
            Some("2026-12-01T12:00:00Z".into()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        let dev27_dir = device_scan_dir(journal, "sha256:dev27");
        let batch_before = fs::read(dev27_dir.join("batch-000000.json")).unwrap();
        let albums_before = fs::read(dev27_dir.join("smart_albums.json")).unwrap();

        let err = scan_start(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            1,
            ios26_catalog(),
        )
        .unwrap_err();
        assert!(is_smart_album_contract_error(&err));
        assert!(photos_needs_attention(journal));
        assert_eq!(
            fs::read(dev27_dir.join("batch-000000.json")).unwrap(),
            batch_before
        );
        assert_eq!(
            fs::read(dev27_dir.join("smart_albums.json")).unwrap(),
            albums_before
        );
    }

    #[test]
    fn mixed_journal_isolates_ios27_from_incompatible_ios26() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        scan_start(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let row = make_row("own-27", "2026-12-01T12:00:00Z", &[SMART_CAPTURED_BY_ME]);
        scan_batch(journal, "sha256:dev27", 0, vec![row], Some(1)).unwrap();
        scan_finish(
            journal,
            "sha256:dev27",
            Some(1),
            Some("2026-12-01T12:00:00Z".into()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

        let dev27_dir = device_scan_dir(journal, "sha256:dev27");
        let batch_before = fs::read(dev27_dir.join("batch-000000.json")).unwrap();
        let albums_before = fs::read(dev27_dir.join("smart_albums.json")).unwrap();

        // Un-updated iOS 26 reports denied status before scan: must NOT overwrite iOS 27's state.
        update_device_status(
            journal,
            "sha256:dev26",
            Some("Pad 26"),
            Some("ipad"),
            Some("denied"),
            Some(0),
            Some(true),
            Some(true),
        )
        .unwrap();
        assert!(!photos_needs_attention(journal));
        assert_eq!(dashboard_state(journal).unwrap().state, "on");

        // Valid pre-OS-27 iOS 26 catalog ([209, 1000000218]) defers cleanly to iOS 27's
        // higher-fidelity CapturedByMe scan without removing Pad 26 or touching iOS 27's inventory.
        let err = scan_start(
            journal,
            "sha256:dev26",
            "Pad 26",
            "ipad",
            "authorized",
            7,
            ios26_catalog(),
        )
        .unwrap_err();
        assert_eq!(err, HIGHER_FIDELITY_SCAN_ACTIVE);
        assert_eq!(
            fs::read(dev27_dir.join("batch-000000.json")).unwrap(),
            batch_before
        );
        assert_eq!(
            fs::read(dev27_dir.join("smart_albums.json")).unwrap(),
            albums_before
        );
        let mut kinds = capable_device_kinds(journal);
        kinds.sort();
        assert_eq!(kinds, vec!["ipad".to_owned(), "iphone".to_owned()]);
        let st = dashboard_state(journal).unwrap();
        assert_eq!(st.state, "on");
        assert!(st.attention_reason.is_none());
        assert_eq!(st.devices.len(), 2);
        let wanted = lease_wanted(journal, "sha256:dev27", 10, None).unwrap();
        assert_eq!(wanted.wanted.len(), 1);

        // iOS 26 calls scan/changes with [209, 1000000218] -> defers to iOS 27, state intact.
        let ch_err = scan_changes(
            journal,
            "sha256:dev26",
            Vec::new(),
            Vec::new(),
            Some(ios26_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap_err();
        assert_eq!(ch_err, HIGHER_FIDELITY_SCAN_ACTIVE);
        assert_eq!(
            fs::read(dev27_dir.join("smart_albums.json")).unwrap(),
            albums_before
        );
        assert!(!photos_needs_attention(journal));

        // Truly broken/truncated catalog (missing both 1000000220 and 209) from a third device ->
        // returns smart_album_contract_failed, drops un-scanned broken peer, leaves iOS 27 intact.
        let truncated = vec![SmartAlbumCatalogEntry {
            id: "sa-saved".to_owned(),
            subtype: SMART_RECENTLY_SAVED,
            title: Some("Recently Saved".to_owned()),
            count: 1,
        }];
        update_device_status(
            journal,
            "sha256:bad",
            Some("Broken Phone"),
            Some("iphone"),
            Some("authorized"),
            Some(0),
            Some(false),
            Some(true),
        )
        .unwrap();
        let bad_err = scan_start(
            journal,
            "sha256:bad",
            "Broken Phone",
            "iphone",
            "authorized",
            1,
            truncated,
        )
        .unwrap_err();
        assert!(is_smart_album_contract_error(&bad_err));
        assert!(!photos_needs_attention(journal));
        let st_after = dashboard_state(journal).unwrap();
        assert_eq!(st_after.devices.len(), 2);
        assert!(st_after.devices.iter().all(|d| d.cid != "sha256:bad"));
    }

    #[test]
    fn legacy_state_without_last_valid_scan_cid_protects_ios27_and_catches_self_failure() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        scan_start(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        scan_batch(
            journal,
            "sha256:dev27",
            0,
            vec![make_row(
                "own-1",
                "2026-12-01T12:00:00Z",
                &[SMART_CAPTURED_BY_ME],
            )],
            Some(1),
        )
        .unwrap();
        scan_finish(
            journal,
            "sha256:dev27",
            Some(1),
            Some("2026-12-01T12:00:00Z".into()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();

        // Simulate a legacy state.json lacking last_valid_scan_cid, with an un-scanned peer entry.
        update_device_status(
            journal,
            "sha256:dev26",
            Some("Pad 26"),
            Some("ipad"),
            Some("authorized"),
            Some(0),
            Some(false),
            Some(true),
        )
        .unwrap();
        let state_path = holding_root(journal).join("state.json");
        let mut raw_state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        raw_state
            .as_object_mut()
            .unwrap()
            .remove("last_valid_scan_cid");
        raw_state
            .as_object_mut()
            .unwrap()
            .remove("last_valid_scan_mode");
        fs::write(&state_path, serde_json::to_vec(&raw_state).unwrap()).unwrap();
        let devices_path = holding_root(journal).join("devices.json");
        let mut raw_devices: serde_json::Value =
            serde_json::from_slice(&fs::read(&devices_path).unwrap()).unwrap();
        if let Some(d27) = raw_devices["devices"]["sha256:dev27"].as_object_mut() {
            d27.remove("max_smart_album_mode");
            d27.remove("os_major");
        }
        fs::write(&devices_path, serde_json::to_vec(&raw_devices).unwrap()).unwrap();

        // Un-scanned iOS 26 failing contract does NOT trip attention.
        assert!(
            scan_start(
                journal,
                "sha256:dev26",
                "Pad 26",
                "ipad",
                "authorized",
                1,
                ios26_catalog()
            )
            .is_err()
        );
        assert!(!photos_needs_attention(journal));

        // Re-add un-scanned peer, then have dev27 itself fail (e.g. future OS renumbering):
        // MUST fail loudly and NOT treat the un-scanned peer as another valid scanner!
        update_device_status(
            journal,
            "sha256:dev26",
            Some("Pad 26"),
            Some("ipad"),
            Some("authorized"),
            Some(0),
            Some(false),
            Some(true),
        )
        .unwrap();
        assert!(
            scan_start(
                journal,
                "sha256:dev27",
                "Phone 27",
                "iphone",
                "authorized",
                1,
                ios26_catalog()
            )
            .is_err()
        );
        assert!(photos_needs_attention(journal));

        // Recovery via scan_changes(..., access_state: None) clears attention_reason AND sets last_valid_scan_cid.
        scan_changes(
            journal,
            "sha256:dev27",
            Vec::new(),
            Vec::new(),
            Some(std_catalog()),
            None,
            Some(0),
        )
        .unwrap();
        assert!(!photos_needs_attention(journal));
        let healed: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert!(healed.get("attention_reason").is_none());
        assert_eq!(healed["last_valid_scan_cid"], "sha256:dev27");
    }

    #[test]
    fn expired_initial_scan_lease_and_same_scan_id_retry_enforce_catalog_contract() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        scan_start_with_activation(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            10,
            std_catalog(),
            true,
            Some("scan-27"),
        )
        .unwrap();
        // Backdate dev27's initial scan lease past SCAN_LEASE_SECONDS (> 300s).
        let state_path = holding_root(journal).join("state.json");
        let mut raw_state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        raw_state["scan_owner"]["last_batch_at"] = "2020-01-01T00:00:00Z".into();
        fs::write(&state_path, serde_json::to_vec(&raw_state).unwrap()).unwrap();

        // iOS 26 with invalid catalog must fail without clearing dev27's scan_owner or setting attention.
        assert!(
            scan_start(
                journal,
                "sha256:dev26",
                "Pad 26",
                "ipad",
                "authorized",
                5,
                ios26_catalog()
            )
            .is_err()
        );
        let after: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(after["scan_owner"]["cid"], "sha256:dev27");
        assert!(after.get("attention_reason").is_none());

        // Same-scan_id retry with bad catalog must fail 422 rather than returning Ok(()).
        let err = scan_start_with_activation(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            10,
            ios26_catalog(),
            true,
            Some("scan-27"),
        )
        .unwrap_err();
        assert!(is_smart_album_contract_error(&err));
    }
    #[test]
    fn missing_result_custody_rebuild_retirement_and_negative_twins() {
        use crate::holding::{WantedAssetStatus, load_wanted_state, save_wanted_state};
        use crate::received::{PhotoReceipt, lookup_raw_receipts, record_received};
        use sha2::{Digest, Sha256};
        use solstone_core_format::content::{
            IMAGE_META_FILENAME, LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ,
            LIBRARY_PHOTO_RESULT, PHOTO_OBSERVATION_FILENAME,
        };
        const EVENTS_FILE: &str = "events.jsonl";
        use solstone_core_generate::{
            ClientError, GenerateResponse, RefusalReason, RefusedResponse,
        };
        use solstone_core_segment::photo_observation::{
            PhotoObservationState, THINKING_OFF_RETRY_DELAY_SECS, library_photo_is_pending,
            library_photo_is_private, read_photo_observation, write_photo_observation,
        };

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let encoder = seed_meeting_person(journal, "ent-p", "Person", 0);
        let detector = StubDetector {
            encoder: encoder.clone(),
            faces: vec![],
        };
        let ready = || {
            Ok(generated(
                r#"{"description":"Mountain trail.","visible_text":null,"belonging_class":"lived_moment"}"#,
            ))
        };
        let transient = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::IncompleteJson,
                reason_code: Some(solstone_core_generate::ReasonCodeValue::Known(
                    solstone_core_generate::ReasonCode::new("incomplete_json_length").unwrap(),
                )),
                retryable: true,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "the model reached its output ceiling before its JSON answer was complete"
                    .into(),
            }))
        };
        let thinking_off = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::NoEngineConfigured,
                reason_code: None,
                retryable: false,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "no-engine-configured".into(),
            }))
        };

        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let ids = [
            ("intact", Some("c-intact"), "2026-12-03T10:00:00Z"),
            ("no-events", Some("c-no-events"), "2026-12-03T10:05:00Z"),
            ("no-cid", Some("c-no-cid"), "2026-12-03T10:10:00Z"),
            ("bad-events", Some("c-bad-events"), "2026-12-03T10:15:00Z"),
            ("think-off", Some("c-think-off"), "2026-12-03T10:20:00Z"),
            (
                "repair-cloud",
                Some("c-repair-cloud"),
                "2026-12-03T10:25:00Z",
            ),
            ("damaged-sense", Some("c-dmg-s"), "2026-12-03T10:30:00Z"),
            ("damaged-lease", Some("c-dmg-l"), "2026-12-03T10:35:00Z"),
            ("foreign-coord", Some("c-foreign"), "2026-12-03T10:40:00Z"),
            ("unledgered", Some("c-unled"), "2026-12-03T10:45:00Z"),
            ("neg-others", Some("c-neg-o"), "2026-12-03T10:50:00Z"),
            ("sup-a", Some("c-sup"), "2026-12-03T10:55:00Z"),
            ("sup-new", Some("c-partial"), "2026-12-03T11:00:00Z"),
            ("lock-busy", Some("c-lock"), "2026-12-03T11:05:00Z"),
            ("legacy-kept", None, "2026-11-28T10:00:00Z"),
            ("hist-others", None, "2026-11-28T10:05:00Z"),
            ("hist-noise", None, "2026-11-28T10:10:00Z"),
        ];
        let rows: Vec<_> = ids
            .iter()
            .map(|(id, cloud, ts)| {
                let mut r = make_row(id, ts, &[SMART_CAPTURED_BY_ME]);
                r.favorite = true;
                r.cloud_id = cloud.map(str::to_owned);
                r
            })
            .collect();
        scan_batch(journal, "phone", 0, rows, None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

        let land = |id: &str,
                    cloud: Option<&str>,
                    seed: u8,
                    resp: Result<GenerateResponse, ClientError>| {
            let jpeg = distinct_jpeg(seed);
            let CopyIngestOutcome::Received {
                day,
                segment,
                receipt_id,
                ..
            } = receive_photo_copy(journal, "phone", id, cloud, &jpeg, None).unwrap()
            else {
                panic!("expected received for {id}");
            };
            let dir = journal
                .join("chronicle")
                .join(&day)
                .join(PHOTOS_SOURCE)
                .join(&segment);
            assert!(
                process_raw_photo_with(
                    journal,
                    &dir.join(LIBRARY_PHOTO_RAW),
                    &SeqWire::new(vec![resp]),
                    &detector,
                    &|| false,
                )
                .unwrap()
            );
            (day, segment, receipt_id, dir, jpeg)
        };

        // 1. Intact post-rollout missing-result: lease_wanted skips, receive_photo_copy rebuilds duplicate.
        let (day1, seg1, rid1, dir1, jpeg1) = land("intact", Some("c-intact"), 10, ready());
        let segs_before = fs::read_dir(dir1.parent().unwrap()).unwrap().count();
        fs::remove_file(dir1.join(LIBRARY_PHOTO_RESULT)).unwrap();
        assert!(
            !lease_wanted(journal, "phone", 50, None)
                .unwrap()
                .wanted
                .iter()
                .any(|w| w.asset_id == "intact")
        );
        // Fail-closed twin: processing sidecars present block custody.
        for sidecar in [LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ] {
            fs::write(dir1.join(sidecar), b"{}").unwrap();
            let rec = lookup_raw_receipts(journal, "intact", None)
                .unwrap()
                .0
                .unwrap();
            assert!(
                !crate::raw::custody_present(
                    journal,
                    &rec,
                    crate::raw::CustodyMode::CachedLedgerKeep
                )
                .unwrap()
            );
            fs::remove_file(dir1.join(sidecar)).unwrap();
        }
        // Fail-closed twin: source_bytes == None or mismatched photo_observation.json fails custody.
        let mut rec_nobytes = lookup_raw_receipts(journal, "intact", None)
            .unwrap()
            .0
            .unwrap();
        rec_nobytes.source_bytes = None;
        assert!(
            !crate::raw::custody_present(
                journal,
                &rec_nobytes,
                crate::raw::CustodyMode::CachedLedgerKeep
            )
            .unwrap()
        );
        let saved_obs1 = fs::read(dir1.join(PHOTO_OBSERVATION_FILENAME)).unwrap();
        let mut bad_obs1 = read_photo_observation(&dir1).unwrap();
        bad_obs1.source.segment = "999999_9".into();
        write_photo_observation(&dir1, &bad_obs1).unwrap();
        let rec1 = lookup_raw_receipts(journal, "intact", None)
            .unwrap()
            .0
            .unwrap();
        assert!(
            !crate::raw::custody_present(journal, &rec1, crate::raw::CustodyMode::CachedLedgerKeep)
                .unwrap()
        );
        fs::write(dir1.join(PHOTO_OBSERVATION_FILENAME), saved_obs1).unwrap();

        let dup =
            receive_photo_copy(journal, "phone", "intact", Some("c-intact"), &jpeg1, None).unwrap();
        assert!(matches!(
            dup,
            CopyIngestOutcome::Received {
                duplicate: true,
                ref receipt_id,
                settled: Some(ref inner),
                ..
            } if receipt_id == &rid1 && matches!(inner.as_ref(), CopyIngestOutcome::AlreadyReceived { day, segment, .. } if day == &day1 && segment == &seg1)
        ));
        assert_eq!(
            fs::read_dir(dir1.parent().unwrap()).unwrap().count(),
            segs_before
        );
        let rebuilt: serde_json::Value =
            serde_json::from_slice(&fs::read(dir1.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(rebuilt["status"], "kept");
        assert_eq!(rebuilt["receipt_id"], rid1);
        assert_eq!(rebuilt["ingest_cid"], "phone");
        assert!(rebuilt["original_file"].is_object());
        assert!(rebuilt["input_received_at"].is_string());

        // 2. Missing result AND missing events.jsonl rebuilt via image_meta.json["device_cid"].
        let (_, _, _, dir2, jpeg2) = land("no-events", Some("c-no-events"), 11, ready());
        fs::remove_file(dir2.join(LIBRARY_PHOTO_RESULT)).unwrap();
        fs::remove_file(dir2.join(EVENTS_FILE)).unwrap();
        assert!(matches!(
            receive_photo_copy(
                journal,
                "phone",
                "no-events",
                Some("c-no-events"),
                &jpeg2,
                None
            )
            .unwrap(),
            CopyIngestOutcome::Received {
                duplicate: true,
                ..
            }
        ));
        assert!(dir2.join(LIBRARY_PHOTO_RESULT).is_file());
        assert!(dir2.join(EVENTS_FILE).is_file());

        // 3. Missing result, events.jsonl, AND device_cid -> Err(Retry("missing photo sending-device provenance")), neither written;
        //    repair_kept settles retryable obs to AnalysisUnavailable (!is_pending) and leaves result absent.
        let (_, _, _, dir3, jpeg3) = land("no-cid", Some("c-no-cid"), 12, transient());
        let mut obs3 = read_photo_observation(&dir3).unwrap();
        obs3.updated_at = "2020-01-01T00:00:00Z".into();
        write_photo_observation(&dir3, &obs3).unwrap();
        fs::remove_file(dir3.join(LIBRARY_PHOTO_RESULT)).unwrap();
        fs::remove_file(dir3.join(EVENTS_FILE)).unwrap();
        let mut meta3: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&fs::read(dir3.join(IMAGE_META_FILENAME)).unwrap()).unwrap();
        meta3.remove("device_cid");
        fs::write(
            dir3.join(IMAGE_META_FILENAME),
            serde_json::to_vec(&meta3).unwrap(),
        )
        .unwrap();
        let err3 = receive_photo_copy(journal, "phone", "no-cid", Some("c-no-cid"), &jpeg3, None)
            .unwrap_err();
        assert!(
            matches!(err3, PhotoCopyError::Retry(ref m) if m.contains("missing photo sending-device provenance")),
            "unexpected error: {err3:?}"
        );
        assert!(!dir3.join(LIBRARY_PHOTO_RESULT).exists());
        assert!(!dir3.join(EVENTS_FILE).exists());
        assert!(
            process_raw_photo_with(
                journal,
                &dir3.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .is_err()
        );
        assert!(!dir3.join(LIBRARY_PHOTO_RESULT).exists());
        assert_eq!(
            read_photo_observation(&dir3).unwrap().state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert!(!library_photo_is_pending(&dir3));

        // 4. Corrupt/unparseable line in events.jsonl -> permanent Provenance failure (never silently appends).
        let (_, _, _, dir4, jpeg4) = land("bad-events", Some("c-bad-events"), 13, transient());
        let mut obs4 = read_photo_observation(&dir4).unwrap();
        obs4.updated_at = "2020-01-01T00:00:00Z".into();
        write_photo_observation(&dir4, &obs4).unwrap();
        fs::remove_file(dir4.join(LIBRARY_PHOTO_RESULT)).unwrap();
        let events_before = b"{truncated-json-line\n";
        fs::write(dir4.join(EVENTS_FILE), events_before).unwrap();
        assert!(matches!(
            receive_photo_copy(
                journal,
                "phone",
                "bad-events",
                Some("c-bad-events"),
                &jpeg4,
                None
            ),
            Err(PhotoCopyError::Retry(_))
        ));
        assert_eq!(fs::read(dir4.join(EVENTS_FILE)).unwrap(), events_before);
        assert!(!dir4.join(LIBRARY_PHOTO_RESULT).exists());
        assert!(
            process_raw_photo_with(
                journal,
                &dir4.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .is_err()
        );
        assert_eq!(
            read_photo_observation(&dir4).unwrap().state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert!(!library_photo_is_pending(&dir4));

        // 5. ThinkingOff with retry_count >= 6 rebuilds retry_after: Some(base + 64m), never None.
        let (_, _, _, dir5, jpeg5) = land("think-off", Some("c-think-off"), 14, thinking_off());
        let mut obs5 = read_photo_observation(&dir5).unwrap();
        obs5.retry_count = 8;
        obs5.updated_at = "2026-12-03T12:00:00Z".into();
        let base5 = obs5
            .updated_at
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_second();
        write_photo_observation(&dir5, &obs5).unwrap();
        fs::remove_file(dir5.join(LIBRARY_PHOTO_RESULT)).unwrap();
        receive_photo_copy(
            journal,
            "phone",
            "think-off",
            Some("c-think-off"),
            &jpeg5,
            None,
        )
        .unwrap();
        let res5: serde_json::Value =
            serde_json::from_slice(&fs::read(dir5.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(
            res5["retry_after"].as_i64(),
            Some(base5 + THINKING_OFF_RETRY_DELAY_SECS)
        );

        // 6. repair_kept rebuilds missing result + missing events.jsonl via cloud_id alias.
        let (_, _, _, dir6, _) = land("repair-cloud", Some("c-repair-cloud"), 15, ready());
        let asset_hash6 = crate::received::id_hash("asset", "repair-cloud");
        fs::remove_file(
            journal
                .join("config/photos/received")
                .join(&asset_hash6[..2])
                .join(format!("{asset_hash6}.json")),
        )
        .unwrap();
        fs::remove_file(dir6.join(LIBRARY_PHOTO_RESULT)).unwrap();
        fs::remove_file(dir6.join(EVENTS_FILE)).unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &dir6.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .unwrap()
        );
        assert!(dir6.join(LIBRARY_PHOTO_RESULT).is_file());
        assert!(dir6.join(EVENTS_FILE).is_file());

        // 7. Damaged missing-result keep in repair_kept -> copy_unavailable, Ok(false), !is_pending, is_private.
        let (_, _, _, dir7, _) = land("damaged-sense", Some("c-dmg-s"), 16, transient());
        let mut obs7 = read_photo_observation(&dir7).unwrap();
        obs7.updated_at = "2020-01-01T00:00:00Z".into();
        write_photo_observation(&dir7, &obs7).unwrap();
        fs::remove_file(dir7.join(LIBRARY_PHOTO_RESULT)).unwrap();
        fs::write(dir7.join("original.jpg"), b"truncated").unwrap();
        assert!(library_photo_is_pending(&dir7));
        assert!(
            !process_raw_photo_with(
                journal,
                &dir7.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .unwrap()
        );
        let res7: serde_json::Value =
            serde_json::from_slice(&fs::read(dir7.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(res7["status"], "copy_unavailable");
        assert!(!library_photo_is_pending(&dir7));
        assert!(library_photo_is_private(&dir7));

        // 8. Damaged missing-result keep retired by retire_unavailable_keep during lease_wanted (no lock deadlock).
        let (_, _, _, dir8, _) = land("damaged-lease", Some("c-dmg-l"), 17, ready());
        fs::remove_file(dir8.join(LIBRARY_PHOTO_RESULT)).unwrap();
        fs::write(dir8.join("original.jpg"), b"short").unwrap();
        let leases = lease_wanted(journal, "phone", 50, None).unwrap().wanted;
        assert!(leases.iter().any(|w| w.asset_id == "damaged-lease"));
        let res8: serde_json::Value =
            serde_json::from_slice(&fs::read(dir8.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(res8["status"], "copy_unavailable");
        assert!(library_photo_is_private(&dir8));

        // 9. retire_unavailable_keep negative twin: foreign asset_id without matching events.jsonl is untouched.
        let (_, _, _, dir9, _) = land("foreign-coord", Some("c-foreign"), 18, ready());
        fs::remove_file(dir9.join(LIBRARY_PHOTO_RESULT)).unwrap();
        fs::remove_file(dir9.join(EVENTS_FILE)).unwrap();
        fs::write(dir9.join("original.jpg"), b"other-bytes").unwrap();
        let mut obs9 = read_photo_observation(&dir9).unwrap();
        obs9.source.asset_id = Some("different-asset".into());
        write_photo_observation(&dir9, &obs9).unwrap();
        let rec9 = lookup_raw_receipts(journal, "foreign-coord", None)
            .unwrap()
            .0
            .unwrap();
        crate::raw::retire_unavailable_keep(journal, "foreign-coord", &rec9).unwrap();
        assert!(!dir9.join(LIBRARY_PHOTO_RESULT).exists());

        // 10. Unledgered WantedAssetStatus::Received missing result + sidecars is NOT treated as committed.
        let (_, _, _, dir10, jpeg10) = land("unledgered", Some("c-unled"), 19, ready());
        let rec10 = lookup_raw_receipts(journal, "unledgered", None)
            .unwrap()
            .0
            .unwrap();
        let lib_unled =
            solstone_core_segment::photo_receipt::ReceiptAliasKey::LibraryInventoryAsset {
                collection_id:
                    solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                        .to_owned(),
                submitter_cid: "phone".to_owned(),
                local_id: "unledgered".to_owned(),
            }
            .alias_key_hash();
        for h in [
            crate::received::id_hash("asset", "unledgered"),
            crate::received::id_hash("cloud", "c-unled"),
            lib_unled,
        ] {
            let _ = fs::remove_file(
                journal
                    .join("config/photos/received")
                    .join(&h[..2])
                    .join(format!("{h}.json")),
            );
        }
        fs::remove_file(dir10.join(LIBRARY_PHOTO_RESULT)).unwrap();
        let mut ws = load_wanted_state(journal).unwrap();
        ws.set(
            "unledgered".into(),
            WantedAssetStatus::Received {
                receipt: rec10.clone(),
                bytes: jpeg10.len() as u64,
                conditional: false,
                cloud_id: Some("c-unled".into()),
            },
        );
        save_wanted_state(journal, &ws).unwrap();
        assert!(!crate::raw::raw_committed(journal, &rec10));
        assert!(
            lease_wanted(journal, "phone", 50, None)
                .unwrap()
                .wanted
                .iter()
                .any(|w| w.asset_id == "unledgered")
        );

        // 11. Negative receipt with receipt: Some missing result (even with stale pixels) fails closed and writes no kept.
        let (_, _, _, dir11, jpeg11) = land("neg-others", Some("c-neg-o"), 20, ready());
        let rec11 = lookup_raw_receipts(journal, "neg-others", None)
            .unwrap()
            .0
            .unwrap();
        let lib_neg_o =
            solstone_core_segment::photo_receipt::ReceiptAliasKey::LibraryInventoryAsset {
                collection_id:
                    solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                        .to_owned(),
                submitter_cid: "phone".to_owned(),
                local_id: "neg-others".to_owned(),
            }
            .alias_key_hash();
        for h in [
            crate::received::id_hash("asset", "neg-others"),
            crate::received::id_hash("cloud", "c-neg-o"),
            lib_neg_o,
        ] {
            let _ = fs::remove_file(
                journal
                    .join("config/photos/received")
                    .join(&h[..2])
                    .join(format!("{h}.json")),
            );
        }
        fs::remove_file(dir11.join(LIBRARY_PHOTO_RESULT)).unwrap();
        let mut ws = load_wanted_state(journal).unwrap();
        ws.set(
            "neg-others".into(),
            WantedAssetStatus::OthersNoFaceMatch {
                at: "2026-12-03T10:50:00Z".into(),
                cloud_id: Some("c-neg-o".into()),
                reason: Some("others_no_face_match".into()),
                receipt: Some(rec11),
            },
        );
        save_wanted_state(journal, &ws).unwrap();
        assert!(
            receive_photo_copy(
                journal,
                "phone",
                "neg-others",
                Some("c-neg-o"),
                &jpeg11,
                None
            )
            .is_err()
        );
        assert!(!dir11.join(LIBRARY_PHOTO_RESULT).exists());

        // 12. Two-device cloud_id supersession retires older seg1, while partial record_received crash rebuilds newer seg2.
        let (_, _, _, dir_sup, _) = land("sup-a", Some("c-sup"), 21, transient());
        fs::remove_file(dir_sup.join(LIBRARY_PHOTO_RESULT)).unwrap();
        let newer_cloud = PhotoReceipt {
            schema: 1,
            day: "20261204".into(),
            stream: PHOTOS_SOURCE.into(),
            segment: "090000_0".into(),
            received_at: "2099-01-01T00:00:00Z".into(),
            receipt_id: Some("rcpt-newer".into()),
            source_sha256: Some("00".repeat(32)),
            source_bytes: Some(12),
            owner_suppressed: false,
        };
        record_received(journal, "sup-b", Some("c-sup"), &newer_cloud).unwrap();
        assert!(
            !process_raw_photo_with(
                journal,
                &dir_sup.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .unwrap()
        );
        let sup_res: serde_json::Value =
            serde_json::from_slice(&fs::read(dir_sup.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(sup_res["status"], "copy_unavailable");
        assert!(!library_photo_is_pending(&dir_sup));

        let (_, _, _, dir_new, _) = land("sup-new", Some("c-partial"), 22, ready());
        fs::remove_file(dir_new.join(LIBRARY_PHOTO_RESULT)).unwrap();
        let stale_cloud = PhotoReceipt {
            schema: 1,
            day: "20261201".into(),
            stream: PHOTOS_SOURCE.into(),
            segment: "010000_0".into(),
            received_at: "2020-01-01T00:00:00Z".into(),
            receipt_id: Some("rcpt-stale".into()),
            source_sha256: Some("11".repeat(32)),
            source_bytes: Some(12),
            owner_suppressed: false,
        };
        record_received(journal, "sup-old", Some("c-partial"), &stale_cloud).unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &dir_new.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .unwrap()
        );
        let new_res: serde_json::Value =
            serde_json::from_slice(&fs::read(dir_new.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert_eq!(new_res["status"], "kept");

        // 13. Transient SegmentMutation error leaves retryable observation in TransientFailure (never settles).
        let (_, _, _, dir_lock, _) = land("lock-busy", Some("c-lock"), 23, transient());
        let mut obs_lock = read_photo_observation(&dir_lock).unwrap();
        obs_lock.updated_at = "2020-01-01T00:00:00Z".into();
        write_photo_observation(&dir_lock, &obs_lock).unwrap();
        fs::remove_file(dir_lock.join(LIBRARY_PHOTO_RESULT)).unwrap();
        // Replace events.jsonl with a directory to force a fast CallosumReadError::Io (Transient) without waiting 10s on flock.
        fs::remove_file(dir_lock.join(EVENTS_FILE)).unwrap();
        fs::create_dir(dir_lock.join(EVENTS_FILE)).unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &dir_lock.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .is_err()
        );
        assert_eq!(
            read_photo_observation(&dir_lock).unwrap().state,
            PhotoObservationState::TransientFailure
        );
        assert!(!dir_lock.join(LIBRARY_PHOTO_RESULT).exists());
        // On a damaged copy too, Transient events error returns Err without writing copy_unavailable.
        fs::write(dir_lock.join("original.jpg"), b"short").unwrap();
        let rec_lock = lookup_raw_receipts(journal, "lock-busy", None)
            .unwrap()
            .0
            .unwrap();
        assert!(crate::raw::retire_unavailable_keep(journal, "lock-busy", &rec_lock).is_err());
        assert!(!dir_lock.join(LIBRARY_PHOTO_RESULT).exists());
        assert!(
            process_raw_photo_with(
                journal,
                &dir_lock.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &detector,
                &|| false,
            )
            .is_err()
        );
        assert!(!dir_lock.join(LIBRARY_PHOTO_RESULT).exists());
        fs::remove_dir(dir_lock.join(EVENTS_FILE)).unwrap();

        // 14. Legacy receipt_id: None copy stays suppressed, AlreadyReceived, listed with serve_file thumb_url, unsafe selector sanitized.
        let leg_dir = journal.join("chronicle/20261128/photos/100000_0");
        fs::create_dir_all(&leg_dir).unwrap();
        let leg_jpeg = distinct_jpeg(24);
        fs::write(leg_dir.join("original.jpg"), &leg_jpeg).unwrap();
        let leg_sha = format!("{:x}", Sha256::digest(&leg_jpeg));
        fs::write(
            leg_dir.join(PHOTO_OBSERVATION_FILENAME),
            serde_json::json!({
                "schema": 1,
                "observation_revision": 1,
                "source": {
                    "day": "20261128",
                    "stream": "photos",
                    "segment": "100000_0",
                    "artifact_selector": "../secret.jpg",
                    "source_sha256": leg_sha,
                    "asset_id": "legacy-kept"
                },
                "time": {
                    "placed_at": "2026-11-28T10:00:00",
                    "precision": "second",
                    "provenance": "library_metadata",
                    "time_source": "capture"
                },
                "state": "ready",
                "retry_count": 0,
                "updated_at": "2026-11-28T10:00:00Z"
            })
            .to_string(),
        )
        .unwrap();
        record_received(
            journal,
            "legacy-kept",
            None,
            &PhotoReceipt {
                schema: 1,
                day: "20261128".into(),
                stream: PHOTOS_SOURCE.into(),
                segment: "100000_0".into(),
                received_at: "2026-11-28T10:00:00Z".into(),
                receipt_id: None,
                source_sha256: None,
                source_bytes: None,
                owner_suppressed: false,
            },
        )
        .unwrap();
        assert!(matches!(
            receive_photo_copy(journal, "phone", "legacy-kept", None, &leg_jpeg, None).unwrap(),
            CopyIngestOutcome::AlreadyReceived { ref day, ref segment, .. } if day == "20261128" && segment == "100000_0"
        ));
        assert!(!leg_dir.join(LIBRARY_PHOTO_RESULT).exists());
        let listed = list_landed_photos(journal, None, None, Some(200)).unwrap();
        let leg_item = listed
            .items
            .iter()
            .find(|i| i.day == "20261128" && i.segment == "100000_0")
            .expect("legacy photo listed");
        assert_eq!(
            leg_item.thumb_url,
            "/app/transcripts/api/serve_file/20261128/photos/100000_0/original.jpg"
        );
        assert!(
            listed
                .items
                .iter()
                .all(|i| i.thumb_url.starts_with("/app/transcripts/api/serve_file/"))
        );

        // 15. Historical receipt: None negative rows return LeftOut without error and are skipped by lease_wanted.
        let mut ws = load_wanted_state(journal).unwrap();
        ws.set(
            "hist-others".into(),
            WantedAssetStatus::OthersNoFaceMatch {
                at: "2026-11-28T10:05:00Z".into(),
                cloud_id: None,
                reason: None,
                receipt: None,
            },
        );
        ws.set(
            "hist-noise".into(),
            WantedAssetStatus::NoiseDropped {
                at: "2026-11-28T10:10:00Z".into(),
                cloud_id: None,
                receipt: None,
            },
        );
        save_wanted_state(journal, &ws).unwrap();
        assert!(matches!(
            receive_photo_copy(journal, "phone", "hist-others", None, &distinct_jpeg(25), None)
                .unwrap(),
            CopyIngestOutcome::LeftOut { ref reason } if reason == "others_no_face_match"
        ));
        assert!(matches!(
            receive_photo_copy(journal, "phone", "hist-noise", None, &distinct_jpeg(26), None)
                .unwrap(),
            CopyIngestOutcome::LeftOut { ref reason } if reason == "noise"
        ));
        let leases_after = lease_wanted(journal, "phone", 50, None).unwrap().wanted;
        assert!(
            !leases_after
                .iter()
                .any(|w| w.asset_id == "hist-others" || w.asset_id == "hist-noise")
        );
    }

    #[test]
    fn shape_a_deferred_faces_and_legacy_shape_b_retry_and_settlement() {
        use crate::holding::set_paused;
        use sha2::{Digest, Sha256};
        use solstone_core_format::content::{
            LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT, PHOTO_OBSERVATION_FILENAME,
        };
        use solstone_core_generate::{
            ClientError, GenerateRequest, GenerateResponse, RefusalReason, RefusedResponse,
        };
        use solstone_core_segment::photo_observation::{
            PhotoObservationState, library_photo_has_outcome, library_photo_is_pending,
            read_photo_observation, write_photo_observation,
        };
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct CountingWire<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync> {
            calls: AtomicUsize,
            f: F,
        }
        impl<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync> WireClient
            for CountingWire<F>
        {
            fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                (self.f)()
            }
        }
        struct CountingDetector {
            inner: StubDetector,
            calls: AtomicUsize,
        }
        impl PhotoFaceDetector for CountingDetector {
            fn detect_photo(
                &self,
                path: &Path,
                journal: Option<&Path>,
                with_crops: bool,
            ) -> Result<DetectedPhotoFaces, solstone_core_import_sources::photo_faces::PhotoFaceError>
            {
                self.calls.fetch_add(1, Ordering::SeqCst);
                self.inner.detect_photo(path, journal, with_crops)
            }
        }

        let inc_json = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::IncompleteJson,
                reason_code: Some(solstone_core_generate::ReasonCodeValue::Known(
                    solstone_core_generate::ReasonCode::new("incomplete_json_length").unwrap(),
                )),
                retryable: true,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "the model reached its output ceiling before its JSON answer was complete"
                    .into(),
            }))
        };
        let non_retryable_inc = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::IncompleteJson,
                reason_code: Some(solstone_core_generate::ReasonCodeValue::Known(
                    solstone_core_generate::ReasonCode::new("thinking_consumed_budget").unwrap(),
                )),
                retryable: false,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "budget exhausted".into(),
            }))
        };
        let ready = || {
            Ok(generated(
                r#"{"description":"Recovered caption.","visible_text":null,"belonging_class":"lived_moment"}"#,
            ))
        };

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let encoder = seed_meeting_person(journal, "ent-face", "Face", 1);
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"photos_library":{"enabled":true},"faces":{"enabled":true,"photo_match_enabled":true}}"#,
        )
        .unwrap();
        scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            1,
            std_catalog(),
        )
        .unwrap();
        let rows: Vec<_> = [
            ("shape-a", "2026-12-03T09:00:00Z"),
            ("unavail-faces", "2026-12-03T09:05:00Z"),
            ("unavail-crash", "2026-12-03T09:10:00Z"),
            ("ready-high", "2026-12-03T09:15:00Z"),
        ]
        .into_iter()
        .map(|(id, ts)| {
            let mut r = make_row(id, ts, &[SMART_CAPTURED_BY_ME]);
            r.favorite = true;
            r
        })
        .collect();
        scan_batch(journal, "phone", 0, rows, None).unwrap();
        scan_finish(journal, "phone", None, None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

        let ok_det = || CountingDetector {
            inner: StubDetector {
                encoder: encoder.clone(),
                faces: vec![],
            },
            calls: AtomicUsize::new(0),
        };
        let land = |id: &str, seed: u8, resp: Result<GenerateResponse, ClientError>| {
            let CopyIngestOutcome::Received { day, segment, .. } =
                receive_photo_copy(journal, "phone", id, None, &distinct_jpeg(seed), None).unwrap()
            else {
                panic!("expected received");
            };
            let dir = journal
                .join("chronicle")
                .join(&day)
                .join(PHOTOS_SOURCE)
                .join(&segment);
            assert!(
                process_raw_photo_with(
                    journal,
                    &dir.join(LIBRARY_PHOTO_RAW),
                    &SeqWire::new(vec![resp]),
                    &ok_det(),
                    &|| false,
                )
                .unwrap()
            );
            dir
        };

        // Shape A: kept with retry_after: None and retry_count >= 6 settles with 0 wire/face calls;
        // respects paused == true and cancelled() == true.
        let dir_a = land("shape-a", 40, inc_json());
        let mut obs_a = read_photo_observation(&dir_a).unwrap();
        obs_a.retry_count = 12;
        let orig_reason = obs_a.state_reason.clone();
        write_photo_observation(&dir_a, &obs_a).unwrap();
        let mut res_a: serde_json::Value =
            serde_json::from_slice(&fs::read(dir_a.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        res_a.as_object_mut().unwrap().remove("retry_after");
        res_a["retry_faces"] = serde_json::json!(false);
        fs::write(
            dir_a.join(LIBRARY_PHOTO_RESULT),
            serde_json::to_vec(&res_a).unwrap(),
        )
        .unwrap();
        let tx_a_before = fs::read(dir_a.join("image_transcript.md")).unwrap();
        assert!(library_photo_is_pending(&dir_a));

        // Cancelled returns Ok(false) untouched.
        assert!(
            !process_raw_photo_with(
                journal,
                &dir_a.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &ok_det(),
                &|| true,
            )
            .unwrap()
        );
        assert_eq!(
            read_photo_observation(&dir_a).unwrap().state,
            PhotoObservationState::TransientFailure
        );

        // Paused returns Ok(false) untouched.
        set_paused(journal, true).unwrap();
        assert!(
            !process_raw_photo_with(
                journal,
                &dir_a.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &ok_det(),
                &|| false,
            )
            .unwrap()
        );
        set_paused(journal, false).unwrap();

        let wire_a = CountingWire {
            calls: AtomicUsize::new(0),
            f: inc_json,
        };
        let det_a = ok_det();
        assert!(
            process_raw_photo_with(
                journal,
                &dir_a.join(LIBRARY_PHOTO_RAW),
                &wire_a,
                &det_a,
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(wire_a.calls.load(Ordering::SeqCst), 0);
        assert_eq!(det_a.calls.load(Ordering::SeqCst), 0);
        let obs_a_after = read_photo_observation(&dir_a).unwrap();
        assert_eq!(
            obs_a_after.state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert_eq!(obs_a_after.state_reason, orig_reason);
        assert_eq!(obs_a_after.retry_count, 12);
        assert_eq!(
            fs::read(dir_a.join("image_transcript.md")).unwrap(),
            tx_a_before
        );
        assert!(!library_photo_is_pending(&dir_a));
        assert!(library_photo_has_outcome(&dir_a));

        // AnalysisUnavailable at retry_count == 0 with retry_faces: true runs 0 wire calls and 1 face call!
        let dir_uf = land("unavail-faces", 41, non_retryable_inc());
        let mut obs_uf = read_photo_observation(&dir_uf).unwrap();
        assert_eq!(obs_uf.state, PhotoObservationState::AnalysisUnavailable);
        obs_uf.faces_checked = false;
        obs_uf.retry_count = 0;
        write_photo_observation(&dir_uf, &obs_uf).unwrap();
        let mut res_uf: serde_json::Value =
            serde_json::from_slice(&fs::read(dir_uf.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        res_uf["retry_after"] = serde_json::json!(1);
        res_uf["retry_faces"] = serde_json::json!(true);
        fs::write(
            dir_uf.join(LIBRARY_PHOTO_RESULT),
            serde_json::to_vec(&res_uf).unwrap(),
        )
        .unwrap();
        let wire_uf = CountingWire {
            calls: AtomicUsize::new(0),
            f: ready,
        };
        let det_uf = ok_det();
        assert!(
            process_raw_photo_with(
                journal,
                &dir_uf.join(LIBRARY_PHOTO_RAW),
                &wire_uf,
                &det_uf,
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(wire_uf.calls.load(Ordering::SeqCst), 0);
        assert_eq!(det_uf.calls.load(Ordering::SeqCst), 1);
        assert!(read_photo_observation(&dir_uf).unwrap().faces_checked);

        // Crash recovery: already AnalysisUnavailable with stale due retry_after and retry_faces: false clears with 0 calls.
        let dir_uc = land("unavail-crash", 42, non_retryable_inc());
        let mut res_uc: serde_json::Value =
            serde_json::from_slice(&fs::read(dir_uc.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        res_uc["retry_after"] = serde_json::json!(1);
        res_uc["retry_faces"] = serde_json::json!(false);
        fs::write(
            dir_uc.join(LIBRARY_PHOTO_RESULT),
            serde_json::to_vec(&res_uc).unwrap(),
        )
        .unwrap();
        let det_uc = ok_det();
        assert!(
            process_raw_photo_with(
                journal,
                &dir_uc.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &det_uc,
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(det_uc.calls.load(Ordering::SeqCst), 0);
        let res_uc_after: serde_json::Value =
            serde_json::from_slice(&fs::read(dir_uc.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        assert!(res_uc_after.get("retry_after").is_none());

        // Negative twin: Ready with retry_count > 6 stays Ready.
        let dir_rh = land("ready-high", 43, ready());
        let mut obs_rh = read_photo_observation(&dir_rh).unwrap();
        obs_rh.retry_count = 10;
        write_photo_observation(&dir_rh, &obs_rh).unwrap();
        assert!(!library_photo_is_pending(&dir_rh));
        let mut res_rh: serde_json::Value =
            serde_json::from_slice(&fs::read(dir_rh.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
        res_rh["retry_after"] = serde_json::json!(1);
        fs::write(
            dir_rh.join(LIBRARY_PHOTO_RESULT),
            serde_json::to_vec(&res_rh).unwrap(),
        )
        .unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &dir_rh.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &ok_det(),
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(
            read_photo_observation(&dir_rh).unwrap().state,
            PhotoObservationState::Ready
        );

        // Legacy Shape B helper (no library_photo_result.json).
        let write_legacy =
            |seg: &str, seed: Option<u8>, state: &str, retries: u32, asset_id: Option<&str>| {
                let dir = journal.join("chronicle/20261129/photos").join(seg);
                fs::create_dir_all(&dir).unwrap();
                let sha = seed.map(|s| {
                    let bytes = distinct_jpeg(s);
                    fs::write(dir.join("original.jpg"), &bytes).unwrap();
                    format!("{:x}", Sha256::digest(&bytes))
                });
                fs::write(
                    dir.join(PHOTO_OBSERVATION_FILENAME),
                    serde_json::json!({
                        "schema": 1,
                        "observation_revision": 1,
                        "source": {
                            "day": "20261129",
                            "stream": "photos",
                            "segment": seg,
                            "artifact_selector": "original.jpg",
                            "source_sha256": sha,
                            "asset_id": asset_id
                        },
                        "time": {
                            "placed_at": "2026-11-29T10:00:00",
                            "precision": "second",
                            "provenance": "library_metadata",
                            "time_source": "capture"
                        },
                        "state": state,
                        "state_reason": "incomplete-json: ceiling",
                        "retry_count": retries,
                        "faces_checked": true,
                        "updated_at": "2020-01-01T00:00:00Z"
                    })
                    .to_string(),
                )
                .unwrap();
                dir
            };

        // B1: legacy retry_count = 1 (with asset_id: None) recovers to Ready, bumps stream.updated, no result fabricated.
        let leg_rec = write_legacy("100000_0", Some(50), "transient_failure", 1, None);
        let marker = journal.join("chronicle/20261129/health/stream.updated");
        let _ = fs::remove_file(&marker);
        assert!(library_photo_is_pending(&leg_rec));
        assert!(
            process_raw_photo_with(
                journal,
                &leg_rec.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![ready()]),
                &ok_det(),
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(
            read_photo_observation(&leg_rec).unwrap().state,
            PhotoObservationState::Ready
        );
        assert!(!leg_rec.join(LIBRARY_PHOTO_RESULT).exists());
        assert!(marker.is_file());

        // B2: legacy repeated failure backs off (direct call during backoff makes 0 wire calls, returns Ok(true)),
        //     and exhausts to AnalysisUnavailable at retry_count == 6 with no result file created.
        let leg_ex = write_legacy("100100_0", Some(51), "transient_failure", 1, Some("leg-ex"));
        for expected in 2..=6u32 {
            let mut o = read_photo_observation(&leg_ex).unwrap();
            o.updated_at = "2020-01-01T00:00:00Z".into();
            write_photo_observation(&leg_ex, &o).unwrap();
            assert!(
                process_raw_photo_with(
                    journal,
                    &leg_ex.join(LIBRARY_PHOTO_RAW),
                    &SeqWire::new(vec![inc_json()]),
                    &ok_det(),
                    &|| false,
                )
                .unwrap()
            );
            let after = read_photo_observation(&leg_ex).unwrap();
            assert_eq!(after.retry_count, expected);
            assert!(!leg_ex.join(LIBRARY_PHOTO_RESULT).exists());
            assert!(!library_photo_is_pending(&leg_ex));
            assert!(library_photo_has_outcome(&leg_ex));
            if expected < 6 {
                assert_eq!(after.state, PhotoObservationState::TransientFailure);
                let zero_wire = CountingWire {
                    calls: AtomicUsize::new(0),
                    f: inc_json,
                };
                assert!(
                    process_raw_photo_with(
                        journal,
                        &leg_ex.join(LIBRARY_PHOTO_RAW),
                        &zero_wire,
                        &ok_det(),
                        &|| false,
                    )
                    .unwrap()
                );
                assert_eq!(zero_wire.calls.load(Ordering::SeqCst), 0);
            } else {
                assert_eq!(after.state, PhotoObservationState::AnalysisUnavailable);
            }
        }

        // B3: legacy ThinkingOff with undecodable or replaced pixels settles to AnalysisUnavailable.
        let leg_bad = write_legacy("100200_0", Some(52), "thinking_off", 0, Some("leg-bad"));
        fs::write(leg_bad.join("original.jpg"), b"not-a-jpeg").unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &leg_bad.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &ok_det(),
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(
            read_photo_observation(&leg_bad).unwrap().state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert!(!library_photo_is_pending(&leg_bad));

        let leg_rep = write_legacy("100300_0", Some(53), "thinking_off", 0, Some("leg-rep"));
        fs::write(leg_rep.join("original.jpg"), distinct_jpeg(54)).unwrap();
        assert!(
            process_raw_photo_with(
                journal,
                &leg_rep.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &ok_det(),
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(
            read_photo_observation(&leg_rep).unwrap().state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert!(!library_photo_is_pending(&leg_rep));

        // B4: pre-exhausted legacy without pixel file settles with 0 wire calls.
        let leg_nopix = write_legacy("100400_0", None, "transient_failure", 6, Some("leg-np"));
        assert!(library_photo_is_pending(&leg_nopix));
        assert!(
            process_raw_photo_with(
                journal,
                &leg_nopix.join(LIBRARY_PHOTO_RAW),
                &NoWire,
                &ok_det(),
                &|| false,
            )
            .unwrap()
        );
        assert_eq!(
            read_photo_observation(&leg_nopix).unwrap().state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert!(!library_photo_is_pending(&leg_nopix));
    }

    fn recents_only_catalog() -> Vec<SmartAlbumCatalogEntry> {
        vec![SmartAlbumCatalogEntry {
            id: "sa-recents".to_owned(),
            subtype: SMART_RECENTS,
            title: Some("Recents".to_owned()),
            count: 5,
        }]
    }

    fn write_authorized_clients(journal: &Path, cids: &[&str]) {
        let link_dir = journal.join("link");
        fs::create_dir_all(&link_dir).unwrap();
        let arr: Vec<serde_json::Value> = cids
            .iter()
            .map(|c| serde_json::json!({ "kind": "cert", "fingerprint": c }))
            .collect();
        fs::write(
            link_dir.join("authorized_clients.json"),
            serde_json::to_vec(&arr).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn pre27_apple_adapter_mode_resolution_truthfulness_and_drift_guards() {
        use crate::types::{AppleSmartAlbumMode, SMART_REFERENCE};
        let resolver = geo::GeoResolver::shared();
        let cfg = SelectionConfig::v2();
        let corr = OwnerCorrections::default();

        // 1. RecentsMinusSaved selection truthfulness, owner-mark promotion, ±2h negative twin,
        // sourceType exclusions, and bursts (both inside 209 and omitted from 209).
        let cam = make_row("cam-1", "2026-12-01T12:00:00Z", &[SMART_RECENTS]);
        let saved_near = make_row(
            "saved-near",
            "2026-12-01T12:30:00Z",
            &[SMART_RECENTS, SMART_RECENTLY_SAVED],
        );
        let saved_far = make_row(
            "saved-far",
            "2026-12-03T12:00:00Z",
            &[SMART_RECENTS, SMART_RECENTLY_SAVED],
        );
        // Negative twin: favorited dual-tagged (Recents + Recently Saved) must NOT anchor ±2h!
        let mut fav_saved = make_row(
            "fav-saved",
            "2026-12-05T12:00:00Z",
            &[SMART_RECENTS, SMART_RECENTLY_SAVED],
        );
        fav_saved.favorite = true;
        let saved_near_fav_only = make_row(
            "saved-near-fav-only",
            "2026-12-05T12:30:00Z",
            &[SMART_RECENTS, SMART_RECENTLY_SAVED],
        );
        let mut src_shared = make_row("src-shared", "2026-12-07T12:00:00Z", &[]);
        src_shared.source_type = Some("cloud_shared".to_owned());
        let mut src_itunes = make_row("src-itunes", "2026-12-08T12:00:00Z", &[]);
        src_itunes.source_type = Some("itunes_synced".to_owned());
        let mut burst_rep = make_row("b-rep", "2026-12-09T12:00:00Z", &[SMART_RECENTS]);
        burst_rep.burst_identifier = Some("burst-a".to_owned());
        burst_rep.represents_burst = true;
        let mut burst_in_209 = make_row("b-in", "2026-12-09T12:00:01Z", &[SMART_RECENTS]);
        burst_in_209.burst_identifier = Some("burst-a".to_owned());
        burst_in_209.represents_burst = false;
        let mut burst_outside_209 = make_row("b-out", "2026-12-09T12:00:02Z", &[]);
        burst_outside_209.burst_identifier = Some("burst-a".to_owned());
        burst_outside_209.represents_burst = false;
        let mut ss = make_row("ss-1", "2026-12-01T12:05:00Z", &[SMART_RECENTS]);
        ss.screenshot = true;

        let rows = vec![
            cam,
            saved_near,
            saved_far,
            fav_saved,
            saved_near_fav_only,
            src_shared,
            src_itunes,
            burst_rep,
            burst_in_209,
            burst_outside_209,
            ss,
        ];
        let opts26 = SmartAlbumContractOptions {
            os_major: Some(26),
            client_platform: Some("ios".to_owned()),
            ..Default::default()
        };
        let (out, mode) = select_library_rows_with_options(
            &rows,
            &cfg,
            &corr,
            Some(&ios26_catalog()),
            &opts26,
            resolver,
        )
        .unwrap();
        assert_eq!(mode, AppleSmartAlbumMode::RecentsMinusSaved);
        let by_id: std::collections::BTreeMap<_, _> =
            out.decisions.iter().map(|d| (d.id.as_str(), d)).collect();
        assert_eq!(by_id["cam-1"].decision, DecisionKind::Keep);
        assert_eq!(by_id["cam-1"].reason, "collection_photo_single");
        assert!(!by_id["cam-1"].in_cbm);
        assert_eq!(
            by_id["saved-near"].decision,
            DecisionKind::StageOthersFaceCheck
        );
        assert_eq!(by_id["saved-far"].decision, DecisionKind::LeftOut);
        assert_eq!(by_id["saved-far"].reason, "recently_saved");
        assert_eq!(by_id["fav-saved"].decision, DecisionKind::Keep);
        assert!(by_id["fav-saved"].admitted_via_owner_mark);
        assert_eq!(
            by_id["saved-near-fav-only"].decision,
            DecisionKind::LeftOut,
            "owner-marked saved photo must NOT anchor ±2h others rung"
        );
        assert_eq!(by_id["src-shared"].reason, "cloud_shared_album");
        assert!(by_id["src-shared"].in_cloud_shared);
        assert_eq!(by_id["src-itunes"].reason, "not_captured_by_me");
        assert_eq!(by_id["b-rep"].decision, DecisionKind::Keep);
        assert_eq!(by_id["b-in"].reason, "burst_non_pick");
        assert_eq!(by_id["b-out"].reason, "burst_non_pick");
        assert_eq!(by_id["ss-1"].reason, "screenshot");

        // 2. Saved-only burst (recents_count == 0, rep in 1000000218, non-rep outside) succeeds.
        let mut s_rep = make_row("sb-rep", "2026-12-01T12:00:00Z", &[SMART_RECENTLY_SAVED]);
        s_rep.burst_identifier = Some("sb".to_owned());
        s_rep.represents_burst = true;
        let mut s_non = make_row("sb-non", "2026-12-01T12:00:01Z", &[]);
        s_non.burst_identifier = Some("sb".to_owned());
        s_non.represents_burst = false;
        assert_eq!(
            resolve_smart_album_mode(
                &[s_rep, s_non],
                Some(&ios26_catalog()),
                &SmartAlbumContractOptions::default()
            )
            .unwrap(),
            AppleSmartAlbumMode::RecentsMinusSaved
        );

        // 3. RecentsOnly allowed ONLY for explicit macos 15..26 without require_recently_saved.
        let mac15 = SmartAlbumContractOptions {
            os_major: Some(15),
            client_platform: Some("macOS".to_owned()),
            ..Default::default()
        };
        assert_eq!(
            resolve_smart_album_mode(
                &[make_row("m1", "2026-12-01T12:00:00Z", &[SMART_RECENTS])],
                Some(&recents_only_catalog()),
                &mac15,
            )
            .unwrap(),
            AppleSmartAlbumMode::RecentsOnly
        );
        // Rejects saved_count > 0 on rows when 1000000218 absent from catalog.
        assert!(
            resolve_smart_album_mode(
                &[make_row(
                    "m-saved",
                    "2026-12-01T12:00:00Z",
                    &[SMART_RECENTS, SMART_RECENTLY_SAVED]
                )],
                Some(&recents_only_catalog()),
                &mac15,
            )
            .is_err()
        );
        for bad_opts in [
            SmartAlbumContractOptions::default(),
            SmartAlbumContractOptions {
                os_major: Some(0),
                client_platform: Some("macos".to_owned()),
                ..Default::default()
            },
            SmartAlbumContractOptions {
                os_major: Some(14),
                client_platform: Some("macos".to_owned()),
                ..Default::default()
            },
            SmartAlbumContractOptions {
                os_major: Some(26),
                client_platform: Some("macos".to_owned()),
                ..Default::default()
            },
            SmartAlbumContractOptions {
                os_major: Some(15),
                client_platform: Some("ios".to_owned()),
                ..Default::default()
            },
            SmartAlbumContractOptions {
                os_major: Some(15),
                client_platform: Some("macos".to_owned()),
                require_recently_saved: true,
                ..Default::default()
            },
        ] {
            assert!(
                resolve_smart_album_mode(&[], Some(&recents_only_catalog()), &bad_opts).is_err(),
                "expected RecentsOnly rejection for {bad_opts:?}"
            );
        }

        // 4. Drift guards: OS 27+, SMART_REFERENCE, require_captured_by_me, catalog title drift,
        // 1000000220 without 1000000218, missing 209, 209 matching 0 rows, 1000000220 row without catalog.
        assert!(
            resolve_smart_album_mode(
                &[],
                Some(&ios26_catalog()),
                &SmartAlbumContractOptions {
                    os_major: Some(27),
                    ..Default::default()
                }
            )
            .is_err()
        );
        let mut with_ref = ios26_catalog();
        with_ref.push(SmartAlbumCatalogEntry {
            id: "sa-ref".to_owned(),
            subtype: SMART_REFERENCE,
            title: Some("Reference".to_owned()),
            count: 0,
        });
        assert!(
            resolve_smart_album_mode(&[], Some(&with_ref), &SmartAlbumContractOptions::default())
                .is_err()
        );
        assert!(
            resolve_smart_album_mode(
                &[],
                Some(&ios26_catalog()),
                &SmartAlbumContractOptions {
                    require_captured_by_me: true,
                    ..Default::default()
                }
            )
            .is_err()
        );
        for (bad_title, bad_sub) in [
            ("Captured by Me", 999_001),
            ("Recently Saved", 999_002),
            ("Recents", 999_003),
        ] {
            let mut cat = ios26_catalog();
            cat.push(SmartAlbumCatalogEntry {
                id: "sa-drift".to_owned(),
                subtype: bad_sub,
                title: Some(bad_title.to_owned()),
                count: 1,
            });
            let err =
                resolve_smart_album_mode(&[], Some(&cat), &SmartAlbumContractOptions::default())
                    .unwrap_err();
            assert!(is_smart_album_contract_error(&err.0), "{}", err.0);
        }
        assert!(
            resolve_smart_album_mode(
                &[],
                Some(&[SmartAlbumCatalogEntry {
                    id: "sa-cbm".to_owned(),
                    subtype: SMART_CAPTURED_BY_ME,
                    title: Some("Captured by Me".to_owned()),
                    count: 1,
                }]),
                &SmartAlbumContractOptions::default(),
            )
            .is_err()
        );
        assert!(
            resolve_smart_album_mode(
                &[make_row("unexplained", "2026-12-01T12:00:00Z", &[])],
                Some(&ios26_catalog()),
                &SmartAlbumContractOptions::default(),
            )
            .is_err()
        );
        assert!(
            resolve_smart_album_mode(
                &[make_row(
                    "surprise-cbm",
                    "2026-12-01T12:00:00Z",
                    &[SMART_RECENTS, SMART_CAPTURED_BY_ME]
                )],
                Some(&ios26_catalog()),
                &SmartAlbumContractOptions::default(),
            )
            .is_err()
        );
    }

    #[test]
    fn pre27_sole_ios26_lifecycle_self_heal_and_recents_only_offline_rebuild() {
        // Sole un-updated iOS 26 (os_major: None) recovers from stuck 2.0.103 contract hold.
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let scan_dir = holding_root(journal).join("scan");
        fs::create_dir_all(&scan_dir).unwrap();
        fs::write(
            scan_dir.join("smart_albums.json"),
            serde_json::to_vec(&ios26_catalog()).unwrap(),
        )
        .unwrap();
        fs::write(
            holding_root(journal).join("state.json"),
            serde_json::to_vec(&serde_json::json!({
                "schema": 1,
                "scan_active": false,
                "scan_complete": true,
                "scan_paused": false,
                "scan_items_checked": 1,
                "scan_items_total": 1,
                "paused": false,
                "attention_reason": "smart_album_contract_failed",
                "attention_detail": "Expected smart album subtype 1000000220 missing."
            }))
            .unwrap(),
        )
        .unwrap();
        assert!(photos_needs_attention(journal));

        scan_start(
            journal,
            "sha256:dev26",
            "Phone 26",
            "iphone",
            "authorized",
            2,
            ios26_catalog(),
        )
        .unwrap();
        scan_batch(
            journal,
            "sha256:dev26",
            0,
            vec![
                make_row("cam-26", "2026-12-01T12:00:00Z", &[SMART_RECENTS]),
                make_row(
                    "saved-26",
                    "2026-12-03T12:00:00Z",
                    &[SMART_RECENTS, SMART_RECENTLY_SAVED],
                ),
            ],
            Some(2),
        )
        .unwrap();
        let summary = scan_finish(
            journal,
            "sha256:dev26",
            Some(2),
            Some("2026-12-01T12:00:00Z".into()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert_eq!(summary.kept, 1);
        assert_eq!(summary.left_out, 1);
        assert!(!photos_needs_attention(journal));
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        let wanted = lease_wanted(journal, "sha256:dev26", 10, None).unwrap();
        assert_eq!(wanted.wanted.len(), 1);
        assert_eq!(wanted.wanted[0].asset_id, "cam-26");

        let rebuilt = rebuild_from_plain_json(journal).unwrap();
        assert_eq!(rebuilt.summary.decisions_sha256, summary.decisions_sha256);

        // macOS 15 RecentsOnly retains scan_os_major/platform across a rescan omitting client_os_major.
        let dir_mac = tempfile::tempdir().unwrap();
        let jmac = dir_mac.path();
        scan_start_with_client(
            jmac,
            "sha256:mac15",
            "Mac 15",
            "mac",
            "authorized",
            1,
            recents_only_catalog(),
            true,
            None,
            Some(15),
            Some("macos"),
        )
        .unwrap();
        scan_batch(
            jmac,
            "sha256:mac15",
            0,
            vec![make_row("m1", "2026-12-01T12:00:00Z", &[SMART_RECENTS])],
            Some(1),
        )
        .unwrap();
        let s1 = scan_finish(
            jmac,
            "sha256:mac15",
            Some(1),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        // Rescan with client_os_major = None inherits dev.os_major = Some(15).
        scan_start(
            jmac,
            "sha256:mac15",
            "Mac 15",
            "mac",
            "authorized",
            1,
            recents_only_catalog(),
        )
        .unwrap();
        scan_batch(
            jmac,
            "sha256:mac15",
            0,
            vec![make_row("m1", "2026-12-01T12:00:00Z", &[SMART_RECENTS])],
            Some(1),
        )
        .unwrap();
        let s2 = scan_finish(
            jmac,
            "sha256:mac15",
            Some(1),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        let r_mac = rebuild_from_plain_json(jmac).unwrap();
        assert_eq!(s1.decisions_sha256, s2.decisions_sha256);
        assert_eq!(r_mac.summary.decisions_sha256, s2.decisions_sha256);
    }

    #[test]
    fn pre27_scan_changes_mode_transitions_require_restart_and_upgrade_isolates_prior_scanner() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();

        scan_start_with_client(
            journal,
            "sha256:dev26",
            "Phone 26",
            "iphone",
            "authorized",
            1,
            ios26_catalog(),
            true,
            None,
            Some(26),
            Some("ios"),
        )
        .unwrap();
        let mut r26 = make_row("local-26", "2026-12-01T12:00:00Z", &[SMART_RECENTS]);
        r26.cloud_id = Some("cloud-shared-1".to_owned());
        scan_batch(journal, "sha256:dev26", 0, vec![r26], Some(1)).unwrap();
        scan_finish(
            journal,
            "sha256:dev26",
            Some(1),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

        let dev26_dir = device_scan_dir(journal, "sha256:dev26");
        let batch_before = fs::read(dev26_dir.join("batch-000000.json")).unwrap();
        let albums_before = fs::read(dev26_dir.join("smart_albums.json")).unwrap();

        // Upgraded same-device scan/changes carrying catalog_27 returns SCAN_RESTART (no silent drop!).
        let err_cat = scan_changes_with_client(
            journal,
            "sha256:dev26",
            vec![make_row(
                "new-27",
                "2026-12-07T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap_err();
        assert_eq!(err_cat, SCAN_RESTART);
        assert_eq!(
            fs::read(dev26_dir.join("batch-000000.json")).unwrap(),
            batch_before
        );
        assert_eq!(
            fs::read(dev26_dir.join("smart_albums.json")).unwrap(),
            albums_before
        );

        // smart_albums: None carrying a 1000000220 row also returns SCAN_RESTART.
        let err_none = scan_changes(
            journal,
            "sha256:dev26",
            vec![make_row(
                "new-27",
                "2026-12-07T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
            Vec::new(),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap_err();
        assert_eq!(err_none, SCAN_RESTART);
        assert_eq!(
            fs::read(dev26_dir.join("batch-000000.json")).unwrap(),
            batch_before
        );

        // Start a dev27 upgrade scan over completed dev26, expire dev27's lease (>300s),
        // and prove dev26 cannot clobber dev27's in-flight upgrade scan ([B2]).
        scan_start_with_client(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            1,
            std_catalog(),
            true,
            Some("up-27"),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        let state_path = holding_root(journal).join("state.json");
        let mut raw_state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        raw_state["scan_owner"]["last_batch_at"] = "2020-01-01T00:00:00Z".into();
        fs::write(&state_path, serde_json::to_vec(&raw_state).unwrap()).unwrap();

        let clobber_err = scan_start_with_client(
            journal,
            "sha256:dev26",
            "Phone 26",
            "iphone",
            "authorized",
            1,
            ios26_catalog(),
            true,
            None,
            Some(26),
            Some("ios"),
        )
        .unwrap_err();
        assert_eq!(clobber_err, HIGHER_FIDELITY_SCAN_ACTIVE);
        let st_mid: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(st_mid["scan_owner"]["cid"], "sha256:dev27");

        // Finish dev27 upgrade; previously-scanned dev26 sending denied/paused MUST NOT halt dev27 ([M5]).
        let mut r27 = make_row(
            "local-27",
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        r27.cloud_id = Some("cloud-shared-1".to_owned());
        scan_batch_for_attempt(
            journal,
            "sha256:dev27",
            0,
            vec![r27],
            Some(1),
            Some("up-27"),
        )
        .unwrap();
        scan_finish_for_attempt(
            journal,
            "sha256:dev27",
            Some(1),
            None,
            Some("authorized"),
            Some(0),
            Some("up-27"),
        )
        .unwrap();
        let st_up: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(st_up["last_valid_scan_cid"], "sha256:dev27");
        assert_eq!(st_up["last_valid_scan_mode"], "captured_by_me");

        update_device_status(
            journal,
            "sha256:dev26",
            Some("Phone 26"),
            Some("iphone"),
            Some("denied"),
            Some(0),
            Some(true),
            Some(true),
        )
        .unwrap();
        assert!(!photos_needs_attention(journal));
        let st_post: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(st_post["scan_paused"], false);
        assert!(st_post.get("attention_reason").is_none());

        // RecentsOnly -> RecentsMinusSaved on scan/changes also requires SCAN_RESTART.
        let dir_mac = tempfile::tempdir().unwrap();
        let jm = dir_mac.path();
        scan_start_with_client(
            jm,
            "sha256:mac",
            "Mac",
            "mac",
            "authorized",
            1,
            recents_only_catalog(),
            true,
            None,
            Some(15),
            Some("macos"),
        )
        .unwrap();
        scan_batch(
            jm,
            "sha256:mac",
            0,
            vec![make_row("m1", "2026-12-01T12:00:00Z", &[SMART_RECENTS])],
            Some(1),
        )
        .unwrap();
        scan_finish(jm, "sha256:mac", Some(1), None, Some("authorized"), Some(0)).unwrap();
        let mac_up = scan_changes_with_client(
            jm,
            "sha256:mac",
            Vec::new(),
            Vec::new(),
            Some(ios26_catalog()),
            Some("authorized"),
            Some(0),
            Some(26),
            Some("macos"),
        )
        .unwrap_err();
        assert_eq!(mac_up, SCAN_RESTART);
    }

    #[test]
    fn pre27_unpaired_ios27_allows_ios26_takeover_and_noop_fast_path_persists_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        write_authorized_clients(journal, &["sha256:dev27", "sha256:dev26"]);

        scan_start_with_client(
            journal,
            "sha256:dev27",
            "Phone 27",
            "iphone",
            "authorized",
            1,
            std_catalog(),
            true,
            None,
            Some(27),
            Some("ios"),
        )
        .unwrap();
        scan_batch(
            journal,
            "sha256:dev27",
            0,
            vec![make_row(
                "p27",
                "2026-12-01T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
            Some(1),
        )
        .unwrap();
        scan_finish(
            journal,
            "sha256:dev27",
            Some(1),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();

        // No-op fast path persists mode/OS metadata even when legacy state removed them ([M6]).
        let state_path = holding_root(journal).join("state.json");
        let mut raw_state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        raw_state
            .as_object_mut()
            .unwrap()
            .remove("last_valid_scan_mode");
        raw_state.as_object_mut().unwrap().remove("scan_os_major");
        fs::write(&state_path, serde_json::to_vec(&raw_state).unwrap()).unwrap();
        scan_changes_with_client(
            journal,
            "sha256:dev27",
            Vec::new(),
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        let after_noop: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(after_noop["last_valid_scan_mode"], "captured_by_me");
        assert_eq!(after_noop["scan_os_major"], 27);

        // Pre-write row-level drift in scan_changes fails without mutating batch-*.json.
        let dev27_dir = device_scan_dir(journal, "sha256:dev27");
        let batch_before = fs::read(dev27_dir.join("batch-000000.json")).unwrap();
        let mut drifted = make_row("drift-1", "2026-12-02T12:00:00Z", &[SMART_RECENTS]);
        drifted.albums.push(AssetAlbumRef {
            id: "sa-bad".to_owned(),
            kind: "smart".to_owned(),
            subtype: 1_000_000_999,
            title: Some("Captured by Me".to_owned()),
        });
        let drift_err = scan_changes_with_client(
            journal,
            "sha256:dev27",
            vec![drifted],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap_err();
        assert!(is_smart_album_contract_error(&drift_err));
        assert_eq!(
            fs::read(dev27_dir.join("batch-000000.json")).unwrap(),
            batch_before
        );

        // Unpair dev27: dev26 scan_changes requests SCAN_RESTART, and dev26 scan_start takes over ([M1]).
        write_authorized_clients(journal, &["sha256:dev26"]);
        let ch_some = scan_changes_with_client(
            journal,
            "sha256:dev26",
            Vec::new(),
            Vec::new(),
            Some(ios26_catalog()),
            Some("authorized"),
            Some(0),
            Some(26),
            Some("ios"),
        )
        .unwrap_err();
        assert_eq!(ch_some, SCAN_RESTART);
        let ch_none = scan_changes_with_client(
            journal,
            "sha256:dev26",
            Vec::new(),
            Vec::new(),
            None,
            Some("authorized"),
            Some(0),
            Some(26),
            Some("ios"),
        )
        .unwrap_err();
        assert_eq!(ch_none, SCAN_RESTART);

        scan_start_with_client(
            journal,
            "sha256:dev26",
            "Phone 26",
            "iphone",
            "authorized",
            1,
            ios26_catalog(),
            true,
            None,
            Some(26),
            Some("ios"),
        )
        .unwrap();
        scan_batch(
            journal,
            "sha256:dev26",
            0,
            vec![make_row("p26", "2026-12-01T12:00:00Z", &[SMART_RECENTS])],
            Some(1),
        )
        .unwrap();
        scan_finish(
            journal,
            "sha256:dev26",
            Some(1),
            None,
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        let st_taken: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(st_taken["last_valid_scan_cid"], "sha256:dev26");
        assert_eq!(st_taken["last_valid_scan_mode"], "recents_minus_saved");
        assert!(!photos_needs_attention(journal));
    }

    #[test]
    fn omitted_catalog_delta_from_non_owner_preserves_colliding_local_id_and_pending_photo() {
        for (label, catalog, row_albums, os_major) in [
            (
                "captured_by_me",
                std_catalog(),
                vec![SMART_RECENTS, SMART_CAPTURED_BY_ME],
                Some(27),
            ),
            (
                "recents_minus_saved",
                ios26_catalog(),
                vec![SMART_RECENTS],
                Some(26),
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path();

            // Owner device A scans local ID "SHARED-LOCAL-42" and holds an unprocessed Received photo.
            scan_start_with_client(
                journal,
                "sha256:dev-a",
                "Phone A",
                "iphone",
                "authorized",
                1,
                catalog.clone(),
                true,
                None,
                os_major,
                Some("ios"),
            )
            .unwrap();
            let owner_row = make_row("SHARED-LOCAL-42", "2026-12-01T12:00:00Z", &row_albums);
            scan_batch(journal, "sha256:dev-a", 0, vec![owner_row.clone()], Some(1)).unwrap();
            scan_finish(
                journal,
                "sha256:dev-a",
                Some(1),
                None,
                Some("authorized"),
                Some(0),
            )
            .unwrap();
            choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

            let raw_dir = journal.join("chronicle/20261201/photos/seg-pending");
            fs::create_dir_all(&raw_dir).unwrap();
            fs::write(raw_dir.join("raw.jpg"), b"pending-bytes").unwrap();
            let mut wanted_file = holding::WantedStateFile::default();
            wanted_file.schema = 1;
            wanted_file
                .pending_assets
                .insert("SHARED-LOCAL-42".to_owned());
            wanted_file.assets.insert(
                "SHARED-LOCAL-42".to_owned(),
                holding::WantedAssetStatus::Received {
                    receipt: PhotoReceipt {
                        schema: 1,
                        day: "20261201".to_owned(),
                        stream: "photos".to_owned(),
                        segment: "seg-pending".to_owned(),
                        received_at: "2026-12-01T12:05:00Z".to_owned(),
                        receipt_id: Some("rcpt-42".to_owned()),
                        source_sha256: None,
                        source_bytes: None,
                        owner_suppressed: false,
                    },
                    cloud_id: None,
                    bytes: 13,
                    conditional: false,
                },
            );
            let wanted_path = holding_root(journal).join("wanted/state.json");
            fs::write(&wanted_path, serde_json::to_vec(&wanted_file).unwrap()).unwrap();

            let dev_a_dir = device_scan_dir(journal, "sha256:dev-a");
            let batch_before = fs::read(dev_a_dir.join("batch-000000.json")).unwrap();
            let wanted_before = fs::read(&wanted_path).unwrap();

            // Disjoint same-tier device B sends omitted-catalog delta removing & replacing "SHARED-LOCAL-42".
            let colliding_row = make_row("SHARED-LOCAL-42", "2026-12-06T09:00:00Z", &row_albums);
            let err_rm = scan_changes_with_client(
                journal,
                "sha256:dev-b",
                Vec::new(),
                vec!["SHARED-LOCAL-42".to_owned()],
                None,
                Some("authorized"),
                Some(0),
                os_major,
                Some("ios"),
            )
            .unwrap_err();
            assert_eq!(err_rm, NON_OWNER_CATALOG_REQUIRED, "{label}: remove");
            let err_upd = scan_changes_with_client(
                journal,
                "sha256:dev-b",
                vec![colliding_row],
                Vec::new(),
                None,
                Some("authorized"),
                Some(0),
                os_major,
                Some("ios"),
            )
            .unwrap_err();
            assert_eq!(err_upd, NON_OWNER_CATALOG_REQUIRED, "{label}: update");
            assert_eq!(
                fs::read(dev_a_dir.join("batch-000000.json")).unwrap(),
                batch_before,
                "{label}: owner inventory must be untouched"
            );
            assert_eq!(
                fs::read(&wanted_path).unwrap(),
                wanted_before,
                "{label}: pending_assets / Received photo must be untouched"
            );
            assert!(raw_dir.join("raw.jpg").is_file(), "{label}: raw.jpg intact");
            assert!(
                !photos_needs_attention(journal),
                "{label}: no global attention"
            );

            // Same-owner omitted-catalog delta (dev-a) stays preserved!
            let added = make_row("owner-new-2", "2026-12-02T12:00:00Z", &row_albums);
            let ok_summary = scan_changes_with_client(
                journal,
                "sha256:dev-a",
                vec![added],
                Vec::new(),
                None,
                Some("authorized"),
                Some(0),
                os_major,
                Some("ios"),
            )
            .unwrap();
            assert_eq!(ok_summary.kept, 2, "{label}: owner None delta succeeds");
        }
    }
}
