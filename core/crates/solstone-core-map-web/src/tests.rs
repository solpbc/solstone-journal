// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::Value;
use tower::ServiceExt;

use solstone_core_convey_http::window_catalog::ENGLISH;

use super::*;

const IPHONE_HEADER: &str = r#"{"accuracy":"full","fix_count":2,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#;

fn fix(t: &str, lat: f64, lon: f64) -> String {
    format!(
        r#"{{"alt":null,"course":null,"h_acc":10,"lat":{lat},"lon":{lon},"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"{t}","v_acc":null}}"#
    )
}

fn write(root: &Path, day: &str, stream: &str, segment: &str, text: &str) {
    let dir = root.join("chronicle").join(day).join(stream).join(segment);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("location.jsonl"), text).unwrap();
}

/// A journal whose only capture is location: two days from an iPhone near
/// Golden and Denver, nothing else at all.
fn location_only_journal() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        "20261001",
        "phone_location",
        "140000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n{}\n",
            fix("2026-10-01T20:00:10Z", 39.7555, -105.2211),
            fix("2026-10-01T20:04:10Z", 39.7556, -105.2212)
        ),
    );
    write(
        root.path(),
        "20261003",
        "phone_location",
        "090000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n{}\n",
            r#"{"arrival":"2026-10-03T14:58:00Z","departure":null,"h_acc":40,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#,
            fix("2026-10-03T15:00:00Z", 39.7527, -105.0001)
        ),
    );
    let mut reconciler = Reconciler::default();
    let report = solstone_core_location::reconcile_journal(root.path(), &mut reconciler).unwrap();
    assert_eq!(report.written, 2, "{report:?}");
    root
}

fn app(root: PathBuf) -> Router {
    router(root, || Response::new(Body::from("shell")))
}

async fn get(root: &Path, uri: &str) -> (StatusCode, Option<String>, Value) {
    let response = app(root.to_path_buf())
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let location = response
        .headers()
        .get(header::LOCATION)
        .map(|value| value.to_str().unwrap().to_owned());
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        location,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn every_location_day_is_reachable_in_a_location_only_journal() {
    let journal = location_only_journal();
    let (status, _, index) = get(journal.path(), "/app/map/api/index").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(index["coverage"]["start"], "20261001");
    assert_eq!(index["coverage"]["end"], "20261003");
    let (_, _, month) = get(journal.path(), "/app/map/api/stats/202610").await;
    let days: Vec<&String> = month.as_object().unwrap().keys().collect();
    assert_eq!(days, ["20261001", "20261003"]);
    let (status, location, _) = get(journal.path(), "/app/map/").await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(location.as_deref(), Some("/app/map/20261003"));
}

#[test]
fn a_reading_split_between_two_rows_has_no_search_target() {
    let journal = location_only_journal();
    let root = journal.path();
    let store = PlaceStore::read(root);
    let view = solstone_core_location::read_journal_day(root, "20261001", &store).unwrap();
    let lately = Lately::new(root, jiff::Timestamp::now());
    let rows = day_lines(&view, &store, &lately);
    assert_eq!(search_rows(&view, &store, &rows).len(), 1);
    let mut split = [rows[0].clone(), rows[0].clone()];
    for (i, row) in split.iter_mut().enumerate() {
        let Entry::Readings { sources, .. } = &mut row.entry else {
            panic!("expected readings");
        };
        assert_eq!(sources[0].lines.len(), 2);
        sources[0].lines.remove(i);
    }
    assert!(search_rows(&view, &store, &split).is_empty());
}

#[tokio::test]
async fn a_day_lists_its_records_and_draws_the_same_ones() {
    let journal = location_only_journal();
    let (status, _, day) = get(journal.path(), "/app/map/api/day/20261003").await;
    assert_eq!(status, StatusCode::OK);
    let entries = day["entries"].as_array().unwrap();
    // The reading made during the visit, where it was, counts with it.
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["kind"], "visit");
    assert_eq!(entries[0]["area"]["label"], "near Denver, Colorado");
    assert_eq!(entries[0]["area"]["qualifier"], "Colorado");
    assert_eq!(entries[0]["departure"], Value::Null);
    assert_eq!(entries[0]["readings"], 1);
    let rows = day["search_rows"].as_object().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.values().all(|index| index == 0));
    assert_eq!(
        entries[0]["segments"][0]["url"],
        "/app/memories/20261003?stream=phone_location#090000_300"
    );
    let map = &day["map"];
    assert!(
        map["towns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|town| town["name"] == "Denver")
    );
    // Denver sits well inside Colorado, so no state line crosses this view.
    assert!(map["regions"].as_array().unwrap().is_empty());
    assert_eq!(map["bounds"].as_array().unwrap().len(), 4);
    assert_eq!(day["nearby"]["previous"], "20261001");
    assert_eq!(day["nearby"]["next"], Value::Null);
}

#[tokio::test]
async fn a_photo_keeps_its_local_date_and_clock_on_the_day_and_week() {
    use solstone_core_location::{DeviceDirectory, JournalDirectory};

    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    fs::create_dir(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        r#"{"identity":{"region":"US","timezone":"UTC"}}"#,
    )
    .unwrap();
    let instant = "2026-10-01T00:30:00+00:00";
    let header = r#"{"schema":"solstone.location.segment/1","kind":"location","source":"photo_exif","platform":"photo","accuracy":"full","fix_count":0,"visit_count":1}"#;
    let photo = visit(instant, Some(instant), HOME.0, HOME.1);
    write(
        root,
        "20261001",
        "photos",
        "003000_0",
        &format!("{header}\n{photo}\n"),
    );
    let segment = root.join("chronicle/20261001/photos/003000_0");
    let cid = format!("sha256:{}", "a".repeat(64));
    let receipt = |meta: Value| {
        let event = json!({
            "record_type": "device_ingest", "record_version": 1, "outcome": "accepted",
            "protocol_version": 3, "cid": cid, "source": "", "stream": "photos",
            "day": "20261001", "segment": "003000_0", "files": [], "meta": meta,
        });
        fs::write(segment.join("events.jsonl"), format!("{event}\n")).unwrap();
    };
    receipt(json!({}));
    let (_, _, plain) = get(root, "/app/map/api/day/20261001").await;
    assert_eq!(plain["entries"][0]["arrival"]["clock"], "00:30");
    fs::write(
        segment.join("image_meta.json"),
        r#"{"tz":"America/Los_Angeles","utc_offset_seconds":-25200}"#,
    )
    .unwrap();
    let directory = JournalDirectory::read(root);
    let context = directory.segment_context(&segment);
    assert_eq!(context.cid.as_ref(), Some(&cid));
    let (_, _, day) = get(root, "/app/map/api/day/20261001").await;
    let (_, _, week) = get(root, "/app/map/api/week/20261001").await;
    let expected = json!({"utc": instant, "day": "20260930", "clock": "17:30"});
    for item in [&day["entries"][0], &week["days"][4]["items"][0]] {
        assert_eq!(item["arrival"], expected, "{item}");
        assert_eq!(item["photos"][0], expected);
        assert_eq!(
            item["segments"][0]["url"],
            "/app/memories/20261001?stream=photos#003000_0"
        );
    }
    receipt(json!({"tz": "Asia/Tokyo"}));
    let context = directory.segment_context(&segment);
    assert_eq!(context.tz.as_deref(), Some("Asia/Tokyo"));
}

#[tokio::test]
async fn an_empty_day_says_so_and_points_at_the_nearest_days() {
    let journal = location_only_journal();
    let (status, _, day) = get(journal.path(), "/app/map/api/day/20261002").await;
    assert_eq!(status, StatusCode::OK);
    assert!(day["entries"].as_array().unwrap().is_empty());
    assert_eq!(day["map"], Value::Null);
    assert_eq!(day["journal_has_location"], true);
    assert_eq!(day["nearby"]["previous"], "20261001");
    assert_eq!(day["nearby"]["next"], "20261003");
}

#[tokio::test]
async fn a_journal_with_no_location_serves_the_app_and_an_empty_index() {
    let root = tempfile::tempdir().unwrap();
    let (status, _, index) = get(root.path(), "/app/map/api/index").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(index["coverage"], Value::Null);
    let (status, location, _) = get(root.path(), "/app/map/").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(location, None);
}

#[tokio::test]
async fn bad_days_and_months_are_refused() {
    let root = tempfile::tempdir().unwrap();
    for uri in [
        "/app/map/api/day/2026",
        "/app/map/api/day/20261341",
        "/app/map/20261341",
    ] {
        let (status, _, body) = get(root.path(), uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["reason_code"], "invalid_day");
    }
    let (status, _, body) = get(root.path(), "/app/map/api/stats/202613").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "invalid_month");
}

