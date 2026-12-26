// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Isolated integration coverage for standalone read-only Convey.
//!
//! Lives in its own Cargo integration target (dedicated OS process) because it
//! toggles process-global `solstone_core_journal_io::set_read_only_locks`,
//! applies Unix `chmod -R a-w` permissions, and binds a real loopback TCP
//! listener via `bind_read_only`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_shell::{
    bind_read_only, read_only_router, run_convey_read_only_from_executable_dir,
};
use solstone_core_entity::faceprints as fp;
use solstone_core_journal_io::{LockOptions, set_read_only_locks};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tower::ServiceExt;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileMeta {
    is_dir: bool,
    bytes: Vec<u8>,
    mtime_nanos: u128,
}

fn snapshot_tree(root: &Path) -> BTreeMap<PathBuf, FileMeta> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, FileMeta>) {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .expect("read_dir")
            .map(|entry| entry.expect("dir entry"))
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let rel = path
                .strip_prefix(base)
                .expect("relative path")
                .to_path_buf();
            let meta = fs::symlink_metadata(&path).expect("metadata");
            let mtime_nanos = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos());
            out.insert(
                rel,
                FileMeta {
                    is_dir: meta.is_dir(),
                    bytes: if meta.is_file() {
                        fs::read(&path).expect("file bytes")
                    } else {
                        Vec::new()
                    },
                    mtime_nanos,
                },
            );
            if meta.is_dir() {
                walk(base, &path, out);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn write_file(root: &Path, relative: &str, bytes: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn seed_folder_photos_collection_with_receipt_shard(root: &Path) {
    use solstone_core_format::photo_collection::{
        CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, CloudAvailability,
        FolderOriginSignal, FolderPhotoCandidate,
    };
    use solstone_core_photos_library::{
        FolderScanStartRequest, default_photo_receipt_store, folder_scan_batch, folder_scan_finish,
        folder_scan_start,
    };
    let cid = "sha256:9999999999999999999999999999999999999999999999999999999999999999";
    let fid = "f-ro";
    folder_scan_start(
        root,
        cid,
        FolderScanStartRequest {
            folder_id: fid.to_owned(),
            scan_id: Some("s-ro".to_owned()),
            activate: true,
            display_name: Some("Read Only Photos".to_owned()),
            device_name: Some("Laptop".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: 1,
            interpretation: None,
            keep_originals: None,
            facet: None,
            recognized_export: None,
        },
    )
    .expect("seed folder scan_start");
    let cand = FolderPhotoCandidate {
        candidate_id: "ro-cand-1".to_owned(),
        item_id: "ro-cand-1".to_owned(),
        relative_path: "ro.jpg".to_owned(),
        media_type: "photo".to_owned(),
        capture_time: CaptureTimeEvidence::ExactInstant {
            instant: "2026-06-10T12:00:00Z".to_owned(),
            recorded_offset_seconds: Some(0),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
        origin_signal: FolderOriginSignal::TrustedCameraFolder,
        availability: CloudAvailability::LocalAvailable,
        file_bytes: Some(1024),
        revision: Some("r1".to_owned()),
        ..FolderPhotoCandidate::default()
    };
    folder_scan_batch(root, cid, fid, Some("s-ro"), 0, vec![cand], Some(1))
        .expect("seed folder scan_batch");
    let store = default_photo_receipt_store(root);
    folder_scan_finish(
        root,
        cid,
        fid,
        Some("s-ro"),
        Some(1),
        None,
        Some("authorized"),
        Some(0),
        None,
        store.as_ref(),
    )
    .expect("seed folder scan_finish");
    // Seed a real receipt shard in config/photos/received/ and remove all `.lock` sidecars
    // so read-only GETs exercise actual shard lookup with zero lock creation.
    use solstone_core_format::photo_collection::{
        DigestEvidence, DigestTrust, IdentityResolutionState, PhotoCollectionRef,
        PhotoSegmentCoordinate, RenditionIdentity, RenditionKind, TypedDigest,
    };
    use solstone_core_segment::photo_receipt::{
        PhotoReceiptRequest, PhotoSourceRef, ReceiptAliasKey,
    };
    let seg_path = root
        .join("chronicle")
        .join("20260610")
        .join("photos")
        .join("120000_000");
    fs::create_dir_all(&seg_path).unwrap();
    fs::write(seg_path.join("library_photo.jpg"), b"\xff\xd8\xff\xe0ro").unwrap();
    let alias = ReceiptAliasKey::FolderItem {
        device_cid: cid.to_owned(),
        folder_id: fid.to_owned(),
        item_id: "ro-cand-1".to_owned(),
    };
    store
        .record_photo_receipt(
            &PhotoReceiptRequest {
                source_ref: PhotoSourceRef {
                    alias,
                    collection: Some(PhotoCollectionRef::Folder {
                        device_cid: cid.to_owned(),
                        folder_id: fid.to_owned(),
                    }),
                    coordinate: PhotoSegmentCoordinate {
                        day: "20260610".to_owned(),
                        stream: "photos".to_owned(),
                        segment: "120000_000".to_owned(),
                    },
                    facet: None,
                    folder_event: None,
                },
                additional_aliases: Vec::new(),
                received_at: "2026-06-15T11:00:00Z".to_owned(),
                receipt_id: Some("rcpt-ro-1".to_owned()),
                rendition: RenditionIdentity {
                    rendition_kind: RenditionKind::Preview,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                digests: DigestEvidence {
                    original: None,
                    rendition: None,
                    preview: Some(TypedDigest {
                        sha256: "a".repeat(64),
                        bytes: Some(6),
                        trust: DigestTrust::JournalVerifiedPreview,
                    }),
                    resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                },
            },
            &|_| false,
        )
        .expect("seed real photo receipt shard");
    let _ = fs::remove_file(
        root.join("config")
            .join("photos")
            .join("received")
            .join(".lock"),
    );
    if let Ok(entries) = fs::read_dir(root.join("config").join("photos-collections")) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.ends_with(".lock"))
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

fn seed_established_journal_with_entity_and_faces(root: &Path) {
    write_file(
        root,
        "config/journal.json",
        br#"{"setup":{"completed_at":1767225600},"timezone":"UTC","faces":{"enabled":true},"folder_photos":{"enabled":true}}"#,
    );
    write_file(
        root,
        "entities/alice/entity.json",
        br#"{"id":"alice","name":"Alice Example","type":"Person"}"#,
    );
    let faces: Vec<_> = (0..5)
        .map(|i| {
            let mut embedding = vec![0.0_f32; 128];
            embedding[0] = 0.8;
            embedding[i + 1] = 0.6;
            let key = fp::FaceKey {
                day: "20260615".into(),
                stream: "screen".into(),
                stream_layout: "named".into(),
                segment_key: format!("{i:06}_300"),
                source_name: "screen.webm".into(),
                frame_id: i as u64,
                face_idx: 0,
            };
            let crop = format!(
                "{}-crops/{i}-0-test.jpg",
                fp::accumulation::source_prefix("screen.webm")
            );
            let crop_full = fp::crop_path(root, &key, &crop).unwrap();
            fs::create_dir_all(crop_full.parent().unwrap()).unwrap();
            fs::write(&crop_full, b"\xff\xd8\xff\xe0synthetic-jpeg").unwrap();
            fp::Face {
                embedding,
                metadata: fp::Metadata {
                    schema_version: 1,
                    key,
                    activities: BTreeSet::new(),
                    source: fp::Source::Anchored,
                    label_text: None,
                    quality: 0.9,
                    det_score: 0.95,
                    face_w: 100.0,
                    category: "meeting".into(),
                    crop: Some(crop),
                    added_at: "2026-06-15T12:00:00Z".into(),
                    rejected: false,
                },
            }
        })
        .collect();
    fp::reconcile(
        root,
        &json!(["work", "20260615", "meeting"]).to_string(),
        &fp::Encoder {
            id: "synthetic".into(),
            sha256: "0".repeat(64),
            width: 128,
        },
        &BTreeMap::from([("alice".into(), faces)]),
    )
    .expect("seed faceprints archive");
    // Seed sync state and an existing Plaud lock sidecar so `/app/sources/api/catalog`
    // proves zero lock creation or file mutation even before `set_read_only_locks(true)`.
    write_file(
        root,
        "config/email/state.json",
        br#"{"phase":"not_connected","scan_complete":false,"scan_paused":false,"scan_checked":0,"scan_total":0,"scan_sent_found":0,"scan_eligible_sent":0,"fetching_active":false,"fetch_done":0,"fetch_total":0,"file_history_done":0,"file_history_total":0}"#,
    );
    write_file(root, "imports/granola-source.json", br#"{"notes":{}}"#);
    write_file(root, "imports/garmin-source.json", br#"{"runs":[]}"#);
    write_file(root, "imports/plaud.json.lock", b"");
    write_file(
        root,
        "config/photos-library/state.json",
        br#"{"schema":1,"scan_active":false,"scan_complete":false,"scan_paused":false,"scan_items_checked":0,"scan_items_total":0,"paused":false}"#,
    );
    seed_folder_photos_collection_with_receipt_shard(root);
    // Remove lock sidecars left behind by seeding so read-only checks start clean.
    let _ = fs::remove_dir_all(root.join("health/locks"));
    let _ = fs::remove_file(root.join("entities/alice/faceprints.npz.lock"));
}

/// Files an ordinary journal repairs when a page reads them: a damaged
/// awareness state, a log row cut off inside a character, a facet that isn't
/// one, and a health marker that isn't one, on a day older than the days that
/// are always scanned.
fn seed_damaged_files(root: &Path) {
    write_file(
        root,
        "config/journal.json",
        br#"{"setup":{"completed_at":1767225600},"timezone":"UTC"}"#,
    );
    write_file(root, "awareness/current.json", b"{ not json");
    write_file(root, "facets/odd/facet.json", b"[]");
    write_file(
        root,
        "awareness/20261222.jsonl",
        b"{\"n\":1}\n{\"n\":\"\xe2\x82\n{\"n\":2}\n",
    );
    write_file(root, "chronicle/20260409/120000_60/screen.jsonl", b"{}\n");
    write_file(
        root,
        "chronicle/20260409/health/stream.updated",
        b"not a marker",
    );
    for day in 10..=30 {
        fs::create_dir_all(root.join(format!("chronicle/202604{day}"))).unwrap();
    }
    for day in 1..=15 {
        fs::create_dir_all(root.join(format!("chronicle/202605{day:02}"))).unwrap();
    }
}

/// Browsing answers as an ordinary journal would and leaves damaged files as
/// they are, on media that can be written and on media that can't. The caller
/// has turned read-only mode on.
async fn browsing_leaves_damaged_files_as_they_are() {
    for writable in [true, false] {
        let journal = tempfile::TempDir::new_in("/var/tmp").unwrap();
        seed_damaged_files(journal.path());
        #[cfg(unix)]
        let _guard = (!writable).then(|| ReadOnlyTreeGuard::lock_tree(journal.path()));
        let before = snapshot_tree(journal.path());
        let app = read_only_router(
            journal.path().to_path_buf(),
            Some("2026-12-22T12:00:00Z".parse().unwrap()),
            vec![],
        );
        let mut answers = Vec::new();
        for path in [
            "/app/awareness/api/state",
            "/app/awareness/api/log?day=20261222",
            "/app/health/api/media-backlog",
            "/app/entities/api/journal",
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::get(path)
                        .header(header::HOST, "localhost")
                        .extension(AccessBasis::Localhost)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::OK,
                "writable={writable} {path}"
            );
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            answers.push(serde_json::from_slice::<Value>(&body).unwrap());
        }
        assert_eq!(answers[0], json!({}), "writable={writable}");
        assert_eq!(
            answers[1],
            json!({"items": [{"n": 1}, {"n": 2}], "total": 2}),
            "writable={writable}"
        );
        assert_eq!(
            answers[2]["segment_backlog"]["not_sensed"], 1,
            "writable={writable}"
        );
        assert_eq!(snapshot_tree(journal.path()), before, "writable={writable}");
    }
}

#[cfg(unix)]
struct ReadOnlyTreeGuard(PathBuf);

#[cfg(unix)]
impl ReadOnlyTreeGuard {
    fn lock_tree(root: &Path) -> Self {
        fn chmod_readonly(dir: &Path) {
            for entry in fs::read_dir(dir).expect("read_dir for chmod") {
                let path = entry.expect("dir entry").path();
                let meta = fs::symlink_metadata(&path).expect("metadata");
                if meta.is_dir() {
                    chmod_readonly(&path);
                    let mode = meta.permissions().mode() & !0o222;
                    fs::set_permissions(&path, fs::Permissions::from_mode(mode))
                        .expect("chmod dir a-w");
                } else {
                    let mode = meta.permissions().mode() & !0o222;
                    fs::set_permissions(&path, fs::Permissions::from_mode(mode))
                        .expect("chmod file a-w");
                }
            }
        }
        chmod_readonly(root);
        let root_mode = fs::symlink_metadata(root).unwrap().permissions().mode() & !0o222;
        fs::set_permissions(root, fs::Permissions::from_mode(root_mode)).expect("chmod root a-w");
        Self(root.to_path_buf())
    }
}

#[cfg(unix)]
impl Drop for ReadOnlyTreeGuard {
    fn drop(&mut self) {
        fn restore_writable(dir: &Path) {
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o755));
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if let Ok(meta) = fs::symlink_metadata(&path) {
                        if meta.is_dir() {
                            restore_writable(&path);
                        } else {
                            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o644));
                        }
                    }
                }
            }
        }
        restore_writable(&self.0);
    }
}

