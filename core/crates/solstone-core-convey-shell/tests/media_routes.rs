// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[allow(dead_code)]
use crate::support;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::{Body, to_bytes};
use axum::http::Request;
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_convey_shell::router;
use tower::ServiceExt;

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct EmptyEstablishedJournal(PathBuf);

impl EmptyEstablishedJournal {
    fn new() -> Self {
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock is after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "solstone-media-routes-{}-{nanos}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("temporary journal creates");
        fs::create_dir(path.join("config")).expect("config directory creates");
        fs::write(
            path.join("config/journal.json"),
            br#"{"setup":{"completed_at":1767225600}}"#,
        )
        .expect("journal config writes");
        Self(path)
    }
}

impl Drop for EmptyEstablishedJournal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn speakers_cases() -> Vec<Value> {
    let corpus: Value = serde_json::from_str(include_str!(
        "../../../fixtures/convey_speakers_corpus.json"
    ))
    .expect("speakers corpus parses");
    corpus["cases"]
        .as_array()
        .expect("cases are an array")
        .clone()
}

async fn request(
    app: axum::Router,
    path: &str,
    headers: &serde_json::Map<String, Value>,
) -> (u16, axum::http::HeaderMap, Vec<u8>) {
    let mut request = Request::get(path);
    for (name, value) in headers {
        request = request.header(name, value.as_str().expect("request header is text"));
    }
    let response = app
        .oneshot(request.body(Body::empty()).expect("request builds"))
        .await
        .expect("router responds");
    let status = response.status().as_u16();
    let response_headers = response.headers().clone();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body reads")
        .to_vec();
    (status, response_headers, body)
}

async fn assert_json_case(app: axum::Router, expected: &Value) {
    let headers = expected["request_headers"]
        .as_object()
        .expect("request headers are an object");
    let (status, actual_headers, body) = request(
        app,
        expected["path"].as_str().expect("path is text"),
        headers,
    )
    .await;
    assert_eq!(status, expected["status"], "{}", expected["path"]);
    assert_eq!(actual_headers["content-type"], "application/json");
    let actual: Value = serde_json::from_slice(&body).expect("response JSON parses");
    assert_eq!(actual, expected["json"], "{}", expected["path"]);
}

#[tokio::test]
async fn people_search_matches_every_populated_corpus_case() {
    let journal = support::build_populated_journal();
    let app = router(journal.root().to_path_buf());
    for expected in speakers_cases().iter().filter(|case| {
        case["path"]
            .as_str()
            .is_some_and(|path| path.starts_with("/app/speakers/api/people/search"))
    }) {
        assert_json_case(app.clone(), expected).await;
    }
}

