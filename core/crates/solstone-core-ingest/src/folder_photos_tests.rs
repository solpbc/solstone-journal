// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end HTTP tests for watched-folder photo selection routes,
//! `PhotoReceiptStore` integration in `source: "folder"`, separate
//! `MetadataAck` & `PixelReceiptAck`, two clocks, folder-event linkage,
//! D's 0-item existing-folder opt-in, original delivery, and fallback.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use image::{ImageFormat, RgbImage};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW};
use solstone_core_format::photo_collection::{
    CandidateLocation, CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance,
    CloudAvailability, FolderOriginSignal, FolderPhotoCandidate, METADATA_ACK_KIND, MetadataAck,
    OriginalDigestTrust, PIXEL_RECEIPT_ACK_KIND, PhotoCollectionRef, PhotoCollectionStatus,
    PixelReceiptAck, PixelReceiptClientClass, WantedNonCopyReport, WantedNonCopyStatus,
};
use solstone_core_ingest_resolve::{IngestNotice, IngestNotifier};
use solstone_core_photos_library::{collection_root, default_photo_receipt_store};
use solstone_core_segment::photo_receipt::{
    FolderEventLink, PHOTO_RECEIPT_SCHEMA_V2, PhotoReceiptError, PhotoReceiptLookup,
    PhotoReceiptMatch, PhotoReceiptOutcome, PhotoReceiptRecord, PhotoReceiptRequest,
    PhotoReceiptStore, PhotoSuppressionTarget, ReceiptAliasKey, ReceiptMatchKind,
};
use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use tower::ServiceExt;

use crate::router::{
    api_router_with_pdf, api_router_with_pdf_and_receipts, api_router_with_receipts,
};
use crate::validation::PROTOCOL_HEADER;

const LINUX_CID: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const OTHER_CID: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
const JPEG: &[u8] = include_bytes!("../tests/fixtures/library_photo.jpg");
/// 2026-12-08T03:00:00Z — UTC day is 2026-12-08, America/Denver local day is 2026-12-07.
const DENVER_SPLIT_NOW_MS: i64 = 1_796_698_800_000;

#[derive(Default)]
struct QuietNotifier;

impl IngestNotifier for QuietNotifier {
    fn notify(
        &self,
        _notice: &IngestNotice<'_>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn assert_photo_descriptor(
    root: &Path,
    body: &Value,
    submitted: &str,
    written: &str,
    bytes: &[u8],
) {
    let segment = root
        .join("chronicle")
        .join(body["day"].as_str().unwrap())
        .join("photos")
        .join(body["segment"].as_str().unwrap());
    let descriptor = &body["file_descriptors"][0];
    assert_eq!(descriptor["written"], written);
    assert_eq!(descriptor["submitted"], submitted);
    assert_eq!(descriptor["size"], bytes.len());
    assert_eq!(descriptor["sha256"], sha256_hex(bytes));
    assert_eq!(fs::read(segment.join(written)).unwrap(), bytes);
    let events = fs::read_to_string(segment.join("events.jsonl")).unwrap();
    let landed = events
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|e| e["record_type"] == "device_ingest")
        .unwrap();
    let file = landed["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["submitted"] == submitted)
        .unwrap();
    for key in ["submitted", "written", "size", "sha256"] {
        assert_eq!(descriptor[key], file[key]);
    }
}

fn make_png(r: u8, g: u8, b: u8) -> Vec<u8> {
    let img = RgbImage::from_fn(24, 24, |x, y| {
        image::Rgb([r.wrapping_add(x as u8), g.wrapping_add(y as u8), b])
    });
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

fn make_jpeg(r: u8, g: u8, b: u8) -> Vec<u8> {
    let img = RgbImage::from_fn(24, 24, |x, y| {
        image::Rgb([r.wrapping_add(x as u8), g.wrapping_add(y as u8), b])
    });
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Jpeg).unwrap();
    out.into_inner()
}

fn linked_basis(cid: &str) -> AccessBasis {
    AccessBasis::LinkedDevice {
        carrier: Carrier::Direct,
        cid: LinkedDeviceCid::try_from(cid).unwrap(),
        leaf_spki: vec![0x30, 0x00],
    }
}

fn authorize(root: &Path, cid: &str, name: &str) {
    AuthorizationLedger::new(root)
        .add(ClientEntry::new(
            cid,
            name,
            "2026-11-01T00:00:00Z",
            "dev-1",
            ClientRole::Roleless,
        ))
        .unwrap();
}

fn write_journal_config(root: &Path, val: Value) {
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        serde_json::to_vec_pretty(&val).unwrap(),
    )
    .unwrap();
}

fn enable_folder_photos(root: &Path, tz: Option<&str>) {
    let mut cfg = json!({ "folder_photos": { "enabled": true } });
    if let Some(iana) = tz {
        cfg["identity"] = json!({ "timezone": iana });
    }
    write_journal_config(root, cfg);
}

fn pend_restore(root: &Path) {
    let source = solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Byo {
        repository: "repo".into(),
        backend: "s3".into(),
    };
    let snapshot = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    #[cfg(unix)]
    solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore(
        root, &source, snapshot, "/journal",
    )
    .expect("restore obligation");
    #[cfg(windows)]
    {
        use solstone_core_journal_io::whole_journal_restore::WholeJournalRestore;
        let bound = solstone_core_journal_io::JournalRoot::open(root).unwrap();
        let record = WholeJournalRestore {
            settings_lineage: Vec::new(),
            v: 1,
            attempt: 1,
            root: bound.canonical_path().to_string_lossy().into_owned(),
            root_identity: bound.identity().observation_id(),
            source,
            snapshot_id: snapshot.into(),
            subtree: "/journal".into(),
        };
        fs::create_dir_all(root.join("health")).unwrap();
        fs::write(
            root.join("health").join("whole-journal-restore.json"),
            serde_json::to_vec(&record).unwrap(),
        )
        .unwrap();
    }
}

fn build_multipart(envelope: &Value, parts: &[(&str, &[u8])]) -> (String, Vec<u8>) {
    let boundary = "folder-photos-test-boundary";
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"envelope\"\r\n\r\n");
    body.extend_from_slice(serde_json::to_string(envelope).unwrap().as_bytes());
    body.extend_from_slice(b"\r\n");
    for (filename, bytes) in parts {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!(
                "Content-Disposition: form-data; name=\"files\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

async fn send_json_with(
    app: &Router,
    method: Method,
    uri: &str,
    basis: AccessBasis,
    protocol: Option<&str>,
    raw_body: Vec<u8>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(crate::folder_photos::FOLDER_PHOTOS_HEADER, "2");
    if let Some(p) = protocol {
        builder = builder.header(PROTOCOL_HEADER, p);
    }
    if !raw_body.is_empty() {
        builder = builder.header("content-type", "application/json");
    }
    let mut req = builder.body(Body::from(raw_body)).unwrap();
    req.extensions_mut().insert(basis);
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let parsed: Value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }));
    (status, parsed)
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    cid: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let raw = body
        .map(|v| serde_json::to_vec(&v).unwrap())
        .unwrap_or_default();
    send_json_with(app, method, uri, linked_basis(cid), Some("3"), raw).await
}

async fn post_multipart(
    app: &Router,
    cid: &str,
    envelope: &Value,
    parts: &[(&str, &[u8])],
) -> (StatusCode, Value) {
    let (content_type, body) = build_multipart(envelope, parts);
    let mut req = Request::builder()
        .method(Method::POST)
        .uri("/app/devices/ingest")
        .header(PROTOCOL_HEADER, "3")
        .header("content-type", content_type)
        .body(Body::from(body))
        .unwrap();
    req.extensions_mut().insert(linked_basis(cid));
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let parsed: Value = serde_json::from_slice(&raw)
        .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&raw) }));
    (status, parsed)
}

async fn post_folder_activity(
    app: &Router,
    cid: &str,
    day: &str,
    segment: &str,
    folder_meta: Value,
    lines: &[Value],
    companions: &[(&str, &[u8])],
) -> (StatusCode, Value) {
    let mut activity = String::new();
    for line in lines {
        activity.push_str(&serde_json::to_string(line).unwrap());
        activity.push('\n');
    }
    let activity_bytes = activity.into_bytes();
    let activity_name = format!("folder_{}.jsonl", sha256_hex(&activity_bytes));
    let mut file_entries = vec![json!({ "submitted": activity_name })];
    let mut all_parts: Vec<(&str, &[u8])> = vec![(&activity_name, &activity_bytes)];
    for (name, bytes) in companions {
        file_entries.push(json!({ "submitted": name }));
        all_parts.push((name, bytes));
    }
    let envelope = json!({
        "day": day,
        "segment": segment,
        "source": "folder",
        "files": file_entries,
        "meta": { "folder": folder_meta }
    });
    post_multipart(app, cid, &envelope, &all_parts).await
}

fn candidate(id: &str, rel_path: &str, capture_time: CaptureTimeEvidence) -> FolderPhotoCandidate {
    FolderPhotoCandidate {
        candidate_id: id.to_owned(),
        item_id: id.to_owned(),
        relative_path: rel_path.to_owned(),
        media_type: "photo".to_owned(),
        capture_time,
        origin_signal: FolderOriginSignal::TrustedCameraFolder,
        availability: CloudAvailability::LocalAvailable,
        camera_make: Some("Fujifilm".to_owned()),
        camera_model: Some("X100VI".to_owned()),
        file_bytes: Some(123_456),
        file_modified_at: Some("2026-12-07T18:00:00Z".to_owned()),
        revision: Some("rev-1".to_owned()),
        ..FolderPhotoCandidate::default()
    }
}

fn recent_exact_candidate(id: &str, rel_path: &str, utc_iso: &str) -> FolderPhotoCandidate {
    candidate(
        id,
        rel_path,
        CaptureTimeEvidence::ExactInstant {
            instant: utc_iso.to_owned(),
            recorded_offset_seconds: Some(0),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
    )
}

fn app_for(root: &Path, now_ms: i64) -> Router {
    api_router_with_pdf(
        root,
        Arc::new(QuietNotifier),
        Arc::new(move || now_ms),
        Arc::new(crate::folder::SystemFolderPdfReader),
    )
}

fn walk_json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_json_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
            out.push(path);
        }
    }
}

// ---- AC 1 -------------------------------------------------------------------