#[tokio::test]
async fn a_deleted_segment_leaves_the_day_view_at_once() {
    let journal = location_only_journal();
    fs::remove_dir_all(
        journal
            .path()
            .join("chronicle/20261001/phone_location/140000_300"),
    )
    .unwrap();
    let (_, _, day) = get(journal.path(), "/app/map/api/day/20261001").await;
    assert!(day["entries"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn the_accuracy_choice_is_offered_and_removal_is_safe_when_nothing_is_installed() {
    let journal = location_only_journal();
    let (status, _, accuracy) = get(journal.path(), "/app/map/api/accuracy").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(accuracy["installed"], Value::Null);
    assert_eq!(accuracy["current"], false);
    assert!(accuracy["offered"]["size_bytes"].as_u64().unwrap() > 0);
    assert!(
        accuracy["offered"]["files"]
            .as_array()
            .unwrap()
            .contains(&Value::from("venues.slpk"))
    );
    let (_, _, day) = get(journal.path(), "/app/map/api/day/20261003").await;
    assert_eq!(day["accuracy"]["offered"], accuracy["offered"]);
    let response = app(journal.path().to_path_buf())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/app/map/api/accuracy/remove")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn accuracy_status_presents_failed_job_and_installed_packs() {
    let journal = location_only_journal();
    let offered = solstone_core_location::install::offered().expect("offered accuracy");
    let version = &offered.version;
    let acc_dir = journal.path().join("cache/location/accuracy").join(version);
    fs::create_dir_all(&acc_dir).unwrap();
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../solstone-core-location/fixtures/accuracy");
    let venues_bytes = fs::read(fixtures.join("venues.slpk")).unwrap();
    let containment_bytes = fs::read(fixtures.join("containment.slpk")).unwrap();
    fs::write(acc_dir.join("venues.slpk"), &venues_bytes).unwrap();
    fs::write(acc_dir.join("containment.slpk"), &containment_bytes).unwrap();

    use sha2::{Digest, Sha256};
    let installed_record = json!({
        "version": version,
        "files": [
            {
                "file": "venues.slpk",
                "sha256": format!("{:x}",Sha256::digest(&venues_bytes)),
                "size_bytes": venues_bytes.len(),
            },
            {
                "file": "containment.slpk",
                "sha256": format!("{:x}",Sha256::digest(&containment_bytes)),
                "size_bytes": containment_bytes.len(),
            }
        ]
    });
    fs::write(
        journal
            .path()
            .join("cache/location/accuracy/installed.json"),
        serde_json::to_vec_pretty(&installed_record).unwrap(),
    )
    .unwrap();

    let job_record = json!({
        "state": "failed",
        "source": "automatic",
        "reason_code": "download_failed"
    });
    fs::write(
        journal.path().join("cache/location/accuracy/job.json"),
        serde_json::to_vec_pretty(&job_record).unwrap(),
    )
    .unwrap();

    let (status, _, accuracy) = get(journal.path(), "/app/map/api/accuracy").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(accuracy["job"]["state"], "failed");
    assert_eq!(accuracy["job"]["reason_code"], "download_failed");
    assert_eq!(accuracy["installed"]["venues"], true);
    assert_eq!(accuracy["installed"]["containment"], true);

    let (_, _, day) = get(journal.path(), "/app/map/api/day/20261003").await;
    assert_eq!(day["accuracy"]["job"]["state"], "failed");
    assert_eq!(day["accuracy"]["job"]["reason_code"], "download_failed");
    assert_eq!(day["accuracy"]["installed"]["venues"], true);
    assert_eq!(day["accuracy"]["installed"]["containment"], true);
}

#[tokio::test]
async fn accuracy_status_current_and_pack_load_states() {
    let journal = location_only_journal();
    let version = "test-v1";
    let acc_dir = journal.path().join("cache/location/accuracy").join(version);
    fs::create_dir_all(&acc_dir).unwrap();

    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../solstone-core-location/fixtures/accuracy");
    let venues_bytes = fs::read(fixtures.join("venues.slpk")).unwrap();
    let containment_bytes = fs::read(fixtures.join("containment.slpk")).unwrap();

    use sha2::{Digest, Sha256};
    let venues_sha = format!("{:x}", Sha256::digest(&venues_bytes));
    let containment_sha = format!("{:x}", Sha256::digest(&containment_bytes));

    let offered = solstone_core_location::install::Offered {
        version: version.to_string(),
        files: vec![
            solstone_core_location::install::OfferedFile {
                file: "venues.slpk".to_string(),
                sha256: venues_sha.to_string(),
                size_bytes: venues_bytes.len() as u64,
                origin_key: "assets/test/venues.slpk",
            },
            solstone_core_location::install::OfferedFile {
                file: "containment.slpk".to_string(),
                sha256: containment_sha.to_string(),
                size_bytes: containment_bytes.len() as u64,
                origin_key: "assets/test/containment.slpk",
            },
        ],
    };

    // 1. Both packs loaded and record matches -> current is true
    fs::write(acc_dir.join("venues.slpk"), &venues_bytes).unwrap();
    fs::write(acc_dir.join("containment.slpk"), &containment_bytes).unwrap();
    let installed_record = json!({
        "version": version,
        "files": [
            {
                "file": "venues.slpk",
                "sha256": venues_sha,
                "size_bytes": venues_bytes.len(),
            },
            {
                "file": "containment.slpk",
                "sha256": containment_sha,
                "size_bytes": containment_bytes.len(),
            }
        ]
    });
    fs::write(
        journal
            .path()
            .join("cache/location/accuracy/installed.json"),
        serde_json::to_vec_pretty(&installed_record).unwrap(),
    )
    .unwrap();

    let accuracy =
        crate::accuracy::status_with_offered(journal.path(), Some(offered.clone()), ENGLISH);
    assert_eq!(accuracy["current"], true);
    assert_eq!(accuracy["installed"]["venues"], true);
    assert_eq!(accuracy["installed"]["containment"], true);

    // 2. Corrupt packs: neither loads -> current is false and idle job becomes failed / download_failed
    fs::write(acc_dir.join("venues.slpk"), b"corrupt").unwrap();
    fs::write(acc_dir.join("containment.slpk"), b"corrupt").unwrap();
    solstone_core_location::accuracy::release_loaded();

    let accuracy =
        crate::accuracy::status_with_offered(journal.path(), Some(offered.clone()), ENGLISH);
    assert_eq!(accuracy["current"], false);
    assert_eq!(accuracy["installed"]["venues"], false);
    assert_eq!(accuracy["installed"]["containment"], false);
    assert_eq!(accuracy["job"]["state"], "failed");
    assert_eq!(accuracy["job"]["reason_code"], "integrity_failed");
}

#[tokio::test]
async fn accuracy_downloading_job_without_worker_lock_is_idle_and_allows_remove() {
    let journal = location_only_journal();
    let acc_root = journal.path().join("cache/location/accuracy");
    fs::create_dir_all(&acc_root).unwrap();

    let downloading_job = json!({
        "state": "downloading",
        "source": "explicit",
        "received": 50,
        "total": 100
    });
    fs::write(
        acc_root.join("job.json"),
        serde_json::to_vec_pretty(&downloading_job).unwrap(),
    )
    .unwrap();

    let (status, _, accuracy) = get(journal.path(), "/app/map/api/accuracy").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(accuracy["job"]["state"], "idle");

    let (status, _) = post(journal.path(), "/app/map/api/accuracy/remove", "{}").await;
    assert_ne!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn installed_accuracy_can_be_removed_while_an_automatic_worker_is_active() {
    let journal = location_only_journal();
    let root = journal.path().join("cache/location/accuracy");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("installed.json"),
        serde_json::to_vec(&json!({"version": "incumbent", "files": []})).unwrap(),
    )
    .unwrap();
    let _reservation = solstone_core_location::install::reserve_install(journal.path()).unwrap();
    let (code, _) = post(journal.path(), "/app/map/api/accuracy/remove", "{}").await;
    assert_eq!(
        code,
        StatusCode::CONFLICT,
        "explicit downloads retain their existing Busy policy"
    );
    fs::write(
        root.join("job.json"),
        serde_json::to_vec(
            &json!({"state": "downloading", "source": "automatic", "received": 1, "total": 10}),
        )
        .unwrap(),
    )
    .unwrap();
    let (code, _, state) = get(journal.path(), "/app/map/api/accuracy").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(state["job"]["state"], "downloading");
    assert_eq!(state["job"]["source"], "automatic");
    let (code, state) = post(journal.path(), "/app/map/api/accuracy/remove", "{}").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(state["installed"], Value::Null);
    assert_eq!(state["job"]["state"], "idle");
    assert!(!root.join("installed.json").exists());
}

#[test]
fn failed_download_spawn_reports_failure_and_releases_the_reservation_for_retry() {
    let journal = location_only_journal();
    let response =
        crate::accuracy::start_download(journal.path(), ENGLISH, |path, _reservation| {
            assert_eq!(
                solstone_core_location::install::accuracy_job(&path)
                    .unwrap()
                    .state,
                "downloading"
            );
            Err(std::io::Error::other("injected thread refusal"))
        });
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(solstone_core_location::install::accuracy_job(journal.path()).is_none());
    let _retry = solstone_core_location::install::reserve_install(journal.path()).unwrap();
    assert_eq!(
        solstone_core_location::install::accuracy_job(journal.path())
            .unwrap()
            .state,
        "downloading"
    );
}

async fn post(root: &Path, uri: &str, body: &str) -> (StatusCode, Value) {
    let response = app(root.to_path_buf())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Visits a few metres apart on two dates: one place.
fn set_region(root: &Path, region: &str) {
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        serde_json::json!({"identity": {"region": region}}).to_string(),
    )
    .unwrap();
}

fn journal_with_a_place() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    set_region(root.path(), "US");
    for (day, iso) in [("20261001", "2026-10-01"), ("20261002", "2026-10-02")] {
        write(
            root.path(),
            day,
            "phone_location",
            "150000_300",
            &format!(
                "{IPHONE_HEADER}\n{{\"arrival\":\"{iso}T21:02:00Z\",\"departure\":\"{iso}T22:40:00Z\",\"h_acc\":20,\"lat\":39.7527,\"lon\":-105.0001,\"schema\":\"solstone.location.visit/1\"}}\n"
            ),
        );
    }
    let mut reconciler = Reconciler::default();
    solstone_core_location::reconcile_journal(root.path(), &mut reconciler).unwrap();
    root
}

#[tokio::test]
async fn map_reads_pause_on_a_bad_place_list_and_recover_without_unhiding() {
    let journal = journal_with_a_place();
    let root = journal.path();
    let path = solstone_core_location::places::store_path(root);
    let mut store = PlaceStore::read_strict(root).unwrap();
    store.places[0].hidden = true;
    let place = format!("/app/map/api/place/{}", store.places[0].id);
    let routes = [
        "/app/map/api/day/20261002",
        "/app/map/api/week/20261002",
        "/app/map/api/month/202610",
        "/app/map/api/places",
        &place,
    ];

    fs::remove_file(&path).unwrap();
    for uri in routes {
        let expected = if uri == place {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::OK
        };
        assert_eq!(get(root, uri).await.0, expected, "{uri}");
    }
    let mut invalid = serde_json::to_value(&store).unwrap();
    invalid["places"][0]["alias"] = json!("private-marker");
    let mut newer = store.clone();
    newer.version += 1;
    for bad in [invalid.to_string(), serde_json::to_string(&newer).unwrap()] {
        fs::write(&path, &bad).unwrap();
        for uri in routes {
            let (status, _, body) = get(root, uri).await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{uri}");
            assert_eq!(body["reason_code"], "places_unavailable");
            assert_eq!(body.as_object().unwrap().len(), 3);
            assert!(!body.to_string().contains("private-marker"));
            assert!(!body.to_string().contains("39.7527"));
        }
        let (status, error) = post(root, &place, r#"{"hidden":false}"#).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(error["reason_code"], "place_edit_failed");
        assert!(!error.to_string().contains("private-marker"));
        assert_eq!(fs::read_to_string(&path).unwrap(), bad);
    }

    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    for uri in routes {
        assert_eq!(get(root, uri).await.2["reason_code"], "places_unavailable");
    }
    fs::remove_dir(&path).unwrap();
    store.write(root).unwrap();
    for (uri, pointer) in routes.into_iter().zip([
        "/entries/0/place_ref",
        "/days/5/items/0/place_ref",
        "/days/1/items/0/place_ref",
        "/places/0",
        "",
    ]) {
        let (status, _, body) = get(root, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(body.pointer(pointer).unwrap()["hidden"], true, "{uri}");
    }
    assert_eq!(get(root, routes[0]).await.2["entries"][0]["on_map"], false);
    let (status, _, missing) = get(root, "/app/map/api/place/ffffffffffff").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing["reason_code"], "unknown_place");
}

#[tokio::test]
async fn a_saved_place_with_no_fresh_view_is_acknowledged() {
    use solstone_core_location::PlaceReadError;
    use solstone_core_location::area::AreaTierError;

    for (result, reason) in [
        (Ok(None), "unknown_place"),
        (
            Err(PlaceReadError::Store(
                std::io::ErrorKind::PermissionDenied.into(),
            )),
            "places_unavailable",
        ),
        (
            Err(PlaceReadError::Area(AreaTierError::Unavailable(
                "missing".into(),
            ))),
            "area_names_unavailable",
        ),
    ] {
        let response = places::saved_response(result, ENGLISH);
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["saved"], true);
        assert_eq!(body["reason_code"], reason);
        assert!(body.get("id").is_none());
    }
}

#[tokio::test]
async fn a_place_is_listed_described_renamed_and_hidden() {
    let journal = journal_with_a_place();
    let (status, _, list) = get(journal.path(), "/app/map/api/places").await;
    assert_eq!(status, StatusCode::OK);
    let places = list["places"].as_array().unwrap();
    assert_eq!(places.len(), 1);
    assert_eq!(places[0]["dates"], 2);
    let id = places[0]["id"].as_str().unwrap().to_owned();
    let uri = format!("/app/map/api/place/{id}");

    let (status, _) = post(journal.path(), &uri, r#"{"alias":"garage"}"#).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = post(
        journal.path(),
        "/app/map/api/place/ffffffffffff",
        r#"{"hidden":true}"#,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, edited) = post(
        journal.path(),
        &uri,
        r#"{"name":"  the climbing gym ","alias":"work","hidden":true}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(edited["label"], "the climbing gym");
    assert_eq!(edited["alias"], "work");
    assert_eq!(edited["hidden"], true);
    assert_eq!(edited["stays"].as_array().unwrap().len(), 2);

    let (_, _, day) = get(journal.path(), "/app/map/api/day/20261002").await;
    let visit = &day["entries"][0];
    assert_eq!(visit["place_ref"]["owner_name"], "the climbing gym");
    assert_eq!(visit["place_ref"]["hidden"], true);
    assert_eq!(
        visit["on_map"], false,
        "a hidden place's visit is off the map"
    );
    assert_eq!(
        day["map"],
        Value::Null,
        "with nothing left to draw, there is no map"
    );

    let (_, cleared) = post(journal.path(), &uri, r#"{"name":null,"alias":null}"#).await;
    assert_eq!(cleared["owner_name"], Value::Null);
    assert_eq!(cleared["hidden"], true, "a field left out is unchanged");
}

#[tokio::test]
async fn a_week_follows_the_country_with_its_visits() {
    let journal = journal_with_a_place();
    let (status, _, week) = get(journal.path(), "/app/map/api/week/20261002").await;
    assert_eq!(status, StatusCode::OK);
    let days = week["days"].as_array().unwrap();
    assert_eq!(days[4]["day"], "20261001");
    assert_eq!(days[4]["items"].as_array().unwrap().len(), 1);
    assert_eq!(days[0]["items"].as_array().unwrap().len(), 0);

    // A day in the week, its Sunday and Saturday, the Sunday after, and a week
    // that crosses the year: where each starts and ends, and the weeks beside it.
    for (day, start, end, previous, next) in [
        ("20261002", "20260927", "20261003", "20260920", "20261004"),
        ("20260927", "20260927", "20261003", "20260920", "20261004"),
        ("20261003", "20260927", "20261003", "20260920", "20261004"),
        ("20261004", "20261004", "20261010", "20260927", "20261011"),
        ("20270101", "20261227", "20270102", "20261220", "20270103"),
    ] {
        let (_, _, week) = get(journal.path(), &format!("/app/map/api/week/{day}")).await;
        let days = week["days"].as_array().unwrap();
        assert_eq!(days.len(), 7, "{day}");
        assert_eq!(week["start"], start, "{day}");
        assert_eq!(days[0]["day"], start, "{day}");
        assert_eq!(days[6]["day"], end, "{day}");
        assert_eq!(week["previous"], previous, "{day}");
        assert_eq!(week["next"], next, "{day}");
    }
    for (region, start, previous, next, thursday) in [
        ("ES", "20260928", "20260921", "20261005", 3usize),
        ("EG", "20260926", "20260919", "20261003", 5),
        ("MV", "20260925", "20260918", "20261002", 6),
        ("US", "20260927", "20260920", "20261004", 4),
    ] {
        set_region(journal.path(), region);
        let (_, _, week) = get(journal.path(), "/app/map/api/week/20261001").await;
        assert_eq!(week["start"], start, "{region}");
        assert_eq!(week["previous"], previous);
        assert_eq!(week["next"], next);
        let days = week["days"].as_array().unwrap();
        assert_eq!(days.len(), 7);
        assert_eq!(days[0]["day"], start);
        assert_eq!(days[thursday]["day"], "20261001");
        assert_eq!(days[thursday]["items"].as_array().unwrap().len(), 1);
    }
    let (status, _, _) = get(journal.path(), "/app/map/api/week/2026100").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

fn month_journal() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        "20260930",
        "phone_location",
        "100000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            r#"{"arrival":"2026-09-30T10:00:00Z","departure":"2026-09-30T11:00:00Z","h_acc":20,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#
        ),
    );
    write(
        root.path(),
        "20261001",
        "phone_location",
        "120000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            r#"{"arrival":"2026-10-01T12:00:00Z","departure":"2026-10-01T13:00:00Z","h_acc":20,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#
        ),
    );
    write(
        root.path(),
        "20261015",
        "phone_location",
        "140000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            r#"{"arrival":"2026-10-15T14:00:00Z","departure":"2026-10-15T15:00:00Z","h_acc":20,"lat":41.878,"lon":-87.630,"schema":"solstone.location.visit/1"}"#
        ),
    );
    write(
        root.path(),
        "20261101",
        "phone_location",
        "160000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            r#"{"arrival":"2026-11-01T16:00:00Z","departure":"2026-11-01T17:00:00Z","h_acc":20,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#
        ),
    );
    let mut reconciler = Reconciler::default();
    solstone_core_location::reconcile_journal(root.path(), &mut reconciler).unwrap();
    root
}

#[tokio::test]
async fn a_month_runs_first_to_last_calendar_day_with_before_and_after() {
    let journal = month_journal();
    let (status, _, month) = get(journal.path(), "/app/map/api/month/202610").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(month["month"], "202610");
    assert_eq!(month["previous"], "202609");
    assert_eq!(month["next"], "202611");

    let days = month["days"].as_array().unwrap();
    assert_eq!(days.len(), 31);
    assert_eq!(days[0]["day"], "20261001");
    assert_eq!(days[30]["day"], "20261031");

    for d in days {
        let day_str = d["day"].as_str().unwrap();
        assert_ne!(day_str, "20260930");
        assert_ne!(day_str, "20261101");
    }

    assert_eq!(month["before"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(month["after"]["items"].as_array().unwrap().len(), 1);

    use sha2::{Digest, Sha256};
    let expected_key =
        format!("{:064x}", Sha256::digest(b"stream:phone_location"))[..8].to_string();
    let key1 = days[0]["devices"][0]["key"].as_str().unwrap();
    let key15 = days[14]["devices"][0]["key"].as_str().unwrap();
    assert_eq!(key1, expected_key);
    assert_eq!(key15, expected_key);

    let body_str = serde_json::to_string(&month).unwrap();
    assert!(!body_str.contains("stream:phone_location"));

    let towns = month["towns"].as_array().unwrap();
    assert!(towns.len() >= 2);
    let has_denver = towns.iter().any(|t| {
        (t["lat"].as_f64().unwrap() - 39.7527).abs() <= 0.5
            && (t["lon"].as_f64().unwrap() - (-105.0001)).abs() <= 0.5
    });
    let has_far = towns.iter().any(|t| {
        (t["lat"].as_f64().unwrap() - 41.878).abs() <= 0.5
            && (t["lon"].as_f64().unwrap() - (-87.630)).abs() <= 0.5
    });
    assert!(has_denver, "must have a town near Denver");
    assert!(has_far, "must have a town near far point");
}

#[cfg(unix)]
#[tokio::test]
async fn a_day_that_cant_be_read_is_never_a_day_without_location() {
    use std::os::unix::fs::PermissionsExt;
    let journal = journal_with_a_place();
    let pages = [
        ("/app/map/api/day/20261001", None),
        ("/app/map/api/week/20261001", Some(4)),
        ("/app/map/api/month/202610", Some(0)),
    ];
    let folder = journal.path().join("chronicle/20261001/phone_location");
    let lock = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    for (unread, mode) in [(false, 0o755), (true, 0o000), (false, 0o755)] {
        lock(mode);
        assert_eq!(fs::read_dir(&folder).is_err(), unread, "run without root");
        let mut found = Vec::new();
        for (uri, at) in pages {
            let (status, _, body) = get(journal.path(), uri).await;
            found.push((uri, at, status, body));
        }
        lock(0o755);
        for (uri, at, status, body) in found {
            assert_eq!(status, StatusCode::OK, "{uri}");
            let day = at.map_or(&body, |at: usize| &body["days"][at]);
            assert_eq!(day["day"], "20261001", "{uri}");
            assert_eq!(day.get("unread"), unread.then_some(&Value::Bool(true)));
            if let Some(at) = at {
                assert_eq!(body["days"][at + 1].get("unread"), None, "{uri}");
            }
        }
    }
}

#[tokio::test]
async fn a_month_handles_hidden_places() {
    let journal = journal_with_a_place();
    let (status, _, list) = get(journal.path(), "/app/map/api/places").await;
    assert_eq!(status, StatusCode::OK);
    let id = list["places"][0]["id"].as_str().unwrap().to_owned();
    let uri = format!("/app/map/api/place/{id}");
    let (status, _) = post(journal.path(), &uri, r#"{"hidden":true}"#).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, month) = get(journal.path(), "/app/map/api/month/202610").await;
    assert_eq!(status, StatusCode::OK);
    let oct1 = &month["days"][0];
    assert_eq!(oct1["items"][0]["on_map"], false);
    assert!(month["places"].as_object().unwrap().contains_key(&id));
}

#[tokio::test]
async fn bad_months_are_refused() {
    let root = tempfile::tempdir().unwrap();
    for uri in ["/app/map/api/month/2026-9", "/app/map/api/month/202613"] {
        let (status, _, body) = get(root.path(), uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(body["reason_code"], "invalid_month");
    }
    let (status, _, body) = get(root.path(), "/app/map/month/202613").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason_code"], "invalid_month");

    let (status, _, body) = get(root.path(), "/app/map/api/stats/202613").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "invalid_month");
}

#[tokio::test]
async fn an_empty_journal_returns_an_empty_month_successfully() {
    let root = tempfile::tempdir().unwrap();
    let (status, _, month) = get(root.path(), "/app/map/api/month/202610").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(month["days"].as_array().unwrap().len(), 31);
    assert_eq!(month["journal_has_location"], false);
}

fn visit(arrival: &str, departure: Option<&str>, lat: f64, lon: f64) -> String {
    let departure = departure.map_or_else(|| "null".to_owned(), |d| format!("\"{d}\""));
    format!(
        r#"{{"arrival":"{arrival}","departure":{departure},"h_acc":40,"lat":{lat},"lon":{lon},"schema":"solstone.location.visit/1"}}"#
    )
}

fn departures(items: &Value) -> Vec<Option<String>> {
    items
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["kind"] == "visit")
        .map(|item| item["departure"]["clock"].as_str().map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn the_day_and_week_list_each_visit_once_when_its_complete_report_lands_the_next_day() {
    let root = tempfile::tempdir().unwrap();
    // The clocks below are Denver's, so name the owner's zone rather than
    // reading the zone of the computer running the test.
    fs::create_dir_all(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"region":"US","timezone":"America/Denver"}}"#,
    )
    .unwrap();
    let report = |day: &str, segment: &str, line: String| {
        write(
            root.path(),
            day,
            "phone_location",
            segment,
            &format!("{IPHONE_HEADER}\n{line}\n"),
        );
    };
    // A morning visit reported twice on its own day, the second time refined.
    report(
        "20261001",
        "085800_300",
        visit("2026-10-01T14:58:00Z", None, 39.7527, -105.0001),
    );
    report(
        "20261001",
        "120500_300",
        visit(
            "2026-10-01T15:00:00Z",
            Some("2026-10-01T18:06:00Z"),
            39.7530,
            -105.0003,
        ),
    );
    // An evening visit whose complete report lands on October 2.
    report(
        "20261001",
        "211000_300",
        visit("2026-10-02T03:10:00Z", None, 39.7555, -105.2211),
    );
    report(
        "20261002",
        "080000_300",
        visit(
            "2026-10-02T03:11:00Z",
            Some("2026-10-02T14:00:00Z"),
            39.7556,
            -105.2212,
        ),
    );
    // An arrival that never got a complete report stays open-ended.
    report(
        "20261002",
        "190000_300",
        visit("2026-10-03T01:00:00Z", None, 39.7527, -105.0001),
    );

    let (status, _, day) = get(root.path(), "/app/map/api/day/20261001").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        departures(&day["entries"]),
        vec![Some("12:06".to_owned()), Some("08:00".to_owned())]
    );
    let (_, _, week) = get(root.path(), "/app/map/api/week/20261001").await;
    let days = week["days"].as_array().unwrap();
    assert_eq!(days[4]["day"], "20261001");
    assert_eq!(
        departures(&days[4]["items"]),
        vec![Some("12:06".to_owned()), Some("08:00".to_owned())]
    );
    assert_eq!(days[5]["day"], "20261002");
    assert_eq!(
        departures(&days[5]["items"]),
        vec![Some("08:00".to_owned()), None]
    );
}

/// A phone and a tablet at one spot overnight, and a phone's early report of
/// arriving that its full report, two days on, was never matched with.
#[tokio::test]
async fn an_overnight_stay_two_devices_reported_is_one_row_with_both_its_dates() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();
    let report = |day: &str, stream: &str, line: String| {
        write(
            root.path(),
            day,
            stream,
            "080000_300",
            &format!("{IPHONE_HEADER}\n{line}\n").replace("\"h_acc\":40", "\"h_acc\":20"),
        );
    };
    let at = |arrival: &str, departure: Option<&str>| visit(arrival, departure, 39.7527, -105.0001);
    // 21:00 on October 1 to 07:00 on October 3, by the owner's clock.
    report(
        "20261001",
        "phone_location",
        at("2026-10-02T03:00:00Z", None),
    );
    let left = Some("2026-10-03T13:00:00Z");
    report(
        "20261003",
        "phone_location",
        at("2026-10-02T03:01:00Z", left),
    );
    report(
        "20261003",
        "tablet_location",
        at("2026-10-02T03:04:00Z", left),
    );
    let mut reconciler = Reconciler::default();
    solstone_core_location::reconcile_journal(root.path(), &mut reconciler).unwrap();

    let (_, _, list) = get(root.path(), "/app/map/api/places").await;
    let place = &list["places"][0];
    assert_eq!(place["dates"], 3, "the day between counts: {place}");
    assert_eq!(place["night_dates"], 2);
    let uri = format!("/app/map/api/place/{}", place["id"].as_str().unwrap());
    let (_, _, place) = get(root.path(), &uri).await;
    assert_eq!(
        place["stays"],
        json!([{
            "day": "20261001",
            "start": {"day": "20261001", "clock": "21:01"},
            "end": {"day": "20261003", "clock": "07:00"},
            "lasted": 122_340,
            "kind": "reported",
            "photos": 0,
        }])
    );

    let (_, _, day) = get(root.path(), "/app/map/api/day/20261003").await;
    let entries = day["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["reports"].as_array().unwrap().len(), 2);
    assert_eq!(entries[0]["segments"].as_array().unwrap().len(), 2);
}

/// A phone reported arriving at 18:00 on October 1, and a tablet was there from
/// 18:05 to 20:00. `phone` is what else the phone recorded, by day.
fn arrived_with_a_tablet(phone: &[(&str, String)]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();
    let report = |day: &str, stream: &str, segment: &str, lines: &str| {
        write(
            root.path(),
            day,
            stream,
            segment,
            &format!("{IPHONE_HEADER}\n{lines}\n"),
        );
    };
    let (lat, lon) = HOME;
    // An earlier date there, so the spot is a place.
    let earlier = visit(
        "2026-09-29T00:00:00Z",
        Some("2026-09-29T01:00:00Z"),
        lat,
        lon,
    );
    report("20260928", "phone_location", "180000_300", &earlier);
    let arrived = visit("2026-10-02T00:00:00Z", None, lat, lon);
    report("20261001", "phone_location", "180000_300", &arrived);
    let tablet: Vec<String> = (5..=120)
        .step_by(5)
        .map(|minute| {
            let (hour, minute) = (minute / 60, minute % 60);
            fix(&format!("2026-10-02T{hour:02}:{minute:02}:00Z"), lat, lon)
        })
        .collect();
    report(
        "20261001",
        "tablet_location",
        "180500_300",
        &tablet.join("\n"),
    );
    for (day, lines) in phone {
        report(day, "phone_location", "203000_300", lines);
    }
    let mut reconciler = Reconciler::default();
    solstone_core_location::reconcile_journal(root.path(), &mut reconciler).unwrap();
    root
}

const HOME: (f64, f64) = (39.7527, -105.0001);
/// 800 m from it.
const DOWN_THE_ROAD: (f64, f64) = (39.7599, -105.0001);

/// When the stop that began at 18:00 on October 1, or at 18:01 by the phone's
/// complete report, ended, by the day, the week, the month and the place's page,
/// as of `now`.
fn end_on_each_page(root: &Path, now: &str) -> [Option<String>; 4] {
    let now: jiff::Timestamp = now.parse().unwrap();
    let lately = Lately::new(root, now);
    let store = PlaceStore::read(root);
    let tier = solstone_core_location::area_tier().unwrap();
    let views = |keys: &[String]| {
        solstone_core_location::read_journal_days_with_unnamed_readings(root, keys, &store).unwrap()
    };
    let only = |items: &Value| {
        assert_eq!(departures(items).len(), 1, "{items}");
        let visit = items.as_array().unwrap().iter();
        let left = &visit.clone().find(|item| item["kind"] == "visit").unwrap()["departure"];
        Some(format!(
            "{} {}",
            left["day"].as_str()?,
            left["clock"].as_str()?
        ))
    };

    let view = solstone_core_location::read_journal_day(root, "20261001", &store).unwrap();
    let day = day_payload(&view, tier, &[], &store, &lately, ENGLISH);

    let sunday = solstone_core_time::parse_day("20260927").unwrap();
    let keys: Vec<String> = ["20260927", "20260928", "20260929", "20260930", "20261001"]
        .map(str::to_owned)
        .to_vec();
    let week = places::build_week_json(
        sunday,
        keys.clone(),
        views(&keys),
        &store,
        &lately,
        String::new(),
        String::new(),
        ENGLISH,
    );

    let mut keys = vec!["20260930".to_owned()];
    keys.extend((1..=31).map(|date| format!("202610{date:02}")));
    keys.push("20261101".to_owned());
    let month = places::build_month_json(
        root,
        "202610",
        String::new(),
        String::new(),
        "20261001".to_owned(),
        keys.clone(),
        views(&keys),
        tier,
        &store,
        &lately,
        ENGLISH,
    );

    let id = &store.places[0].id;
    let place = solstone_core_location::read_place(root, id, now)
        .unwrap()
        .unwrap();
    let stay = place
        .stays
        .iter()
        .find(|stay| {
            stay.start.as_ref().is_some_and(|start| {
                start.day == "20261001" && ["18:00", "18:01"].contains(&start.clock.as_str())
            })
        })
        .unwrap();
    [
        only(&day["entries"]),
        only(&week["days"][4]["items"]),
        only(&month["days"][0]["items"]),
        (stay.end.as_ref()).map(|end| format!("{} {}", end.day, end.clock)),
    ]
}

#[test]
fn every_page_agrees_on_whether_a_stop_is_still_going() {
    let at =
        |clock: &str, (lat, lon): (f64, f64)| fix(&format!("2026-10-02T{clock}:00Z"), lat, lon);
    let home_until_2030 = format!(
        "{}\n{}\n{}",
        at("00:01", DOWN_THE_ROAD),
        at("01:00", HOME),
        at("02:30", HOME)
    );
    let going = || [None, None, None, None];
    let ended = || [(); 4].map(|()| Some("20261001 20:00".to_owned()));

    // One reading down the road as the phone arrived, then home until 20:30.
    let root = arrived_with_a_tablet(&[("20261001", home_until_2030.clone())]);
    assert_eq!(
        end_on_each_page(root.path(), "2026-10-02T02:45:00Z"),
        going()
    );

    // Down the road and not back.
    let left = format!("{home_until_2030}\n{}", at("02:40", DOWN_THE_ROAD));
    let root = arrived_with_a_tablet(&[("20261001", left)]);
    assert_eq!(
        end_on_each_page(root.path(), "2026-10-02T02:45:00Z"),
        ended()
    );

    // It never recorded anything again.
    let root = arrived_with_a_tablet(&[]);
    assert_eq!(
        end_on_each_page(root.path(), "2026-10-02T23:59:00Z"),
        going()
    );
    assert_eq!(
        end_on_each_page(root.path(), "2026-10-03T00:01:00Z"),
        ended()
    );
    assert_eq!(
        end_on_each_page(root.path(), "2026-12-01T00:00:00Z"),
        ended()
    );

    // Still there two days on, and there again after a visit elsewhere.
    let (lat, lon) = HOME;
    let sunday = ("20261003", fix("2026-10-03T16:00:00Z", lat, lon));
    let root = arrived_with_a_tablet(std::slice::from_ref(&sunday));
    assert_eq!(
        end_on_each_page(root.path(), "2026-10-03T17:00:00Z"),
        going()
    );
    let (lat, lon) = DOWN_THE_ROAD;
    let away = visit(
        "2026-10-02T17:00:00Z",
        Some("2026-10-02T18:00:00Z"),
        lat,
        lon,
    );
    let root = arrived_with_a_tablet(&[("20261002", away), sunday]);
    assert_eq!(
        end_on_each_page(root.path(), "2026-10-03T17:00:00Z"),
        ended()
    );
}

/// The phone's full report is kept under the day it left, two midnights on.
#[test]
fn a_stop_ends_when_the_phone_said_days_later_that_it_left() {
    let (lat, lon) = HOME;
    let full = |arrival: &str, left: &str| visit(arrival, Some(left), lat, lon);
    let left = |end: &str| [(); 4].map(|()| Some(end.to_owned()));

    let report = full("2026-10-02T00:01:00Z", "2026-10-03T13:00:00Z");
    let root = arrived_with_a_tablet(&[("20261003", report)]);
    for now in ["2026-10-03T14:00:00Z", "2026-12-01T00:00:00Z"] {
        assert_eq!(end_on_each_page(root.path(), now), left("20261003 07:00"));
    }
    // The phone's own line says so too, by its complete report.
    let phone_line = |root: &Path| {
        let store = PlaceStore::read(root);
        let view = solstone_core_location::read_journal_day(root, "20261001", &store).unwrap();
        let lately = Lately::new(root, "2026-12-01T00:00:00Z".parse().unwrap());
        let line = line_json(&day_lines(&view, &store, &lately)[0], &store, ENGLISH);
        line["reports"][0].clone()
    };
    assert_eq!(phone_line(root.path())["departure"]["day"], "20261003");
    assert_eq!(phone_line(root.path())["departure"]["clock"], "07:00");

    // Too long ago for a day to look for it, and the clocks went back an hour
    // on November 1, while it was there: the phone's line still says when.
    let report = full("2026-10-02T00:01:00Z", "2026-11-02T14:00:00Z");
    let root = arrived_with_a_tablet(&[("20261102", report)]);
    assert_eq!(
        end_on_each_page(root.path(), "2026-11-02T15:00:00Z"),
        left("20261102 07:00")
    );
    let phone = phone_line(root.path());
    assert_eq!(phone["departure"], Value::Null);
    assert_eq!(phone["left"]["day"], "20261102");
    assert_eq!(phone["left"]["clock"], "07:00");

    // A full report of another arrival doesn't say when this one ended.
    let report = full("2026-10-03T00:00:00Z", "2026-10-03T13:00:00Z");
    let root = arrived_with_a_tablet(&[("20261003", report)]);
    assert_eq!(
        end_on_each_page(root.path(), "2026-10-03T14:00:00Z"),
        left("20261001 20:00")
    );
}

/// A journal in Denver's zone holding one line for each day given, in the
/// phone's stream, with every day's record built.
fn phone_journal(lines: &[(&str, &str, String)]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();
    for (day, segment, line) in lines {
        write(
            root.path(),
            day,
            "phone_location",
            segment,
            &format!("{IPHONE_HEADER}\n{line}\n"),
        );
    }
    let mut reconciler = Reconciler::default();
    solstone_core_location::reconcile_journal(root.path(), &mut reconciler).unwrap();
    root
}

/// Every visit a page lists, by day: its two ends and where it was.
fn visits_of(items: &Value) -> Vec<(String, Option<String>, String)> {
    let time = |time: &Value| {
        Some(format!(
            "{} {}",
            time["day"].as_str()?,
            time["clock"].as_str()?
        ))
    };
    (items.as_array().unwrap().iter())
        .filter(|item| item["kind"] == "visit")
        .map(|item| {
            (
                time(&item["arrival"]).unwrap(),
                time(&item["departure"]),
                item["point"].to_string(),
            )
        })
        .collect()
}

async fn visits_on(root: &Path, day: &str) -> Vec<(String, Option<String>, String)> {
    let (status, _, page) = get(root, &format!("/app/map/api/day/{day}")).await;
    assert_eq!(status, StatusCode::OK);
    visits_of(&page["entries"])
}

/// The visits the week and the month around October 1 list on a day.
async fn visits_in_week_and_month(
    root: &Path,
    day: &str,
) -> [Vec<(String, Option<String>, String)>; 2] {
    let mut found = Vec::new();
    for uri in [
        format!("/app/map/api/week/{day}"),
        format!("/app/map/api/month/{}", &day[..6]),
    ] {
        let (status, _, page) = get(root, &uri).await;
        assert_eq!(status, StatusCode::OK);
        let days = page["days"].as_array().unwrap();
        let day = days.iter().find(|entry| entry["day"] == *day).unwrap();
        found.push(visits_of(&day["items"]));
    }
    found.try_into().unwrap()
}

/// Two reports of a stay from 18:00 on October 2 to 08:00 on October 5, about
/// 90 m apart, the one made on arriving the closer of the two.
fn weekend_away() -> [(&'static str, &'static str, String); 2] {
    let arrived = visit("2026-10-03T00:00:00Z", None, 39.7527, -105.0001);
    let left = Some("2026-10-05T14:00:00Z");
    let whole = visit("2026-10-03T00:01:00Z", left, 39.7535, -105.0001);
    [
        (
            "20261002",
            "180000_300",
            arrived.replace("\"h_acc\":40", "\"h_acc\":25"),
        ),
        ("20261005", "080000_300", whole),
    ]
}

#[tokio::test]
async fn a_stay_over_several_midnights_is_the_same_on_every_day_it_covers() {
    let root = phone_journal(&weekend_away());
    let stay = (
        "20261002 18:01".to_owned(),
        Some("20261005 08:00".to_owned()),
        "[39.7527,-105.0001,25.0]".to_owned(),
    );
    for day in ["20261002", "20261003", "20261004", "20261005"] {
        assert_eq!(
            visits_on(root.path(), day).await,
            std::slice::from_ref(&stay),
            "{day}"
        );
        let pages = visits_in_week_and_month(root.path(), day).await;
        assert_eq!(pages, [vec![stay.clone()], vec![stay.clone()]], "{day}");
    }
    for day in ["20261001", "20261006"] {
        assert_eq!(visits_on(root.path(), day).await, [], "{day}");
    }
    // The device is named on a day it sent nothing else on, with one visit.
    let (_, _, page) = get(root.path(), "/app/map/api/day/20261003").await;
    assert_eq!(page["devices"].as_array().unwrap().len(), 1);
    assert_eq!(page["devices"][0]["visits"], 1);
    assert_eq!(page["devices"][0]["readings"], 0);
    let (_, _, page) = get(root.path(), "/app/map/api/day/20261002").await;
    assert_eq!(page["devices"][0]["visits"], 1);

    // Once the complete report is deleted, nothing says when it ended.
    fs::remove_dir_all(root.path().join("chronicle/20261005/phone_location")).unwrap();
    let open = visits_on(root.path(), "20261002").await;
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].1, None);
    assert_eq!(visits_on(root.path(), "20261003").await, []);
}

#[cfg(unix)]
#[tokio::test]
async fn a_stay_kept_where_it_cant_be_read_leaves_no_day_looking_empty() {
    use std::os::unix::fs::PermissionsExt;
    let root = phone_journal(&weekend_away());
    let folder = root.path().join("chronicle/20261005/phone_location");
    let lock = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    for (locked, mode) in [(true, 0o000), (false, 0o755)] {
        lock(mode);
        assert_eq!(fs::read_dir(&folder).is_err(), locked, "run without root");
        let mut found = Vec::new();
        for day in ["20261001", "20261002", "20261003", "20261004"] {
            let (_, _, page) = get(root.path(), &format!("/app/map/api/day/{day}")).await;
            found.push((day, "day", page));
            for (name, uri) in [
                ("week", format!("/app/map/api/week/{day}")),
                ("month", "/app/map/api/month/202610".to_owned()),
            ] {
                let (_, _, page) = get(root.path(), &uri).await;
                let days = page["days"].as_array().unwrap();
                let entry = days.iter().find(|entry| entry["day"] == *day).unwrap();
                found.push((day, name, entry.clone()));
            }
        }
        lock(0o755);
        for (day, page, body) in found {
            let unread = locked && day != "20261001";
            assert_eq!(
                body.get("unread"),
                unread.then_some(&Value::Bool(true)),
                "{day} {page}"
            );
        }
    }
}

#[tokio::test]
async fn an_arrival_no_report_ever_closes_keeps_no_end() {
    let (lat, lon) = HOME;
    let arrived = visit("2026-10-03T00:00:00Z", None, lat, lon);
    let another = |arrival: &str, (lat, lon): (f64, f64)| {
        visit(arrival, Some("2026-10-05T14:00:00Z"), lat, lon)
    };
    for (later, on_the_fourth) in [
        // Nothing at all, a later visit there, and one elsewhere that began
        // as this one did.
        (None, 0),
        (Some(another("2026-10-04T23:00:00Z", HOME)), 1),
        (Some(another("2026-10-03T00:01:00Z", DOWN_THE_ROAD)), 1),
    ] {
        let mut lines = vec![("20261002", "180000_300", arrived.clone())];
        lines.extend(later.map(|line| ("20261005", "080000_300", line)));
        let root = phone_journal(&lines);
        let open = |visits: Vec<(String, Option<String>, String)>| {
            visits.iter().filter(|(_, end, _)| end.is_none()).count()
        };
        for day in ["20261002", "20261003", "20261004", "20261005"] {
            let expected = usize::from(day == "20261002");
            assert_eq!(open(visits_on(root.path(), day).await), expected, "{day}");
            for page in visits_in_week_and_month(root.path(), day).await {
                assert_eq!(open(page), expected, "{day}");
            }
        }
        let fourth = visits_on(root.path(), "20261004").await;
        assert_eq!(fourth.len(), on_the_fourth);
    }
}

#[tokio::test]
async fn a_stay_longer_than_a_page_looks_ahead_is_left_as_reported() {
    let (lat, lon) = HOME;
    let journal = |left_on: &'static str, left: &str| {
        phone_journal(&[
            (
                "20261002",
                "180000_300",
                visit("2026-10-03T00:00:00Z", None, lat, lon),
            ),
            (
                left_on,
                "070000_300",
                visit("2026-10-03T00:01:00Z", Some(left), lat, lon),
            ),
        ])
    };
    // 31 days after it began, and 32.
    let root = journal("20261102", "2026-11-02T14:00:00Z");
    for day in ["20261002", "20261017", "20261102"] {
        let end = visits_on(root.path(), day).await.remove(0).1;
        assert_eq!(end.as_deref(), Some("20261102 07:00"), "{day}");
    }
    let root = journal("20261103", "2026-11-03T14:00:00Z");
    assert_eq!(visits_on(root.path(), "20261002").await[0].1, None);
    assert_eq!(visits_on(root.path(), "20261017").await, []);
    assert_eq!(visits_on(root.path(), "20261103").await.len(), 1);
}

