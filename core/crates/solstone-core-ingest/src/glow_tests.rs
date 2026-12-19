// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

async fn send(app: &axum::Router, access: AccessBasis, op: &str, body: &str) -> (u16, Value) {
    send_session(app, access, op, body, None).await
}
async fn send_session(
    app: &axum::Router,
    access: AccessBasis,
    op: &str,
    body: &str,
    session: Option<&str>,
) -> (u16, Value) {
    let mut request = Request::builder()
        .uri(format!("/app/devices/ingest/glow/{op}"))
        .method(if op == "bundle" { "GET" } else { "POST" })
        .header("X-Solstone-Protocol-Version", "3")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    if let Some(id) = session {
        request
            .headers_mut()
            .insert("X-Solstone-Glow-Session", id.parse().unwrap());
    }
    request.extensions_mut().insert(access);
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    if status == 200 && op == "bundle" {
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store")
    }
    let bytes = to_bytes(response.into_body(), 524288).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn glow_refuses_unlinked_and_generic_uploads() {
    let dir = root();
    let app = router(dir.path());
    for op in ["bundle", "part", "finish"] {
        assert_eq!(send(&app, AccessBasis::Localhost, op, "").await.0, 403);
        #[cfg(not(feature = "glow-dev"))]
        assert_eq!(
            send(&app, basis(CID_A), op, "").await.1["reason_code"],
            "feature_unavailable"
        );
    }
    let error = super::super::parse_envelope_body(Map::new(), "glow".to_owned(), vec![])
        .err()
        .unwrap();
    assert_eq!(error.0, crate::model::ReasonCode::EnvelopeInvalid);
}

#[cfg(feature = "glow-dev")]
#[cfg(test)]
mod enabled {
    use super::*;
    use base64::{Engine, engine::general_purpose::STANDARD};

    #[tokio::test]
    async fn glow_session_is_a_hint_on_independent_immutable_sends() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        let session = "68462fb6-30c7-420f-9efb-4acc0874b319";
        let case = &cases()["cases"][0];
        let body = case["parts"][0]["body"].as_str().unwrap();
        let finish = case["finish"]["body"].as_str().unwrap();
        for (id, hint) in [
            ("db54e2b0-708d-4074-bab8-fd5578e77183", Some(session)),
            ("db54e2b0-708d-4074-bab8-fd5578e77184", Some(session)),
            ("db54e2b0-708d-4074-bab8-fd5578e77185", Some("invalid")),
            ("db54e2b0-708d-4074-bab8-fd5578e77186", None),
        ] {
            let mut close: Value = serde_json::from_str(finish).unwrap();
            let part = body.replace(close["id"].as_str().unwrap(), id);
            close["id"] = json!(id);
            close["parts_sha256"] = json!(format!(
                "{:x}",
                sha2::Sha256::digest(sha2::Sha256::digest(&part))
            ));
            let bytes = close.to_string();
            assert_eq!(send(&app, basis(CID_A), "part", &part).await.0, 201);
            let first = send_session(&app, basis(CID_A), "finish", &bytes, hint).await;
            assert_eq!(first.0, 201);
            assert_eq!(
                send_session(&app, basis(CID_A), "finish", &bytes, Some(id)).await,
                (200, first.1)
            );
            let r: Value = serde_json::from_slice(
                &std::fs::read(dir.path().join("config/glow/received").join(id)).unwrap(),
            )
            .unwrap();
            let folder = dir
                .path()
                .join("chronicle")
                .join(r["day"].as_str().unwrap())
                .join(r["stream"].as_str().unwrap())
                .join(r["key"].as_str().unwrap());
            let glow = solstone_core_segment::glow::load(&folder).unwrap();
            assert_eq!(glow.id, id);
            assert_eq!(glow.session_id.as_deref(), hint.filter(|h| *h == session));
        }
    }

    #[tokio::test]
    async fn glow_two_openings_in_one_second_and_expiry() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        let case = &cases()["cases"][0];
        let part = case["parts"][0]["body"].as_str().unwrap();
        let finish = case["finish"]["body"].as_str().unwrap();
        let mut second: Value = serde_json::from_str(part).unwrap();
        second["id"] = json!("db54e2b0-708d-4074-bab8-fd5578e77182");
        let mut close: Value = serde_json::from_str(finish).unwrap();
        close["id"] = second["id"].clone();
        let other = second.to_string();
        close["parts_sha256"] = json!(format!(
            "{:x}",
            sha2::Sha256::digest(sha2::Sha256::digest(&other))
        ));
        let other_finish = close.to_string();
        assert_eq!(send(&app, basis(CID_A), "part", part).await.0, 201);
        let active = dir
            .path()
            .join("config/glow/incoming")
            .join(format!("{:x}", sha2::Sha256::digest(CID_A)))
            .join("db54e2b0-708d-4074-bab8-fd5578e77180/active");
        std::fs::OpenOptions::new()
            .write(true)
            .open(&active)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH)
            .unwrap();
        crate::reap_staging(dir.path()).unwrap();
        assert!(!active.exists());
        assert_eq!(send(&app, basis(CID_A), "part", part).await.0, 201);
        assert_eq!(send(&app, basis(CID_A), "part", &other).await.0, 201);
        assert_eq!(
            send(
                &app,
                basis(CID_A),
                "finish",
                &finish.replace("2026-", "2099-")
            )
            .await
            .1["reason_code"],
            "glow_ahead"
        );
        let (a, b) = tokio::join!(
            send(&app, basis(CID_A), "finish", finish),
            send(&app, basis(CID_A), "finish", &other_finish)
        );
        assert_eq!((a.0, b.0), (201, 201));
        let records = std::fs::read_dir(dir.path().join("config/glow/received"))
            .unwrap()
            .map(|p| {
                let r: Value =
                    serde_json::from_slice(&std::fs::read(p.unwrap().path()).unwrap()).unwrap();
                r["key"].as_str().unwrap().to_string()
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            records,
            ["235958_1".to_owned(), "235958_2".to_owned()].into()
        );
    }
    #[tokio::test]
    async fn glow_invalid_parts_and_lengths() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        let case = &cases()["cases"][1];
        let part = case["parts"][0]["body"].as_str().unwrap();
        let later = case["parts"][1]["body"].as_str().unwrap();
        assert_eq!(
            send(&app, basis(CID_A), "part", later).await.1["reason_code"],
            "glow_incomplete"
        );
        for body in [
            part.replace("voice", "selfie"),
            part.replace("UklG", "AAAA"),
            part.replace("voice", "rear"),
            part.replace("at_ms", "other"),
            part.replace("4074", "0074"),
        ] {
            assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 400);
        }
        assert_eq!(
            send(&app, basis(CID_A), "part", &" ".repeat(4194305))
                .await
                .0,
            413
        );
    }
    fn cases() -> Value {
        serde_json::from_str(include_str!(
            "../../../../docs/openapi/client-ingest-contract/fixtures/glow.json"
        ))
        .unwrap()
    }
    fn app(dir: &Path, spy: Arc<SpyNotifier>) -> axum::Router {
        api_router_with(dir, spy, Arc::new(|| 1800000000000))
    }
    #[tokio::test]
    async fn glow_bundle_pins_and_bad_refresh() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        let (status, b) = send(&app, basis(CID_A), "bundle", "").await;
        assert_eq!(status, 200);
        assert_eq!(b["words"], json!([]));
        // Sibling words-state.json without config/glow/words/ still serves [].
        std::fs::create_dir_all(dir.path().join("config/glow")).unwrap();
        std::fs::write(
            dir.path().join("config/glow/words-state.json"),
            r#"{"version":1,"last_outcome":"refused"}"#,
        )
        .unwrap();
        let (status, b_state) = send(&app, basis(CID_A), "bundle", "").await;
        assert_eq!(status, 200);
        assert_eq!(b_state["words"], json!([]));
        let wire: Value = serde_json::from_str(include_str!(
            "../../../../docs/openapi/client-ingest-contract/projection.openapi.json"
        ))
        .unwrap();
        for key in ["stars", "garden"] {
            let bytes = STANDARD.decode(b[key].as_str().unwrap()).unwrap();
            assert_eq!(
                wire["x-glow"]["scenes"][key]["sha256"],
                format!("{:x}", sha2::Sha256::digest(bytes))
            );
        }
        let words = dir.path().join("config/glow/words");
        std::fs::create_dir_all(&words).unwrap();
        assert_eq!(send(&app, basis(CID_A), "bundle", "").await.0, 503);
        for bad in [
            json!([" A"]),
            json!(["maya", "maya"]),
            json!(["a\nb"]),
            json!(["🌙".repeat(25)]),
            json!({}),
        ] {
            std::fs::write(words.join("current.json"), bad.to_string()).unwrap();
            assert_eq!(send(&app, basis(CID_A), "bundle", "").await.0, 503);
        }
        let list = json!(["café", "maya"]);
        std::fs::write(words.join("current.json"), list.to_string()).unwrap();
        assert_eq!(
            send(&app, basis(CID_A), "bundle", "").await.1["words"],
            list
        );
    }
    #[track_caller]
    fn probe(root: &std::path::Path, text: &str, visible: bool) {
        use solstone_core_indexer_query::{
            ConnectionBoundary, ConnectionScope, Order, OwnerBoundary, SearchRequest, search,
            search_connection,
        };
        let day = jiff::civil::date(2026, 12, 12);
        let mut request = SearchRequest::new(text, Order::Relevance);
        request.counts = true;
        let evidence = search(root, OwnerBoundary, &request, day).unwrap();
        assert!(
            evidence.results.is_empty() && evidence.total == Some(0),
            "{evidence:?}"
        );
        request.glow_owner_text = true;
        let hits = search(root, OwnerBoundary, &request, day).unwrap();
        assert_eq!(!hits.results.is_empty(), visible, "owner {text} {hits:?}");
        let req = serde_json::from_value(json!({"query":text,"limit":10})).unwrap();
        for (categories, ok) in [
            (vec!["transcripts", "photos"], false),
            (vec!["glows"], visible),
        ] {
            let boundary = ConnectionBoundary::from_category_tokens(
                categories.clone(),
                ConnectionScope::WholeJournal,
            )
            .unwrap();
            let response = search_connection(root, &boundary, &req, day).unwrap();
            assert_eq!(
                !response.results.is_empty(),
                ok,
                "{text} {categories:?} {response:?}"
            );
        }
    }

    fn recording(offset: u64, value: u8, count: usize) -> String {
        let mut wav = solstone_core_segment::glow::runs::wav_header(2 * count as u32);
        wav.resize(44 + 2 * count, value);
        wav.extend(b"LIST\x14\0\0\0glw1samp\x08\0\0\0");
        wav.extend(offset.to_le_bytes());
        let size = wav.len() as u32 - 8;
        wav[4..8].copy_from_slice(&size.to_le_bytes());
        STANDARD.encode(wav)
    }

    #[tokio::test]
    async fn glow_recording_across_requests_and_short_restart() {
        use solstone_core_segment::glow;
        let root = root();
        let base = root.path();
        let app = app(base, SpyNotifier::succeeding());
        let mut finish: Value =
            serde_json::from_str(cases()["cases"][1]["finish"]["body"].as_str().unwrap()).unwrap();
        let mut hash = sha2::Sha256::new();
        let mut index = 0;
        for minute in 0..5 {
            let data = recording(minute * 960000, minute as u8, 960000);
            let body = json!({"v":1,"source":"glow","id":finish["id"],"index":index,"items":[{"kind":"voice","at_ms":minute*60000,"data":data}]}).to_string();
            assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 201);
            hash.update(sha2::Sha256::digest(body));
            index += 1;
            if minute == 0 {
                let frame = STANDARD.encode(include_bytes!(
                    "../../../fixtures/glow/face_alice_selfie1.jpg"
                ));
                let body = json!({"v":1,"source":"glow","id":finish["id"],"index":index,"items":[{"kind":"front","at_ms":1234,"data":frame}]}).to_string();
                assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 201);
                hash.update(sha2::Sha256::digest(body));
                index += 1;
            }
        }
        let body = json!({"v":1,"source":"glow","id":finish["id"],"index":index,"items":[
            {"kind":"voice","at_ms":300000,"data":recording(4800000, 5, 960000)},
            {"kind":"voice","at_ms":360000,"data":recording(5760000, 8, 1)},
            {"kind":"voice","at_ms":360020,"data":recording(0, 9, 16)}]})
        .to_string();
        assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 201);
        hash.update(sha2::Sha256::digest(body));
        finish["parts"] = json!(index + 1);
        finish["duration_ms"] = json!(361000);
        assert_eq!(
            send(&app, basis(CID_A), "finish", &finish.to_string())
                .await
                .0,
            409
        );
        finish["parts_sha256"] = json!(format!("{:x}", hash.finalize()));
        for status in [201, 200] {
            assert_eq!(
                send(&app, basis(CID_A), "finish", &finish.to_string())
                    .await
                    .0,
                status
            );
        }
        let stream = solstone_core_segment::lookup_stream(base, CID_A, "glow")
            .unwrap()
            .unwrap();
        let key = format!("20261212/{stream}/235958_361");
        let dir = base.join("chronicle").join(&key);
        let manifest = glow::load(&dir).unwrap();
        let fingerprint = || {
            solstone_core_system::catchup::read_segment_input_fingerprint(base, "20261212", &dir)
                .unwrap()
        };
        let previous = fingerprint();
        let header = json!({"raw":"glow-0.gwav","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"analyzed","input_size":11520046}});
        std::fs::write(
            dir.join("glow-0.gtext"),
            format!(
                "{header}\n{}\n",
                json!({"text":"marker","timing":{"start":180.0}})
            ),
        )
        .unwrap();
        let spoken = fingerprint();
        assert_ne!(previous, spoken);
        assert_eq!(manifest.media.len(), 3);
        assert_eq!(manifest.voice_runs().len(), 2);
        assert_eq!(manifest.media[0].samples, Some(5760001));
        let path = dir.join("glow-0.gwav");
        assert_eq!(glow::handler(&path), Some("transcribe"));
        assert_eq!(
            std::fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .filter(|p| p.path().extension().is_some_and(|e| e == "gwav"))
                .count(),
            2
        );
        let owner = solstone_core_transcripts_web::router(
            base.into(),
            solstone_core_transcripts_web::Clock::system(),
            || axum::response::Response::new(Body::empty()),
        );
        let request = |start| {
            Request::builder()
                .uri(format!("/app/transcripts/api/serve_file/{key}/glow-0.gwav"))
                .header("range", format!("bytes={start}-{}", start + 3))
                .body(Body::empty())
                .unwrap()
        };
        for (cut, expected) in [(1, [0, 0, 1, 1]), (3, [2, 2, 3, 3]), (6, [5, 5, 8, 8])] {
            let response = owner
                .clone()
                .oneshot(request(42 + cut * 1920000))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
            assert_eq!(
                to_bytes(response.into_body(), 4).await.unwrap().as_ref(),
                expected
            );
        }
        use std::io::Write;
        std::fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .write_all(b"xxxx")
            .unwrap();
        assert_eq!(glow::handler(&path), None);
        assert_eq!(
            owner.clone().oneshot(request(44)).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
        let detail = get_transcripts_json(base, &format!("segment/{key}")).await;
        let items = detail["glow"]["items"].as_array().unwrap();
        assert!(
            items
                .iter()
                .any(|i| i["modality"] == "voice" && i["at_ms"] == 0 && i["audio_url"].is_null())
        );
        std::fs::remove_file(&path).unwrap();
        assert_eq!(fingerprint(), spoken);
        assert_eq!(
            owner.oneshot(request(44)).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn glow_recording_bounds_whole_file_analysis() {
        use solstone_core_segment::glow;
        let root = root();
        let base = root.path();
        let app = app(base, SpyNotifier::succeeding());
        let mut finish: Value =
            serde_json::from_str(cases()["cases"][1]["finish"]["body"].as_str().unwrap()).unwrap();
        let mut hash = sha2::Sha256::new();
        let limit = glow::RECORDING_SAMPLES / 960000;
        for minute in 0..=limit {
            let data = recording(
                minute * 960000,
                minute as u8,
                if minute == limit { 16 } else { 960000 },
            );
            let body = json!({"v":1,"source":"glow","id":finish["id"],"index":minute,"items":[{"kind":"voice","at_ms":minute*60000,"data":data}]}).to_string();
            assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 201);
            hash.update(sha2::Sha256::digest(body));
        }
        finish["parts"] = json!(limit + 1);
        finish["duration_ms"] = json!(limit * 60000 + 1000);
        finish["parts_sha256"] = json!(format!("{:x}", hash.finalize()));
        assert_eq!(
            send(&app, basis(CID_A), "finish", &finish.to_string())
                .await
                .0,
            201
        );
        let stream = solstone_core_segment::lookup_stream(base, CID_A, "glow")
            .unwrap()
            .unwrap();
        let dir = base.join(format!(
            "chronicle/20261212/{stream}/235958_{}",
            limit * 60 + 1
        ));
        let g = glow::load(&dir).unwrap();
        assert_eq!(g.voice_runs().len(), 2);
        assert!(g.continuous(&g.media[0], &g.media[1]));
        assert_eq!(
            glow::input(&dir.join("glow-0.gwav")).unwrap().samples,
            Some(glow::RECORDING_SAMPLES)
        );
        assert_eq!(
            glow::input(&dir.join("glow-1.gwav")).unwrap().samples,
            Some(16)
        );
    }

    #[tokio::test]
    async fn glow_rejects_invalid_cross_request_sequence_before_publication() {
        let mut unmarked = STANDARD.decode(recording(0, 2, 16)).unwrap();
        unmarked.truncate(44 + 32);
        unmarked[4..8].copy_from_slice(&68u32.to_le_bytes());
        for (at, data) in [
            (60000, recording(1920000, 2, 16)),
            (60001, recording(960000, 2, 16)),
            (60000, STANDARD.encode(unmarked)),
        ] {
            let root = root();
            let app = app(root.path(), SpyNotifier::succeeding());
            let mut finish: Value =
                serde_json::from_str(cases()["cases"][1]["finish"]["body"].as_str().unwrap())
                    .unwrap();
            let mut hash = sha2::Sha256::new();
            for (index, (ms, data)) in [(0, recording(0, 1, 960000)), (at, data)]
                .into_iter()
                .enumerate()
            {
                let body=json!({"v":1,"source":"glow","id":finish["id"],"index":index,"items":[{"kind":"voice","at_ms":ms,"data":data}]}).to_string();
                assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 201);
                hash.update(sha2::Sha256::digest(body));
            }
            finish["duration_ms"] = json!(62000);
            finish["parts"] = json!(2);
            finish["parts_sha256"] = json!(format!("{:x}", hash.finalize()));
            assert_eq!(
                send(&app, basis(CID_A), "finish", &finish.to_string())
                    .await
                    .0,
                400
            );
            assert!(
                !root
                    .path()
                    .join("config/glow/received")
                    .join(finish["id"].as_str().unwrap())
                    .exists()
            );
        }
    }

    #[tokio::test]
    async fn glow_rejects_inconsistent_recording_offsets() {
        let tail = "UklGRkIAAABXQVZFZm10IBAAAAABAAEAgD4AAAB9AAACABAAZGF0YQIAAAD+/0xJU1QUAAAAZ2x3MXNhbXAIAAAAAKYOAAAAAAA=";
        for (at, data) in [
            (0, tail.to_owned()),
            (60001, tail.to_owned()),
            (60000, recording(1920000, 2, 1)),
        ] {
            let root = root();
            let app = app(root.path(), SpyNotifier::succeeding());
            let mut finish: Value =
                serde_json::from_str(cases()["cases"][1]["finish"]["body"].as_str().unwrap())
                    .unwrap();
            let body = json!({"v":1,"source":"glow","id":finish["id"],"index":0,"items":[
                {"kind":"voice","at_ms":0,"data":recording(0,1,960000)},
                {"kind":"voice","at_ms":at,"data":data}]})
            .to_string();
            assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 400);
            finish["parts"] = json!(1);
            assert!(
                !root
                    .path()
                    .join("config/glow/received")
                    .join(finish["id"].as_str().unwrap())
                    .exists()
            );
        }
    }

    #[tokio::test]
    async fn glow_joined_speech_replaces_old_index_and_ranges_only_verified_audio() {
        use solstone_core_retention::{
            content::{ClosedHandlerSet, JournalMedia},
            scan::scan_segment,
        };
        use solstone_core_segment::glow::{self, runs};
        use std::fs;
        let root = root();
        let base = root.path();
        let app = app(base, SpyNotifier::succeeding());
        let case = &cases()["cases"][1];
        let mut part: Value =
            serde_json::from_str(case["parts"][0]["body"].as_str().unwrap()).unwrap();
        let voice = part["items"][0].clone();
        let mut next = voice.clone();
        next["at_ms"] = json!(101);
        let mut bytes = STANDARD.decode(voice["data"].as_str().unwrap()).unwrap();
        bytes[44..].fill(18);
        next["data"] = json!(STANDARD.encode(&bytes));
        let frame = json!({"kind":"front","at_ms":20,"data":STANDARD.encode(include_bytes!("../../../fixtures/glow/face_alice_selfie1.jpg"))});
        part["items"] = json!([voice, frame, next]);
        let body = part.to_string();
        let mut finish: Value =
            serde_json::from_str(case["finish"]["body"].as_str().unwrap()).unwrap();
        finish["parts"] = json!(1);
        finish["parts_sha256"] = json!(format!(
            "{:x}",
            sha2::Sha256::digest(sha2::Sha256::digest(&body))
        ));
        assert_eq!(send(&app, basis(CID_A), "part", &body).await.0, 201);
        assert_eq!(
            send(&app, basis(CID_A), "finish", &finish.to_string())
                .await
                .0,
            201
        );
        let stream = solstone_core_segment::lookup_stream(base, CID_A, "glow")
            .unwrap()
            .unwrap();
        let key = format!("20261212/{stream}/235958_5");
        let dir = base.join("chronicle").join(&key);
        let leader = dir.join("glow-0.gwav");
        let run = runs::voice_run(&leader).unwrap();
        let name = glow::output(&leader);
        let owner = solstone_core_transcripts_web::router(
            base.into(),
            solstone_core_transcripts_web::Clock::system(),
            || axum::response::Response::new(Body::empty()),
        );
        let url = format!("/app/transcripts/api/serve_file/{key}/glow-0.gwav");
        let range = || {
            Request::builder()
                .uri(&url)
                .header("range", "bytes=3274-3339")
                .body(Body::empty())
                .unwrap()
        };
        let response = owner.clone().oneshot(range()).await.unwrap();
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(response.headers()["content-range"], "bytes 3274-3339/3340");
        assert_eq!(
            to_bytes(response.into_body(), 100).await.unwrap().as_ref(),
            [vec![0; 2], vec![18; 64]].concat()
        );
        let index = || {
            solstone_core_indexer_todo::enqueue_path(base, &dir.join("glow.json")).unwrap();
            assert_eq!(
                solstone_core_indexer_store::todo::drain(base, Default::default())
                    .unwrap()
                    .failed,
                0
            );
        };
        let fingerprint =
            || solstone_core_system::catchup::read_raw_input_fingerprint(base, "20261212").unwrap();
        let proven = || {
            use solstone_core_journal_io::{JournalRoot, media::MediaDirectory};
            use solstone_core_retention::{
                eligibility::{FileVerdict, FoundContent, resolve_file},
                scan::{scan_segment_bound, scan_segment_checked},
            };
            let root = Arc::new(JournalRoot::open(&fs::canonicalize(base).unwrap()).unwrap());
            let bound = MediaDirectory::open(root, dir.strip_prefix(base).unwrap()).unwrap();
            let count = |files: &[FoundContent]| {
                files
                    .iter()
                    .filter(|m| {
                        m.name.as_str().ends_with(".gwav")
                            && matches!(
                                resolve_file(
                                    &ClosedHandlerSet,
                                    "20261212",
                                    &stream,
                                    "235958_5",
                                    &m.name,
                                    m.size,
                                    &m.sidecar
                                ),
                                FileVerdict::Releasable(_)
                            )
                    })
                    .count()
            };
            let expected = count(&scan_segment(&dir, &ClosedHandlerSet, &JournalMedia));
            assert_eq!(
                expected,
                count(
                    scan_segment_checked(&dir, &ClosedHandlerSet, &JournalMedia)
                        .unwrap()
                        .files()
                )
            );
            assert_eq!(
                expected,
                count(
                    scan_segment_bound(&bound, &ClosedHandlerSet, &JournalMedia, 100)
                        .unwrap()
                        .files()
                )
            );
            expected
        };
        let header = json!({"raw":"glow-0.gwav","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","input_size":run.proof["sizes"][0],"state":"analyzed"}});
        fs::write(
            leader.with_extension("gtext"),
            format!("{header}\n{}\n", json!({"text":"oldfragment"})),
        )
        .unwrap();
        index();
        probe(base, "oldfragment", true);
        let old = fingerprint();
        assert_eq!(proven(), 0);
        let mut header = header;
        header["_solstone_processing"][runs::RUN] = run.proof;
        header["_solstone_processing"]["state"] = json!("empty");
        fs::write(&name, format!("{header}\n")).unwrap();
        assert_eq!(proven(), 0);
        assert_eq!(old, fingerprint());
        header["_solstone_processing"]["state"] = json!("analyzed");
        for row in [
            "",
            r#"{"start":"00:00:00"}"#,
            r#"{"start":"00:00:00","text":" "}"#,
        ] {
            fs::write(&name, format!("{header}\n{row}\n")).unwrap();
            assert_eq!(proven(), 0);
        }
        fs::write(
            &name,
            format!(
                "{header}\n{}\n",
                json!({"start":"00:00:00","text":"recoveredlarkspur","timing":{"start":0.101}})
            ),
        )
        .unwrap();
        assert_eq!(proven(), 2);
        let valid = fs::read(&name).unwrap();
        for raw in [json!("glow-2.gwav"), Value::Null] {
            let mut wrong = header.clone();
            wrong["raw"] = raw;
            fs::write(
                &name,
                format!(
                    "{wrong}\n{}\n",
                    json!({"start":"00:00:00","text":"mismatch"})
                ),
            )
            .unwrap();
            assert_eq!(proven(), 0);
            assert_eq!(old, fingerprint());
        }
        let mut unknown = header.clone();
        unknown["_solstone_processing"]["schema"] = json!("unknown");
        fs::write(
            &name,
            format!(
                "{unknown}\n{}\n",
                json!({"start":"00:00:00","text":"unknown"})
            ),
        )
        .unwrap();
        assert_eq!(proven(), 0);
        assert_eq!(old, fingerprint());
        assert_eq!(glow::lines(&dir).unwrap()[0].text, "oldfragment");
        fs::write(&name, valid).unwrap();
        let new = fingerprint();
        assert_ne!(old, new);
        for _ in 0..2 {
            index();
            probe(base, "oldfragment", false);
            probe(base, "recoveredlarkspur", true);
            let lines = glow::lines(&dir).unwrap();
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].at_ms, 101);
            assert_eq!(new, fingerprint());
        }
        let follower = dir.join("glow-2.gwav");
        let mut data = fs::read(&follower).unwrap();
        fs::write(&follower, &data[1..]).unwrap();
        assert!(proven() < 2);
        *data.last_mut().unwrap() ^= 1;
        fs::write(&follower, &data).unwrap();
        assert_eq!(
            owner.oneshot(range()).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(glow::handler(&leader), None);
    }

    #[tokio::test]
    async fn glow_wire_replays_after_repair_and_removal() {
        for case in cases()["cases"].as_array().unwrap() {
            let dir = root();
            let spy = SpyNotifier::succeeding();
            let app = app(dir.path(), spy.clone());
            let finish = case["finish"]["body"].as_str().unwrap();
            assert_eq!(
                send(&app, basis(CID_A), "finish", finish).await.1["reason_code"],
                "glow_incomplete"
            );
            for (pass, cid) in [CID_A, CID_B].into_iter().enumerate() {
                for part in case["parts"].as_array().unwrap() {
                    let body = part["body"].as_str().unwrap();
                    let receipt: Value =
                        serde_json::from_str(part["receipt"].as_str().unwrap()).unwrap();
                    assert_eq!(
                        send(&app, basis(cid), "part", body).await,
                        (201 - pass as u16, receipt.clone())
                    );
                    assert_eq!(send(&app, basis(cid), "part", body).await, (200, receipt));
                    assert_eq!(
                        send(&app, basis(cid), "part", &format!("{body} ")).await.0,
                        409
                    );
                }
                let receipt: Value =
                    serde_json::from_str(case["finish"]["receipt"].as_str().unwrap()).unwrap();
                assert_eq!(
                    send(&app, basis(cid), "finish", finish).await,
                    (201 - pass as u16, receipt)
                );
                if pass == 0 {
                    let day = dir.path().join("chronicle/20261212");
                    let stream = solstone_core_segment::lookup_stream(dir.path(), CID_A, "glow")
                        .unwrap()
                        .unwrap();
                    let key = if case["name"] == "typed" {
                        "235958_1"
                    } else {
                        "235958_5"
                    };
                    let owner = solstone_core_transcripts_web::router(
                        dir.path().into(),
                        solstone_core_transcripts_web::Clock::system(),
                        || axum::response::Response::new(Body::empty()),
                    );
                    for (url, field) in [
                        ("day/20261212".to_string(), "segments"),
                        (format!("segment/20261212/{stream}/{key}"), "glow"),
                    ] {
                        let req = Request::builder()
                            .uri(format!("/app/transcripts/api/{url}"))
                            .body(Body::empty())
                            .unwrap();
                        let resp = owner.clone().oneshot(req).await.unwrap();
                        assert_eq!(resp.status(), StatusCode::OK);
                        let view: Value = serde_json::from_slice(
                            &to_bytes(resp.into_body(), 524288).await.unwrap(),
                        )
                        .unwrap();
                        if field == "segments" {
                            assert_eq!(view["segments"][0]["types"], json!(["glow"]), "{view}");
                        } else {
                            assert!(view["glow"]["items"].as_array().unwrap().iter().any(
                                |row| row["text"] == "café"
                                    && row["at_ms"] == 20
                                    && row["owner"] == true
                            ));
                        }
                    }
                    let path = day.join(&stream).join(key);
                    let saved: Value =
                        serde_json::from_slice(&std::fs::read(path.join("glow.json")).unwrap())
                            .unwrap();
                    let manifest = solstone_core_segment::glow::load(&path).unwrap();
                    assert_eq!(manifest.text, "café");
                    let root = dir.path();
                    let independent = day.join("import.test/070000_1");
                    std::fs::create_dir_all(&independent).unwrap();
                    let independent = independent.join("imported.md");
                    std::fs::write(&independent, "independentkumquat").unwrap();
                    solstone_core_indexer_todo::enqueue_path(root, &independent).unwrap();
                    assert_eq!(
                        solstone_core_indexer_store::todo::drain(root, Default::default())
                            .unwrap()
                            .failed,
                        0
                    );
                    probe(root, "café", true);
                    for m in &manifest.media {
                        let (handler, word) = match m.kind.as_str() {
                            "voice" => ("transcribe", "larkspur"),
                            "front" => ("depict", "snapdragon"),
                            _ => ("depict", "marigold"),
                        };
                        let header = json!({"raw":m.file,"_solstone_processing":{"handler":handler,"state":"analyzed"}});
                        let row = json!({"text":word,"timing":{"start":0.001}});
                        std::fs::write(
                            path.join(&m.file).with_extension("gtext"),
                            format!("{header}\n{row}\n"),
                        )
                        .unwrap();
                        solstone_core_indexer_todo::enqueue_path(root, &path.join("glow.json"))
                            .unwrap();
                        assert_eq!(
                            solstone_core_indexer_store::todo::drain(root, Default::default())
                                .unwrap()
                                .failed,
                            0
                        );
                        probe(root, word, true);
                    }
                    let segment = solstone_core_journal_io::paths::Segment::resolve_exact(
                        root, "20261212", &stream, key,
                    )
                    .unwrap()
                    .unwrap();
                    use solstone_core_format::content::AdmittedCategory as Permission;
                    for allowed in [false, true] {
                        let mut categories = std::collections::BTreeSet::from([
                            Permission::Transcripts,
                            Permission::Photos,
                        ]);
                        if allowed {
                            categories.insert(Permission::Glows);
                        }
                        let result=solstone_core_transcripts::read_segment_transcript_page_with_permissions(&segment,None,None,None,&Default::default(),Some(&categories));
                        assert_eq!(result.is_ok(), allowed, "{result:?}");
                        if let Ok(page) = result {
                            assert_eq!(page.content_kinds, ["glows"]);
                            assert!(
                                page.entries
                                    .iter()
                                    .any(|e| e.text.contains("owner typed] café"))
                            );
                            assert!(page.entries.iter().all(|e| !e.text.contains("glow-")));
                        }
                    }
                    let neighbours =
                        ["235957_1", "235959_1"].map(|k| day.join("device_audio").join(k));
                    for n in &neighbours {
                        std::fs::create_dir_all(n).unwrap();
                        std::fs::write(n.join("audio.flac"), b"neighbour").unwrap();
                    }
                    let resp = owner
                        .clone()
                        .oneshot(
                            Request::builder()
                                .method("DELETE")
                                .uri(format!(
                                    "/app/transcripts/api/segment/20261212/{stream}/{key}"
                                ))
                                .body(Body::empty())
                                .unwrap(),
                        )
                        .await
                        .unwrap();
                    let status = resp.status();
                    let result: Value =
                        serde_json::from_slice(&to_bytes(resp.into_body(), 524288).await.unwrap())
                            .unwrap();
                    assert_eq!(status, StatusCode::OK, "{result}");
                    assert!(solstone_core_segment::glow::load(&path).is_none());
                    assert!(!path.join("glow.json").exists());
                    probe(root, "café", false);
                    let hits = solstone_core_indexer_query::search(
                        root,
                        solstone_core_indexer_query::OwnerBoundary,
                        &solstone_core_indexer_query::SearchRequest::new(
                            "independentkumquat",
                            solstone_core_indexer_query::Order::Relevance,
                        ),
                        jiff::civil::date(2026, 12, 12),
                    )
                    .unwrap();
                    assert_eq!(hits.results.len(), 1);
                    let index = solstone_core_indexer_store::RetentionIndex::new(root);
                    let made = solstone_core_import::made_from::MadeFromIt::new();
                    let recordings =
                        solstone_core_retention::recording_trash::Recordings::new(&index, &made);
                    solstone_core_trash::attach(
                        root,
                        &[&recordings],
                        result["trash"]["id"].as_str().unwrap(),
                        solstone_core_removals::Action::Recover,
                        solstone_core_removals::Surface::Web {
                            page: solstone_core_removals::Page::Settings,
                        },
                    )
                    .unwrap();
                    assert_eq!(
                        solstone_core_segment::glow::load(&path).unwrap().id,
                        manifest.id
                    );
                    for n in &neighbours {
                        assert_eq!(std::fs::read(n.join("audio.flac")).unwrap(), b"neighbour")
                    }
                    assert_eq!(
                        solstone_core_indexer_store::todo::drain(root, Default::default())
                            .unwrap()
                            .failed,
                        0
                    );
                    probe(root, "café", true);
                    if let Some(media) = manifest.media.first() {
                        let audio = path.join(&media.file);
                        assert_eq!(
                            solstone_core_segment::glow::handler(&audio),
                            Some("transcribe")
                        );
                        let mut bad = std::fs::read(&audio).unwrap();
                        bad[44] ^= 1;
                        std::fs::write(&audio, bad).unwrap();
                        assert!(solstone_core_segment::glow::handler(&audio).is_none());
                    }
                    std::fs::write(
                        path.join("glow.json"),
                        saved.to_string().replace("café", "cafè"),
                    )
                    .unwrap();
                    assert!(solstone_core_segment::glow::load(&path).is_none());
                    probe(root, "café", false);
                    assert_eq!(saved["text"], "café");
                    assert_eq!(saved["text_at_ms"], 20);
                    assert_eq!(saved["owner"], true);
                    std::fs::remove_dir_all(path).unwrap();
                }
            }
            assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        }
    }
    #[tokio::test]
    async fn glow_revocation_and_lost_notification() {
        let dir = root();
        let spy = SpyNotifier::fail_next();
        let app = app(dir.path(), spy.clone());
        let case = &cases()["cases"][0];
        let part = case["parts"][0]["body"].as_str().unwrap();
        let finish = case["finish"]["body"].as_str().unwrap();
        assert_eq!(send(&app, basis(CID_A), "part", part).await.0, 201);
        AuthorizationLedger::new(dir.path()).remove(CID_A).unwrap();
        crate::reap_staging(dir.path()).unwrap();
        assert_eq!(send(&app, basis(CID_A), "finish", finish).await.0, 403);
        seed_authorized_client(dir.path(), CID_A);
        assert_eq!(
            send(&app, basis(CID_A), "finish", finish).await.1["reason_code"],
            "glow_incomplete"
        );
        assert_eq!(send(&app, basis(CID_A), "part", part).await.0, 201);
        assert_eq!(send(&app, basis(CID_A), "finish", finish).await.0, 503);
        assert_eq!(send(&app, basis(CID_B), "finish", finish).await.0, 200);
        assert_eq!(send(&app, basis(CID_B), "finish", finish).await.0, 200);
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
        let metas = spy.metas.lock().unwrap();
        assert_eq!(metas.len(), 2);
        for meta in metas.iter() {
            assert_eq!(
                meta.get("utc_offset_seconds"),
                Some(&json!(-25200)),
                "initial and crash-recovery replay notices must carry utc_offset_seconds: {meta:?}"
            );
        }
    }

    fn set_owner_timezone(root: &Path, tz: &str) {
        let cfg_dir = root.join("config");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::write(
            cfg_dir.join("journal.json"),
            json!({ "identity": { "timezone": tz } }).to_string(),
        )
        .unwrap();
    }

    async fn ingest_typed_with_offset(
        root: &Path,
        spy: Arc<SpyNotifier>,
        id: &str,
        opened_at: &str,
    ) -> (String, String) {
        let app = app(root, spy);
        let case = &cases()["cases"][0];
        let mut part_val: Value =
            serde_json::from_str(case["parts"][0]["body"].as_str().unwrap()).unwrap();
        part_val["id"] = json!(id);
        let part_body = part_val.to_string();
        let part_hash = format!(
            "{:x}",
            sha2::Sha256::digest(sha2::Sha256::digest(part_body.as_bytes()))
        );
        let mut finish_val: Value =
            serde_json::from_str(case["finish"]["body"].as_str().unwrap()).unwrap();
        finish_val["id"] = json!(id);
        finish_val["opened_at"] = json!(opened_at);
        finish_val["parts_sha256"] = json!(part_hash);
        let finish_body = finish_val.to_string();
        assert_eq!(send(&app, basis(CID_A), "part", &part_body).await.0, 201);
        assert_eq!(
            send(&app, basis(CID_A), "finish", &finish_body).await.0,
            201
        );
        let stream = solstone_core_segment::lookup_stream(root, CID_A, "glow")
            .unwrap()
            .unwrap();
        let receipt: Value = serde_json::from_slice(
            &std::fs::read(root.join("config/glow/received").join(id)).unwrap(),
        )
        .unwrap();
        (stream, receipt["key"].as_str().unwrap().to_owned())
    }

    async fn get_transcripts_json(root: &Path, path: &str) -> Value {
        let owner = solstone_core_transcripts_web::router(
            root.to_path_buf(),
            solstone_core_transcripts_web::Clock::system(),
            || axum::response::Response::new(Body::empty()),
        );
        let req = Request::builder()
            .uri(format!("/app/transcripts/api/{path}"))
            .body(Body::empty())
            .unwrap();
        let resp = owner.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        serde_json::from_slice(&to_bytes(resp.into_body(), 524288).await.unwrap()).unwrap()
    }

    #[tokio::test]
    async fn glow_capture_zone_propagates_from_ingest_to_day_and_detail_with_utc_twins() {
        // 1. Matching vs differing owner timezone on -07:00 capture.
        let dir = root();
        set_owner_timezone(dir.path(), "America/Denver");
        let spy = SpyNotifier::succeeding();
        let (stream, key) = ingest_typed_with_offset(
            dir.path(),
            spy.clone(),
            "db54e2b0-708d-4074-bab8-fd5578e77190",
            "2026-12-12T23:59:58.000-07:00",
        )
        .await;
        assert_eq!(
            spy.metas.lock().unwrap()[0].get("utc_offset_seconds"),
            Some(&json!(-25200))
        );
        let seg_dir = dir
            .path()
            .join("chronicle/20261212")
            .join(&stream)
            .join(&key);
        assert_eq!(
            solstone_core_callosum::read_reported_zone(dir.path(), &seg_dir),
            Some(solstone_core_callosum::ReportedZone {
                tz: None,
                utc_offset_seconds: Some(-25200),
            })
        );
        let day_same = get_transcripts_json(dir.path(), "day/20261212").await;
        assert!(
            day_same.get("zones").is_none(),
            "matching owner zone must omit day zones: {day_same}"
        );
        let detail_same =
            get_transcripts_json(dir.path(), &format!("segment/20261212/{stream}/{key}")).await;
        assert_eq!(
            detail_same["capture_zone"],
            json!({
                "tz": null,
                "utc_offset_seconds": -25200,
                "label": "UTC-7",
                "differs": false,
            })
        );
        // Day/detail data_state parity on typing-only glow.
        assert_eq!(
            day_same["segments"][0]["data_state"],
            json!({"glow": "analyzed"})
        );
        assert_eq!(detail_same["data_state"], json!({"glow": "analyzed"}));

        // Flip owner timezone to Asia/Tokyo -> day zones + detail capture_zone both show differs: true.
        set_owner_timezone(dir.path(), "Asia/Tokyo");
        let day_diff = get_transcripts_json(dir.path(), "day/20261212").await;
        assert_eq!(
            day_diff["zones"],
            json!({
                "zones": [{"label": "UTC-7", "place": false}],
                "all": true,
            })
        );
        let detail_diff =
            get_transcripts_json(dir.path(), &format!("segment/20261212/{stream}/{key}")).await;
        assert_eq!(
            detail_diff["capture_zone"],
            json!({
                "tz": null,
                "utc_offset_seconds": -25200,
                "label": "UTC-7",
                "differs": true,
            })
        );

        // 2. Positive UTC+0 twin (+00:00 against America/Denver).
        let dir_utc = root();
        set_owner_timezone(dir_utc.path(), "America/Denver");
        let spy_utc = SpyNotifier::succeeding();
        let (stream_u, key_u) = ingest_typed_with_offset(
            dir_utc.path(),
            spy_utc.clone(),
            "db54e2b0-708d-4074-bab8-fd5578e77191",
            "2026-12-12T12:00:00.000+00:00",
        )
        .await;
        assert_eq!(
            spy_utc.metas.lock().unwrap()[0].get("utc_offset_seconds"),
            Some(&json!(0))
        );
        let detail_utc = get_transcripts_json(
            dir_utc.path(),
            &format!("segment/20261212/{stream_u}/{key_u}"),
        )
        .await;
        assert_eq!(
            detail_utc["capture_zone"],
            json!({
                "tz": null,
                "utc_offset_seconds": 0,
                "label": "UTC",
                "differs": true,
            })
        );

        // 3. Negative twins: RFC 3339 -00:00 (unknown local offset) and +19:00 (>18h).
        for (id, opened_at) in [
            (
                "db54e2b0-708d-4074-bab8-fd5578e77192",
                "2026-12-12T12:00:00.000-00:00",
            ),
            (
                "db54e2b0-708d-4074-bab8-fd5578e77193",
                "2026-12-12T12:00:00.000+19:00",
            ),
        ] {
            let dir_neg = root();
            set_owner_timezone(dir_neg.path(), "America/Denver");
            let spy_neg = SpyNotifier::succeeding();
            let (s_neg, k_neg) =
                ingest_typed_with_offset(dir_neg.path(), spy_neg.clone(), id, opened_at).await;
            assert!(
                spy_neg.metas.lock().unwrap()[0]
                    .get("utc_offset_seconds")
                    .is_none(),
                "{opened_at} must not populate utc_offset_seconds"
            );
            let seg = dir_neg
                .path()
                .join("chronicle/20261212")
                .join(&s_neg)
                .join(&k_neg);
            assert_eq!(
                solstone_core_callosum::read_reported_zone(dir_neg.path(), &seg),
                None,
                "{opened_at} must produce None reported zone"
            );
            let detail_neg =
                get_transcripts_json(dir_neg.path(), &format!("segment/20261212/{s_neg}/{k_neg}"))
                    .await;
            assert!(
                detail_neg["capture_zone"].is_null(),
                "{opened_at} must emit null capture_zone: {detail_neg}"
            );
        }

        // 4. Day/detail data_state parity on a mixed media glow (pending -> analyzed).
        let dir_mix = root();
        set_owner_timezone(dir_mix.path(), "America/Denver");
        let app_mix = app(dir_mix.path(), SpyNotifier::succeeding());
        let mix_case = &cases()["cases"][1];
        for part in mix_case["parts"].as_array().unwrap() {
            assert_eq!(
                send(
                    &app_mix,
                    basis(CID_A),
                    "part",
                    part["body"].as_str().unwrap()
                )
                .await
                .0,
                201
            );
        }
        assert_eq!(
            send(
                &app_mix,
                basis(CID_A),
                "finish",
                mix_case["finish"]["body"].as_str().unwrap(),
            )
            .await
            .0,
            201
        );
        let mix_stream = solstone_core_segment::lookup_stream(dir_mix.path(), CID_A, "glow")
            .unwrap()
            .unwrap();
        let mix_key = "235958_5";
        let day_pending = get_transcripts_json(dir_mix.path(), "day/20261212").await;
        let detail_pending = get_transcripts_json(
            dir_mix.path(),
            &format!("segment/20261212/{mix_stream}/{mix_key}"),
        )
        .await;
        assert_eq!(
            day_pending["segments"][0]["data_state"],
            json!({"glow": "pending"})
        );
        assert_eq!(detail_pending["data_state"], json!({"glow": "pending"}));
    }
}
