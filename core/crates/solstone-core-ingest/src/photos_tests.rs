// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
use solstone_core_ingest_resolve::IngestNotifier;
use solstone_core_photos_library::types::{
    AssetAlbumRef, RangeSpec, SMART_CAPTURED_BY_ME, SMART_RECENTLY_SAVED, ScanAssetRow,
    SmartAlbumCatalogEntry,
};
use solstone_core_photos_library::{PhotoReceipt, holding_root, record_received};
use solstone_core_sol_link::client_status::{
    ClientAssessment, ClientCaptureState, ClientInspection, SourceDelivery, inspect_clients_at,
};
use solstone_core_sol_link::ledger::{
    AuthorizationLedger, ClientActivity, ClientEntry, ClientRole, DeviceActivityRead, SourceRecord,
    read_device_activity,
};
use tower::ServiceExt;

use super::*;
use crate::router::api_router_with_pdf;
use crate::validation::PROTOCOL_HEADER;

const PHONE: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
/// The committed reduced copy every upload here sends.
const JPEG: &[u8] = include_bytes!("../tests/fixtures/library_photo.jpg");
/// The published answers a device reads.
const WIRE: &str =
    include_str!("../../../../docs/openapi/client-ingest-contract/fixtures/wire-behavior.json");
/// Where the library's capture time places `own` and `saved`.
const DAY: &str = "20261119";
const SEGMENT: &str = "180000_0";
/// 2026-11-30, after every capture here.
const NOW_MS: i64 = 1_796_000_000_000;

// ---- receipt result to answer -------------------------------------------

fn row_id(row: &PhotosRow) -> &'static str {
    match row {
        PhotosRow::Ok(_) => "ok",
        PhotosRow::DuplicateExisting(_) => "duplicate_existing",
        PhotosRow::DuplicateNone => "duplicate_none",
        PhotosRow::NotWanted => "not_wanted",
        PhotosRow::SelectionPending => "selection_pending",
        PhotosRow::Invalid => "invalid",
        PhotosRow::Retry => "retry",
    }
}

fn at(day: &str, segment: &str) -> AcceptedSegment {
    AcceptedSegment {
        day: day.to_owned(),
        name: segment.to_owned(),
    }
}

fn received(duplicate: bool, settled: Option<CopyIngestOutcome>) -> CopyIngestOutcome {
    CopyIngestOutcome::Received {
        day: DAY.to_owned(),
        stream: "photos".to_owned(),
        segment: SEGMENT.to_owned(),
        duplicate,
        receipt_id: "receipt".to_owned(),
        settled: settled.map(Box::new),
    }
}

#[test]
fn every_receipt_result_maps_to_its_named_row() {
    let here = || at(DAY, SEGMENT);
    let accepted = || DeviceActivity::Accepted(here());
    let already = || CopyIngestOutcome::AlreadyReceived {
        day: DAY.to_owned(),
        stream: "photos".to_owned(),
        segment: SEGMENT.to_owned(),
    };
    let left_out = || CopyIngestOutcome::LeftOut {
        reason: "noise".to_owned(),
    };
    type Case = (
        Result<CopyIngestOutcome, PhotoCopyError>,
        &'static str,
        DeviceActivity,
        bool,
    );
    let cases: Vec<Case> = vec![
        (Ok(received(false, None)), "ok", accepted(), true),
        (
            Ok(received(true, None)),
            "duplicate_existing",
            accepted(),
            true,
        ),
        (
            Ok(received(true, Some(already()))),
            "duplicate_existing",
            accepted(),
            false,
        ),
        (
            Ok(received(true, Some(left_out()))),
            "duplicate_existing",
            accepted(),
            false,
        ),
        (
            Ok(CopyIngestOutcome::Landed {
                day: DAY.to_owned(),
                stream: "photos".to_owned(),
                segment: SEGMENT.to_owned(),
            }),
            "duplicate_existing",
            accepted(),
            false,
        ),
        (Ok(already()), "duplicate_existing", accepted(), false),
        (
            Ok(left_out()),
            "duplicate_none",
            DeviceActivity::Unrecorded,
            false,
        ),
        (
            Err(PhotoCopyError::NotWanted("no".to_owned())),
            "not_wanted",
            DeviceActivity::Unrecorded,
            false,
        ),
        (
            Err(PhotoCopyError::SelectionPending("later".to_owned())),
            "selection_pending",
            DeviceActivity::Unrecorded,
            false,
        ),
        (
            Err(PhotoCopyError::Invalid("bad".to_owned())),
            "invalid",
            DeviceActivity::Rejected(ReasonCode::EnvelopeInvalid),
            false,
        ),
        (
            Err(PhotoCopyError::Retry("busy".to_owned())),
            "retry",
            DeviceActivity::Rejected(ReasonCode::JournalWriteFailed),
            false,
        ),
    ];
    for (result, row, activity, notify) in cases {
        let label = format!("{result:?}");
        let answer = photos_answer(result);
        assert_eq!(row_id(&answer.row), row, "{label}");
        assert_eq!(answer.device_activity, activity, "{label}");
        assert_eq!(answer.notify, notify, "{label}");
        if let PhotosRow::Ok(named) | PhotosRow::DuplicateExisting(named) = &answer.row {
            assert_eq!(*named, here(), "{label}");
        }
    }
}

// ---- a journal, a phone and its uploads ---------------------------------

#[derive(Default)]
struct Spy {
    notices: Mutex<Vec<Value>>,
    fail: AtomicBool,
}

impl Spy {
    fn notices(&self) -> Vec<Value> {
        self.notices.lock().unwrap().clone()
    }
}

impl IngestNotifier for Spy {
    fn notify(
        &self,
        notice: &IngestNotice<'_>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.notices.lock().unwrap().push(json!({
            "cid": notice.cid,
            "source": notice.source,
            "stream": notice.stream,
            "day": notice.day,
            "segment": notice.segment,
            "files": notice.files,
            "meta": notice.meta,
        }));
        if self.fail.load(Ordering::SeqCst) {
            return Err("bus unavailable".into());
        }
        Ok(())
    }
}

struct Phone {
    _dir: tempfile::TempDir,
    root: PathBuf,
    spy: Arc<Spy>,
    app: Router,
}