#[tokio::test]
async fn a_stay_shown_on_each_day_takes_in_what_the_day_says_of_it() {
    // On the day between, the phone's readings make a stay at the spot, it
    // went out for an hour, and a second complete report ends the stay later.
    let mut lines = weekend_away().to_vec();
    let readings: Vec<String> = (0..12)
        .map(|n| {
            fix(
                &format!("2026-10-03T20:{:02}:00Z", n * 5),
                39.7527,
                -105.0001,
            )
        })
        .collect();
    lines.push(("20261003", "140000_300", readings.join("\n")));
    let (lat, lon) = DOWN_THE_ROAD;
    let left = Some("2026-10-04T17:00:00Z");
    lines.push((
        "20261004",
        "110000_300",
        visit("2026-10-04T16:00:00Z", left, lat, lon),
    ));
    let left = Some("2026-10-05T15:00:00Z");
    lines.push((
        "20261005",
        "090000_300",
        visit("2026-10-03T00:01:00Z", left, 39.7535, -105.0002),
    ));
    let root = phone_journal(&lines);
    for (day, others) in [
        ("20261002", 0),
        ("20261003", 0),
        ("20261004", 1),
        ("20261005", 0),
    ] {
        let visits = visits_on(root.path(), day).await;
        assert_eq!(visits.len(), 1 + others, "{day}: {visits:?}");
        assert_eq!(visits[0].0, "20261002 18:01", "{day}");
        assert_eq!(visits[0].1.as_deref(), Some("20261005 09:00"), "{day}");
        let (_, _, page) = get(root.path(), &format!("/app/map/api/day/{day}")).await;
        let entries = page["entries"].as_array().unwrap();
        assert!(
            !entries.iter().any(|entry| entry["kind"] == "stay"),
            "{day}"
        );
    }
}