#[tokio::test]
async fn read_only_convey_zero_writes_startup_refusals_locks_and_live_tcp() {
    // 1. Writable-journal zero-write startup & browse proof.
    let writable = tempfile::TempDir::new_in("/var/tmp").unwrap();
    write_file(
        writable.path(),
        "config/journal.json",
        br#"{"setup":{"completed_at":1767225600},"timezone":"UTC","folder_photos":{"enabled":true}}"#,
    );
    seed_folder_photos_collection_with_receipt_shard(writable.path());
    // Plant expired .trash entry, activity JSONL without BODY_ENTRIES_QUEUED, and export staging stub.
    write_file(
        writable.path(),
        ".trash/20200101_old/marker.txt",
        b"must not be swept in read-only mode",
    );
    write_file(
        writable.path(),
        "facets/work/activities/20260615.jsonl",
        b"{\"id\":\"a1\",\"facet\":\"work\",\"day\":\"20260615\",\"type\":\"activity\",\"summary\":\"Walk\",\"start\":\"09:00\",\"end\":\"09:30\",\"segments\":[\"090000_300\"]}\n",
    );
    write_file(
        writable.path(),
        "health/exports/orphan.part",
        b"must not be reaped in read-only mode",
    );
    let before_writable = snapshot_tree(writable.path());
    let writable_app = read_only_router(
        writable.path().to_path_buf(),
        Some("2026-06-15T12:00:00Z".parse().unwrap()),
        vec![],
    );
    for path in [
        "/",
        "/api/shell",
        "/app/memories/",
        "/app/items/api/list",
        "/app/import/api/sources",
        "/app/sources/photos",
        "/app/sources/photos/api/state",
        "/app/sources/photos/api/photos",
        "/app/sources/folders/f-ro",
        "/app/sources/api/folders",
        "/app/sources/api/folders/f-ro/photos/status?device_cid=sha256%3A9999999999999999999999999999999999999999999999999999999999999999",
        "/app/sources/api/catalog",
        "/app/export/api/state",
        "/app/backup/status",
        "/app/backup/offload/status",
    ] {
        let resp = writable_app
            .clone()
            .oneshot(
                Request::get(path)
                    .header(header::HOST, "localhost")
                    .extension(AccessBasis::Localhost)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "writable browse {path}");
    }
    let after_writable = snapshot_tree(writable.path());
    assert_eq!(
        before_writable, after_writable,
        "read-only router construction and browsing must perform zero writes even on a writable journal"
    );

    // 2. Startup precondition failures return Err cleanly (never panic).
    let unestablished = tempfile::TempDir::new_in("/var/tmp").unwrap();
    let unest_err = bind_read_only(
        unestablished.path().to_path_buf(),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        0,
        None,
        vec![],
    )
    .await
    .err()
    .expect("unestablished journal must refuse startup");
    assert!(
        unest_err.contains("not established"),
        "unexpected unestablished error: {unest_err}"
    );

    let missing_roots_dir = tempfile::TempDir::new_in("/var/tmp").unwrap();
    let roots_err = run_convey_read_only_from_executable_dir(
        writable.path().to_path_buf(),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        18442,
        None,
        vec![],
        missing_roots_dir.path(),
    )
    .expect_err("missing packaged TalentRoots must fail cleanly without panicking");
    assert!(!roots_err.is_empty());

    // 3. Unix chmod -R a-w negative control -> enable read-only locks -> positive proof.
    let ro_dir = tempfile::TempDir::new_in("/var/tmp").unwrap();
    seed_established_journal_with_entity_and_faces(ro_dir.path());
    #[cfg(unix)]
    let _ro_guard = ReadOnlyTreeGuard::lock_tree(ro_dir.path());
    let before_ro = snapshot_tree(ro_dir.path());

    #[cfg(unix)]
    {
        set_read_only_locks(false);

        // Negative control: before enabling read-only locks, sidecar lock and entity detail fail on a-w tree.
        assert!(
            solstone_core_journal_io::hold_lock(
                ro_dir.path().join("health/locks/entity-trust"),
                LockOptions::default(),
            )
            .is_err(),
            "hold_lock must fail on chmod a-w before set_read_only_locks(true)"
        );
        let ro_app_before = read_only_router(
            ro_dir.path().to_path_buf(),
            Some("2026-06-15T12:00:00Z".parse().unwrap()),
            vec![],
        );
        let entity_before = ro_app_before
            .clone()
            .oneshot(
                Request::get("/app/entities/api/journal/entity/alice")
                    .header(header::HOST, "localhost")
                    .extension(AccessBasis::Localhost)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_ne!(
            entity_before.status(),
            StatusCode::OK,
            "entity detail must fail on chmod a-w before read-only locks are enabled"
        );
        // `/app/sources/api/catalog` and folder-photo GET routes must succeed even before read-only
        // locks are enabled because every status reader they invoke is strictly lock-free.
        for lock_free_path in [
            "/app/sources/api/catalog",
            "/app/sources/api/folders",
            "/app/sources/api/folders/f-ro/photos/status?device_cid=sha256%3A9999999999999999999999999999999999999999999999999999999999999999",
            "/app/sources/folders/f-ro",
        ] {
            let resp_before = ro_app_before
                .clone()
                .oneshot(
                    Request::get(lock_free_path)
                        .header(header::HOST, "localhost")
                        .extension(AccessBasis::Localhost)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                resp_before.status(),
                StatusCode::OK,
                "{lock_free_path} must succeed lock-free on chmod a-w even before set_read_only_locks(true)"
            );
        }
    }

    // Enable read-only locks for the remainder of this isolated test process.
    set_read_only_locks(true);

    // Ordinary locks succeed without creating files; validation & checkpoints still enforce.
    let lock_excl = solstone_core_journal_io::hold_lock(
        ro_dir.path().join("health/locks/entity-trust"),
        LockOptions::default(),
    )
    .expect("hold_lock succeeds in read-only lock mode");
    assert_eq!(
        lock_excl.path(),
        ro_dir.path().join("health/locks/entity-trust")
    );
    drop(lock_excl);

    let lock_shared = solstone_core_journal_io::hold_shared_lock(
        ro_dir.path().join("entities/alice/faceprints.npz"),
        LockOptions::default(),
    )
    .expect("hold_shared_lock succeeds in read-only lock mode");
    drop(lock_shared);

    assert!(
        solstone_core_journal_io::hold_lock_checked(
            ro_dir.path().join("health/locks/entity-trust"),
            LockOptions::default(),
            &|| Err("checkpoint refused".to_owned()),
        )
        .is_err(),
        "failing checkpoint must still return Err in read-only lock mode"
    );

    #[cfg(unix)]
    {
        let parent_dir = fs::File::open(ro_dir.path().join("entities/alice")).unwrap();
        let bound = solstone_core_journal_io::hold_lock_bound_checked(
            &parent_dir,
            std::ffi::OsStr::new("faceprints.npz"),
            &ro_dir.path().join("entities/alice"),
            LockOptions::default(),
            true,
            &|| Ok(()),
        )
        .expect("hold_lock_bound_checked succeeds in read-only lock mode");
        drop(bound);

        assert!(
            solstone_core_journal_io::hold_lock_bound_checked(
                &parent_dir,
                std::ffi::OsStr::new("../escape"),
                &ro_dir.path().join("entities/alice"),
                LockOptions::default(),
                true,
                &|| Ok(()),
            )
            .is_err(),
            "invalid lock name must still return Err in read-only lock mode"
        );

        assert!(
            solstone_core_journal_io::hold_lock_bound_checked(
                &parent_dir,
                std::ffi::OsStr::new("faceprints.npz"),
                &ro_dir.path().join("entities/alice"),
                LockOptions::default(),
                true,
                &|| Err("bound checkpoint refused".to_owned()),
            )
            .is_err(),
            "failing bound checkpoint must still return Err in read-only lock mode"
        );

        // hold_exclusive_parent_lock_bound_checked MUST NOT bypass or panic; it fails closed on a-w.
        assert!(
            solstone_core_journal_io::hold_exclusive_parent_lock_bound_checked(
                &parent_dir,
                std::ffi::OsStr::new("faceprints.npz"),
                &ro_dir.path().join("entities/alice"),
                LockOptions::default(),
                &|| Ok(()),
            )
            .is_err(),
            "hold_exclusive_parent_lock_bound_checked must fail closed on a-w even when read-only locks are enabled"
        );
    }

    // Positive browse proof on chmod a-w fixture: shell, entity detail, faces, portrait, year all 200; POST 405.
    let ro_app = read_only_router(
        ro_dir.path().to_path_buf(),
        Some("2026-06-15T12:00:00Z".parse().unwrap()),
        vec![],
    );
    for path in [
        "/",
        "/api/shell",
        "/app/entities/api/journal/entity/alice",
        "/app/entities/api/journal/entity/alice/faces",
        "/app/entities/api/journal/entity/alice/photo",
        "/app/year/api/view?year=2026",
        "/app/items/api/list",
        "/app/items/api/list?limit=0",
        "/app/sources/api/catalog",
    ] {
        let resp = ro_app
            .clone()
            .oneshot(
                Request::get(path)
                    .header(header::HOST, "localhost")
                    .extension(AccessBasis::Localhost)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "read-only browse {path}");
        let body = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        assert!(!body.is_empty(), "expected non-empty payload for {path}");
    }

    let post_resp = ro_app
        .oneshot(
            Request::post("/api/shell/pins")
                .header(header::HOST, "localhost")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(post_resp.status(), StatusCode::METHOD_NOT_ALLOWED);
    let post_body: Value =
        serde_json::from_slice(&to_bytes(post_resp.into_body(), usize::MAX).await.unwrap())
            .unwrap();
    assert_eq!(post_body["reason_code"], "read_only");

    // 4. Production bind_read_only TCP loopback listener + HTTP/1 round-trip + clean shutdown.
    let handle = bind_read_only(
        ro_dir.path().to_path_buf(),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        0,
        Some("2026-06-15T12:00:00Z".parse().unwrap()),
        vec!["demo.solstone.app".to_owned()],
    )
    .await
    .expect("bind_read_only binds 127.0.0.1:0");

    let mut get_stream = tokio::net::TcpStream::connect(handle.addr())
        .await
        .expect("connect to read-only listener");
    get_stream
        .write_all(
            b"GET /api/shell HTTP/1.1\r\nHost: demo.solstone.app\r\nConnection: close\r\n\r\n",
        )
        .await
        .unwrap();
    let mut get_buf = Vec::new();
    get_stream.read_to_end(&mut get_buf).await.unwrap();
    let get_text = String::from_utf8_lossy(&get_buf);
    assert!(
        get_text.starts_with("HTTP/1.1 200 OK"),
        "expected 200 OK over TCP, got: {}",
        get_text.lines().next().unwrap_or("")
    );

    let mut post_stream = tokio::net::TcpStream::connect(handle.addr())
        .await
        .expect("connect for POST");
    post_stream
        .write_all(
            b"POST /api/shell/pins HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        )
        .await
        .unwrap();
    let mut post_buf = Vec::new();
    post_stream.read_to_end(&mut post_buf).await.unwrap();
    let post_text = String::from_utf8_lossy(&post_buf);
    assert!(
        post_text.starts_with("HTTP/1.1 405 Method Not Allowed"),
        "expected 405 over TCP, got: {}",
        post_text.lines().next().unwrap_or("")
    );

    handle.shutdown().await;

    assert!(
        !ro_dir.path().join("health/convey.port").exists(),
        "read-only convey must never write health/convey.port"
    );
    let after_ro = snapshot_tree(ro_dir.path());
    assert_eq!(
        before_ro, after_ro,
        "journal tree must be byte-for-byte unchanged after all read-only operations"
    );

    // 5. Files an ordinary journal would repair while they are read.
    browsing_leaves_damaged_files_as_they_are().await;
}