/// A journal with the phone paired and nothing set up for photos.
fn phone() -> Phone {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    // `DAY`/`SEGMENT` are UTC. Without a zone the journal takes this computer's.
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        json!({"identity": {"timezone": "UTC"}}).to_string(),
    )
    .unwrap();
    AuthorizationLedger::new(&root)
        .add(ClientEntry::new(
            PHONE,
            "Phone",
            "2026-11-01T00:00:00Z",
            "phone-1",
            ClientRole::Roleless,
        ))
        .unwrap();
    let spy = Arc::new(Spy::default());
    let app = api_router_with_pdf(
        &root,
        spy.clone(),
        Arc::new(|| NOW_MS),
        Arc::new(crate::folder::SystemFolderPdfReader),
    );
    Phone {
        _dir: dir,
        root,
        spy,
        app,
    }
}

/// A journal whose photos source has scanned the library and chosen it all:
/// `own` is kept and `saved` waits on a face check, both captured at
/// `DAY`/`SEGMENT`.
fn chosen() -> Phone {
    let phone = phone();
    let row = |id: &str, subtype: i64| ScanAssetRow {
        id: id.to_owned(),
        captured_at: Some("2026-11-19T18:00:00Z".to_owned()),
        media_type: "photo".to_owned(),
        favorite: subtype == SMART_CAPTURED_BY_ME,
        albums: vec![AssetAlbumRef {
            id: format!("sa-{subtype}"),
            kind: "smart".to_owned(),
            subtype,
            title: None,
        }],
        ..ScanAssetRow::default()
    };
    let catalog = [SMART_CAPTURED_BY_ME, SMART_RECENTLY_SAVED]
        .into_iter()
        .map(|subtype| SmartAlbumCatalogEntry {
            id: format!("sa-{subtype}"),
            subtype,
            title: None,
            count: 1,
        })
        .collect();
    let root = &phone.root;
    solstone_core_photos_library::scan_start(
        root,
        "phone",
        "Phone",
        "iphone",
        "authorized",
        2,
        catalog,
    )
    .unwrap();
    solstone_core_photos_library::scan_batch(
        root,
        "phone",
        0,
        vec![
            row("own", SMART_CAPTURED_BY_ME),
            row("saved", SMART_RECENTLY_SAVED),
        ],
        Some(2),
    )
    .unwrap();
    solstone_core_photos_library::scan_finish(root, "phone", Some(2), None, None, None).unwrap();
    solstone_core_photos_library::choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
    phone
}

/// A photos envelope for `asset`, with an advisory coordinate the journal
/// ignores.
fn photo(asset: &str) -> Value {
    json!({
        "source": "photos",
        "day": "20200101",
        "segment": "000000_1",
        "files": [{"submitted": "library_photo.jpg"}],
        "meta": {"photo": {"v": 1, "asset_id": asset}},
    })
}