/// Reports of one stay can fall in two places: it is counted at one.
#[tokio::test]
async fn a_stay_reported_in_two_places_counts_at_the_one_the_days_show() {
    let mut lines = weekend_away().to_vec();
    // Two dates at each spot, so each is a place of its own.
    for (day, date, lat) in [
        ("20260901", "2026-09-01", 39.7527),
        ("20260903", "2026-09-03", 39.7527),
        ("20260905", "2026-09-05", 39.7538),
        ("20260907", "2026-09-07", 39.7538),
    ] {
        let (from, to) = (format!("{date}T16:00:00Z"), format!("{date}T17:00:00Z"));
        lines.push((day, "100000_300", visit(&from, Some(&to), lat, -105.0001)));
    }
    let root = phone_journal(&lines);
    let (_, _, list) = get(root.path(), "/app/map/api/places").await;
    let places = list["places"].as_array().unwrap();
    assert_eq!(places.len(), 2, "{list}");
    let dates: Vec<&Value> = places.iter().map(|place| &place["dates"]).collect();
    assert_eq!(dates, [&json!(6), &json!(2)], "{list}");
    assert_eq!(places[0]["night_dates"], 3);
    assert_eq!(places[1]["last"], "20260907");
    // The day links to the place that counts it.
    let (_, _, day) = get(root.path(), "/app/map/api/day/20261003").await;
    assert_eq!(day["entries"][0]["place_ref"]["id"], places[0]["id"]);
    let uri = format!("/app/map/api/place/{}", places[0]["id"].as_str().unwrap());
    let (_, _, place) = get(root.path(), &uri).await;
    let stays = place["stays"].as_array().unwrap();
    assert_eq!(stays.len(), 3, "{place}");
    assert_eq!(stays[2]["start"]["clock"], "18:01");
    assert_eq!(stays[2]["end"]["day"], "20261005");
}