#[tokio::test]
async fn ac1_folder_photos_routes_gates_boundaries_and_pixel_acks() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    authorize(root, LINUX_CID, "Linux Desktop");
    authorize(root, OTHER_CID, "Other Box");
    let app = app_for(root, DENVER_SPLIT_NOW_MS);

    write_journal_config(root, json!({"folder_photos": {"enabled": false}}));
    // 1. Explicitly disabled: all 8 routes return 404 folder_photos_disabled and create zero dirs/files.
    let disabled_calls = [
        (
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/start",
            Some(json!({"folder_id": "photos-1"})),
        ),
        (
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/batch",
            Some(json!({"folder_id": "photos-1", "batch_index": 0, "candidates": []})),
        ),
        (
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/finish",
            Some(json!({"folder_id": "photos-1"})),
        ),
        (
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/changes",
            Some(json!({"folder_id": "photos-1"})),
        ),
        (
            Method::POST,
            "/app/devices/ingest/folder/photos/status",
            Some(json!({"folder_id": "photos-1"})),
        ),
        (
            Method::POST,
            "/app/devices/ingest/folder/photos/configure",
            Some(json!({"folder_id": "photos-1", "turn_off": true})),
        ),
        (
            Method::GET,
            "/app/devices/ingest/folder/photos/wanted?folder_id=photos-1",
            None,
        ),
        (
            Method::POST,
            "/app/devices/ingest/folder/photos/non-copy",
            Some(
                serde_json::to_value(WantedNonCopyReport {
                    collection: PhotoCollectionRef::Folder {
                        device_cid: LINUX_CID.to_owned(),
                        folder_id: "photos-1".to_owned(),
                    },
                    candidate_id: "c1".to_owned(),
                    submitter_local_id: None,
                    wanted_revision: "wrev-1".to_owned(),
                    status: WantedNonCopyStatus::Unavailable,
                    current_revision: None,
                    detail: None,
                })
                .unwrap(),
            ),
        ),
    ];
    for (method, uri, body) in disabled_calls {
        let (status, json_body) = send_json(&app, method, uri, LINUX_CID, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {json_body}");
        assert_eq!(json_body["reason_code"], "folder_photos_disabled", "{uri}");
    }
    assert!(
        !root.join("config/photos-collections").exists(),
        "disabled routes must create zero collection dirs or lock files"
    );

    // 2. Enable folder_photos; verify GET .../wanted on unconfigured folder creates zero disk state.
    enable_folder_photos(root, Some("America/Denver"));
    let (w_st, w_body) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=photos-unconfigured",
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(w_st, StatusCode::OK, "{w_body}");
    assert_eq!(w_body["wanted"].as_array().unwrap().len(), 0);
    assert!(
        !root.join("config/photos-collections").exists(),
        "GET .../wanted on unconfigured folder must create zero directories or lock files"
    );

    // 3. Auth & protocol gates.
    let (st_local, b_local) = send_json_with(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=photos-1",
        AccessBasis::Localhost,
        Some("3"),
        Vec::new(),
    )
    .await;
    assert_eq!(st_local, StatusCode::FORBIDDEN, "{b_local}");
    assert_eq!(b_local["reason_code"], "linked_device_required");

    let (st_noprot, b_noprot) = send_json_with(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=photos-1",
        linked_basis(LINUX_CID),
        None,
        Vec::new(),
    )
    .await;
    assert_eq!(st_noprot, StatusCode::BAD_REQUEST, "{b_noprot}");
    assert_eq!(b_noprot["reason_code"], "protocol_version_required");

    for bad_ver in ["2", "4"] {
        let (st_ver, _) = send_json_with(
            &app,
            Method::GET,
            "/app/devices/ingest/folder/photos/wanted?folder_id=photos-1",
            linked_basis(LINUX_CID),
            Some(bad_ver),
            Vec::new(),
        )
        .await;
        assert_eq!(st_ver, StatusCode::UPGRADE_REQUIRED, "version {bad_ver}");
    }

    // 4. Body limit boundaries (> 64 KiB -> 413 on /status, /configure, /non-copy).
    let big = vec![b' '; 70 * 1024];
    for uri in [
        "/app/devices/ingest/folder/photos/status",
        "/app/devices/ingest/folder/photos/configure",
        "/app/devices/ingest/folder/photos/non-copy",
    ] {
        let (st, _) = send_json_with(
            &app,
            Method::POST,
            uri,
            linked_basis(LINUX_CID),
            Some("3"),
            big.clone(),
        )
        .await;
        assert_eq!(st, StatusCode::PAYLOAD_TOO_LARGE, "{uri}");
    }

    // 5. Spoofed device_cid on /non-copy -> 403.
    let spoofed_nc = WantedNonCopyReport {
        collection: PhotoCollectionRef::Folder {
            device_cid: OTHER_CID.to_owned(),
            folder_id: "photos-1".to_owned(),
        },
        candidate_id: "c1".to_owned(),
        submitter_local_id: None,
        wanted_revision: "wrev-1".to_owned(),
        status: WantedNonCopyStatus::Unavailable,
        current_revision: None,
        detail: None,
    };
    let (st_spoof, b_spoof) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/non-copy",
        LINUX_CID,
        Some(serde_json::to_value(&spoofed_nc).unwrap()),
    )
    .await;
    assert_eq!(st_spoof, StatusCode::FORBIDDEN, "{b_spoof}");
    assert_eq!(b_spoof["reason_code"], "linked_device_required");

    // 6. Start scan, test >5000 candidates -> 400, wrong scan_id -> 409, mid-scan changes -> 423.
    let (st_start, b_start) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/start",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "scan_id": "scan-a",
            "display_name": "Camera Roll",
            "device_name": "Linux Desktop",
            "device_kind": "linux",
            "access_state": "authorized",
            "total_items": 2,
        })),
    )
    .await;
    assert_eq!(st_start, StatusCode::OK, "{b_start}");

    let too_many: Vec<FolderPhotoCandidate> = (0..5_001)
        .map(|i| {
            recent_exact_candidate(
                &format!("id-{i}"),
                &format!("p/{i}.jpg"),
                "2026-12-01T12:00:00Z",
            )
        })
        .collect();
    let (st_5001, b_5001) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/batch",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "scan_id": "scan-a",
            "batch_index": 0,
            "candidates": too_many,
        })),
    )
    .await;
    assert_eq!(st_5001, StatusCode::BAD_REQUEST, "{b_5001}");
    assert_eq!(b_5001["reason_code"], "invalid_request");

    let (st_wrong_scan, b_wrong_scan) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/batch",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "scan_id": "scan-stale",
            "batch_index": 0,
            "candidates": [],
        })),
    )
    .await;
    assert_eq!(st_wrong_scan, StatusCode::CONFLICT, "{b_wrong_scan}");
    assert_eq!(b_wrong_scan["reason_code"], "photos_scan_restart");

    let (st_busy, b_busy) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/changes",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "added_or_updated": [],
            "removed_ids": [],
        })),
    )
    .await;
    assert_eq!(st_busy, StatusCode::LOCKED, "{b_busy}");
    assert_eq!(b_busy["reason_code"], "photos_scan_busy");

    // 7. Complete batch + finish, test complete_listing=false with removed_ids -> 400,
    //    test /status and bare PhotoCollectionStatus on /configure.
    let cand1 = recent_exact_candidate("photo-1", "2026/a.jpg", "2026-12-01T12:00:00Z");
    let cand2 = recent_exact_candidate("photo-2", "2026/b.jpg", "2026-12-02T12:00:00Z");
    let (st_b, b_b) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/batch",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "scan_id": "scan-a",
            "batch_index": 0,
            "candidates": [cand1, cand2],
            "items_checked": 2,
        })),
    )
    .await;
    assert_eq!(st_b, StatusCode::OK, "{b_b}");
    assert_eq!(b_b["accepted"], 2);

    let (st_fin, b_fin) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/finish",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "scan_id": "scan-a",
            "items_checked": 2,
            "access_state": "authorized",
        })),
    )
    .await;
    assert_eq!(st_fin, StatusCode::OK, "{b_fin}");

    let (st_partial, b_partial) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/changes",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "added_or_updated": [],
            "removed_ids": ["photo-2"],
            "complete_listing": false,
        })),
    )
    .await;
    assert_eq!(st_partial, StatusCode::BAD_REQUEST, "{b_partial}");
    assert_eq!(b_partial["reason_code"], "invalid_request");

    let (st_stat, b_stat) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/status",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "access_state": "authorized",
            "waiting_count": 0,
        })),
    )
    .await;
    assert_eq!(st_stat, StatusCode::OK, "{b_stat}");
    assert_eq!(b_stat["ok"], true);

    // /configure MUST return bare PhotoCollectionStatus (no outer wrapper).
    let (st_cfg, b_cfg) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": "photos-1",
            "interpretation": "personal_photo_collection",
            "range": "all",
        })),
    )
    .await;
    assert_eq!(st_cfg, StatusCode::OK, "{b_cfg}");
    let parsed_cfg: PhotoCollectionStatus = serde_json::from_value(b_cfg.clone())
        .expect("configure must return bare PhotoCollectionStatus");
    parsed_cfg.validate().unwrap();
    assert_eq!(parsed_cfg.contract_version, 1);

    let (st_w, b_w) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=photos-1&limit=10",
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(st_w, StatusCode::OK, "{b_w}");
    let wanted_items = b_w["wanted"].as_array().unwrap();
    assert_eq!(wanted_items.len(), 2);
    let wrev_1 = wanted_items
        .iter()
        .find(|w| w["candidate_id"] == "photo-1")
        .unwrap()["wanted_revision"]
        .as_str()
        .unwrap()
        .to_owned();
    let wrev_2 = wanted_items
        .iter()
        .find(|w| w["candidate_id"] == "photo-2")
        .unwrap()["wanted_revision"]
        .as_str()
        .unwrap()
        .to_owned();

    // 8. Scoped POST /app/devices/ingest (source: "photos") PixelReceiptAck across all 4 classes:
    let col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "photos-1".to_owned(),
    };
    let scoped_env = |asset: &str, wrev: Option<&str>, col_ref: &PhotoCollectionRef| {
        let mut photo = json!({
            "v": 1,
            "asset_id": asset,
            "collection": col_ref,
            "delivery_mode": "preview_512",
            "rendition_kind": "preview",
        });
        if let Some(w) = wrev {
            photo["wanted_revision"] = json!(w);
        }
        json!({
            "source": "photos",
            "day": "20200101",
            "segment": "000000_1",
            "files": [{"submitted": "library_photo.jpg"}],
            "meta": { "photo": photo },
        })
    };

    // Missing wanted_revision -> 400 envelope_invalid.
    let (st_missing_wrev, b_missing_wrev) = post_multipart(
        &app,
        LINUX_CID,
        &scoped_env("photo-1", None, &col),
        &[("library_photo.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_missing_wrev, StatusCode::BAD_REQUEST, "{b_missing_wrev}");
    assert_eq!(b_missing_wrev["reason_code"], "envelope_invalid");

    // (a) Delivered -> 200 OK + validated PixelReceiptAck(Delivered).
    let (st_ok, b_ok) = post_multipart(
        &app,
        LINUX_CID,
        &scoped_env("photo-1", Some(&wrev_1), &col),
        &[("library_photo.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_ok, StatusCode::OK, "{b_ok}");
    let ack_ok: PixelReceiptAck =
        serde_json::from_value(b_ok["pixel_receipt_ack"].clone()).unwrap();
    ack_ok.validate().unwrap();
    assert_eq!(ack_ok.ack_kind, PIXEL_RECEIPT_ACK_KIND);
    assert_eq!(ack_ok.client_class, PixelReceiptClientClass::Delivered);

    // (b) Stale wanted_revision -> 409 photo_not_wanted + NotWanted.
    let (st_stale, b_stale) = post_multipart(
        &app,
        LINUX_CID,
        &scoped_env("photo-2", Some("wrev-stale-999"), &col),
        &[("library_photo.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_stale, StatusCode::CONFLICT, "{b_stale}");
    assert_eq!(b_stale["reason_code"], "photo_not_wanted");
    let ack_nw: PixelReceiptAck =
        serde_json::from_value(b_stale["pixel_receipt_ack"].clone()).unwrap();
    ack_nw.validate().unwrap();
    assert_eq!(ack_nw.client_class, PixelReceiptClientClass::NotWanted);

    // (c) Attention -> spoofed collection.device_cid -> 403 + Attention, and invalid bytes -> 400 + Attention.
    let spoof_col = PhotoCollectionRef::Folder {
        device_cid: OTHER_CID.to_owned(),
        folder_id: "photos-1".to_owned(),
    };
    let (st_att_cid, b_att_cid) = post_multipart(
        &app,
        LINUX_CID,
        &scoped_env("photo-2", Some(&wrev_2), &spoof_col),
        &[("library_photo.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_att_cid, StatusCode::FORBIDDEN, "{b_att_cid}");
    let ack_att: PixelReceiptAck =
        serde_json::from_value(b_att_cid["pixel_receipt_ack"].clone()).unwrap();
    ack_att.validate().unwrap();
    assert_eq!(ack_att.client_class, PixelReceiptClientClass::Attention);

    let (st_att_bad, b_att_bad) = post_multipart(
        &app,
        LINUX_CID,
        &scoped_env("photo-2", Some(&wrev_2), &col),
        &[("library_photo.jpg", b"not-a-jpeg")],
    )
    .await;
    assert_eq!(st_att_bad, StatusCode::BAD_REQUEST, "{b_att_bad}");
    let ack_bad: PixelReceiptAck =
        serde_json::from_value(b_att_bad["pixel_receipt_ack"].clone()).unwrap();
    ack_bad.validate().unwrap();
    assert_eq!(ack_bad.client_class, PixelReceiptClientClass::Attention);

    // (d) Hold -> 409 restore_pending for scoped upload, AND zero pixel_receipt_ack for legacy omitted collection.
    let restoring_dir = tempfile::tempdir().unwrap();
    let rroot = restoring_dir.path();
    authorize(rroot, LINUX_CID, "Linux Desktop");
    enable_folder_photos(rroot, Some("America/Denver"));
    pend_restore(rroot);
    let rapp = app_for(rroot, DENVER_SPLIT_NOW_MS);
    let (st_hold, b_hold) = post_multipart(
        &rapp,
        LINUX_CID,
        &scoped_env("photo-2", Some(&wrev_2), &col),
        &[("library_photo.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_hold, StatusCode::CONFLICT, "{b_hold}");
    assert_eq!(b_hold["reason_code"], "journal_write_failed");
    let ack_hold: PixelReceiptAck =
        serde_json::from_value(b_hold["pixel_receipt_ack"].clone()).unwrap();
    ack_hold.validate().unwrap();
    assert_eq!(ack_hold.client_class, PixelReceiptClientClass::Hold);

    let legacy_env = json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "library_photo.jpg"}],
        "meta": { "photo": { "v": 1, "asset_id": "legacy-own" } },
    });
    let (st_leg_restore, b_leg_restore) = post_multipart(
        &rapp,
        LINUX_CID,
        &legacy_env,
        &[("library_photo.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_leg_restore, StatusCode::CONFLICT, "{b_leg_restore}");
    assert!(
        b_leg_restore.get("pixel_receipt_ack").is_none(),
        "legacy omitted-collection restore_pending must emit zero pixel_receipt_ack"
    );

    // 9. turn_off -> scan/start(activate=false) -> 400; corrupt state.json -> 500 without wiping file.
    let (st_off, b_off) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({ "folder_id": "photos-1", "turn_off": true })),
    )
    .await;
    assert_eq!(st_off, StatusCode::OK, "{b_off}");

    let (st_act_false, b_act_false) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/start",
        LINUX_CID,
        Some(json!({ "folder_id": "photos-1", "activate": false })),
    )
    .await;
    assert_eq!(st_act_false, StatusCode::BAD_REQUEST, "{b_act_false}");
    assert_eq!(b_act_false["reason_code"], "invalid_request");

    let col_dir = collection_root(root, &col);
    fs::create_dir_all(&col_dir).unwrap();
    let corrupt_bytes = b"{not valid json".to_vec();
    let state_path = col_dir.join("state.json");
    fs::write(&state_path, &corrupt_bytes).unwrap();
    let (st_corrupt, b_corrupt) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/status",
        LINUX_CID,
        Some(json!({ "folder_id": "photos-1", "access_state": "authorized" })),
    )
    .await;
    assert_eq!(st_corrupt, StatusCode::INTERNAL_SERVER_ERROR, "{b_corrupt}");
    assert_eq!(
        fs::read(&state_path).unwrap(),
        corrupt_bytes,
        "corrupt state.json must not be reset or overwritten"
    );
}

// ---- AC 2 -------------------------------------------------------------------

enum SpyMode {
    Forward(Arc<dyn PhotoReceiptStore + Send + Sync>),
    Unavailable,
    OwnerSuppressed(PhotoReceiptRecord),
    AlreadyLive(PhotoReceiptRecord),
}

struct SpyReceiptStore {
    mode: Mutex<SpyMode>,
    lookups: Mutex<Vec<PhotoReceiptLookup>>,
    records: Mutex<Vec<PhotoReceiptRequest>>,
}

impl SpyReceiptStore {
    fn forwarding(inner: Arc<dyn PhotoReceiptStore + Send + Sync>) -> Arc<Self> {
        Arc::new(Self {
            mode: Mutex::new(SpyMode::Forward(inner)),
            lookups: Mutex::new(Vec::new()),
            records: Mutex::new(Vec::new()),
        })
    }

    fn set_mode(&self, mode: SpyMode) {
        *self.mode.lock().unwrap() = mode;
    }
}

impl PhotoReceiptStore for SpyReceiptStore {
    fn lookup_photo_receipt(
        &self,
        lookup: &PhotoReceiptLookup,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<PhotoReceiptMatch, PhotoReceiptError> {
        self.lookups.lock().unwrap().push(lookup.clone());
        match &*self.mode.lock().unwrap() {
            SpyMode::Forward(inner) => inner.lookup_photo_receipt(lookup, pending_suppresses),
            SpyMode::Unavailable => Err(PhotoReceiptError::LedgerUnavailable(
                "injected outage".into(),
            )),
            SpyMode::OwnerSuppressed(rec) => Ok(PhotoReceiptMatch::OwnerSuppressed {
                match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                record: rec.clone(),
            }),
            SpyMode::AlreadyLive(rec) => Ok(PhotoReceiptMatch::Live {
                match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                record: rec.clone(),
            }),
        }
    }

    fn record_photo_receipt(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<PhotoReceiptOutcome, PhotoReceiptError> {
        self.records.lock().unwrap().push(request.clone());
        match &*self.mode.lock().unwrap() {
            SpyMode::Forward(inner) => inner.record_photo_receipt(request, pending_suppresses),
            SpyMode::Unavailable => Err(PhotoReceiptError::LedgerUnavailable(
                "injected outage".into(),
            )),
            SpyMode::OwnerSuppressed(rec) => Ok(PhotoReceiptOutcome::SuppressedByOwner {
                match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                record: rec.clone(),
            }),
            SpyMode::AlreadyLive(rec) => Ok(PhotoReceiptOutcome::LinkedExisting {
                match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                record: rec.clone(),
            }),
        }
    }

    fn link_existing_live_receipt(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<Option<PhotoReceiptOutcome>, PhotoReceiptError> {
        match &*self.mode.lock().unwrap() {
            SpyMode::Forward(inner) => {
                inner.link_existing_live_receipt(request, pending_suppresses)
            }
            SpyMode::Unavailable => Err(PhotoReceiptError::LedgerUnavailable(
                "injected outage".into(),
            )),
            SpyMode::OwnerSuppressed(rec) => Ok(Some(PhotoReceiptOutcome::SuppressedByOwner {
                match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                record: rec.clone(),
            })),
            SpyMode::AlreadyLive(rec) => Ok(Some(PhotoReceiptOutcome::LinkedExisting {
                match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                record: rec.clone(),
            })),
        }
    }

    fn attach_photo_alias(
        &self,
        existing: &ReceiptAliasKey,
        new_alias: &ReceiptAliasKey,
    ) -> Result<bool, PhotoReceiptError> {
        match &*self.mode.lock().unwrap() {
            SpyMode::Forward(inner) => inner.attach_photo_alias(existing, new_alias),
            SpyMode::Unavailable => Err(PhotoReceiptError::LedgerUnavailable(
                "injected outage".into(),
            )),
            SpyMode::OwnerSuppressed(_) | SpyMode::AlreadyLive(_) => Ok(true),
        }
    }

    fn attach_source_ref(
        &self,
        existing: &ReceiptAliasKey,
        source_ref: &solstone_core_segment::photo_receipt::PhotoSourceRef,
    ) -> Result<bool, PhotoReceiptError> {
        match &*self.mode.lock().unwrap() {
            SpyMode::Forward(inner) => inner.attach_source_ref(existing, source_ref),
            SpyMode::Unavailable => Err(PhotoReceiptError::LedgerUnavailable(
                "injected outage".into(),
            )),
            SpyMode::OwnerSuppressed(_) | SpyMode::AlreadyLive(_) => Ok(true),
        }
    }

    fn mark_owner_suppressed(
        &self,
        target: &PhotoSuppressionTarget,
    ) -> Result<usize, PhotoReceiptError> {
        match &*self.mode.lock().unwrap() {
            SpyMode::Forward(inner) => inner.mark_owner_suppressed(target),
            SpyMode::Unavailable => Err(PhotoReceiptError::LedgerUnavailable(
                "injected outage".into(),
            )),
            SpyMode::OwnerSuppressed(_) | SpyMode::AlreadyLive(_) => Ok(1),
        }
    }
}

#[tokio::test]
async fn ac2_folder_ingest_calls_receipt_store_key_consistency_fail_closed_and_privacy() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    authorize(root, LINUX_CID, "Linux Desktop");
    enable_folder_photos(root, Some("America/Denver"));

    let real_store = default_photo_receipt_store(root);
    let spy = SpyReceiptStore::forwarding(real_store.clone());
    let _public_router = api_router_with_receipts(root, spy.clone());
    let app = api_router_with_pdf_and_receipts(
        root,
        Arc::new(QuietNotifier),
        Arc::new(|| DENVER_SPLIT_NOW_MS),
        Arc::new(crate::folder::SystemFolderPdfReader),
        spy.clone(),
    );

    // Seed a tracked folder candidate whose item_id ("inode-99") differs from relative_path.
    let tracked = FolderPhotoCandidate {
        candidate_id: "inode-99".to_owned(),
        item_id: "inode-99".to_owned(),
        relative_path: "trips/beach.jpg".to_owned(),
        ..recent_exact_candidate("inode-99", "trips/beach.jpg", "2026-12-01T12:00:00Z")
    };
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/start",
        LINUX_CID,
        Some(json!({ "folder_id": "cam-1", "scan_id": "s1", "total_items": 1 })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/batch",
        LINUX_CID,
        Some(json!({ "folder_id": "cam-1", "scan_id": "s1", "batch_index": 0, "candidates": [tracked] })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/finish",
        LINUX_CID,
        Some(json!({ "folder_id": "cam-1", "scan_id": "s1", "items_checked": 1 })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Inline TriageKind::Photos upload via source: "folder" calls lookup + record with exact FolderItem key.
    let img1 = make_jpeg(10, 80, 190);
    let img1_sha = sha256_hex(&img1);
    let folder_meta = json!({
        "v": 1,
        "id": "cam-1",
        "name": "Camera",
        "kinds": ["photos"],
    });
    let (st1, b1) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "100000_300",
        folder_meta.clone(),
        &[json!({
            "v": 1,
            "event": "added",
            "path": "trips/beach.jpg",
            "at": "2026-12-07T10:00:10-07:00",
            "observed_at": "2026-12-07T10:00:11-07:00",
            "content_hash": img1_sha,
            "part": "p_01.jpg",
            "kind_hint": "photos",
        })],
        &[("p_01.jpg", &img1)],
    )
    .await;
    assert_eq!(st1, StatusCode::OK, "{b1}");

    let expected_alias = ReceiptAliasKey::FolderItem {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "cam-1".to_owned(),
        item_id: "inode-99".to_owned(),
    };
    {
        let lookups = spy.lookups.lock().unwrap();
        let photo_lookup = lookups
            .iter()
            .find(|l| {
                l.original_digest
                    .as_ref()
                    .is_some_and(|d| d.sha256 == img1_sha)
            })
            .expect("inline folder photo must call lookup_photo_receipt");
        assert!(
            photo_lookup.aliases.contains(&expected_alias),
            "lookup alias must match collections.rs FolderItem key: {:?}",
            photo_lookup.aliases
        );
        assert_eq!(
            photo_lookup.original_digest.as_ref().unwrap().trust,
            OriginalDigestTrust::JournalVerifiedOriginal
        );
    }
    {
        let records = spy.records.lock().unwrap();
        let rec_req = records
            .iter()
            .find(|r| r.digests.verified_original_sha256() == Some(img1_sha.as_str()))
            .expect("inline folder photo must call record_photo_receipt");
        assert_eq!(rec_req.source_ref.alias, expected_alias);
        let link = rec_req
            .source_ref
            .folder_event
            .as_ref()
            .expect("record must carry FolderEventLink");
        assert_eq!(link.relative_path, "trips/beach.jpg");
        assert_eq!(link.event_day, "20261207");
        assert_eq!(link.event_segment, "100000_300");
    }

    // Privacy invariant: zero raw relative_path or original_filename under config/photos/received/**/*.json.
    let mut receipt_files = Vec::new();
    walk_json_files(&root.join("config/photos/received"), &mut receipt_files);
    assert!(
        !receipt_files.is_empty(),
        "expected persisted receipt files"
    );
    for path in &receipt_files {
        let text = fs::read_to_string(path).unwrap();
        assert!(
            !text.contains("trips/beach.jpg") && !text.contains("beach.jpg"),
            "receipt {} leaked raw path/filename: {text}",
            path.display()
        );
    }

    // OwnerSuppressed -> skip writing pixel file, STILL land copy-day folder activity event.
    let dummy_rec = PhotoReceiptRecord {
        schema: PHOTO_RECEIPT_SCHEMA_V2,
        day: "20261101".to_owned(),
        stream: "photos".to_owned(),
        segment: "120000_0".to_owned(),
        received_at: "2026-11-01T12:00:00Z".to_owned(),
        receipt_id: Some("rcpt-existing".to_owned()),
        source_sha256: None,
        source_bytes: None,
        owner_suppressed: true,
        collection_hash: None,
        rendition: None,
        digests: None,
        source_refs: Vec::new(),
    };
    spy.set_mode(SpyMode::OwnerSuppressed(dummy_rec.clone()));
    let img_sup = make_jpeg(40, 20, 200);
    let img_sup_sha = sha256_hex(&img_sup);
    let (st_sup, b_sup) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "100500_300",
        folder_meta.clone(),
        &[json!({
            "v": 1,
            "event": "added",
            "path": "trips/suppressed.jpg",
            "at": "2026-12-07T10:05:10-07:00",
            "observed_at": "2026-12-07T10:05:11-07:00",
            "content_hash": img_sup_sha,
            "part": "p_sup.jpg",
            "kind_hint": "photos",
        })],
        &[("p_sup.jpg", &img_sup)],
    )
    .await;
    assert_eq!(st_sup, StatusCode::OK, "{b_sup}");
    let sup_files = b_sup["files"].as_array().unwrap();
    assert!(
        !sup_files
            .iter()
            .any(|f| f.as_str().is_some_and(|s| s.starts_with("photo_"))),
        "OwnerSuppressed must skip pixel file write: {sup_files:?}"
    );

    // AlreadyLive -> skip duplicate pixel file, STILL land copy-day folder activity event.
    let mut live_rec = dummy_rec;
    live_rec.owner_suppressed = false;
    spy.set_mode(SpyMode::AlreadyLive(live_rec));
    let img_live = make_jpeg(90, 90, 20);
    let img_live_sha = sha256_hex(&img_live);
    let (st_live, b_live) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "101000_300",
        folder_meta.clone(),
        &[json!({
            "v": 1,
            "event": "added",
            "path": "trips/live.jpg",
            "at": "2026-12-07T10:10:10-07:00",
            "observed_at": "2026-12-07T10:10:11-07:00",
            "content_hash": img_live_sha,
            "part": "p_live.jpg",
            "kind_hint": "photos",
        })],
        &[("p_live.jpg", &img_live)],
    )
    .await;
    assert_eq!(st_live, StatusCode::OK, "{b_live}");
    let live_files = b_live["files"].as_array().unwrap();
    assert!(
        !live_files
            .iter()
            .any(|f| f.as_str().is_some_and(|s| s.starts_with("photo_"))),
        "Live receipt match must skip duplicate pixel file write: {live_files:?}"
    );

    // LedgerUnavailable -> fail-closed 503 retryable, zero files written to segment.
    spy.set_mode(SpyMode::Unavailable);
    let img_unavail = make_jpeg(200, 10, 10);
    let img_unavail_sha = sha256_hex(&img_unavail);
    let (st_unavail, b_unavail) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "101500_300",
        folder_meta.clone(),
        &[json!({
            "v": 1,
            "event": "added",
            "path": "trips/outage.jpg",
            "at": "2026-12-07T10:15:10-07:00",
            "observed_at": "2026-12-07T10:15:11-07:00",
            "content_hash": img_unavail_sha,
            "part": "p_unavail.jpg",
            "kind_hint": "photos",
        })],
        &[("p_unavail.jpg", &img_unavail)],
    )
    .await;
    assert_eq!(st_unavail, StatusCode::SERVICE_UNAVAILABLE, "{b_unavail}");
    assert_eq!(b_unavail["status"], "retryable", "{b_unavail}");
    assert_eq!(b_unavail["reason_code"], "journal_read_failed");
    assert!(
        !root
            .join("chronicle/20261207")
            .read_dir()
            .unwrap()
            .flatten()
            .any(|e| { e.path().join("101500_300").exists() }),
        "503 LedgerUnavailable must write zero segment files"
    );

    // Corrupt collection scan batch during resolve_folder_item_id -> fail-closed 503 (never fallback to line.path).
    spy.set_mode(SpyMode::Forward(real_store));
    let col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "cam-1".to_owned(),
    };
    fs::write(
        collection_root(root, &col).join("scan/batch-000000.json"),
        b"{corrupt batch",
    )
    .unwrap();
    let img_corrupt = make_jpeg(5, 220, 5);
    let img_corrupt_sha = sha256_hex(&img_corrupt);
    let (st_cor, b_cor) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "102000_300",
        folder_meta,
        &[json!({
            "v": 1,
            "event": "added",
            "path": "trips/beach.jpg",
            "at": "2026-12-07T10:20:10-07:00",
            "observed_at": "2026-12-07T10:20:11-07:00",
            "content_hash": img_corrupt_sha,
            "part": "p_cor.jpg",
            "kind_hint": "photos",
        })],
        &[("p_cor.jpg", &img_corrupt)],
    )
    .await;
    assert_eq!(st_cor, StatusCode::SERVICE_UNAVAILABLE, "{b_cor}");
    assert_eq!(b_cor["reason_code"], "journal_read_failed");
}

// ---- AC 3 -------------------------------------------------------------------

#[tokio::test]
async fn ac3_separate_metadata_ack_preserves_pending_pixels_and_stale_non_copy_safe() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    authorize(root, LINUX_CID, "Linux Desktop");
    enable_folder_photos(root, Some("America/Denver"));
    let app = app_for(root, DENVER_SPLIT_NOW_MS);

    let col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "photos-ack".to_owned(),
    };
    let c1 = recent_exact_candidate("p1", "a/one.jpg", "2026-12-01T12:00:00Z");
    let c2 = recent_exact_candidate("p2", "a/two.jpg", "2026-12-02T12:00:00Z");

    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/start",
            LINUX_CID,
            Some(json!({ "folder_id": "photos-ack", "scan_id": "s1", "total_items": 2 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/batch",
            LINUX_CID,
            Some(json!({ "folder_id": "photos-ack", "scan_id": "s1", "batch_index": 0, "candidates": [c1, c2] })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/finish",
            LINUX_CID,
            Some(json!({ "folder_id": "photos-ack", "scan_id": "s1", "items_checked": 2 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/configure",
            LINUX_CID,
            Some(json!({
                "folder_id": "photos-ack",
                "interpretation": "personal_photo_collection",
                "range": "all",
            })),
        )
        .await
        .0,
        StatusCode::OK
    );

    // Lease both, then deliver p1 so wanted/state.json holds BOTH Received (p1) AND Leased (p2).
    let (st_w, b_w) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=photos-ack&limit=10",
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(st_w, StatusCode::OK, "{b_w}");
    let wrev_1 = b_w["wanted"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["candidate_id"] == "p1")
        .unwrap()["wanted_revision"]
        .as_str()
        .unwrap()
        .to_owned();
    let p1_env = json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "library_photo.jpg"}],
        "meta": { "photo": {
            "v": 1,
            "asset_id": "p1",
            "collection": col,
            "wanted_revision": wrev_1,
            "delivery_mode": "preview_512",
            "rendition_kind": "preview",
        } },
    });
    assert_eq!(
        post_multipart(&app, LINUX_CID, &p1_env, &[("library_photo.jpg", JPEG)])
            .await
            .0,
        StatusCode::OK
    );

    let wanted_path = collection_root(root, &col).join("wanted/state.json");
    let before_wanted = fs::read(&wanted_path).unwrap();

    // Send 200 ok AND exact replay (200 duplicate) on source: "folder".
    let folder_meta = json!({
        "v": 1,
        "id": "photos-ack",
        "name": "Photos Ack",
        "kinds": ["photos"],
    });
    let lines = [json!({
        "v": 1,
        "event": "added",
        "path": "a/two.jpg",
        "at": "2026-12-07T11:00:10-07:00",
        "observed_at": "2026-12-07T11:00:11-07:00",
    })];
    let (st_ok, b_ok) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "110000_300",
        folder_meta.clone(),
        &lines,
        &[],
    )
    .await;
    assert_eq!(st_ok, StatusCode::OK, "{b_ok}");
    assert_eq!(b_ok["status"], "ok");
    let ack_ok: MetadataAck = serde_json::from_value(b_ok["metadata_ack"].clone()).unwrap();
    ack_ok.validate().unwrap();
    assert_eq!(ack_ok.ack_kind, METADATA_ACK_KIND);
    assert!(!ack_ok.releases_pending_pixels);
    assert!(ack_ok.pending_pixels_remaining > 0);
    let bound_stream = ack_ok.segment.stream.clone();
    assert_ne!(bound_stream, "folder");

    let (st_dup, b_dup) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "110000_300",
        folder_meta.clone(),
        &lines,
        &[],
    )
    .await;
    assert_eq!(st_dup, StatusCode::OK, "{b_dup}");
    assert_eq!(b_dup["status"], "duplicate");
    let ack_dup: MetadataAck = serde_json::from_value(b_dup["metadata_ack"].clone()).unwrap();
    ack_dup.validate().unwrap();
    assert_eq!(ack_dup.ack_kind, METADATA_ACK_KIND);
    assert!(!ack_dup.releases_pending_pixels);
    assert!(ack_dup.pending_pixels_remaining > 0);
    assert_eq!(
        ack_dup.segment.stream, bound_stream,
        "200 duplicate metadata_ack must report the folder's actual bound stream"
    );

    assert_eq!(
        fs::read(&wanted_path).unwrap(),
        before_wanted,
        "source: folder uploads must leave wanted/state.json byte-identical"
    );

    let delta = collection_root(root, &col).join("folder-delta.json");
    for (i, unknown) in [Some(&delta), Some(&wanted_path), None]
        .into_iter()
        .enumerate()
    {
        if let Some(path) = unknown {
            fs::write(path, b"broken").unwrap();
        }
        let mut events = lines.clone();
        events[0]["path"] = format!("another-{i}.jpg").into();
        for status in ["ok", "duplicate"] {
            let (code, body) = post_folder_activity(
                &app,
                LINUX_CID,
                "20261207",
                "110000_300",
                folder_meta.clone(),
                if unknown == Some(&delta) && status == "duplicate" {
                    &lines
                } else {
                    &events
                },
                &[],
            )
            .await;
            if unknown == Some(&delta) && status == "ok" {
                // A damaged delta prevents the linkage write itself. Keep
                // this failure distinct from an unavailable count.
                assert_eq!(code, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
                assert_eq!(body["reason_code"], "journal_write_failed");
                assert!(body.get("metadata_ack").is_none());
                continue;
            }
            assert_eq!(code, StatusCode::OK, "{body}");
            assert_eq!(body["status"], status);
            if unknown.is_some() {
                assert!(body.get("metadata_ack").is_none(), "{body}");
            } else {
                let ack: MetadataAck =
                    serde_json::from_value(body["metadata_ack"].clone()).unwrap();
                ack.validate().unwrap();
                assert_eq!(
                    ack.pending_pixels_remaining,
                    ack_ok.pending_pixels_remaining
                );
                assert!(!ack.releases_pending_pixels);
            }
        }
        if delta.exists() {
            fs::remove_file(&delta).unwrap();
        }
        fs::write(&wanted_path, &before_wanted).unwrap();
    }
    let decisions = collection_root(root, &col).join("selection/decisions.json");
    let before = fs::read(&decisions).unwrap();
    fs::remove_file(&decisions).unwrap();
    let mut added = lines.clone();
    added[0]["path"] = "new.jpg".into();
    for status in ["ok", "duplicate"] {
        let (code, body) = post_folder_activity(
            &app,
            LINUX_CID,
            "20261207",
            "110000_300",
            folder_meta.clone(),
            &added,
            &[],
        )
        .await;
        assert_eq!(code, StatusCode::OK, "{body}");
        assert_eq!(body["status"], status);
        assert!(body.get("metadata_ack").is_none(), "{body}");
    }
    fs::write(&decisions, before).unwrap();
    let mut empty = folder_meta.clone();
    empty["id"] = "empty-ack".into();
    for status in ["ok", "duplicate"] {
        let (code, body) = post_folder_activity(
            &app,
            LINUX_CID,
            "20261207",
            "110000_300",
            empty.clone(),
            &lines,
            &[],
        )
        .await;
        assert_eq!(code, StatusCode::OK, "{body}");
        assert_eq!(body["status"], status);
        let ack: MetadataAck = serde_json::from_value(body["metadata_ack"].clone()).unwrap();
        ack.validate().unwrap();
        assert_eq!(ack.pending_pixels_remaining, 0);
        assert!(!ack.releases_pending_pixels);
    }
    // Falsification: stale wanted_revision on POST .../non-copy -> "deferred", wanted/state.json untouched.
    let stale_report = WantedNonCopyReport {
        collection: col.clone(),
        candidate_id: "p2".to_owned(),
        submitter_local_id: None,
        wanted_revision: "wrev-obsolete-000".to_owned(),
        status: WantedNonCopyStatus::Unavailable,
        current_revision: None,
        detail: Some("offline".to_owned()),
    };
    let (st_nc, b_nc) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/non-copy",
        LINUX_CID,
        Some(serde_json::to_value(&stale_report).unwrap()),
    )
    .await;
    assert_eq!(st_nc, StatusCode::OK, "{b_nc}");
    assert_eq!(b_nc["status"], "deferred");
    assert_eq!(
        fs::read(&wanted_path).unwrap(),
        before_wanted,
        "stale non-copy report must leave newer leases and Received entries byte-identical"
    );
}

// ---- AC 6 -------------------------------------------------------------------

#[tokio::test]
async fn ac6_two_clocks_folder_event_linkage_capture_day_placement_and_undated_review() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    authorize(root, LINUX_CID, "Linux Desktop");
    enable_folder_photos(root, Some("America/Denver"));
    let app = app_for(root, DENVER_SPLIT_NOW_MS);

    let col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "two-clocks".to_owned(),
    };
    let folder_meta = json!({
        "v": 1,
        "id": "two-clocks",
        "name": "Two Clocks",
        "kinds": ["photos"],
    });

    // Seed 6 candidates covering:
    // - order_a: folder BEFORE photos (ExactInstant with -07:00 where UTC is next day 2026-12-02, local is 2026-12-01)
    // - order_b: photos BEFORE folder + renamed + removed (LocalWallTime + GPS near Denver -> ResolvedFromLocation)
    // - local_sec / local_min / local_day: LocalWithoutOffset at Second, Minute, Day precision
    // - undated: CaptureTimeEvidence::Missing -> explicitly overridden with keep_candidate_ids
    let c_order_a = candidate(
        "order-a",
        "trips/sunset.jpg",
        CaptureTimeEvidence::ExactInstant {
            instant: "2026-12-02T03:30:00Z".to_owned(),
            recorded_offset_seconds: Some(-25_200),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
    );
    let mut c_order_b = candidate(
        "order-b",
        "trips/peaks.jpg",
        CaptureTimeEvidence::LocalWallTime {
            local: "2026-12-03T15:45:10".to_owned(),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
    );
    c_order_b.location = Some(CandidateLocation {
        latitude: 39.7392,
        longitude: -104.9903,
        horizontal_accuracy_m: Some(10.0),
        altitude: None,
    });
    let c_local_sec = candidate(
        "local-sec",
        "trips/sec.jpg",
        CaptureTimeEvidence::LocalWallTime {
            local: "2026-12-04T09:12:34".to_owned(),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
    );
    let c_local_min = candidate(
        "local-min",
        "trips/min.jpg",
        CaptureTimeEvidence::LocalWallTime {
            local: "2026-12-05T14:20".to_owned(),
            precision: CaptureTimePrecision::Minute,
            provenance: CaptureTimeProvenance::EmbeddedXmp,
        },
    );
    let c_local_day = candidate(
        "local-day",
        "trips/day.jpg",
        CaptureTimeEvidence::LocalWallTime {
            local: "2026-12-06".to_owned(),
            precision: CaptureTimePrecision::Day,
            provenance: CaptureTimeProvenance::EmbeddedXmp,
        },
    );
    let c_undated = candidate("undated-1", "trips/scan.jpg", CaptureTimeEvidence::Missing);

    // Order A: copy-day source: "folder" arrives BEFORE scan/photos upload.
    let (st_fa, b_fa) = post_folder_activity(
        &app,
        LINUX_CID,
        "20261207",
        "090000_300",
        folder_meta.clone(),
        &[json!({
            "v": 1,
            "event": "added",
            "path": "trips/sunset.jpg",
            "at": "2026-12-07T09:00:10-07:00",
            "observed_at": "2026-12-07T09:00:11-07:00",
        })],
        &[],
    )
    .await;
    assert_eq!(st_fa, StatusCode::OK, "{b_fa}");

    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/start",
            LINUX_CID,
            Some(json!({ "folder_id": "two-clocks", "scan_id": "s1", "total_items": 6 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/batch",
            LINUX_CID,
            Some(json!({
                "folder_id": "two-clocks",
                "scan_id": "s1",
                "batch_index": 0,
                "candidates": [c_order_a, c_order_b, c_local_sec, c_local_min, c_local_day, c_undated],
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/finish",
            LINUX_CID,
            Some(json!({ "folder_id": "two-clocks", "scan_id": "s1", "items_checked": 6 })),
        )
        .await
        .0,
        StatusCode::OK
    );

    // Anchor the 30 days to DENVER_SPLIT_NOW_MS. The "30d" preset uses the system clock.
    let (st_cfg, b_cfg) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": "two-clocks",
            "interpretation": "personal_photo_collection",
            "range": { "since": "2026-11-08T03:00:00Z", "until": "2026-12-08T03:00:00Z" },
            "keep_candidate_ids": ["undated-1"],
        })),
    )
    .await;
    assert_eq!(st_cfg, StatusCode::OK, "{b_cfg}");

    let (st_w, b_w) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=two-clocks&limit=20",
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(st_w, StatusCode::OK, "{b_w}");
    let wanted = b_w["wanted"].as_array().unwrap();
    assert_eq!(
        wanted.len(),
        6,
        "all 6 candidates must be leased in the fixed window with the undated override"
    );

    let expected_days = [
        ("order-a", "20261201"),
        ("order-b", "20261203"),
        ("local-sec", "20261204"),
        ("local-min", "20261205"),
        ("local-day", "20261206"),
        ("undated-1", "20261207"), // Denver local day for 2026-12-08T03:00:00Z, NOT 20261208 UTC or 19700101
    ];

    let owner_tz = solstone_core_time::zone("America/Denver").unwrap();
    for (idx, (cid_item, expected_day)) in expected_days.iter().enumerate() {
        let wrev = wanted
            .iter()
            .find(|w| w["candidate_id"] == *cid_item)
            .unwrap()["wanted_revision"]
            .as_str()
            .unwrap()
            .to_owned();
        let img = make_jpeg(20 + (idx as u8) * 30, 50, 140);
        let env = json!({
            "source": "photos",
            "day": "20200101",
            "segment": "000000_1",
            "files": [{"submitted": "library_photo.jpg"}],
            "meta": { "photo": {
                "v": 1,
                "asset_id": cid_item,
                "collection": col,
                "wanted_revision": wrev,
                "delivery_mode": "preview_512",
                "rendition_kind": "preview",
            } },
        });
        let (st, body) =
            post_multipart(&app, LINUX_CID, &env, &[("library_photo.jpg", &img)]).await;
        assert_eq!(st, StatusCode::OK, "upload {cid_item} failed: {body}");
        assert_eq!(
            body["day"].as_str().unwrap(),
            *expected_day,
            "{cid_item} landed on wrong day: {body}"
        );
        let seg = body["segment"].as_str().unwrap();
        let input_path = root
            .join("chronicle")
            .join(expected_day)
            .join("photos")
            .join(seg)
            .join(LIBRARY_PHOTO_INPUT);
        let input_json: Value = serde_json::from_slice(&fs::read(&input_path).unwrap()).unwrap();
        let local_iso = input_json["metadata"]["local_iso"]
            .as_str()
            .unwrap_or_else(|| panic!("{cid_item} missing metadata.local_iso: {input_json}"));
        let tz_for_parse = input_json["metadata"]["timezone"]
            .as_str()
            .and_then(solstone_core_time::zone)
            .unwrap_or_else(|| owner_tz.clone());
        let moment = solstone_core_import::parse_client_captured_at(local_iso, &tz_for_parse)
            .unwrap_or_else(|| {
                panic!("{cid_item}: parse_client_captured_at failed on {local_iso}")
            });
        assert_eq!(
            &moment.stamp.as_str()[..8],
            *expected_day,
            "{cid_item}: parse_client_captured_at day mismatch for {local_iso}"
        );
    }

    // Verify Order A receipt carries linked_folder_event_hash from the earlier folder upload.
    let store = default_photo_receipt_store(root);
    let lookup_item = |item_id: &str| {
        let alias = ReceiptAliasKey::FolderItem {
            device_cid: LINUX_CID.to_owned(),
            folder_id: "two-clocks".to_owned(),
            item_id: item_id.to_owned(),
        };
        let m = store
            .lookup_photo_receipt(
                &PhotoReceiptLookup {
                    aliases: vec![alias.clone()],
                    original_digest: None,
                    preview_sha256: None,
                },
                &|_| true,
            )
            .unwrap();
        match m {
            PhotoReceiptMatch::Live { record, .. } => {
                let hash = alias.alias_key_hash();
                record
                    .source_refs
                    .into_iter()
                    .find(|r| r.alias_hash == hash)
                    .unwrap()
                    .linked_folder_event_hash
            }
            other => panic!("expected Live receipt for {item_id}, got {other:?}"),
        }
    };

    let expected_order_a_hash = FolderEventLink {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "two-clocks".to_owned(),
        relative_path: "trips/sunset.jpg".to_owned(),
        event_day: "20261207".to_owned(),
        event_segment: "090000_300".to_owned(),
    }
    .opaque_hash();
    assert_eq!(
        lookup_item("order-a").as_deref(),
        Some(expected_order_a_hash.as_str())
    );

    // Order B: photo landed first (no link yet), then folder added -> renamed -> removed.
    assert_eq!(lookup_item("order-b"), None);

    assert_eq!(
        post_folder_activity(
            &app,
            LINUX_CID,
            "20261207",
            "120000_300",
            folder_meta.clone(),
            &[json!({
                "v": 1,
                "event": "added",
                "path": "trips/peaks.jpg",
                "at": "2026-12-07T12:00:10-07:00",
                "observed_at": "2026-12-07T12:00:11-07:00",
            })],
            &[],
        )
        .await
        .0,
        StatusCode::OK
    );
    let expected_b1 = FolderEventLink {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "two-clocks".to_owned(),
        relative_path: "trips/peaks.jpg".to_owned(),
        event_day: "20261207".to_owned(),
        event_segment: "120000_300".to_owned(),
    }
    .opaque_hash();
    assert_eq!(
        lookup_item("order-b").as_deref(),
        Some(expected_b1.as_str())
    );

    assert_eq!(
        post_folder_activity(
            &app,
            LINUX_CID,
            "20261207",
            "120500_300",
            folder_meta.clone(),
            &[json!({
                "v": 1,
                "event": "renamed",
                "path": "trips/rocky-peaks.jpg",
                "previous_path": "trips/peaks.jpg",
                "at": "2026-12-07T12:05:10-07:00",
                "observed_at": "2026-12-07T12:05:11-07:00",
            })],
            &[],
        )
        .await
        .0,
        StatusCode::OK
    );
    let expected_b2 = FolderEventLink {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "two-clocks".to_owned(),
        relative_path: "trips/rocky-peaks.jpg".to_owned(),
        event_day: "20261207".to_owned(),
        event_segment: "120500_300".to_owned(),
    }
    .opaque_hash();
    assert_eq!(
        lookup_item("order-b").as_deref(),
        Some(expected_b2.as_str())
    );

    // Removed event MUST preserve the historical linked_folder_event_hash.
    assert_eq!(
        post_folder_activity(
            &app,
            LINUX_CID,
            "20261207",
            "121000_300",
            folder_meta,
            &[json!({
                "v": 1,
                "event": "removed",
                "path": "trips/rocky-peaks.jpg",
                "at": "2026-12-07T12:10:10-07:00",
                "observed_at": "2026-12-07T12:10:11-07:00",
            })],
            &[],
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        lookup_item("order-b").as_deref(),
        Some(expected_b2.as_str()),
        "removed folder event must preserve historical capture-day linkage"
    );
}

// ---- AC 7 -------------------------------------------------------------------

#[tokio::test]
async fn ac7_d_zero_item_opt_in_prospective_originals_digest_provenance_and_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    authorize(root, LINUX_CID, "Linux Desktop");
    enable_folder_photos(root, Some("America/Denver"));
    let app = app_for(root, DENVER_SPLIT_NOW_MS);

    let col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "d-optin".to_owned(),
    };

    // 1. D's exact 0-item existing-folder opt-in:
    //    scan/start(0) -> scan/finish(0) -> configure(range=none) -> scan/changes([older_trip_photo])
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/start",
            LINUX_CID,
            Some(json!({ "folder_id": "d-optin", "scan_id": "zero-1", "total_items": 0 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/finish",
            LINUX_CID,
            Some(json!({ "folder_id": "d-optin", "scan_id": "zero-1", "items_checked": 0 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    let (st_cfg, b_cfg) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": "d-optin",
            "interpretation": "personal_photo_collection",
            "range": "none",
        })),
    )
    .await;
    assert_eq!(st_cfg, StatusCode::OK, "{b_cfg}");
    // Verify zero money/currency fields anywhere in history_estimates.
    let hist_text = serde_json::to_string(&b_cfg["history_estimates"]).unwrap();
    for forbidden in ["cost", "usd", "cents", "price", "currency", "$"] {
        assert!(
            !hist_text.to_ascii_lowercase().contains(forbidden),
            "history_estimates must never contain money field {forbidden}: {hist_text}"
        );
    }

    let older_trip =
        recent_exact_candidate("older-trip", "trips/2024-alps.jpg", "2024-06-15T10:00:00Z");
    let (st_ch, b_ch) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/changes",
        LINUX_CID,
        Some(json!({
            "folder_id": "d-optin",
            "added_or_updated": [older_trip.clone()],
            "removed_ids": [],
        })),
    )
    .await;
    assert_eq!(st_ch, StatusCode::OK, "{b_ch}");

    let (st_w, b_w) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=d-optin&limit=10",
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(st_w, StatusCode::OK, "{b_w}");
    let items = b_w["wanted"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["candidate_id"], "older-trip");
    let wrev_trip = items[0]["wanted_revision"].as_str().unwrap().to_owned();

    // Preview512 upload with sender_original_sha256: stays SenderReportedOriginal, zero orig_sha256 shard!
    let advisory_sha = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let env_trip = json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "library_photo.jpg"}],
        "meta": { "photo": {
            "v": 1,
            "asset_id": "older-trip",
            "collection": col,
            "wanted_revision": wrev_trip,
            "delivery_mode": "preview_512",
            "rendition_kind": "preview",
            "sender_original_sha256": advisory_sha,
        } },
    });
    let (st_up, b_up) =
        post_multipart(&app, LINUX_CID, &env_trip, &[("library_photo.jpg", JPEG)]).await;
    assert_eq!(st_up, StatusCode::OK, "{b_up}");
    assert_eq!(b_up["day"], "20240615");
    assert_photo_descriptor(root, &b_up, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RAW, JPEG);
    let ack_trip: PixelReceiptAck =
        serde_json::from_value(b_up["pixel_receipt_ack"].clone()).unwrap();
    ack_trip.validate().unwrap();
    assert_eq!(
        ack_trip
            .digests
            .as_ref()
            .unwrap()
            .original
            .as_ref()
            .unwrap()
            .trust,
        OriginalDigestTrust::SenderReportedOriginal
    );
    // Verify ZERO orig_sha256 shard was written for SenderReportedOriginal.
    let orig_shard_key = solstone_core_segment::photo_receipt::verified_original_shard_hash(
        &solstone_core_format::photo_collection::OriginalDigest {
            sha256: advisory_sha.to_owned(),
            bytes: None,
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        },
    )
    .unwrap();
    assert!(
        !root
            .join("config/photos/received")
            .join(&orig_shard_key[..2])
            .join(format!("{orig_shard_key}.json"))
            .exists(),
        "SenderReportedOriginal must never create an orig_sha256 shard"
    );

    // Full rescan with old.jpg + older_trip_photo: older_trip NOT re-requested, old.jpg stays out until widen_range("all").
    let old_cand = recent_exact_candidate("old-photo", "archive/old.jpg", "2023-03-10T12:00:00Z");
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/start",
            LINUX_CID,
            Some(json!({ "folder_id": "d-optin", "scan_id": "full-2", "total_items": 2 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/batch",
            LINUX_CID,
            Some(json!({
                "folder_id": "d-optin",
                "scan_id": "full-2",
                "batch_index": 0,
                "candidates": [old_cand, older_trip],
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/finish",
            LINUX_CID,
            Some(json!({ "folder_id": "d-optin", "scan_id": "full-2", "items_checked": 2 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, b_w_after_full) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=d-optin&limit=10",
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(
        b_w_after_full["wanted"].as_array().unwrap().len(),
        0,
        "older-trip already received and old-photo excluded under range=none"
    );

    // Widen range to "all" + enable keep_originals (prospective for newly uncovered old-photo).
    let (st_wide, b_wide) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": "d-optin",
            "keep_originals": true,
            "widen_range": "all",
        })),
    )
    .await;
    assert_eq!(st_wide, StatusCode::OK, "{b_wide}");
    let (_, b_w_wide) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=d-optin&limit=10",
        LINUX_CID,
        None,
    )
    .await;
    let wide_items = b_w_wide["wanted"].as_array().unwrap();
    assert_eq!(wide_items.len(), 1);
    assert_eq!(wide_items[0]["candidate_id"], "old-photo");
    assert_eq!(wide_items[0]["delivery_mode"], "original");
    let wrev_old = wide_items[0]["wanted_revision"]
        .as_str()
        .unwrap()
        .to_owned();

    // 2. DeliveryMode::Original: HEIC rejected (400 + Attention), omitted collection rejected (400),
    //    default Apple library rejected (400 + Attention), PNG accepted (200, stages original + 512px preview).
    let env_orig_no_col = json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "photo_original.jpg"}],
        "meta": { "photo": {
            "v": 1,
            "asset_id": "old-photo",
            "delivery_mode": "original",
        } },
    });
    let (st_orig_nocol, b_orig_nocol) = post_multipart(
        &app,
        LINUX_CID,
        &env_orig_no_col,
        &[("photo_original.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_orig_nocol, StatusCode::BAD_REQUEST, "{b_orig_nocol}");
    assert_eq!(b_orig_nocol["reason_code"], "envelope_invalid");

    let env_orig_apple = json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "photo_original.jpg"}],
        "meta": { "photo": {
            "v": 1,
            "asset_id": "old-photo",
            "collection": PhotoCollectionRef::default_apple_library(),
            "wanted_revision": "wrev-apple-1",
            "delivery_mode": "original",
        } },
    });
    let (st_orig_apple, b_orig_apple) = post_multipart(
        &app,
        LINUX_CID,
        &env_orig_apple,
        &[("photo_original.jpg", JPEG)],
    )
    .await;
    assert_eq!(st_orig_apple, StatusCode::BAD_REQUEST, "{b_orig_apple}");
    let ack_orig_apple: PixelReceiptAck =
        serde_json::from_value(b_orig_apple["pixel_receipt_ack"].clone()).unwrap();
    ack_orig_apple.validate().unwrap();
    assert_eq!(
        ack_orig_apple.client_class,
        PixelReceiptClientClass::Attention
    );

    let env_heic = json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "photo_original.heic"}],
        "meta": { "photo": {
            "v": 1,
            "asset_id": "old-photo",
            "collection": col,
            "wanted_revision": wrev_old,
            "delivery_mode": "original",
            "rendition_kind": "original",
        } },
    });
    let (st_heic, b_heic) = post_multipart(
        &app,
        LINUX_CID,
        &env_heic,
        &[("photo_original.heic", b"fake-heic")],
    )
    .await;
    assert_eq!(st_heic, StatusCode::BAD_REQUEST, "{b_heic}");

    let png_bytes = make_png(30, 140, 210);
    let png_sha = sha256_hex(&png_bytes);
    let env_png = json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "photo_original.png"}],
        "meta": { "photo": {
            "v": 1,
            "asset_id": "old-photo",
            "collection": col,
            "wanted_revision": wrev_old,
            "delivery_mode": "original",
            "rendition_kind": "original",
        } },
    });
    let (st_png, b_png) = post_multipart(
        &app,
        LINUX_CID,
        &env_png,
        &[("photo_original.png", &png_bytes)],
    )
    .await;
    assert_eq!(st_png, StatusCode::OK, "{b_png}");
    let ack_png: PixelReceiptAck =
        serde_json::from_value(b_png["pixel_receipt_ack"].clone()).unwrap();
    ack_png.validate().unwrap();
    assert_eq!(
        ack_png.digests.as_ref().unwrap().verified_original_sha256(),
        Some(png_sha.as_str())
    );
    let orig_seg = root
        .join("chronicle")
        .join(b_png["day"].as_str().unwrap())
        .join("photos")
        .join(b_png["segment"].as_str().unwrap());
    assert_photo_descriptor(
        root,
        &b_png,
        "photo_original.png",
        "library_photo_original.png",
        &png_bytes,
    );
    let spy = SpyReceiptStore::forwarding(default_photo_receipt_store(root));
    spy.set_mode(SpyMode::AlreadyLive(PhotoReceiptRecord {
        schema: PHOTO_RECEIPT_SCHEMA_V2,
        day: b_png["day"].as_str().unwrap().into(),
        stream: "photos".into(),
        segment: b_png["segment"].as_str().unwrap().into(),
        received_at: "2026-11-01T12:00:00Z".into(),
        receipt_id: None,
        source_sha256: Some(png_sha.clone()),
        source_bytes: Some(png_bytes.len() as u64),
        owner_suppressed: false,
        collection_hash: None,
        rendition: None,
        digests: ack_png.digests.clone(),
        source_refs: Vec::new(),
    }));
    let retry_app = api_router_with_pdf_and_receipts(
        root,
        Arc::new(QuietNotifier),
        Arc::new(|| DENVER_SPLIT_NOW_MS),
        Arc::new(crate::folder::SystemFolderPdfReader),
        spy,
    );
    let retry_bytes = make_png(31, 141, 211);
    let (code, retry) = post_multipart(
        &retry_app,
        LINUX_CID,
        &env_png,
        &[("photo_original.png", &retry_bytes)],
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{retry}");
    assert_eq!(retry["file_descriptors"], json!([]));
    let ack: PixelReceiptAck = serde_json::from_value(retry["pixel_receipt_ack"].clone()).unwrap();
    ack.validate().unwrap();
    assert_eq!(ack.digests, ack_png.digests);
    assert_eq!(
        ack.receipt_id,
        Some(format!("rcpt-{}", &sha256_hex(&retry_bytes)[..16]))
    );
    assert!(orig_seg.join(LIBRARY_PHOTO_RAW).is_file());

    // 3. Idempotent turn_off on never-scanned folder creates zero dirs;
    //    turn_off with pending Received + re-enable proves photo is NOT suppressed by removed_by_owner.
    let never_col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: "never-scanned".to_owned(),
    };
    let (st_never_off, b_never_off) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({ "folder_id": "never-scanned", "turn_off": true })),
    )
    .await;
    assert_eq!(st_never_off, StatusCode::OK, "{b_never_off}");
    assert!(
        !collection_root(root, &never_col).exists(),
        "idempotent turn_off on never-scanned folder must create zero dirs"
    );

    // Turn off d-optin while old-photo is still pending Received, then re-enable & re-scan.
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/configure",
            LINUX_CID,
            Some(json!({ "folder_id": "d-optin", "turn_off": true })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert!(
        !orig_seg.join(LIBRARY_PHOTO_RAW).exists(),
        "turn_off must cancel pending raw pixels"
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/start",
            LINUX_CID,
            Some(json!({ "folder_id": "d-optin", "scan_id": "reenable-3", "activate": true, "total_items": 1 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/batch",
            LINUX_CID,
            Some(json!({
                "folder_id": "d-optin",
                "scan_id": "reenable-3",
                "batch_index": 0,
                "candidates": [recent_exact_candidate("old-photo", "archive/old.jpg", "2023-03-10T12:00:00Z")],
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/finish",
            LINUX_CID,
            Some(json!({ "folder_id": "d-optin", "scan_id": "reenable-3", "items_checked": 1 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/configure",
            LINUX_CID,
            Some(json!({
                "folder_id": "d-optin",
                "interpretation": "personal_photo_collection",
                "range": "all",
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, b_re_w) = send_json(
        &app,
        Method::GET,
        "/app/devices/ingest/folder/photos/wanted?folder_id=d-optin&limit=10",
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(
        b_re_w["wanted"].as_array().unwrap().len(),
        1,
        "photo canceled by turn_off must be re-requested on re-enable, NOT suppressed as removed_by_owner"
    );

    // 4. Old-peer fallback (folder_photos.enabled == false): source: "folder" omits metadata_ack and inline photo works.
    let fb_dir = tempfile::tempdir().unwrap();
    let fb_root = fb_dir.path();
    authorize(fb_root, LINUX_CID, "Old Peer");
    write_journal_config(fb_root, json!({"folder_photos":{"enabled":false}}));
    let fb_app = app_for(fb_root, DENVER_SPLIT_NOW_MS);
    let fb_img = make_jpeg(11, 22, 33);
    let fb_sha = sha256_hex(&fb_img);
    let (st_fb, b_fb) = post_folder_activity(
        &fb_app,
        LINUX_CID,
        "20261207",
        "130000_300",
        json!({ "v": 1, "id": "legacy-f", "name": "Legacy", "kinds": ["photos"] }),
        &[json!({
            "v": 1,
            "event": "added",
            "path": "pic.jpg",
            "at": "2026-12-07T13:00:10-07:00",
            "observed_at": "2026-12-07T13:00:11-07:00",
            "content_hash": fb_sha,
            "part": "pic.jpg",
            "kind_hint": "photos",
        })],
        &[("pic.jpg", &fb_img)],
    )
    .await;
    assert_eq!(st_fb, StatusCode::OK, "{b_fb}");
    assert!(
        b_fb.get("metadata_ack").is_none(),
        "metadata_ack must be omitted when folder_photos.enabled == false"
    );
}

#[tokio::test]
async fn ac8_same_id_edited_revisions_replay_and_prior_erase_suppression_over_http() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    authorize(root, LINUX_CID, "Linux Desktop");
    enable_folder_photos(root, Some("America/Denver"));

    let store = default_photo_receipt_store(root);
    let app = app_for(root, DENVER_SPLIT_NOW_MS);
    let folder_id = "same-id-http";
    let col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    let col_json = serde_json::to_value(&col).unwrap();

    let make_cand = |id: &str, path: &str, utc: &str, rev: &str| {
        let mut c = recent_exact_candidate(id, path, utc);
        c.revision = Some(rev.to_owned());
        c
    };

    // 1. Scan & configure folder with keep_originals=true for two items.
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/start",
            LINUX_CID,
            Some(json!({
                "folder_id": folder_id,
                "scan_id": "s-same-1",
                "activate": true,
                "display_name": "Edits HTTP",
                "facet": "work",
                "access_state": "authorized",
                "total_items": 2,
                "interpretation": "personal_photo_collection",
                "keep_originals": true,
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/batch",
            LINUX_CID,
            Some(json!({
                "folder_id": folder_id,
                "scan_id": "s-same-1",
                "batch_index": 0,
                "candidates": [
                    make_cand("same-file", "same.jpg", "2026-12-07T15:00:00Z", "rev-A"),
                    make_cand("erased-file", "erased.jpg", "2026-12-07T15:05:00Z", "rev-T1"),
                ],
                "items_checked": 2,
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/finish",
            LINUX_CID,
            Some(json!({ "folder_id": folder_id, "scan_id": "s-same-1", "items_checked": 2 })),
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/configure",
            LINUX_CID,
            Some(json!({
                "folder_id": folder_id,
                "interpretation": "personal_photo_collection",
                "keep_originals": true,
                "range": "all",
            })),
        )
        .await
        .0,
        StatusCode::OK
    );

    // 2. Lease & deliver base originals for both items over HTTP.
    let (st_w0, b_w0) = send_json(
        &app,
        Method::GET,
        &format!("/app/devices/ingest/folder/photos/wanted?folder_id={folder_id}&limit=10"),
        LINUX_CID,
        None,
    )
    .await;
    assert_eq!(st_w0, StatusCode::OK, "{b_w0}");
    let w0 = b_w0["wanted"].as_array().unwrap();
    assert_eq!(w0.len(), 2);

    let find_wrev = |items: &[Value], id: &str| -> String {
        items
            .iter()
            .find(|it| it["candidate_id"].as_str() == Some(id))
            .unwrap()["wanted_revision"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let wrev_a = find_wrev(w0, "same-file");
    let wrev_t1 = find_wrev(w0, "erased-file");

    let bytes_a = make_jpeg(10, 20, 30);
    let bytes_t1 = make_jpeg(40, 50, 60);
    let bytes_b = make_jpeg(70, 80, 90);
    let bytes_c = make_jpeg(110, 120, 130);

    let upload_photo = |asset_id: &str, wrev: &str, rendition: Value, bytes: &[u8]| {
        let name = if asset_id == "same-file" {
            "photo_original.jpeg"
        } else {
            "photo_original.png"
        };
        let env = json!({
            "source": "photos",
            "day": "20200101",
            "segment": "000000_1",
            "files": [{"submitted": name}],
            "meta": {
                "photo": {
                    "v": 1,
                    "asset_id": asset_id,
                    "submitter_local_id": asset_id,
                    "collection": col_json,
                    "wanted_revision": wrev,
                    "delivery_mode": "original",
                    "rendition": rendition,
                }
            }
        });
        let app_ref = app.clone();
        let owned = bytes.to_vec();
        async move { post_multipart(&app_ref, LINUX_CID, &env, &[(name, &owned)]).await }
    };

    let (st_a, b_a) = upload_photo(
        "same-file",
        &wrev_a,
        json!({ "rendition_kind": "original" }),
        &bytes_a,
    )
    .await;
    assert_eq!(st_a, StatusCode::OK, "{b_a}");
    assert_eq!(b_a["status"], "ok");
    assert_eq!(b_a["pixel_receipt_ack"]["client_class"], "delivered");
    let coord_a = (
        b_a["day"].as_str().unwrap().to_owned(),
        b_a["segment"].as_str().unwrap().to_owned(),
    );

    // Ordinary configuration omitted the facet. Only an explicit null clears it for future photos.
    let photo_input = |day: &str, segment: &str| -> Value {
        let file = root
            .join("chronicle")
            .join(day)
            .join("photos")
            .join(segment)
            .join("library_photo_input.json");
        serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
    };
    assert_eq!(
        photo_input(&coord_a.0, &coord_a.1)["collection_source"]["facet"],
        "work"
    );
    let (clear, body) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({"folder_id": folder_id, "facet": null})),
    )
    .await;
    assert_eq!(clear, StatusCode::OK, "{body}");

    let (st_t1, b_t1) = upload_photo(
        "erased-file",
        &wrev_t1,
        json!({ "rendition_kind": "original" }),
        &bytes_t1,
    )
    .await;
    assert_eq!(st_t1, StatusCode::OK, "{b_t1}");
    assert_photo_descriptor(
        root,
        &b_a,
        "photo_original.jpeg",
        "library_photo_original.jpg",
        &bytes_a,
    );
    assert_photo_descriptor(
        root,
        &b_t1,
        "photo_original.png",
        "library_photo_original.jpg",
        &bytes_t1,
    );
    let coord_t1 = solstone_core_format::photo_collection::PhotoSegmentCoordinate {
        day: b_t1["day"].as_str().unwrap().to_owned(),
        stream: "photos".to_owned(),
        segment: b_t1["segment"].as_str().unwrap().to_owned(),
    };

    let later = photo_input(&coord_t1.day, &coord_t1.segment);
    assert!(later["collection_source"].is_object());
    assert!(later["collection_source"].get("facet").is_none());
    assert_eq!(
        photo_input(&coord_a.0, &coord_a.1)["collection_source"]["facet"],
        "work"
    );

    // 3. Edit 1 of same-file (rev-B) via scan/changes -> wanted -> HTTP upload (Edited).
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/changes",
            LINUX_CID,
            Some(json!({
                "folder_id": folder_id,
                "complete_listing": false,
                "added_or_updated": [
                    make_cand("same-file", "same.jpg", "2026-12-07T15:00:00Z", "rev-B"),
                ],
                "removed_ids": [],
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, b_wb) = send_json(
        &app,
        Method::GET,
        &format!("/app/devices/ingest/folder/photos/wanted?folder_id={folder_id}&limit=10"),
        LINUX_CID,
        None,
    )
    .await;
    let wb = b_wb["wanted"].as_array().unwrap();
    assert_eq!(wb.len(), 1);
    assert_eq!(wb[0]["candidate_id"], "same-file");
    let wrev_b = wb[0]["wanted_revision"].as_str().unwrap().to_owned();

    let edit1_rend = json!({
        "rendition_kind": "edited",
        "revision": "rev-B",
        "edit_id": "edit-crop-1",
    });
    let (st_b, b_b) = upload_photo("same-file", &wrev_b, edit1_rend.clone(), &bytes_b).await;
    assert_eq!(st_b, StatusCode::OK, "{b_b}");
    assert_eq!(b_b["status"], "ok", "edit 1 must land as fresh ok: {b_b}");
    assert_eq!(b_b["pixel_receipt_ack"]["client_class"], "delivered");
    let coord_b = (
        b_b["day"].as_str().unwrap().to_owned(),
        b_b["segment"].as_str().unwrap().to_owned(),
    );
    assert_ne!(
        coord_b, coord_a,
        "edit 1 must stay distinct from base rev-A"
    );

    // Replay of edit 1 over HTTP returns duplicate pointing at coord_b (never coord_a!).
    let (st_b_dup, b_b_dup) =
        upload_photo("same-file", &wrev_b, edit1_rend.clone(), &bytes_b).await;
    assert_eq!(st_b_dup, StatusCode::OK, "{b_b_dup}");
    assert_eq!(b_b_dup["status"], "duplicate");
    assert_eq!(
        (
            b_b_dup["existing_day"].as_str().unwrap().to_owned(),
            b_b_dup["existing_segment"].as_str().unwrap().to_owned(),
        ),
        coord_b
    );
    assert_eq!(
        (
            b_b_dup["pixel_receipt_ack"]["coordinate"]["day"]
                .as_str()
                .unwrap()
                .to_owned(),
            b_b_dup["pixel_receipt_ack"]["coordinate"]["segment"]
                .as_str()
                .unwrap()
                .to_owned(),
        ),
        coord_b
    );

    // 4. Edit 2 of same-file (rev-C) via scan/changes -> wanted -> HTTP upload (Edited).
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/scan/changes",
            LINUX_CID,
            Some(json!({
                "folder_id": folder_id,
                "complete_listing": false,
                "added_or_updated": [
                    make_cand("same-file", "same.jpg", "2026-12-07T15:00:00Z", "rev-C"),
                ],
                "removed_ids": [],
            })),
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, b_wc) = send_json(
        &app,
        Method::GET,
        &format!("/app/devices/ingest/folder/photos/wanted?folder_id={folder_id}&limit=10"),
        LINUX_CID,
        None,
    )
    .await;
    let wc = b_wc["wanted"].as_array().unwrap();
    assert_eq!(wc.len(), 1);
    let wrev_c = wc[0]["wanted_revision"].as_str().unwrap().to_owned();

    let edit2_rend = json!({
        "rendition_kind": "edited",
        "revision": "rev-C",
        "edit_id": "edit-bw-2",
    });
    let (st_c, b_c) = upload_photo("same-file", &wrev_c, edit2_rend.clone(), &bytes_c).await;
    assert_eq!(st_c, StatusCode::OK, "{b_c}");
    assert_eq!(b_c["status"], "ok", "edit 2 must land as fresh ok: {b_c}");
    let coord_c = (
        b_c["day"].as_str().unwrap().to_owned(),
        b_c["segment"].as_str().unwrap().to_owned(),
    );
    assert_ne!(coord_c, coord_a);
    assert_ne!(coord_c, coord_b, "edit 2 must stay distinct from edit 1");

    // Replay of edit 2 over HTTP returns duplicate pointing at coord_c.
    let (st_c_dup, b_c_dup) = upload_photo("same-file", &wrev_c, edit2_rend, &bytes_c).await;
    assert_eq!(st_c_dup, StatusCode::OK, "{b_c_dup}");
    assert_eq!(b_c_dup["status"], "duplicate");
    assert_eq!(
        (
            b_c_dup["existing_day"].as_str().unwrap().to_owned(),
            b_c_dup["existing_segment"].as_str().unwrap().to_owned(),
        ),
        coord_c
    );
    assert_eq!(
        (
            b_c_dup["pixel_receipt_ack"]["coordinate"]["day"]
                .as_str()
                .unwrap()
                .to_owned(),
            b_c_dup["pixel_receipt_ack"]["coordinate"]["segment"]
                .as_str()
                .unwrap()
                .to_owned(),
        ),
        coord_c
    );

    // 5. Prior erase suppression on base item ("erased-file"): suppress coord_t1,
    //    edit to rev-T2 -> wanted skips it AND direct HTTP upload returns 400 not_wanted.
    assert!(
        store
            .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord_t1))
            .unwrap()
            >= 1
    );
    let (_, b_ch_t2) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/changes",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "complete_listing": false,
            "added_or_updated": [
                make_cand("erased-file", "erased.jpg", "2026-12-07T15:05:00Z", "rev-T2"),
            ],
            "removed_ids": [],
        })),
    )
    .await;
    let srev_t2 = b_ch_t2["selection_revision"].as_str().unwrap().to_owned();
    let (_, b_wt2) = send_json(
        &app,
        Method::GET,
        &format!("/app/devices/ingest/folder/photos/wanted?folder_id={folder_id}&limit=10"),
        LINUX_CID,
        None,
    )
    .await;
    assert!(
        b_wt2["wanted"].as_array().unwrap().is_empty(),
        "prior erase of base FolderItem must keep edited rev-T2 out of wanted: {b_wt2}"
    );
    let wrev_t2 = solstone_core_photos_library::compute_wanted_revision(
        &srev_t2,
        "erased-file",
        solstone_core_format::photo_collection::DeliveryMode::Original,
        Some("rev-T2"),
    );
    let (st_t2, b_t2) = upload_photo(
        "erased-file",
        &wrev_t2,
        json!({ "rendition_kind": "edited", "revision": "rev-T2", "edit_id": "edit-t2" }),
        &make_jpeg(200, 10, 10),
    )
    .await;
    assert_eq!(st_t2, StatusCode::CONFLICT, "{b_t2}");
    assert_eq!(b_t2["reason_code"], "photo_not_wanted");
    assert_eq!(b_t2["pixel_receipt_ack"]["client_class"], "not_wanted");

    // 6. Prior erase suppression on an edited revision (coord_c): suppress coord_c,
    //    edit same-file to rev-D -> wanted skips it AND HTTP upload returns 400 not_wanted.
    let coord_c_seg = solstone_core_format::photo_collection::PhotoSegmentCoordinate {
        day: coord_c.0,
        stream: "photos".to_owned(),
        segment: coord_c.1,
    };
    assert!(
        store
            .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord_c_seg))
            .unwrap()
            >= 1
    );
    let (_, b_ch_d) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/changes",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "complete_listing": false,
            "added_or_updated": [
                make_cand("same-file", "same.jpg", "2026-12-07T15:00:00Z", "rev-D"),
            ],
            "removed_ids": [],
        })),
    )
    .await;
    let srev_d = b_ch_d["selection_revision"].as_str().unwrap().to_owned();
    let (_, b_wd) = send_json(
        &app,
        Method::GET,
        &format!("/app/devices/ingest/folder/photos/wanted?folder_id={folder_id}&limit=10"),
        LINUX_CID,
        None,
    )
    .await;
    assert!(
        b_wd["wanted"].as_array().unwrap().is_empty(),
        "prior erase of edited revision rev-C must suppress subsequent rev-D: {b_wd}"
    );
    let wrev_d = solstone_core_photos_library::compute_wanted_revision(
        &srev_d,
        "same-file",
        solstone_core_format::photo_collection::DeliveryMode::Original,
        Some("rev-D"),
    );
    let (st_d, b_d) = upload_photo(
        "same-file",
        &wrev_d,
        json!({ "rendition_kind": "edited", "revision": "rev-D", "edit_id": "edit-d" }),
        &make_jpeg(210, 20, 20),
    )
    .await;
    assert_eq!(st_d, StatusCode::CONFLICT, "{b_d}");
    assert_eq!(b_d["reason_code"], "photo_not_wanted");
    assert_eq!(b_d["pixel_receipt_ack"]["client_class"], "not_wanted");

    // 7. Privacy: zero raw item_id, path, folder_id, or device_cid strings under config/photos/received/.
    let mut stack = vec![root.join("config/photos/received")];
    while let Some(path) = stack.pop() {
        let Ok(rd) = fs::read_dir(&path) else {
            continue;
        };
        for entry in rd.filter_map(Result::ok) {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.is_file() {
                let text = fs::read_to_string(&p).unwrap_or_default();
                for forbidden in [
                    "same-file",
                    "erased-file",
                    "same.jpg",
                    "erased.jpg",
                    folder_id,
                    LINUX_CID,
                ] {
                    assert!(
                        !text.contains(forbidden),
                        "received shard {} leaked {forbidden}",
                        p.display()
                    );
                }
            }
        }
    }
}

#[tokio::test]
async fn folder_photo_configure_initial_range_conditional_and_rejections() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    enable_folder_photos(root, None);
    authorize(root, LINUX_CID, "Linux Laptop");
    let app = app_for(root, DENVER_SPLIT_NOW_MS);
    let folder_id = "cond-init-1";
    let col = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: folder_id.to_owned(),
    };

    // Uninitialized collection: { paused: true, initial_range: "none" } must fail 400 (never 200).
    let (st_uninit, b_uninit) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "paused": true,
            "initial_range": "none",
        })),
    )
    .await;
    assert_eq!(st_uninit, StatusCode::BAD_REQUEST, "{b_uninit}");

    // Scan one old candidate (180d ago) + one recent candidate (10d ago).
    let (st_start, b_start) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/start",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "scan_id": "scan-ci-1",
            "activate": true,
            "display_name": "Trips",
            "device_name": "Linux Laptop",
            "device_kind": "linux",
            "access_state": "authorized",
            "total_items": 1,
            "interpretation": "mixed",
            "keep_originals": false,
            "facet": "work",
        })),
    )
    .await;
    assert_eq!(st_start, StatusCode::OK, "{b_start}");

    let (st_batch, b_batch) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/batch",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "scan_id": "scan-ci-1",
            "batch_index": 0,
            "items_checked": 1,
            "candidates": [
                {
                    "candidate_id": "old-1",
                    "item_id": "item-old-1",
                    "relative_path": "old_180d.jpg",
                    "media_type": "photo",
                    "origin_signal": "trusted_camera_folder",
                    "capture_time": {
                        "kind": "exact_instant",
                        "instant": "2026-01-15T12:00:00Z",
                        "precision": "second",
                        "provenance": "embedded_exif"
                    },
                    "availability": "local_available",
                    "file_bytes": 4096,
                    "revision": "rev-1"
                }
            ],
        })),
    )
    .await;
    assert_eq!(st_batch, StatusCode::OK, "{b_batch}");

    let (st_fin, b_fin) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/finish",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "scan_id": "scan-ci-1",
            "items_checked": 1,
            "access_state": "authorized",
        })),
    )
    .await;
    assert_eq!(st_fin, StatusCode::OK, "{b_fin}");
    assert_eq!(b_fin["status"]["substate"], "choose");

    let col_dir = collection_root(root, &col);
    let state_path = col_dir.join("state.json");
    let corrections_path = col_dir.join("corrections.json");
    let before_state = fs::read(&state_path).unwrap();
    let before_corr = fs::read(&corrections_path).ok();

    // Historical initial_range values AND range/widen conflicts combined with mutations must
    // return 400 (never 500) and leave state.json and corrections.json byte-identical.
    for bad_body in [
        json!({
            "folder_id": folder_id,
            "initial_range": "30d",
            "interpretation": "personal_photo_collection",
            "keep_originals": true,
            "keep_candidate_ids": ["old-1"],
        }),
        json!({
            "folder_id": folder_id,
            "initial_range": "6m",
            "keep_candidate_ids": ["old-1"],
        }),
        json!({
            "folder_id": folder_id,
            "initial_range": "1y",
        }),
        json!({
            "folder_id": folder_id,
            "initial_range": "all",
        }),
        json!({
            "folder_id": folder_id,
            "initial_range": { "since": "2026-01-01" },
        }),
        json!({
            "folder_id": folder_id,
            "range": "none",
            "initial_range": "none",
            "keep_candidate_ids": ["old-1"],
        }),
        json!({
            "folder_id": folder_id,
            "widen_range": "30d",
            "initial_range": "none",
        }),
        json!({
            "folder_id": folder_id,
            "range": "none",
            "widen_range": "30d",
        }),
        json!({
            "folder_id": folder_id,
            "turn_off": true,
            "initial_range": "30d",
        }),
        json!({
            "folder_id": folder_id,
            "turn_off": true,
            "initial_range": "none",
        }),
        json!({
            "folder_id": folder_id,
            "turn_off": true,
            "range": "none",
            "initial_range": "none",
        }),
    ] {
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/app/devices/ingest/folder/photos/configure",
            LINUX_CID,
            Some(bad_body.clone()),
        )
        .await;
        assert_eq!(
            st,
            StatusCode::BAD_REQUEST,
            "expected 400 for {bad_body}, got {st}: {body}"
        );
        assert!(
            col_dir.is_dir(),
            "collection directory must remain intact on rejected {bad_body}"
        );
        assert_eq!(
            fs::read(&state_path).unwrap(),
            before_state,
            "state.json mutated on rejected {bad_body}"
        );
        assert_eq!(
            fs::read(&corrections_path).ok(),
            before_corr,
            "corrections.json mutated on rejected {bad_body}"
        );
    }

    // Pause before initial_range: initial_range:"none" must commit "none" without unpausing!
    let (st_pause, b_pause) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "paused": true,
        })),
    )
    .await;
    assert_eq!(st_pause, StatusCode::OK, "{b_pause}");

    let (st_init, b_init) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "display_name": "Trips",
            "initial_range": "none",
        })),
    )
    .await;
    assert_eq!(st_init, StatusCode::OK, "{b_init}");
    assert_eq!(b_init["history_estimates"]["none"]["covered"], true);
    assert_eq!(
        b_init["state"], "paused",
        "initial_range must not unpause: {b_init}"
    );

    // Retry with same display_name and omitted facet on faceted collection -> 200 OK, byte-identical state.json.
    let state_after_init = fs::read(&state_path).unwrap();
    let (st_retry, b_retry) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_id,
            "display_name": "Trips",
            "initial_range": "none",
        })),
    )
    .await;
    assert_eq!(st_retry, StatusCode::OK, "{b_retry}");
    assert_eq!(b_retry["state"], "paused");
    assert_eq!(
        fs::read(&state_path).unwrap(),
        state_after_init,
        "idempotent initial_range retry must not rewrite state.json"
    );

    // H confirms 30d + paused=true + personal_photo_collection + keep_originals=true on a second folder,
    // then late device initial_range:"none" arrives -> 200 OK with H's settings & byte-identical state.json!
    let folder_h = "cond-init-h-first";
    let col_h = PhotoCollectionRef::Folder {
        device_cid: LINUX_CID.to_owned(),
        folder_id: folder_h.to_owned(),
    };
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/start",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "scan_id": "scan-h-1",
            "activate": true,
            "display_name": "Family",
            "device_name": "Linux Laptop",
            "device_kind": "linux",
            "access_state": "authorized",
            "total_items": 0,
            "interpretation": "mixed",
            "keep_originals": false,
            "facet": "personal",
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/finish",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "scan_id": "scan-h-1",
            "items_checked": 0,
            "access_state": "authorized",
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st_h, b_h) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "interpretation": "personal_photo_collection",
            "keep_originals": true,
            "range": "30d",
            "paused": true,
        })),
    )
    .await;
    assert_eq!(st_h, StatusCode::OK, "{b_h}");
    assert_eq!(b_h["history_estimates"]["30d"]["covered"], true);
    assert_eq!(b_h["state"], "paused");

    let state_h_path = collection_root(root, &col_h).join("state.json");
    let state_h_before = fs::read(&state_h_path).unwrap();

    // Previously connected clients can cache the first protocol's availability across an upgrade.
    for version in [None, Some("1")] {
        let mut builder = Request::builder()
            .method(Method::POST)
            .uri("/app/devices/ingest/folder/photos/configure")
            .header(PROTOCOL_HEADER, "3")
            .header("content-type", "application/json");
        if let Some(version) = version {
            builder = builder.header(crate::folder_photos::FOLDER_PHOTOS_HEADER, version);
        }
        let mut request = builder
            .body(Body::from(
                json!({"folder_id": folder_h, "range": "all"}).to_string(),
            ))
            .unwrap();
        request.extensions_mut().insert(linked_basis(LINUX_CID));
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let reason = serde_json::from_slice::<Value>(&bytes).unwrap();
        assert_eq!(reason["reason_code"], "folder_photos_disabled");
        assert_eq!(fs::read(&state_h_path).unwrap(), state_h_before);
    }

    // Historical initial_range on already-chosen collection STILL returns 400!
    let (st_bad_h, b_bad_h) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "initial_range": "all",
        })),
    )
    .await;
    assert_eq!(st_bad_h, StatusCode::BAD_REQUEST, "{b_bad_h}");
    assert_eq!(fs::read(&state_h_path).unwrap(), state_h_before);

    // Late device conditional initial_range:"none" with same display_name and omitted facet -> 200 no-op!
    let (st_late, b_late) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "display_name": "Family",
            "initial_range": "none",
        })),
    )
    .await;
    assert_eq!(st_late, StatusCode::OK, "{b_late}");
    assert_eq!(b_late["history_estimates"]["30d"]["covered"], true);
    assert_eq!(b_late["history_estimates"]["none"]["covered"], false);
    assert_eq!(b_late["interpretation"], "personal_photo_collection");
    assert_eq!(b_late["keep_originals"], true);
    assert_eq!(b_late["state"], "paused");
    assert_eq!(
        fs::read(&state_h_path).unwrap(),
        state_h_before,
        "H-confirm-first state.json must be byte-identical after late initial_range:none"
    );

    // Rescan with keep_originals=false and interpretation=mixed must NOT overwrite
    // existing H-confirmed keep_originals=true or interpretation=personal_photo_collection.
    let (st_rs, b_rs) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/start",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "scan_id": "scan-h-rescan",
            "activate": true,
            "display_name": "Family",
            "device_name": "Linux Laptop",
            "device_kind": "linux",
            "access_state": "authorized",
            "total_items": 0,
            "interpretation": "mixed",
            "keep_originals": false,
        })),
    )
    .await;
    assert_eq!(st_rs, StatusCode::OK, "{b_rs}");
    let (st_rf, b_rf) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/scan/finish",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "scan_id": "scan-h-rescan",
            "items_checked": 0,
            "access_state": "authorized",
        })),
    )
    .await;
    assert_eq!(st_rf, StatusCode::OK, "{b_rf}");
    assert_eq!(
        b_rf["status"]["keep_originals"], true,
        "rescan scan/start must not overwrite existing keep_originals: {b_rf}"
    );
    assert_eq!(
        b_rf["status"]["interpretation"], "personal_photo_collection",
        "rescan scan/start must not overwrite existing interpretation: {b_rf}"
    );

    // Explicit configure still toggles keep_originals cleanly!
    let (st_exp, b_exp) = send_json(
        &app,
        Method::POST,
        "/app/devices/ingest/folder/photos/configure",
        LINUX_CID,
        Some(json!({
            "folder_id": folder_h,
            "keep_originals": false,
        })),
    )
    .await;
    assert_eq!(st_exp, StatusCode::OK, "{b_exp}");
    assert_eq!(b_exp["keep_originals"], false);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn queued_scan_cannot_recreate_selection_after_revocation() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap()
        .block_on(check_queued_scan());
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
async fn check_queued_scan() {
    use solstone_core_sol_link::generations::{
        Removal, carriers::Registry, publication::admission::Identity,
    };
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    enable_folder_photos(root, None);
    let app = app_for(root, DENVER_SPLIT_NOW_MS);
    let start = "/app/devices/ingest/folder/photos/scan/start";
    let body =
        || Some(json!({"folder_id":"photos-1","scan_id":"scan-a","total_items":2,"activate":true}));
    let state = |cid: &str| {
        collection_root(
            root,
            &PhotoCollectionRef::Folder {
                device_cid: cid.to_owned(),
                folder_id: "photos-1".into(),
            },
        )
        .join("state.json")
    };
    for cid in [LINUX_CID, OTHER_CID] {
        authorize(root, cid, "Linux");
        let (status, response) = send_json(&app, Method::POST, start, cid, body()).await;
        assert_eq!(status, StatusCode::OK, "{response}");
        assert!(state(cid).exists());
    }
    let live = Registry::default();
    let (lease, _rx) = live
        .generation(Identity {
            id: [5; 16],
            cid: [0x11; 32],
        })
        .unwrap();
    let app = app.layer(axum::Extension(crate::DeviceWrites(lease.work())));
    let empty = json!({});
    let (status, _) = post_multipart(&app, LINUX_CID, &empty, &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let (entered, ready) = tokio::sync::oneshot::channel();
    let held = tokio::task::spawn_blocking(move || {
        entered.send(()).unwrap();
        rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
    });
    ready.await.unwrap();
    let mut pending = std::pin::pin!(send_json(&app, Method::POST, start, LINUX_CID, body()));
    tokio::select! {biased;
        result=&mut pending=>panic!("unexpected scan result {result:?}"),
        _=tokio::task::yield_now()=>{}
    }
    drop(live.retire(&Removal {
        certificates: [[0x11; 32]].into(),
        generations: Default::default(),
    }));
    solstone_core_photos_library::revoke_device(root, LINUX_CID).unwrap();
    tx.send(()).unwrap();
    held.await.unwrap();
    let (status, response) = pending.await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{response}");
    assert!(!state(LINUX_CID).exists());
    assert!(state(OTHER_CID).exists());
    let (status, _) = post_multipart(&app, LINUX_CID, &empty, &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