#[tokio::test]
async fn people_search_is_empty_for_an_established_empty_journal() {
    let journal = EmptyEstablishedJournal::new();
    let (status, headers, body) = request(
        router(journal.0.clone()),
        "/app/speakers/api/people/search?q=anyone",
        &serde_json::Map::new(),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(headers["content-type"], "application/json");
    assert_eq!(
        serde_json::from_slice::<Value>(&body).expect("response JSON parses"),
        serde_json::json!({"query": "anyone", "people": []})
    );
}

#[tokio::test]
async fn people_search_finds_a_name_typed_without_its_accents() {
    let journal = EmptyEstablishedJournal::new();
    for (id, name) in [("jose", "José Núñez"), ("joss", "Joss")] {
        let folder = journal.0.join("entities").join(id);
        fs::create_dir_all(&folder).expect("entity folder creates");
        let entity = serde_json::json!({"id": id, "name": name, "type": "Person"});
        fs::write(folder.join("entity.json"), entity.to_string()).expect("entity writes");
    }
    let (status, _, body) = request(
        router(journal.0.clone()),
        "/app/speakers/api/people/search?q=jose",
        &serde_json::Map::new(),
    )
    .await;
    assert_eq!(status, 200);
    let found: Value = serde_json::from_slice(&body).expect("response JSON parses");
    let people = found["people"].as_array().expect("people is an array");
    assert_eq!(people.len(), 1, "{found}");
    assert_eq!(people[0]["entity_id"], "jose");
}

#[tokio::test]
async fn serve_audio_matches_every_captured_case_except_the_declared_refusal() {
    let journal = support::build_populated_journal();
    let app = router(journal.root().to_path_buf());
    for expected in speakers_cases().iter().filter(|case| {
        case["path"]
            .as_str()
            .is_some_and(|path| path.starts_with("/app/speakers/api/serve_audio"))
    }) {
        let path = expected["path"].as_str().expect("path is text");
        let request_headers = expected["request_headers"]
            .as_object()
            .expect("request headers are an object");
        let (status, headers, body) = request(app.clone(), path, request_headers).await;
        if path.ends_with("mic_audio.xyz") {
            assert_eq!(status, 400);
            assert_eq!(headers["content-type"], "application/json");
            assert_eq!(
                serde_json::from_slice::<Value>(&body).expect("response JSON parses"),
                serde_json::json!({
                    "error": "one of those values couldn't be used.",
                    "reason_code": "invalid_request_value",
                    "detail": "Unregistered media extension",
                })
            );
            continue;
        }
        assert_eq!(status, expected["status"], "{path}");
        for (name, value) in expected["headers"]
            .as_object()
            .expect("headers are an object")
        {
            assert_eq!(
                headers[name],
                value.as_str().expect("header is text"),
                "{path}: {name}"
            );
        }
        assert_eq!(
            body.len(),
            expected["body_bytes"].as_u64().expect("body byte count") as usize,
            "{path}"
        );
        if expected.get("json").is_some() {
            assert_eq!(
                serde_json::from_slice::<Value>(&body).expect("response JSON parses"),
                expected["json"],
                "{path}"
            );
        } else {
            assert_eq!(
                format!("{:x}", Sha256::digest(&body)),
                expected["body_sha256"].as_str().expect("body hash"),
                "{path}"
            );
        }
    }
}

#[tokio::test]
async fn both_media_routes_preserve_zero_range_headers_and_refusals() {
    let journal = EmptyEstablishedJournal::new();
    let day = journal.0.join("chronicle/20260101");
    fs::create_dir_all(&day).unwrap();
    fs::write(day.join("clip.FLAC"), b"abcde").unwrap();
    fs::write(day.join("empty.flac"), b"").unwrap();
    let app = router(journal.0.clone());
    for route in [
        "/app/speakers/api/serve_audio",
        "/app/transcripts/api/serve_file",
    ] {
        for (range, expected_status, expected_body, expected_range) in [
            ("bytes=1-2", 206, &b"bc"[..], Some("bytes 1-2/5")),
            ("bytes=3-", 206, &b"de"[..], Some("bytes 3-4/5")),
            ("bytes=-2", 206, &b"de"[..], Some("bytes 3-4/5")),
            ("bytes=1-99", 206, &b"bcde"[..], Some("bytes 1-4/5")),
            ("bytes=bad", 200, &b"abcde"[..], None),
            ("bytes=0-1,3-4", 200, &b"abcde"[..], None),
            ("bytes=18446744073709551616-", 200, &b"abcde"[..], None),
        ] {
            let headers = serde_json::json!({"range": range});
            let (status, headers, body) = request(
                app.clone(),
                &format!("{route}/20260101/clip.FLAC"),
                headers.as_object().unwrap(),
            )
            .await;
            assert_eq!(status, expected_status, "{route}: {range}");
            assert_eq!(body, expected_body);
            assert_eq!(headers["content-type"], "audio/flac");
            assert_eq!(headers["content-length"], body.len().to_string());
            assert_eq!(headers["content-disposition"], "inline; filename=clip.FLAC");
            assert_eq!(headers["cache-control"], "no-store");
            assert_eq!(
                headers.get("content-range").map(|v| v.to_str().unwrap()),
                expected_range
            );
            assert_eq!(headers["accept-ranges"], "bytes");
        }
        for range in ["bytes=-0", "bytes=5-", "bytes=3-1"] {
            let headers = serde_json::json!({"range": range});
            let (status, headers, body) = request(
                app.clone(),
                &format!("{route}/20260101/clip.FLAC"),
                headers.as_object().unwrap(),
            )
            .await;
            assert_eq!(status, 416);
            assert_eq!(headers["content-type"], "application/json");
            assert!(!headers.contains_key("content-range"));
            assert!(!headers.contains_key("accept-ranges"));
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                serde_json::json!({"error": "that request didn't finish.", "reason_code": "http_error", "detail": ""})
            );
            assert_eq!(body.last(), Some(&b'\n'));
            let (status, headers, body) = request(
                app.clone(),
                &format!("{route}/20260101/empty.flac"),
                serde_json::json!({"range": range}).as_object().unwrap(),
            )
            .await;
            assert_eq!(status, 200);
            assert!(body.is_empty());
            assert_eq!(headers["content-length"], "0");
            assert!(!headers.contains_key("content-range"));
        }
        let (status, _, body) = request(
            app.clone(),
            &format!("{route}/20260101/%2e%2e/clip.FLAC"),
            &serde_json::Map::new(),
        )
        .await;
        assert_eq!(status, 403);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["reason_code"],
            "invalid_path"
        );
        let (status, _, body) = request(
            app.clone(),
            &format!("{route}/20260101/missing.flac"),
            &serde_json::Map::new(),
        )
        .await;
        assert_eq!(status, 404);
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["reason_code"],
            "file_not_found"
        );
    }
}

#[tokio::test]
async fn a_recording_with_more_than_one_audio_track_plays_as_one_mixed_track() {
    let journal = EmptyEstablishedJournal::new();
    let day = journal.0.join("chronicle/20260101");
    fs::create_dir_all(&day).unwrap();
    let fixtures =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/audio");
    let multi = fs::read(fixtures.join("aac_multi_track.m4a")).unwrap();
    let single = fs::read(fixtures.join("aac_single_track.m4a")).unwrap();
    fs::write(day.join("multi_audio.m4a"), &multi).unwrap();
    fs::write(day.join("single_audio.m4a"), &single).unwrap();
    let app = router(journal.0.clone());
    let no_headers = serde_json::Map::new();
    for route in [
        "/app/speakers/api/serve_audio",
        "/app/transcripts/api/serve_file",
    ] {
        let (status, headers, body) = request(
            app.clone(),
            &format!("{route}/20260101/multi_audio.m4a"),
            &no_headers,
        )
        .await;
        assert_eq!(status, 200, "{route}");
        assert_eq!(headers["content-type"], "audio/wav", "{route}");
        assert_eq!(&body[..4], b"RIFF", "{route}");
        assert_eq!(headers["content-length"], body.len().to_string());
        let range = serde_json::json!({"range": "bytes=8-11"});
        let (status, headers, part) = request(
            app.clone(),
            &format!("{route}/20260101/multi_audio.m4a"),
            range.as_object().unwrap(),
        )
        .await;
        assert_eq!(status, 206, "{route}");
        assert_eq!(part, &body[8..12]);
        assert_eq!(
            headers["content-range"],
            format!("bytes 8-11/{}", body.len())
        );

        let (status, headers, body) = request(
            app.clone(),
            &format!("{route}/20260101/single_audio.m4a"),
            &no_headers,
        )
        .await;
        assert_eq!(status, 200, "{route}");
        assert_eq!(headers["content-type"], "audio/mp4", "{route}");
        assert_eq!(body, single, "{route}");
    }
}