#[test]
fn a_visit_placed_by_another_device_s_readings_says_so() {
    let root = arrived_with_a_tablet(&[]);
    let store = PlaceStore::read(root.path());
    let view = solstone_core_location::read_journal_day(root.path(), "20261001", &store).unwrap();
    let lately = Lately::new(root.path(), jiff::Timestamp::now());
    let lines = day_lines(&view, &store, &lately);
    let line = line_json(&lines[0], &PlaceStore::default(), ENGLISH);
    assert_eq!(line["kind"], "visit");
    assert_eq!(line["placed_by"], "stay");
}

#[tokio::test]
async fn month_stats_uses_month_bounds_and_includes_visit_only_days() {
    let root = tempfile::tempdir().unwrap();
    let write_rec = |day: &str, readings: u64, visits: u64| {
        let path = root
            .path()
            .join("chronicle")
            .join(day)
            .join("health/location.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            path,
            format!(
                r#"{{"version":1,"source":"s","area_tier":"t","document":1,"readings":{readings},"visits":{visits},"devices":1}}"#
            ),
        )
        .unwrap();
    };
    write_rec("20260930", 5, 1);
    write_rec("20261001", 4, 0);
    write_rec("20261015", 0, 0);
    write_rec("20261028", 0, 1);
    write_rec("20261031", 2, 1);
    write_rec("20261101", 7, 0);

    let (status, _, body) = get(root.path(), "/app/map/api/stats/202610").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "20261001": 4,
            "20261015": 1,
            "20261028": 1,
            "20261031": 3,
        })
    );
}