fn multipart(envelope: &Value, files: &[(&str, &[u8])]) -> (String, Vec<u8>) {
    let boundary = "photos-boundary";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"envelope\"\r\n\r\n{envelope}\r\n"
        )
        .as_bytes(),
    );
    for (name, bytes) in files {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"{name}\"\r\nContent-Type: image/jpeg\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

impl Phone {
    async fn send_parts(&self, envelope: Value, files: &[(&str, &[u8])]) -> (StatusCode, Value) {
        let (content_type, body) = multipart(&envelope, files);
        let mut request = Request::builder()
            .method("POST")
            .uri("/app/devices/ingest")
            .header(header::CONTENT_TYPE, content_type)
            .header(PROTOCOL_HEADER, "3")
            .body(Body::from(body))
            .unwrap();
        request.extensions_mut().insert(AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(PHONE).unwrap(),
            leaf_spki: vec![0x30, 0x00],
        });
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    async fn send(&self, envelope: Value) -> (StatusCode, Value) {
        let name = envelope["files"][0]["submitted"]
            .as_str()
            .unwrap_or("library_photo.jpg")
            .to_owned();
        self.send_parts(envelope, &[(&name, JPEG)]).await
    }

    fn segment_dir(&self) -> PathBuf {
        self.root
            .join("chronicle")
            .join(DAY)
            .join("photos")
            .join(SEGMENT)
    }

    fn wanted_state(&self) -> Option<Vec<u8>> {
        fs::read(holding_root(&self.root).join("wanted/state.json")).ok()
    }

    fn devices(&self) -> Option<Vec<u8>> {
        fs::read(self.root.join("link/devices.json")).ok()
    }

    fn activity(&self) -> ClientActivity {
        let DeviceActivityRead::Present(activity) =
            read_device_activity(&self.root.join("link/devices.json"))
        else {
            panic!("expected device activity");
        };
        activity.get(PHONE).cloned().expect("phone activity")
    }

    fn assessment(&self) -> ClientAssessment {
        let ClientInspection::Ready { clients, .. } = inspect_clients_at(&self.root, NOW_MS) else {
            panic!("expected paired clients");
        };
        clients
            .into_iter()
            .find(|client| client.cid == PHONE)
            .expect("phone assessment")
    }

    /// Whether the phone's photos row and the phone itself read rejected.
    fn reads_rejected(&self) -> (bool, bool) {
        let assessment = self.assessment();
        let photos = assessment
            .source_delivery
            .get("photos")
            .is_some_and(|row| row.state == SourceDelivery::NeedsAttention);
        (
            photos,
            assessment.capture_state == ClientCaptureState::Degraded,
        )
    }

    /// The receipt the journal holds for the photo at `DAY`/`SEGMENT`.
    fn receipt(&self) -> PhotoReceipt {
        let input: Value = serde_json::from_slice(
            &fs::read(self.segment_dir().join("library_photo_input.json")).unwrap(),
        )
        .unwrap();
        serde_json::from_value(input["receipt"].clone()).unwrap()
    }

    fn config(&self, config: &str) {
        fs::create_dir_all(self.root.join("config")).unwrap();
        fs::write(self.root.join("config/journal.json"), config).unwrap();
    }
}

fn published(row: &str) -> Value {
    let wire: Value = serde_json::from_str(WIRE).unwrap();
    let id = format!("declared.client.ingestUpload.photos.{row}");
    wire["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("no published case {id}"))
        .clone()
}

/// Everything an answer is pinned by: it drops exactly the fields a device
/// never reads.
fn pinned(mut body: Value) -> Value {
    let fields = body.as_object_mut().expect("an answer is an object");
    for unpinned in ["error", "detail", "message", "meta"] {
        fields.remove(unpinned);
    }
    body
}

#[track_caller]
fn assert_published(row: &str, (status, body): (StatusCode, Value)) {
    let case = published(row);
    assert_eq!(
        u64::from(status.as_u16()),
        case["provenance"]["http_status"].as_u64().unwrap(),
        "{row}: {body}"
    );
    assert_eq!(pinned(body), pinned(case["payload"].clone()), "{row}");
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

/// The file parts of one upload.
type Parts = Vec<(&'static str, &'static [u8])>;

/// Envelopes a photos upload refuses as `invalid`, each by one broken rule.
fn malformed() -> Vec<(&'static str, Value, Parts)> {
    let with_photo = |meta_photo: Value| {
        let mut envelope = photo("own");
        envelope["meta"]["photo"] = meta_photo;
        envelope
    };
    let mut two = photo("own");
    two["files"] = json!([{"submitted": "library_photo.jpg"}, {"submitted": "photo.jpg"}]);
    let mut renamed = photo("own");
    renamed["files"] = json!([{"submitted": "photo.jpg"}]);
    let mut screenshot_meta = photo("own");
    screenshot_meta["meta"]["screenshot"] = json!({"v": 1});
    let mut folder_meta = photo("own");
    folder_meta["meta"]["folder"] = json!({});
    let one: Parts = vec![("library_photo.jpg", JPEG)];
    vec![
        (
            "two parts",
            two,
            vec![("library_photo.jpg", JPEG), ("photo.jpg", JPEG)],
        ),
        ("another name", renamed, vec![("photo.jpg", JPEG)]),
        ("no asset id", with_photo(json!({"v": 1})), one.clone()),
        (
            "empty asset id",
            with_photo(json!({"v": 1, "asset_id": ""})),
            one.clone(),
        ),
        (
            "blank asset id",
            with_photo(json!({"v": 1, "asset_id": "  "})),
            one.clone(),
        ),
        (
            "no version",
            with_photo(json!({"asset_id": "own"})),
            one.clone(),
        ),
        (
            "a later version",
            with_photo(json!({"v": 2, "asset_id": "own"})),
            one.clone(),
        ),
        ("screenshot meta", screenshot_meta, one.clone()),
        ("folder meta", folder_meta, one),
    ]
}

// ---- answers as published -------------------------------------------------

#[tokio::test]
async fn a_new_photo_and_each_duplicate_answer_as_published() {
    // ok, then the pending duplicate.
    let journal = chosen();
    assert_published("ok", journal.send(photo("own")).await);
    assert_published("duplicate_existing", journal.send(photo("own")).await);

    // Settled as received in the ledger.
    record_received(&journal.root, "own", None, &journal.receipt()).unwrap();
    assert_published("duplicate_existing", journal.send(photo("own")).await);

    // Settled as left out: the face check is off when Sense reads it.
    let journal = chosen();
    assert_published("ok", journal.send(photo("saved")).await);
    journal.config(r#"{"faces":{"photo_match_enabled":false}}"#);
    assert!(
        !solstone_core_photos_library::process_raw_photo(
            &journal.root,
            &journal.segment_dir().join("library_photo.jpg"),
        )
        .unwrap()
    );
    assert_published("duplicate_existing", journal.send(photo("saved")).await);

    // Left out before any receipt: no segment to name.
    let journal = chosen();
    let wanted = holding_root(&journal.root).join("wanted/state.json");
    fs::create_dir_all(wanted.parent().unwrap()).unwrap();
    fs::write(
        &wanted,
        json!({"schema": 1, "assets": {"own": {"kind": "noise_dropped", "at": "2026-11-20T00:00:00Z"}}})
            .to_string(),
    )
    .unwrap();
    assert_published("duplicate_none", journal.send(photo("own")).await);
    assert!(!journal.root.join("chronicle").exists());

    // Received before receipt ids, with its segment.
    let journal = chosen();
    record_received(
        &journal.root,
        "own",
        None,
        &PhotoReceipt {
            schema: 1,
            day: DAY.to_owned(),
            stream: "photos".to_owned(),
            segment: SEGMENT.to_owned(),
            received_at: "2026-11-20T00:00:00Z".to_owned(),
            receipt_id: None,
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: false,
        },
    )
    .unwrap();
    assert_published("duplicate_existing", journal.send(photo("own")).await);
}

#[tokio::test]
async fn refusals_answer_as_published_and_write_nothing() {
    let journal = chosen();
    let before = journal.wanted_state();
    assert_published("not_wanted", journal.send(photo("unknown")).await);
    assert_published(
        "invalid",
        journal
            .send_parts(photo("own"), &[("library_photo.jpg", &b"not a jpeg"[..])])
            .await,
    );
    for (rule, envelope, files) in malformed() {
        let answer = journal.send_parts(envelope, &files).await;
        assert_eq!(answer.1["reason_code"], "envelope_invalid", "{rule}");
        assert_published("invalid", answer);
    }
    assert_eq!(journal.wanted_state(), before);
    assert!(!journal.root.join("chronicle").exists());

    // Nothing set up yet.
    let fresh = phone();
    assert_published("selection_pending", fresh.send(photo("own")).await);
    assert!(!fresh.root.join("chronicle").exists());

    // Set up with a kept photo, and the source turned off in config.
    let off = chosen();
    off.config(r#"{"photos_library":{"enabled":false}}"#);
    let before = off.wanted_state();
    assert_published("selection_pending", off.send(photo("own")).await);
    assert_eq!(off.wanted_state(), before);
    assert!(!off.root.join("chronicle").exists());

    // A restore is pending: a malformed envelope is still refused as such.
    let restoring = chosen();
    pend_restore(&restoring.root);
    let (_, envelope, files) = malformed().remove(0);
    assert_published("invalid", restoring.send_parts(envelope, &files).await);
    assert_published("restore_pending", restoring.send(photo("own")).await);
    assert!(!restoring.root.join("chronicle").exists());
}

#[tokio::test]
async fn the_advisory_coordinate_is_ignored() {
    let journal = chosen();
    let mut envelope = photo("own");
    // The capture's own day and hour in a zone far east of it.
    envelope["day"] = json!("20261120");
    envelope["segment"] = json!("030000_1");
    let (status, body) = journal.send(envelope).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "ok");
    assert_eq!(body["day"], DAY);
    assert_eq!(body["segment"], SEGMENT);
    assert_eq!(
        fs::read(journal.segment_dir().join("library_photo.jpg")).unwrap(),
        JPEG
    );
    assert!(!journal.root.join("chronicle/20261120").exists());
}

#[tokio::test]
async fn a_held_photos_source_lock_does_not_hold_a_photo() {
    let journal = chosen();
    let _held = solstone_core_segment::hold_source_mutation(&journal.root, "photos").unwrap();
    let (status, body) = journal.send(photo("own")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn other_sources_keep_their_reserved_names() {
    let journal = chosen();
    let mut screenshot = photo("own");
    screenshot["files"] = json!([{"submitted": "screenshot_screen.png"}]);
    let (status, body) = journal.send(screenshot).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["reason_code"], "screenshot_invalid");

    let library_photo = json!({
        "source": "screenshots",
        "day": DAY,
        "segment": "180000_1",
        "files": [{"submitted": "library_photo.jpg"}],
        "meta": {"screenshot": {"v": 1, "captured_at": "2026-11-19T18:00:00Z", "taken_from": "platform"}},
    });
    let (status, body) = journal.send(library_photo).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["reason_code"], "envelope_invalid");
    assert!(!journal.root.join("chronicle").exists());
}

// ---- what the phone's record shows ----------------------------------------

#[tokio::test]
async fn device_activity_follows_each_answer() {
    // Waiting on the selection is never the phone's fault.
    let fresh = phone();
    for _ in 0..2 {
        assert_eq!(
            fresh.send(photo("own")).await.0,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }
    assert_eq!(fresh.devices(), None, "nothing recorded");
    assert_eq!(fresh.reads_rejected(), (false, false));

    // Not wanted records nothing.
    let journal = chosen();
    assert_eq!(journal.send(photo("unknown")).await.0, StatusCode::CONFLICT);
    assert_eq!(journal.devices(), None);

    // A malformed upload is one rejection, and an accepted photo clears it.
    let (_, envelope, files) = malformed().remove(0);
    journal.send_parts(envelope, &files).await;
    let rejection = journal.activity().ingest_rejection.expect("rejected");
    assert_eq!(rejection.reason_code, "envelope_invalid");
    assert_eq!(rejection.active_count, 1);
    assert_eq!(journal.reads_rejected(), (true, true));
    assert_eq!(journal.send(photo("own")).await.0, StatusCode::OK);
    let activity = journal.activity();
    assert_eq!(activity.ingest_rejection, None);
    assert_eq!(activity.last_accepted_segment, Some(at(DAY, SEGMENT)));
    match activity.sources.get("photos") {
        Some(SourceRecord::Valid(photos)) => {
            assert_eq!(photos.ingest_rejection, None);
            assert_eq!(photos.last_accepted_segment, Some(at(DAY, SEGMENT)));
        }
        other => panic!("photos activity, got {other:?}"),
    }
    assert_eq!(journal.reads_rejected(), (false, false));

    // A duplicate with a segment is accepted, naming it.
    fs::remove_file(journal.root.join("link/devices.json")).unwrap();
    assert_eq!(journal.send(photo("own")).await.0, StatusCode::OK);
    assert_eq!(
        journal.activity().last_accepted_segment,
        Some(at(DAY, SEGMENT))
    );

    // A photo received before receipt ids names its segment too.
    let legacy = chosen();
    record_received(
        &legacy.root,
        "own",
        None,
        &PhotoReceipt {
            schema: 1,
            day: DAY.to_owned(),
            stream: "photos".to_owned(),
            segment: SEGMENT.to_owned(),
            received_at: "2026-11-20T00:00:00Z".to_owned(),
            receipt_id: None,
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: false,
        },
    )
    .unwrap();
    legacy.send(photo("own")).await;
    assert_eq!(
        legacy.activity().last_accepted_segment,
        Some(at(DAY, SEGMENT))
    );

    // Left out with no segment leaves the record exactly as it was.
    let left_out = chosen();
    assert_eq!(left_out.send(photo("saved")).await.0, StatusCode::OK);
    let before = left_out.devices();
    assert!(before.is_some());
    let wanted = holding_root(&left_out.root).join("wanted/state.json");
    fs::create_dir_all(wanted.parent().unwrap()).unwrap();
    fs::write(
        &wanted,
        json!({"schema": 1, "assets": {"own": {"kind": "noise_dropped", "at": "2026-11-20T00:00:00Z"}}})
            .to_string(),
    )
    .unwrap();
    assert_eq!(left_out.send(photo("own")).await.1["status"], "duplicate");
    assert_eq!(left_out.devices(), before);
}

#[tokio::test]
async fn a_switched_off_source_waits_without_running_the_receipt() {
    // Set up, switched off, and its wanted state unreadable.
    let broken = chosen();
    broken.config(r#"{"photos_library":{"enabled":false}}"#);
    let wanted = holding_root(&broken.root).join("wanted/state.json");
    fs::create_dir_all(wanted.parent().unwrap()).unwrap();
    fs::write(&wanted, b"{not json").unwrap();
    assert_published("selection_pending", broken.send(photo("own")).await);
    assert_eq!(broken.devices(), None, "nothing recorded");
    assert_eq!(broken.reads_rejected(), (false, false));
    assert!(!broken.root.join("chronicle").exists());

    // Never set up, and switched off: no holding lock appears.
    let fresh = phone();
    fresh.config(r#"{"photos_library":{"enabled":false}}"#);
    assert_published("selection_pending", fresh.send(photo("own")).await);
    assert_eq!(fresh.devices(), None, "nothing recorded");
    assert!(!fresh.root.join("config/.photos-library.lock").exists());
    assert!(!holding_root(&fresh.root).exists());
}

#[tokio::test]
async fn received_photos_are_announced_at_their_own_coordinate() {
    let journal = chosen();
    // The advisory coordinate differs from the one the receipt allocates.
    assert_eq!(journal.send(photo("own")).await.0, StatusCode::OK);
    assert_eq!(
        journal.spy.notices(),
        vec![json!({
            "cid": PHONE,
            "source": "photos",
            "stream": "photos",
            "day": DAY,
            "segment": SEGMENT,
            "files": ["library_photo.jpg"],
            "meta": {},
        })]
    );
    // Pending: announced again.
    journal.send(photo("own")).await;
    assert_eq!(journal.spy.notices().len(), 2);
    // Settled: never.
    record_received(&journal.root, "own", None, &journal.receipt()).unwrap();
    journal.send(photo("own")).await;
    assert_eq!(journal.spy.notices().len(), 2);

    // A failed notice keeps the answer and the photo.
    let failing = chosen();
    failing.spy.fail.store(true, Ordering::SeqCst);
    let (status, body) = failing.send(photo("own")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "ok");
    assert_eq!(failing.spy.notices().len(), 1);
    assert_eq!(
        fs::read(failing.segment_dir().join("library_photo.jpg")).unwrap(),
        JPEG
    );
    // It is durable: the next send is a duplicate of it.
    assert_published("duplicate_existing", failing.send(photo("own")).await);
}

/// A photo that waits out the photos library's 15 s lock is held and sent
/// again, and the phone reads rejected until a photo lands.
#[cfg(feature = "full-tests")]
#[tokio::test(flavor = "multi_thread")]
async fn a_photo_waiting_on_the_holding_lock_is_answered_retryable() {
    use solstone_core_journal_io::locking::{LockOptions, hold_lock};
    let journal = chosen();
    let held = hold_lock(
        journal.root.join("config/.photos-library.lock"),
        LockOptions::default(),
    )
    .unwrap();
    let (status, body) = journal.send(photo("own")).await;
    drop(held);
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["status"], "retryable");
    assert_eq!(body["reason_code"], "journal_write_failed");
    assert_published("retry", (status, body));
    let rejection = journal.activity().ingest_rejection.expect("rejected");
    assert_eq!(rejection.reason_code, "journal_write_failed");
    assert_eq!(rejection.active_count, 1);
    assert_eq!(journal.reads_rejected(), (true, true));
    assert!(!journal.root.join("chronicle").exists());

    assert_eq!(journal.send(photo("own")).await.0, StatusCode::OK);
    assert_eq!(journal.reads_rejected(), (false, false));
}

#[tokio::test]
async fn advisory_sender_original_sha256_persists_across_both_default_apple_http_shapes_restart_sense_and_never_suppresses_erase()
 {
    use solstone_core_format::content::LIBRARY_PHOTO_INPUT;
    use solstone_core_format::photo_collection::{
        DigestTrust, IdentityResolutionState, OriginalDigest, OriginalDigestTrust,
    };
    use solstone_core_segment::photo_receipt::{
        JournalPhotoReceiptStore, PhotoReceiptLookup, PhotoReceiptMatch, PhotoReceiptRequest,
        PhotoReceiptStore, PhotoSourceRef, PhotoSuppressionTarget, ReceiptAliasKey,
        verified_original_shard_hash,
    };

    let preview_sha = format!("{:x}", Sha256::digest(JPEG));
    let adv_legacy = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let adv_scoped = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let adv_other = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let erased_other_src = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
    assert_ne!(preview_sha, adv_legacy);
    assert_ne!(preview_sha, adv_scoped);

    let assert_no_verified_orig_shard = |root: &Path, sha: &str| {
        let key = verified_original_shard_hash(&OriginalDigest {
            sha256: sha.to_owned(),
            bytes: None,
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        })
        .unwrap();
        assert!(
            !root
                .join("config/photos/received")
                .join(&key[..2])
                .join(format!("{key}.json"))
                .exists(),
            "SenderReportedOriginal must never create a verified orig_sha256 shard"
        );
    };

    let rebuild_router = |root: &Path| {
        api_router_with_pdf(
            root,
            Arc::new(Spy::default()),
            Arc::new(|| NOW_MS),
            Arc::new(crate::folder::SystemFolderPdfReader),
        )
    };

    let send_on = |app: Router, env: Value| async move {
        let boundary = "----solstone-advisory-test";
        let mut body = Vec::new();
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"envelope\"\r\nContent-Type: application/json\r\n\r\n{}\r\n",
                env
            )
            .as_bytes(),
        );
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"library_photo.jpg\"\r\nContent-Type: image/jpeg\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(JPEG);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let mut req = Request::builder()
            .method("POST")
            .uri("/app/devices/ingest")
            .header(PROTOCOL_HEADER, "3")
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::LinkedDevice {
            cid: LinkedDeviceCid::try_from(PHONE).unwrap(),
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        });
        let resp = app.oneshot(req).await.unwrap();
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let val: Value = serde_json::from_slice(&bytes).unwrap();
        (status, val)
    };

    // 1. Legacy default Apple HTTP shape (collection omitted) with sender_original_sha256.
    {
        let journal = chosen();
        let mut env = photo("own");
        env["meta"]["photo"]["sender_original_sha256"] = json!(adv_legacy);
        let (st, body) = journal.send(env).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["status"], "ok");
        assert!(
            body.get("pixel_receipt_ack").is_none(),
            "legacy shape must remain free of pixel_receipt_ack"
        );
        // Durable on disk before Sense (survives restart).
        let input_json: Value = serde_json::from_slice(
            &fs::read(journal.segment_dir().join(LIBRARY_PHOTO_INPUT)).unwrap(),
        )
        .unwrap();
        assert_eq!(input_json["sender_original_sha256"], adv_legacy);
        assert_eq!(input_json["sha256"], preview_sha);

        // Simulated restart + Sense keeps the photo and persists advisory digest in JournalPhotoReceiptStore.
        let kept = solstone_core_photos_library::process_raw_photo(
            &journal.root,
            &journal.segment_dir().join("library_photo.jpg"),
        )
        .unwrap();
        assert!(kept, "legacy keep photo must settle via Sense");
        let store = JournalPhotoReceiptStore::new(&journal.root);
        let rec = store
            .lookup_raw_alias(&ReceiptAliasKey::LegacyLibraryAsset {
                local_id: "own".to_owned(),
            })
            .unwrap()
            .expect("settled receipt record");
        let digests = rec.digests.expect("persisted digests");
        let orig = digests.original.expect("persisted advisory original");
        assert_eq!(orig.sha256, adv_legacy);
        assert_eq!(orig.bytes, None);
        assert_eq!(orig.trust, OriginalDigestTrust::SenderReportedOriginal);
        let prev = digests.preview.expect("persisted preview digest");
        assert_eq!(prev.sha256, preview_sha);
        assert_eq!(prev.trust, DigestTrust::JournalVerifiedPreview);
        assert_ne!(prev.sha256, orig.sha256);
        assert_eq!(
            digests.resolution_state,
            IdentityResolutionState::UnresolvedPreviewOnly
        );
        assert_no_verified_orig_shard(&journal.root, adv_legacy);

        // Erasing the Apple photo must NOT suppress another source querying by sender hash!
        solstone_core_photos_library::record_suppression_for_segment(
            &journal.root,
            DAY,
            "photos",
            SEGMENT,
        )
        .unwrap();
        for query_trust in [
            OriginalDigestTrust::JournalVerifiedOriginal,
            OriginalDigestTrust::SenderReportedOriginal,
        ] {
            let m = store
                .lookup_photo_receipt(
                    &PhotoReceiptLookup {
                        aliases: vec![ReceiptAliasKey::FolderItem {
                            device_cid: "other-dev".to_owned(),
                            folder_id: "f1".to_owned(),
                            item_id: "item-9".to_owned(),
                        }],
                        original_digest: Some(OriginalDigest {
                            sha256: adv_legacy.to_owned(),
                            bytes: None,
                            trust: query_trust,
                        }),
                        preview_sha256: None,
                    },
                    &|r| r.owner_suppressed,
                )
                .unwrap();
            assert!(
                !matches!(m, PhotoReceiptMatch::OwnerSuppressed { .. }),
                "sender_original_sha256 must never suppress erase across sources ({query_trust:?}): {m:?}"
            );
        }
    }

    // 2. Explicit-default scoped HTTP shape with sender_original_sha256 + retry across restart/Sense.
    {
        let journal = chosen();
        let default_col =
            serde_json::to_value(PhotoCollectionRef::default_apple_library()).unwrap();
        let scoped_env = |sha_opt: Option<&str>| {
            let mut env = photo("own");
            env["meta"]["photo"]["collection"] = default_col.clone();
            env["meta"]["photo"]["wanted_revision"] = json!("rev-1");
            if let Some(s) = sha_opt {
                env["meta"]["photo"]["sender_original_sha256"] = json!(s);
            }
            env
        };

        let (st, body) = journal.send(scoped_env(Some(adv_scoped))).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let ack: PixelReceiptAck =
            serde_json::from_value(body["pixel_receipt_ack"].clone()).unwrap();
        ack.validate().unwrap();
        let ack_orig = ack.digests.as_ref().unwrap().original.as_ref().unwrap();
        assert_eq!(ack_orig.sha256, adv_scoped);
        assert_eq!(ack_orig.trust, OriginalDigestTrust::SenderReportedOriginal);
        assert_eq!(
            ack.digests
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .sha256,
            preview_sha
        );

        // Pre-Sense duplicate retry on a fresh router carrying a DIFFERENT digest MUST return on-disk adv_scoped!
        let (st_dup, body_dup) =
            send_on(rebuild_router(&journal.root), scoped_env(Some(adv_other))).await;
        assert_eq!(st_dup, StatusCode::OK, "{body_dup}");
        assert_eq!(body_dup["status"], "duplicate");
        let ack_dup: PixelReceiptAck =
            serde_json::from_value(body_dup["pixel_receipt_ack"].clone()).unwrap();
        assert_eq!(
            ack_dup.digests.unwrap().original.unwrap().sha256,
            adv_scoped
        );

        // Sense runs, unlinks library_photo_input.json, writes JournalPhotoReceiptStore.
        assert!(
            solstone_core_photos_library::process_raw_photo(
                &journal.root,
                &journal.segment_dir().join("library_photo.jpg"),
            )
            .unwrap()
        );
        assert_no_verified_orig_shard(&journal.root, adv_scoped);

        // Post-Sense duplicate retry on a fresh router omitting sender_original_sha256 still reads persisted adv_scoped!
        let (st_post, body_post) = send_on(rebuild_router(&journal.root), scoped_env(None)).await;
        assert_eq!(st_post, StatusCode::OK, "{body_post}");
        assert_eq!(body_post["status"], "duplicate");
        let ack_post: PixelReceiptAck =
            serde_json::from_value(body_post["pixel_receipt_ack"].clone()).unwrap();
        let post_orig = ack_post.digests.unwrap().original.unwrap();
        assert_eq!(post_orig.sha256, adv_scoped);
        assert_eq!(post_orig.trust, OriginalDigestTrust::SenderReportedOriginal);
    }

    // 3. Old client omitting sender_original_sha256 stays unchanged; later retry cannot claim absent evidence.
    {
        let journal = chosen();
        let (st, body) = journal.send(photo("own")).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert!(body.get("pixel_receipt_ack").is_none());
        let input_json: Value = serde_json::from_slice(
            &fs::read(journal.segment_dir().join(LIBRARY_PHOTO_INPUT)).unwrap(),
        )
        .unwrap();
        assert!(input_json.get("sender_original_sha256").is_none());

        // Scoped retry claiming adv_other must report digests.original == None (matches disk!).
        let mut retry_env = photo("own");
        retry_env["meta"]["photo"]["collection"] =
            serde_json::to_value(PhotoCollectionRef::default_apple_library()).unwrap();
        retry_env["meta"]["photo"]["wanted_revision"] = json!("rev-1");
        retry_env["meta"]["photo"]["sender_original_sha256"] = json!(adv_other);
        let (st_r, body_r) = send_on(rebuild_router(&journal.root), retry_env).await;
        assert_eq!(st_r, StatusCode::OK, "{body_r}");
        let ack_r: PixelReceiptAck =
            serde_json::from_value(body_r["pixel_receipt_ack"].clone()).unwrap();
        assert!(ack_r.digests.unwrap().original.is_none());

        assert!(
            solstone_core_photos_library::process_raw_photo(
                &journal.root,
                &journal.segment_dir().join("library_photo.jpg"),
            )
            .unwrap()
        );
        let store = JournalPhotoReceiptStore::new(&journal.root);
        let rec = store
            .lookup_raw_alias(&ReceiptAliasKey::LegacyLibraryAsset {
                local_id: "own".to_owned(),
            })
            .unwrap()
            .unwrap();
        assert!(rec.digests.unwrap().original.is_none());
    }

    // 4. Reverse direction: an erased verified original from another source must NOT suppress
    //    a default Apple preview claiming that same hash via advisory sender_original_sha256.
    {
        let journal = chosen();
        let store = JournalPhotoReceiptStore::new(&journal.root);
        let other_coord = PhotoSegmentCoordinate {
            day: "20261110".to_owned(),
            stream: "photos".to_owned(),
            segment: "090000_0".to_owned(),
        };
        store
            .record_photo_receipt(
                &PhotoReceiptRequest {
                    source_ref: PhotoSourceRef {
                        alias: ReceiptAliasKey::FolderItem {
                            device_cid: "linux-1".to_owned(),
                            folder_id: "cam".to_owned(),
                            item_id: "img-1".to_owned(),
                        },
                        collection: None,
                        coordinate: other_coord.clone(),
                        facet: None,
                        folder_event: None,
                    },
                    additional_aliases: Vec::new(),
                    received_at: "2026-11-10T09:00:00Z".to_owned(),
                    receipt_id: Some("rcpt-other-1".to_owned()),
                    rendition: RenditionIdentity {
                        rendition_kind: RenditionKind::Original,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                    digests: DigestEvidence {
                        original: Some(OriginalDigest {
                            sha256: erased_other_src.to_owned(),
                            bytes: Some(4096),
                            trust: OriginalDigestTrust::JournalVerifiedOriginal,
                        }),
                        rendition: None,
                        preview: None,
                        resolution_state: IdentityResolutionState::ResolvedByOriginal,
                    },
                },
                &|_| false,
            )
            .unwrap();
        store
            .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(other_coord))
            .unwrap();

        let mut env = photo("own");
        env["meta"]["photo"]["sender_original_sha256"] = json!(erased_other_src);
        let (st, body) = journal.send(env).await;
        assert_eq!(
            st,
            StatusCode::OK,
            "advisory sender hash must not trigger erase suppression: {body}"
        );
        assert_eq!(body["status"], "ok");
    }

    // 5. Invalid sender_original_sha256 is refused with 400 envelope_invalid and writes nothing.
    {
        let journal = chosen();
        let mut env = photo("own");
        env["meta"]["photo"]["sender_original_sha256"] = json!("NOT-A-VALID-SHA");
        let (st, body) = journal.send(env).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["reason_code"], "envelope_invalid");
        assert!(!journal.root.join("chronicle").exists());
    }
}

#[tokio::test]
async fn scoped_default_apple_retry_after_left_out_never_echoes_retry_bytes_and_colliding_ids_stay_distinct()
 {
    use solstone_core_format::photo_collection::{PhotoCollectionRef, PixelReceiptAck};
    use solstone_core_photos_library::types::{
        AssetAlbumRef, RangeSpec, SMART_CAPTURED_BY_ME, SMART_RECENTLY_SAVED, SMART_RECENTS,
        ScanAssetRow, SmartAlbumCatalogEntry,
    };
    use solstone_core_photos_library::{choose_range, scan_batch, scan_finish, scan_start};

    let default_col = serde_json::to_value(PhotoCollectionRef::default_apple_library()).unwrap();

    // Create a second distinct valid raster-only JPEG (1x1 vs solid 2x2).
    let make_jpeg = |r: u8, g: u8, b: u8| -> Vec<u8> {
        let img = image::RgbImage::from_pixel(2, 2, image::Rgb([r, g, b]));
        let mut out = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85);
        enc.encode_image(&img).unwrap();
        out
    };
    let jpg_a = make_jpeg(10, 40, 200);
    let jpg_b = make_jpeg(210, 60, 20);
    let sha_a = format!("{:x}", Sha256::digest(&jpg_a));
    let sha_b = format!("{:x}", Sha256::digest(&jpg_b));
    assert_ne!(sha_a, sha_b);

    // 1. After Sense leaves a photo out (`face_check_off`), retrying over scoped HTTP with
    //    DIFFERENT bytes must omit `pixel_receipt_ack.digests` (never echoing `sha_b`).
    {
        let journal = chosen();
        let mut env = photo("saved");
        env["meta"]["photo"]["collection"] = default_col.clone();
        env["meta"]["photo"]["wanted_revision"] = json!("rev-lo");
        let (st1, body1) = journal
            .send_parts(env.clone(), &[("library_photo.jpg", &jpg_a)])
            .await;
        assert_eq!(st1, StatusCode::OK, "{body1}");
        journal.config(r#"{"faces":{"photo_match_enabled":false}}"#);
        assert!(
            !solstone_core_photos_library::process_raw_photo(
                &journal.root,
                &journal.segment_dir().join("library_photo.jpg"),
            )
            .unwrap()
        );
        let (st2, body2) = journal
            .send_parts(env, &[("library_photo.jpg", &jpg_b)])
            .await;
        assert_eq!(st2, StatusCode::OK, "{body2}");
        assert_eq!(body2["status"], "duplicate");
        let ack: PixelReceiptAck =
            serde_json::from_value(body2["pixel_receipt_ack"].clone()).unwrap();
        ack.validate().unwrap();
        assert!(
            ack.digests.is_none(),
            "scoped ACK after LeftOut must not echo retry bytes: {body2}"
        );
    }

    // 2. Two paired devices (iPhone + Mac) with separate libraries sharing bare `DUP-LOCAL`
    //    uploading in BOTH orders produce distinct coordinates and exact per-device ACKs after Sense.
    const MAC_CID: &str = "sha256:3333333333333333333333333333333333333333333333333333333333333333";
    let adv_phone = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let adv_mac = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
    let catalog = vec![
        SmartAlbumCatalogEntry {
            id: "sa-rec".into(),
            subtype: SMART_RECENTS,
            title: Some("Recents".into()),
            count: 1,
        },
        SmartAlbumCatalogEntry {
            id: "sa-cbm".into(),
            subtype: SMART_CAPTURED_BY_ME,
            title: Some("Captured by Me".into()),
            count: 1,
        },
        SmartAlbumCatalogEntry {
            id: "sa-saved".into(),
            subtype: SMART_RECENTLY_SAVED,
            title: Some("Recently Saved".into()),
            count: 0,
        },
    ];
    let make_scan_row = |captured: &str| ScanAssetRow {
        id: "DUP-LOCAL".into(),
        cloud_id: None,
        captured_at: Some(captured.into()),
        media_type: "photo".into(),
        favorite: true,
        albums: vec![
            AssetAlbumRef {
                id: "sa-rec".into(),
                kind: "smart".into(),
                subtype: SMART_RECENTS,
                title: Some("Recents".into()),
            },
            AssetAlbumRef {
                id: "sa-cbm".into(),
                kind: "smart".into(),
                subtype: SMART_CAPTURED_BY_ME,
                title: Some("Captured by Me".into()),
            },
        ],
        ..ScanAssetRow::default()
    };

    for phone_first in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let mut ledger = AuthorizationLedger::new(&root);
        for (cid, label, inst) in [(PHONE, "iPhone", "ios-1"), (MAC_CID, "Mac", "mac-1")] {
            ledger
                .add(ClientEntry::new(
                    cid,
                    label,
                    "2026-01-01T00:00:00Z",
                    inst,
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        scan_start(
            &root,
            PHONE,
            "iPhone",
            "iphone",
            "authorized",
            1,
            catalog.clone(),
        )
        .unwrap();
        scan_batch(
            &root,
            PHONE,
            0,
            vec![make_scan_row("2026-12-01T10:00:00Z")],
            Some(1),
        )
        .unwrap();
        scan_finish(&root, PHONE, Some(1), None, Some("authorized"), Some(0)).unwrap();
        choose_range(&root, &RangeSpec::Preset("all".into())).unwrap();

        scan_start(
            &root,
            MAC_CID,
            "Mac",
            "mac",
            "authorized",
            1,
            catalog.clone(),
        )
        .unwrap();
        scan_batch(
            &root,
            MAC_CID,
            0,
            vec![make_scan_row("2026-12-02T10:00:00Z")],
            Some(1),
        )
        .unwrap();
        scan_finish(&root, MAC_CID, Some(1), None, Some("authorized"), Some(0)).unwrap();

        let post_as = |cid: &str, bytes: &[u8], adv: &str| {
            let root = root.clone();
            let cid = cid.to_owned();
            let bytes = bytes.to_vec();
            let mut env = photo("DUP-LOCAL");
            env["meta"]["photo"]["collection"] = default_col.clone();
            env["meta"]["photo"]["wanted_revision"] = json!("rev-col");
            env["meta"]["photo"]["sender_original_sha256"] = json!(adv);
            async move {
                let spy = Arc::new(Spy::default());
                let app = api_router_with_pdf(
                    &root,
                    spy,
                    Arc::new(|| NOW_MS),
                    Arc::new(crate::folder::SystemFolderPdfReader),
                );
                let (content_type, payload) = multipart(&env, &[("library_photo.jpg", &bytes)]);
                let mut req = Request::builder()
                    .method("POST")
                    .uri("/app/devices/ingest")
                    .header(header::CONTENT_TYPE, content_type)
                    .header(PROTOCOL_HEADER, "3")
                    .body(Body::from(payload))
                    .unwrap();
                req.extensions_mut().insert(AccessBasis::LinkedDevice {
                    carrier: Carrier::Direct,
                    cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
                    leaf_spki: vec![0x30, 0x00],
                });
                let resp = app.oneshot(req).await.unwrap();
                let st = resp.status();
                let raw = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
                (st, serde_json::from_slice::<Value>(&raw).unwrap())
            }
        };

        let ((st_p, body_p), (st_m, body_m)) = if phone_first {
            let p = post_as(PHONE, &jpg_a, adv_phone).await;
            let m = post_as(MAC_CID, &jpg_b, adv_mac).await;
            (p, m)
        } else {
            let m = post_as(MAC_CID, &jpg_b, adv_mac).await;
            let p = post_as(PHONE, &jpg_a, adv_phone).await;
            (p, m)
        };
        assert_eq!(st_p, StatusCode::OK, "phone_first={phone_first}: {body_p}");
        assert_eq!(st_m, StatusCode::OK, "phone_first={phone_first}: {body_m}");
        assert_eq!(
            body_p["status"], "ok",
            "phone_first={phone_first}: {body_p}"
        );
        assert_eq!(
            body_m["status"], "ok",
            "phone_first={phone_first}: {body_m}"
        );
        let (dp, sp) = (
            body_p["day"].as_str().unwrap().to_owned(),
            body_p["segment"].as_str().unwrap().to_owned(),
        );
        let (dm, sm) = (
            body_m["day"].as_str().unwrap().to_owned(),
            body_m["segment"].as_str().unwrap().to_owned(),
        );
        assert_ne!((&dp, &sp), (&dm, &sm));

        // Run Sense on both segments.
        for (d, s) in [(&dp, &sp), (&dm, &sm)] {
            assert!(
                solstone_core_photos_library::process_raw_photo(
                    &root,
                    &root
                        .join("chronicle")
                        .join(d)
                        .join("photos")
                        .join(s)
                        .join("library_photo.jpg"),
                )
                .unwrap()
            );
        }

        // Replay both over fresh routers with swapped bytes -> must return each device's OWN settled digests!
        let (st_rp, body_rp) = post_as(PHONE, &jpg_b, adv_mac).await;
        let (st_rm, body_rm) = post_as(MAC_CID, &jpg_a, adv_phone).await;
        assert_eq!(st_rp, StatusCode::OK, "{body_rp}");
        assert_eq!(st_rm, StatusCode::OK, "{body_rm}");
        assert_eq!(body_rp["status"], "duplicate");
        assert_eq!(body_rm["status"], "duplicate");
        let ack_p: PixelReceiptAck =
            serde_json::from_value(body_rp["pixel_receipt_ack"].clone()).unwrap();
        let ack_m: PixelReceiptAck =
            serde_json::from_value(body_rm["pixel_receipt_ack"].clone()).unwrap();
        assert_eq!(
            ack_p
                .digests
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .sha256,
            sha_a
        );
        assert_eq!(
            ack_p
                .digests
                .as_ref()
                .unwrap()
                .original
                .as_ref()
                .unwrap()
                .sha256,
            adv_phone
        );
        assert_eq!(
            ack_m
                .digests
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .sha256,
            sha_b
        );
        assert_eq!(
            ack_m
                .digests
                .as_ref()
                .unwrap()
                .original
                .as_ref()
                .unwrap()
                .sha256,
            adv_mac
        );
    }
}