#[tokio::test]
async fn month_and_week_with_unnamed_readings_match_named_path_across_accuracy_and_edge_cases() {
    use sha2::{Digest, Sha256};

    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"region":"US","timezone":"America/Denver"}}"#,
    )
    .unwrap();

    // Install fixture accuracy packs (venues + containment around 39.7527, -105.0003).
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../solstone-core-location/fixtures/accuracy");
    let version = "fixture-parity";
    let acc_dir = root.path().join("cache/location/accuracy").join(version);
    fs::create_dir_all(&acc_dir).unwrap();
    let venues_bytes = fs::read(fixtures.join("venues.slpk")).unwrap();
    let containment_bytes = fs::read(fixtures.join("containment.slpk")).unwrap();
    fs::write(acc_dir.join("venues.slpk"), &venues_bytes).unwrap();
    fs::write(acc_dir.join("containment.slpk"), &containment_bytes).unwrap();
    fs::write(
        root.path().join("cache/location/accuracy/installed.json"),
        serde_json::to_vec(&json!({
            "version": version,
            "files": [
                {
                    "file": "venues.slpk",
                    "sha256": format!("{:x}", Sha256::digest(&venues_bytes)),
                    "size_bytes": venues_bytes.len(),
                },
                {
                    "file": "containment.slpk",
                    "sha256": format!("{:x}", Sha256::digest(&containment_bytes)),
                    "size_bytes": containment_bytes.len(),
                },
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let installed_packs = solstone_core_location::accuracy::installed_packs(root.path())
        .expect("fixture accuracy packs must load");
    assert!(installed_packs.has_venues() && installed_packs.has_containment());

    let fix_line = |t: &str, lat: f64, lon: f64| {
        format!(
            r#"{{"alt":null,"course":null,"h_acc":15.0,"lat":{lat},"lon":{lon},"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"{t}","v_acc":null}}"#
        )
    };
    let visit_line = visit;

    // (a) Visit + genuine Entry::Stay (>= 3 precise fixes spanning >= 5 min) with pack-resolved
    //     at/within on 20261001, plus (c) distant unhidden non-stay readings across towns within
    //     1 hour (Denver + Golden) exercising collapsed run-grouping while preserving
    //     record_bounds -> towns, plus (d) a hidden-place reading at Colorado Springs excluded
    //     by store.hides.
    write(
        root.path(),
        "20261001",
        "phone_location",
        "090000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n",
            visit_line(
                "2026-10-01T15:00:00Z",
                Some("2026-10-01T16:00:00Z"),
                39.7527,
                -105.0003
            ),
            fix_line("2026-10-01T16:15:00Z", 39.7527, -105.0003),
            fix_line("2026-10-01T16:30:00Z", 39.7555, -105.2211),
            fix_line("2026-10-01T16:45:00Z", 38.8339, -104.8214),
            fix_line("2026-10-01T18:00:00Z", 39.7527, -105.0003),
            fix_line("2026-10-01T18:04:00Z", 39.7527, -105.0003),
            fix_line("2026-10-01T18:08:00Z", 39.7527, -105.0003),
        ),
    );
    // (b) Non-stay-reading-only day (has_location == true, items == []).
    write(
        root.path(),
        "20261002",
        "phone_location",
        "100000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            fix_line("2026-10-02T16:00:00Z", 39.7555, -105.2211),
        ),
    );
    // (d) Hidden place filtering Colorado Springs reading out of record_bounds + (e) arrival-only
    //     visit on the last day of the week (Saturday 20261003 -> 20261004) and of the
    //     month's window (20261101 after_day).
    let mut store = PlaceStore::read(root.path());
    store.places.push(solstone_core_location::places::Place {
        id: "hidden123456".to_owned(),
        name: Some("Hidden Spot".to_owned()),
        alias: None,
        latitude: 38.8339,
        longitude: -104.8214,
        hidden: true,
        days: vec!["20261001".to_owned()],
        dormant: false,
    });
    store.write(root.path()).unwrap();

    write(
        root.path(),
        "20261003",
        "phone_location",
        "210000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            visit_line("2026-10-04T03:10:00Z", None, 39.7527, -105.0003),
        ),
    );
    write(
        root.path(),
        "20261004",
        "phone_location",
        "080000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n{}\n",
            visit_line(
                "2026-10-04T03:11:00Z",
                Some("2026-10-04T14:00:00Z"),
                39.7527,
                -105.0003
            ),
            // Arrival-only visit, completed the next day.
            visit_line("2026-10-05T03:05:00Z", None, 39.7527, -105.0003),
        ),
    );
    write(
        root.path(),
        "20261005",
        "phone_location",
        "080000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            visit_line(
                "2026-10-05T03:06:00Z",
                Some("2026-10-05T14:15:00Z"),
                39.7527,
                -105.0003
            ),
        ),
    );
    // (g) Header-only and unreadable-only days in unreconciled month (zero build records anywhere).
    write(
        root.path(),
        "20261006",
        "phone_location",
        "090000_300",
        &format!("{IPHONE_HEADER}\n"),
    );
    write(
        root.path(),
        "20261007",
        "phone_location",
        "090000_300",
        "not json at all\n",
    );
    // (e) Arrival-only visit on after_day (20261101) of October month view, completed on 20261102.
    write(
        root.path(),
        "20261101",
        "phone_location",
        "210000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            visit_line("2026-11-02T03:10:00Z", None, 39.7527, -105.0003),
        ),
    );
    write(
        root.path(),
        "20261102",
        "phone_location",
        "080000_300",
        &format!(
            "{IPHONE_HEADER}\n{}\n",
            visit_line(
                "2026-11-02T03:11:00Z",
                Some("2026-11-02T14:00:00Z"),
                39.7527,
                -105.0003
            ),
        ),
    );

    let tier = solstone_core_location::area_tier().expect("area tier");
    let store = PlaceStore::read(root.path());

    // Compare October month payload (unnamed vs named) + live HTTP response.
    let mut oct_keys = vec!["20260930".to_owned()];
    for d in 1..=31 {
        oct_keys.push(format!("202610{d:02}"));
    }
    oct_keys.push("20261101".to_owned());
    let named_oct =
        solstone_core_location::read_journal_days(root.path(), &oct_keys, &store).unwrap();
    let unnamed_oct = solstone_core_location::read_journal_days_with_unnamed_readings(
        root.path(),
        &oct_keys,
        &store,
    )
    .unwrap();

    // Falsify `read_journal_days_with_unnamed_readings` directly: on 20261001 (index 1), the
    // named path splits cross-town readings into >= 2 named `Entry::Readings`, whereas the
    // unnamed path collapses them into 1 `Entry::Readings` with `AreaName::default()` and all 3
    // points intact, while preserving both `Entry::Visit` and `Entry::Stay` pack names.
    let named_oct1_readings: Vec<_> = named_oct[1]
        .entries
        .iter()
        .filter(|e| matches!(e, solstone_core_location::Entry::Readings { .. }))
        .collect();
    let unnamed_oct1_readings: Vec<_> = unnamed_oct[1]
        .entries
        .iter()
        .filter(|e| matches!(e, solstone_core_location::Entry::Readings { .. }))
        .collect();
    assert!(
        named_oct1_readings.len() >= 2,
        "named 20261001 must split cross-town readings (got {})",
        named_oct1_readings.len()
    );
    assert_eq!(
        unnamed_oct1_readings.len(),
        1,
        "unnamed 20261001 must collapse cross-town readings into 1 run"
    );
    if let solstone_core_location::Entry::Readings { area, points, .. } = unnamed_oct1_readings[0] {
        assert_eq!(area, &solstone_core_location::AreaName::default());
        assert_eq!(
            points.len(),
            3,
            "collapsed unnamed run must keep all 3 points"
        );
    }
    let unnamed_oct1_stay = unnamed_oct[1]
        .entries
        .iter()
        .find(|e| matches!(e, solstone_core_location::Entry::Stay { .. }))
        .expect("20261001 must contain a genuine Entry::Stay");
    if let solstone_core_location::Entry::Stay { area, place, .. } = unnamed_oct1_stay {
        assert!(area.within.is_some(), "Entry::Stay keeps pack within");
        assert!(place.is_some(), "Entry::Stay keeps pack place");
    }

    let lately = Lately::new(root.path(), jiff::Timestamp::now());
    let expected_oct = places::build_month_json(
        root.path(),
        "202610",
        "202609".to_owned(),
        "202611".to_owned(),
        "20261015".to_owned(),
        oct_keys.clone(),
        named_oct,
        tier,
        &store,
        &lately,
        "en-US",
    );
    let actual_oct = places::build_month_json(
        root.path(),
        "202610",
        "202609".to_owned(),
        "202611".to_owned(),
        "20261015".to_owned(),
        oct_keys,
        unnamed_oct,
        tier,
        &store,
        &lately,
        "en-US",
    );
    assert_eq!(actual_oct, expected_oct);
    assert_eq!(actual_oct["journal_has_location"], true);
    let oct_towns: Vec<&str> = actual_oct["towns"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(
        oct_towns.contains(&"Golden"),
        "unhidden distant reading must widen record_bounds -> towns to include Golden; got {oct_towns:?}"
    );
    assert!(
        !oct_towns.contains(&"Colorado Springs"),
        "hidden place reading must stay excluded from record_bounds -> towns; got {oct_towns:?}"
    );
    let oct_days = actual_oct["days"].as_array().unwrap();
    // 20261001 has both visit and stay items with non-null pack-resolved place.at and area.within.
    assert_eq!(oct_days[0]["day"], "20261001");
    let oct1_items = oct_days[0]["items"].as_array().unwrap();
    assert!(
        oct1_items.iter().any(|i| i["kind"] == "visit"
            && i["place"]["at"].is_object()
            && i["area"]["within"].is_object()),
        "20261001 visit must carry pack place.at and area.within: {oct1_items:?}"
    );
    assert!(
        oct1_items.iter().any(|i| i["kind"] == "stay"
            && i["place"]["at"].is_object()
            && i["area"]["within"].is_object()),
        "20261001 stay must carry pack place.at and area.within: {oct1_items:?}"
    );
    // 20261002 is non-stay-reading-only -> has_location true, items empty.
    assert_eq!(oct_days[1]["day"], "20261002");
    assert_eq!(oct_days[1]["has_location"], true);
    assert!(oct_days[1]["items"].as_array().unwrap().is_empty());
    // after_day (20261101) completed its arrival-only visit from 20261102.
    assert_eq!(
        departures(&actual_oct["after"]["items"]),
        vec![Some("07:00".to_owned())]
    );

    // Live HTTP month check matches (ignoring `today`).
    let (st_m, _, mut http_oct) = get(root.path(), "/app/map/api/month/202610").await;
    assert_eq!(st_m, StatusCode::OK);
    http_oct["today"] = json!("20261015");
    assert_eq!(http_oct, expected_oct);

    // Compare week payload (20260927..=20261003, where Saturday 20261003 completes from Sunday 20261004).
    let week_keys = vec![
        "20260927".to_owned(),
        "20260928".to_owned(),
        "20260929".to_owned(),
        "20260930".to_owned(),
        "20261001".to_owned(),
        "20261002".to_owned(),
        "20261003".to_owned(),
    ];
    let named_week =
        solstone_core_location::read_journal_days(root.path(), &week_keys, &store).unwrap();
    let unnamed_week = solstone_core_location::read_journal_days_with_unnamed_readings(
        root.path(),
        &week_keys,
        &store,
    )
    .unwrap();
    let sunday = solstone_core_time::parse_day("20260927").unwrap();
    let expected_week = places::build_week_json(
        sunday,
        week_keys.clone(),
        named_week,
        &store,
        &lately,
        "20260920".to_owned(),
        "20261004".to_owned(),
        "en-US",
    );
    let actual_week = places::build_week_json(
        sunday,
        week_keys,
        unnamed_week,
        &store,
        &lately,
        "20260920".to_owned(),
        "20261004".to_owned(),
        "en-US",
    );
    assert_eq!(actual_week, expected_week);
    let (st_w, _, mut http_week) = get(root.path(), "/app/map/api/week/20261001").await;
    assert_eq!(st_w, StatusCode::OK);
    let now = http_week.as_object_mut().unwrap().remove("now").unwrap();
    assert!(now["day"].is_string() && now["clock"].is_string());
    assert_eq!(http_week, expected_week);

    // (f) Empty month (202608) when another month has a valid build record -> journal_has_location == true.
    let br = root.path().join("chronicle/20261001/health/location.json");
    fs::create_dir_all(br.parent().unwrap()).unwrap();
    fs::write(
        br,
        r#"{"version":1,"source":"s","area_tier":"t","document":1,"readings":2,"visits":1,"devices":1}"#,
    )
    .unwrap();
    let (st_empty, _, http_empty) = get(root.path(), "/app/map/api/month/202608").await;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(http_empty["journal_has_location"], true);

    // Verify GET /app/map/ redirects to latest_location_day (20261001).
    let (st_root, location, _) = get(root.path(), "/app/map/").await;
    assert_eq!(st_root, StatusCode::FOUND);
    assert_eq!(location.as_deref(), Some("/app/map/20261001"));
}
