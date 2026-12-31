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
        .method(if op == "bundle" || op == "words" {
            "GET"
        } else {
            "POST"
        })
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
    if status == 200 && (op == "bundle" || op == "words") {
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store")
    }
    let bytes = to_bytes(response.into_body(), 524288).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn glow_refuses_unlinked_and_generic_uploads() {
    let dir = root();
    let app = router(dir.path());
    for op in ["bundle", "words", "part", "finish"] {
        assert_eq!(send(&app, AccessBasis::Localhost, op, "").await.0, 403);
        #[cfg(not(feature = "glow-dev"))]
        assert_eq!(
            send(&app, basis(CID_A), op, "").await.1["reason_code"],
            "feature_unavailable"
        );
    }
    for reserved in ["glow", "Glow", "watch-glow", "Watch-Glow"] {
        let error = super::super::parse_envelope_body(Map::new(), reserved.to_owned(), vec![])
            .err()
            .unwrap();
        assert_eq!(error.0, crate::model::ReasonCode::EnvelopeInvalid);
    }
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
                    let is_watch = case["device"].as_str() == Some("watch");
                    let expected_source = if is_watch { "watch-glow" } else { "glow" };
                    let expected_needle = if is_watch {
                        if case["name"] == "watch_tapped" {
                            "Maya"
                        } else {
                            "Café North"
                        }
                    } else {
                        "café"
                    };
                    let day = dir.path().join("chronicle/20261212");
                    let stream =
                        solstone_core_segment::lookup_stream(dir.path(), CID_A, expected_source)
                            .unwrap()
                            .unwrap();
                    let key = match case["name"].as_str().unwrap() {
                        "typed" | "watch_tapped" => "235958_1",
                        _ => "235958_5",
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
                        } else if is_watch {
                            assert_eq!(view["parts"]["tapped_notes"], true, "{view}");
                            assert!(view["glow"]["items"].as_array().unwrap().iter().any(|row| {
                                row["modality"] == "tapped"
                                    && row["owner"] == true
                                    && row["text"]
                                        .as_str()
                                        .is_some_and(|t| t.contains(expected_needle))
                            }));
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
                    if is_watch {
                        assert_eq!(
                            manifest.device,
                            Some(solstone_core_segment::glow::GlowDevice::Watch)
                        );
                        assert!(!manifest.notes.is_empty());
                    } else {
                        assert_eq!(manifest.device, None);
                        assert!(manifest.notes.is_empty());
                        assert!(saved.get("device").is_none());
                        assert!(saved.get("notes").is_none());
                        assert_eq!(manifest.text, "café");
                    }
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
                    probe(root, expected_needle, true);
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
                            let expected_marker = if is_watch {
                                "owner tapped from watch]"
                            } else {
                                "owner typed] café"
                            };
                            assert!(
                                page.entries.iter().any(|e| {
                                    e.text.contains(expected_marker)
                                        && e.text.contains(expected_needle)
                                }),
                                "{:?}",
                                page.entries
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
                    probe(root, expected_needle, false);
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
                    probe(root, expected_needle, true);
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
                        saved.to_string().replace(expected_needle, "tampered_value"),
                    )
                    .unwrap();
                    assert!(solstone_core_segment::glow::load(&path).is_none());
                    probe(root, expected_needle, false);
                    if !is_watch {
                        assert_eq!(saved["text"], "café");
                        assert_eq!(saved["text_at_ms"], 20);
                    }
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

    #[tokio::test]
    async fn watch_glow_ingest_validation_custody_and_crash_recovery() {
        use sha2::{Digest, Sha256};

        let wav_b64 = "UklGRmQAAABXQVZFZm10IBAAAAABAAEAgD4AAAB9AAACABAAZGF0YUAAAAD/////////////////////////////////////////////////////////////////////////////////////";
        let mut jpeg_buf = Vec::new();
        image::RgbImage::from_pixel(2, 2, image::Rgb([10, 20, 30]))
            .write_to(
                &mut std::io::Cursor::new(&mut jpeg_buf),
                image::ImageFormat::Jpeg,
            )
            .unwrap();
        let jpeg_b64 = STANDARD.encode(&jpeg_buf);
        let writing_b64 = STANDARD.encode(br#"{"typing_ms":[[0,10]],"text":"hi"}"#);

        let sha_bin = |s: &str| Sha256::digest(s.as_bytes()).to_vec();
        let parts_hash = |parts: &[String]| {
            let mut h = Sha256::new();
            for p in parts {
                h.update(sha_bin(p));
            }
            format!("{:x}", h.finalize())
        };
        let make_part = |id: &str, index: usize, items: Value| {
            json!({"v": 1, "source": "glow", "id": id, "index": index, "items": items}).to_string()
        };
        let make_finish = |id: &str,
                           device: Option<&str>,
                           opened_at: &str,
                           duration_ms: u64,
                           parts: &[String]| {
            let mut body = json!({
                "v": 1,
                "source": "glow",
                "id": id,
                "owner": true,
                "opened_at": opened_at,
                "duration_ms": duration_ms,
                "parts": parts.len(),
                "parts_sha256": parts_hash(parts),
            });
            if let Some(d) = device {
                body["device"] = json!(d);
            }
            body.to_string()
        };
        let note_line = |id: &str,
                         at_ms: u64,
                         text: &str,
                         cat: &str,
                         parts: Value,
                         word: Option<Value>,
                         via_recent: bool| {
            let mut obj = json!({
                "id": id,
                "at_ms": at_ms,
                "text": text,
                "category": cat,
                "parts": parts,
            });
            if let Some(w) = word {
                obj["word"] = w;
            }
            if via_recent {
                obj["via_recent"] = json!(true);
            }
            obj.to_string()
        };

        // 1. Positive: phone glow + watch glow on same phone CID bind separate streams
        //    ("glow" vs "watch-glow") and isolate cleanly on GET /app/devices/ingest/segments/{day}.
        let dir = root();
        let spy = SpyNotifier::succeeding();
        let app = app(dir.path(), spy.clone());

        let phone_case = &cases()["cases"][0];
        for p in phone_case["parts"].as_array().unwrap() {
            assert_eq!(
                send(&app, basis(CID_A), "part", p["body"].as_str().unwrap())
                    .await
                    .0,
                201
            );
        }
        assert_eq!(
            send(
                &app,
                basis(CID_A),
                "finish",
                phone_case["finish"]["body"].as_str().unwrap()
            )
            .await
            .0,
            201
        );

        let watch_id = "db54e2b0-708d-4074-bab8-fd5578e77201";
        let watch_jsonl = [
            note_line(
                "11111111-1111-4111-8111-111111111201",
                0,
                "i'm with Maya",
                "moment",
                json!(["moment", "i_m_with"]),
                Some(json!({"kind":"person","value":"Maya"})),
                false,
            ),
            note_line(
                "11111111-1111-4111-8111-111111111202",
                1200,
                "i'm at Beacon",
                "moment",
                json!(["moment", "i_m_at"]),
                Some(json!({"kind":"place","value":"Beacon"})),
                false,
            ),
            note_line(
                "11111111-1111-4111-8111-111111111203",
                2400,
                "working on Watch",
                "mind",
                json!(["mind", "working_on"]),
                Some(json!({"kind":"project","value":"Watch"})),
                false,
            ),
            note_line(
                "11111111-1111-4111-8111-111111111204",
                3600,
                "thinking about bike",
                "mind",
                json!(["mind", "thinking_about"]),
                Some(json!({"kind":"thing","value":"bike"})),
                true,
            ),
        ]
        .join("\n")
            + "\n";
        let wpart = make_part(
            watch_id,
            0,
            json!([{"kind": "notes", "data": STANDARD.encode(watch_jsonl.as_bytes())}]),
        );
        let wfin = make_finish(
            watch_id,
            Some("watch"),
            "2026-12-12T14:00:00.000-07:00",
            3600,
            std::slice::from_ref(&wpart),
        );
        let session_id = "68462fb6-30c7-420f-9efb-4acc0874b399";
        assert_eq!(send(&app, basis(CID_A), "part", &wpart).await.0, 201);
        assert_eq!(
            send_session(&app, basis(CID_A), "finish", &wfin, Some(session_id))
                .await
                .0,
            201
        );

        let phone_stream = solstone_core_segment::lookup_stream(dir.path(), CID_A, "glow")
            .unwrap()
            .unwrap();
        let watch_stream = solstone_core_segment::lookup_stream(dir.path(), CID_A, "watch-glow")
            .unwrap()
            .unwrap();
        assert_ne!(phone_stream, watch_stream);
        assert_eq!(
            spy.notices.lock().unwrap().last().unwrap().source,
            "watch-glow"
        );

        // GET /app/devices/ingest/segments/{day}?source=watch-glow vs ?source=glow isolation.
        for (src, expected_key) in [("glow", "235958_1"), ("watch-glow", "140000_4")] {
            let mut req = Request::builder()
                .uri(format!(
                    "/app/devices/ingest/segments/20261212?source={src}"
                ))
                .method("GET")
                .header("X-Solstone-Protocol-Version", "3")
                .body(Body::empty())
                .unwrap();
            req.extensions_mut().insert(basis(CID_A));
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let body: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 524288).await.unwrap()).unwrap();
            assert_eq!(body["total"], 1, "{src}: {body}");
            assert_eq!(body["items"].as_array().unwrap().len(), 1, "{src}: {body}");
            assert_eq!(body["items"][0]["key"], expected_key, "{src}: {body}");
        }

        // Voice-only watch glow (>= 3000ms) succeeds; voice-only watch glow (< 3000ms) fails 400.
        let vw_ok_id = "db54e2b0-708d-4074-bab8-fd5578e77202";
        let vw_ok_part = make_part(
            vw_ok_id,
            0,
            json!([{"kind": "voice", "at_ms": 0, "data": wav_b64}]),
        );
        let vw_ok_fin = make_finish(
            vw_ok_id,
            Some("watch"),
            "2026-12-12T14:10:00.000-07:00",
            3000,
            std::slice::from_ref(&vw_ok_part),
        );
        assert_eq!(send(&app, basis(CID_A), "part", &vw_ok_part).await.0, 201);
        assert_eq!(send(&app, basis(CID_A), "finish", &vw_ok_fin).await.0, 201);

        let vw_short_id = "db54e2b0-708d-4074-bab8-fd5578e77203";
        let vw_short_part = make_part(
            vw_short_id,
            0,
            json!([{"kind": "voice", "at_ms": 0, "data": wav_b64}]),
        );
        let vw_short_fin = make_finish(
            vw_short_id,
            Some("watch"),
            "2026-12-12T14:11:00.000-07:00",
            2999,
            std::slice::from_ref(&vw_short_part),
        );
        assert_eq!(
            send(&app, basis(CID_A), "part", &vw_short_part).await.0,
            201
        );
        assert_eq!(
            send(&app, basis(CID_A), "finish", &vw_short_fin).await.1["reason_code"],
            "glow_invalid"
        );

        // Replay conflict if device field changes on finish.
        let mut altered_fin: Value = serde_json::from_str(&wfin).unwrap();
        altered_fin.as_object_mut().unwrap().remove("device");
        assert_eq!(
            send(&app, basis(CID_A), "finish", &altered_fin.to_string())
                .await
                .1["reason_code"],
            "glow_conflict"
        );

        // 2. Part-level rejections (400 glow_invalid): media after notes, writing+notes mix,
        //    per-part notes > 256 KiB.
        let part_bad_id = "db54e2b0-708d-4074-bab8-fd5578e77210";
        let valid_note_b64 = STANDARD.encode(
            note_line(
                "11111111-1111-4111-8111-111111111210",
                0,
                "i feel calm",
                "feel",
                json!(["feel", "calm"]),
                None,
                false,
            )
            .as_bytes(),
        );
        for bad_items in [
            json!([{"kind": "notes", "data": valid_note_b64}, {"kind": "voice", "at_ms": 0, "data": wav_b64}]),
            json!([{"kind": "writing", "data": writing_b64}, {"kind": "notes", "data": valid_note_b64}]),
            json!([{"kind": "notes", "data": valid_note_b64}, {"kind": "writing", "data": writing_b64}]),
            json!([{"kind": "notes", "data": STANDARD.encode(vec![b'a'; 262_145])}]),
        ] {
            let p = make_part(part_bad_id, 0, bad_items);
            assert_eq!(
                send(&app, basis(CID_A), "part", &p).await.1["reason_code"],
                "glow_invalid"
            );
        }

        // 3. Finish-level rejections (400 glow_invalid):
        let valid_note_str = note_line(
            "11111111-1111-4111-8111-111111111220",
            0,
            "i feel calm",
            "feel",
            json!(["feel", "calm"]),
            None,
            false,
        );
        let too_many_notes = (0..257)
            .map(|i| {
                note_line(
                    &format!("11111111-1111-4111-8111-{i:012x}"),
                    0,
                    "i feel calm",
                    "feel",
                    json!(["feel", "calm"]),
                    None,
                    false,
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let neg_cases: Vec<(&str, Option<&str>, u64, Vec<Value>)> = vec![
            // notes without device="watch"
            (
                "notes_no_device",
                None,
                1000,
                vec![json!([{"kind":"notes","data":STANDARD.encode(valid_note_str.as_bytes())}])],
            ),
            // watch with front camera frame
            (
                "watch_front",
                Some("watch"),
                5000,
                vec![json!([{"kind":"front","at_ms":0,"data":jpeg_b64}])],
            ),
            // watch with rear camera frame
            (
                "watch_rear",
                Some("watch"),
                5000,
                vec![json!([{"kind":"rear","at_ms":0,"data":jpeg_b64}])],
            ),
            // watch with writing
            (
                "watch_writing",
                Some("watch"),
                1000,
                vec![json!([{"kind":"writing","data":writing_b64}])],
            ),
            // cumulative notes > 256 KiB across two parts
            (
                "notes_over_256k_cumulative",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(vec![b'x'; 200_000])}]),
                    json!([{"kind":"notes","data":STANDARD.encode(vec![b'y'; 100_000])}]),
                ],
            ),
            // CRLF
            (
                "crlf",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(format!("{valid_note_str}\r\n").as_bytes())}]),
                ],
            ),
            // blank line
            (
                "blank_line",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(format!("{valid_note_str}\n\n").as_bytes())}]),
                ],
            ),
            // > 256 notes
            (
                "over_256_notes",
                Some("watch"),
                1000,
                vec![json!([{"kind":"notes","data":STANDARD.encode(too_many_notes.as_bytes())}])],
            ),
            // duplicate note id
            (
                "dup_id",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(format!("{valid_note_str}\n{valid_note_str}").as_bytes())}]),
                ],
            ),
            // non-UUIDv4 id
            (
                "bad_uuid",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("not-a-uuid", 0, "i feel calm", "feel", json!(["feel","calm"]), None, false).as_bytes())}]),
                ],
            ),
            // decreasing at_ms
            (
                "decreasing_at_ms",
                Some("watch"),
                5000,
                vec![json!([{"kind":"notes","data":STANDARD.encode(format!(
                    "{}\n{}",
                    note_line("11111111-1111-4111-8111-111111111231", 2000, "a", "feel", json!(["feel"]), None, false),
                    note_line("11111111-1111-4111-8111-111111111232", 1000, "b", "feel", json!(["feel"]), None, false),
                ).as_bytes())}])],
            ),
            // at_ms > duration_ms
            (
                "at_ms_past_duration",
                Some("watch"),
                500,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111233", 501, "a", "feel", json!(["feel"]), None, false).as_bytes())}]),
                ],
            ),
            // unknown/localized category
            (
                "bad_category",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111234", 0, "calm", "sentir", json!(["sentir"]), None, false).as_bytes())}]),
                ],
            ),
            // parts[0] != category
            (
                "parts_prefix_mismatch",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111235", 0, "calm", "feel", json!(["body", "calm"]), None, false).as_bytes())}]),
                ],
            ),
            // empty parts
            (
                "empty_parts",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111236", 0, "calm", "feel", json!([]), None, false).as_bytes())}]),
                ],
            ),
            // > 8 parts
            (
                "too_many_parts",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111237", 0, "calm", "feel", json!(["feel","a","b","c","d","e","f","g","h"]), None, false).as_bytes())}]),
                ],
            ),
            // unknown word.kind
            (
                "bad_word_kind",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111238", 0, "hi", "moment", json!(["moment"]), Some(json!({"kind":"pet","value":"Fido"})), false).as_bytes())}]),
                ],
            ),
            // untrimmed text
            (
                "untrimmed_text",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111239", 0, " calm ", "feel", json!(["feel"]), None, false).as_bytes())}]),
                ],
            ),
            // control char in word.value
            (
                "control_char_word",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(note_line("11111111-1111-4111-8111-111111111240", 0, "calm", "moment", json!(["moment"]), Some(json!({"kind":"person","value":"Maya\t"})), false).as_bytes())}]),
                ],
            ),
            // unknown JSON field
            (
                "unknown_field",
                Some("watch"),
                1000,
                vec![
                    json!([{"kind":"notes","data":STANDARD.encode(br#"{"id":"11111111-1111-4111-8111-111111111241","at_ms":0,"text":"calm","category":"feel","parts":["feel"],"extra":1}"#)}]),
                ],
            ),
        ];

        for (idx, (label, device, dur, part_items)) in neg_cases.into_iter().enumerate() {
            let id = format!("db54e2b0-708d-4074-bab8-fd5578e773{idx:02}");
            let mut parts = Vec::new();
            for (i, items) in part_items.into_iter().enumerate() {
                let p = make_part(&id, i, items);
                assert_eq!(
                    send(&app, basis(CID_A), "part", &p).await.0,
                    201,
                    "{label} part {i}"
                );
                parts.push(p);
            }
            let fin = make_finish(&id, device, "2026-12-12T15:00:00.000-07:00", dur, &parts);
            let (status, body) = send(&app, basis(CID_A), "finish", &fin).await;
            assert_eq!(status, 400, "{label}: {body}");
            assert_eq!(body["reason_code"], "glow_invalid", "{label}: {body}");
        }

        // 4. Mid-publish crash recovery (Receipt written with done: false, notify fails first):
        //    identical /finish retry advances watch-glow, records devices.json, notifies with
        //    source: "watch-glow", and returns 200 exact receipt.
        let crash_dir = root();
        let crash_spy = SpyNotifier::fail_next();
        let crash_app = super::enabled::app(crash_dir.path(), crash_spy.clone());
        let crash_id = "db54e2b0-708d-4074-bab8-fd5578e77401";
        let crash_part = make_part(
            crash_id,
            0,
            json!([{"kind":"notes","data":STANDARD.encode(valid_note_str.as_bytes())}]),
        );
        let crash_fin = make_finish(
            crash_id,
            Some("watch"),
            "2026-12-12T16:00:00.000-07:00",
            0,
            std::slice::from_ref(&crash_part),
        );
        assert_eq!(
            send(&crash_app, basis(CID_A), "part", &crash_part).await.0,
            201
        );
        assert_eq!(
            send(&crash_app, basis(CID_A), "finish", &crash_fin).await.0,
            503
        );
        let pending_receipt: Value = serde_json::from_slice(
            &std::fs::read(crash_dir.path().join("config/glow/received").join(crash_id)).unwrap(),
        )
        .unwrap();
        assert_eq!(pending_receipt["done"], false);
        let (retry_status, retry_body) = send(&crash_app, basis(CID_A), "finish", &crash_fin).await;
        assert_eq!(retry_status, 200, "{retry_body}");
        assert_eq!(retry_body["id"], crash_id);
        assert_eq!(crash_spy.notices.lock().unwrap()[0].source, "watch-glow");
        let devices: Value = serde_json::from_slice(
            &std::fs::read(crash_dir.path().join("link/devices.json")).unwrap(),
        )
        .unwrap();
        assert!(devices[CID_A]["sources"]["watch-glow"]["last_accepted_ingest_at"].is_string());

        // 5. Trashed while done: false -> identical /finish retry returns 409 glow_conflict
        //    without resurrecting the segment.
        let trash_dir = root();
        let trash_spy = SpyNotifier::fail_next();
        let trash_app = super::enabled::app(trash_dir.path(), trash_spy);
        let trash_id = "db54e2b0-708d-4074-bab8-fd5578e77402";
        let trash_part = make_part(
            trash_id,
            0,
            json!([{"kind":"notes","data":STANDARD.encode(valid_note_str.as_bytes())}]),
        );
        let trash_fin = make_finish(
            trash_id,
            Some("watch"),
            "2026-12-12T16:05:00.000-07:00",
            0,
            std::slice::from_ref(&trash_part),
        );
        assert_eq!(
            send(&trash_app, basis(CID_A), "part", &trash_part).await.0,
            201
        );
        assert_eq!(
            send(&trash_app, basis(CID_A), "finish", &trash_fin).await.0,
            503
        );
        let r: Value = serde_json::from_slice(
            &std::fs::read(trash_dir.path().join("config/glow/received").join(trash_id)).unwrap(),
        )
        .unwrap();
        let seg_dir = trash_dir
            .path()
            .join("chronicle")
            .join(r["day"].as_str().unwrap())
            .join(r["stream"].as_str().unwrap())
            .join(r["key"].as_str().unwrap());
        std::fs::write(seg_dir.join("tombstone.json"), "{}").unwrap();
        let (conflict_status, conflict_body) =
            send(&trash_app, basis(CID_A), "finish", &trash_fin).await;
        assert_eq!(conflict_status, 409, "{conflict_body}");
        assert_eq!(conflict_body["reason_code"], "glow_conflict");
        assert!(solstone_core_segment::glow::load(&seg_dir).is_none());
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn watch_glow_finish_serializes_on_watch_glow_source_mutation_lock() {
        use sha2::{Digest, Sha256};
        use solstone_core_journal_io::locking::{LockOptions, hold_lock};
        use solstone_core_sol_link::ledger::AuthorizationLedger;
        use std::time::{Duration, Instant};

        let make_watch_payload = |id: &str, opened_at: &str| {
            let note = json!({
                "id": "e1000000-0000-4000-8000-000000000001",
                "at_ms": 0,
                "text": "i feel calm",
                "category": "feel",
                "parts": ["feel", "calm"]
            })
            .to_string();
            let part = json!({
                "v": 1,
                "source": "glow",
                "id": id,
                "index": 0,
                "items": [{"kind": "notes", "data": STANDARD.encode(format!("{note}\n").as_bytes())}]
            })
            .to_string();
            let mut agg = Sha256::new();
            agg.update(Sha256::digest(part.as_bytes()));
            let finish = json!({
                "v": 1,
                "source": "glow",
                "id": id,
                "owner": true,
                "opened_at": opened_at,
                "duration_ms": 0,
                "parts": 1,
                "parts_sha256": format!("{:x}", agg.finalize()),
                "device": "watch"
            })
            .to_string();
            (part, finish)
        };

        // Wait until the spawned Watch Glow /finish holds the outer "glow" source-mutation
        // lock, deterministically proving it passed the pre-lock admit() check and is parked
        // waiting on "watch-glow".
        async fn wait_until_glow_lock_held(journal_root: &Path) {
            let target = journal_root.join("streams/.source-glow.mutation");
            let probe = LockOptions {
                timeout: Duration::from_millis(5),
                poll_interval: Duration::from_millis(2),
                ..LockOptions::default()
            };
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                if hold_lock(&target, probe).is_err() {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            panic!("watch glow /finish never acquired outer glow source-mutation lock");
        }

        // 1. Revocation while "watch-glow" lock is held (simulating device takeover) must
        //    fail closed after lock acquisition with 403 linked_device_required and no publication.
        let lock_dir = root();
        let lock_spy = SpyNotifier::succeeding();
        let lock_app = super::enabled::app(lock_dir.path(), lock_spy);
        let revoked_id = "db54e2b0-708d-4074-bab8-fd5578e77403";
        let (revoked_part, revoked_fin) =
            make_watch_payload(revoked_id, "2026-12-12T16:10:00.000-07:00");
        assert_eq!(
            send(&lock_app, basis(CID_A), "part", &revoked_part).await.0,
            201
        );
        let watch_lock =
            solstone_core_segment::hold_source_mutation(lock_dir.path(), "watch-glow").unwrap();
        let app_revoked = lock_app.clone();
        let fin_revoked = revoked_fin.clone();
        let handle_revoked =
            tokio::spawn(
                async move { send(&app_revoked, basis(CID_A), "finish", &fin_revoked).await },
            );
        wait_until_glow_lock_held(lock_dir.path()).await;
        assert!(
            !handle_revoked.is_finished(),
            "watch glow /finish must block while watch-glow source-mutation lock is held"
        );
        AuthorizationLedger::new(lock_dir.path())
            .remove(CID_A)
            .unwrap();
        drop(watch_lock);
        let (revoked_status, revoked_body) = handle_revoked.await.unwrap();
        assert_eq!(revoked_status, 403, "{revoked_body}");
        assert_eq!(revoked_body["reason_code"], "linked_device_required");
        assert!(
            !lock_dir
                .path()
                .join("config/glow/received")
                .join(revoked_id)
                .exists()
        );
        assert!(!lock_dir.path().join("chronicle/20261212").exists());

        // 2. Positive release twin: releasing "watch-glow" without revocation publishes cleanly.
        let ok_dir = root();
        let ok_spy = SpyNotifier::succeeding();
        let ok_app = super::enabled::app(ok_dir.path(), ok_spy.clone());
        let ok_id = "db54e2b0-708d-4074-bab8-fd5578e77404";
        let (ok_part, ok_fin) = make_watch_payload(ok_id, "2026-12-12T16:15:00.000-07:00");
        assert_eq!(send(&ok_app, basis(CID_A), "part", &ok_part).await.0, 201);
        let ok_watch_lock =
            solstone_core_segment::hold_source_mutation(ok_dir.path(), "watch-glow").unwrap();
        let app_ok = ok_app.clone();
        let fin_ok = ok_fin.clone();
        let handle_ok =
            tokio::spawn(async move { send(&app_ok, basis(CID_A), "finish", &fin_ok).await });
        wait_until_glow_lock_held(ok_dir.path()).await;
        assert!(
            !handle_ok.is_finished(),
            "watch glow /finish must wait for watch-glow source-mutation lock release"
        );
        drop(ok_watch_lock);
        let (ok_status, ok_body) = handle_ok.await.unwrap();
        assert_eq!(ok_status, 201, "{ok_body}");
        assert_eq!(ok_body["id"], ok_id);
        assert_eq!(ok_spy.notices.lock().unwrap()[0].source, "watch-glow");
    }

    async fn get_words_raw(
        app: &axum::Router,
        access: AccessBasis,
        if_none_match: Option<&str>,
        with_content_type: bool,
    ) -> (u16, axum::http::HeaderMap, Vec<u8>) {
        let mut builder = Request::builder()
            .uri("/app/devices/ingest/glow/words")
            .header(header::ACCEPT_ENCODING, "gzip")
            .method("GET")
            .header("X-Solstone-Protocol-Version", "3");
        if with_content_type {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
        }
        if let Some(tag) = if_none_match {
            builder = builder.header(header::IF_NONE_MATCH, tag);
        }
        let mut request = builder.body(Body::empty()).unwrap();
        request.extensions_mut().insert(access);
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let bytes = to_bytes(response.into_body(), 512 * 1024).await.unwrap().to_vec();
        (status, headers, bytes)
    }

    fn make_test_jpeg(width: u32, height: u32, seed: u8) -> Vec<u8> {
        use image::{ImageBuffer, Rgb};
        let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(width, height, |x, y| {
            // High-entropy deterministic pixel noise so 96x96 portraits stay near ~6-8 KiB.
            let mut h = x
                .wrapping_mul(0x9E37_79B9)
                .wrapping_add(y.wrapping_mul(0x85EB_CA6B))
                .wrapping_add(u32::from(seed).wrapping_mul(0xC2B2_AE35));
            h ^= h >> 16;
            h = h.wrapping_mul(0x7FEB_352D);
            h ^= h >> 15;
            h = h.wrapping_mul(0x846C_A68B);
            h ^= h >> 16;
            Rgb([h as u8, (h >> 8) as u8, (h >> 16) as u8])
        });
        let mut buf = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut buf);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, 90)
            .encode(
                img.as_raw(),
                width,
                height,
                image::ExtendedColorType::Rgb8,
            )
            .unwrap();
        buf
    }

    fn write_entity_record(root: &Path, folder: &str, identity: Value, personal_facet: bool) {
        let dir = root.join("entities").join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("entity.json"), serde_json::to_vec(&identity).unwrap()).unwrap();
        if personal_facet {
            let personal_dir = root.join("facets/personal");
            std::fs::create_dir_all(&personal_dir).unwrap();
            if !personal_dir.join("facet.json").exists() {
                std::fs::write(
                    personal_dir.join("facet.json"),
                    r#"{"title":"Personal","muted":false}"#,
                )
                .unwrap();
            }
            let id = identity["id"].as_str().unwrap_or(folder);
            let link_dir = personal_dir.join("entities").join(folder);
            std::fs::create_dir_all(&link_dir).unwrap();
            std::fs::write(
                link_dir.join("entity.json"),
                serde_json::to_vec(&json!({"entity_id": id})).unwrap(),
            )
            .unwrap();
        }
    }

    fn write_confirmed_face(root: &Path, folder: &str, jpeg: Vec<u8>) {
        use solstone_core_entity::faceprints::{
            ChosenPhoto, Decision, Encoder, Face, FaceKey, FacesState, Metadata, Source, STATE,
            WIDTH,
        };
        let mut embedding = vec![0.0_f32; WIDTH];
        embedding[0] = 1.0;
        let state = FacesState {
            schema_version: 1,
            decision: Decision {
                photo: Some(ChosenPhoto {
                    face: Face {
                        embedding,
                        metadata: Metadata {
                            schema_version: 1,
                            key: FaceKey {
                                day: "20261210".to_owned(),
                                stream: "photos".to_owned(),
                                stream_layout: "named".to_owned(),
                                segment_key: "120000_1".to_owned(),
                                source_name: "photos".to_owned(),
                                frame_id: 1,
                                face_idx: 0,
                            },
                            activities: std::collections::BTreeSet::new(),
                            source: Source::Photo,
                            label_text: None,
                            quality: 0.9,
                            det_score: 0.99,
                            face_w: 120.0,
                            category: "photo".to_owned(),
                            crop: None,
                            added_at: "2026-12-10T12:00:00Z".to_owned(),
                            rejected: false,
                        },
                    },
                    encoder: Encoder {
                        id: "test-enc".to_owned(),
                        sha256: "a".repeat(64),
                        width: WIDTH,
                    },
                    chosen_at: "2026-12-10T12:05:00Z".to_owned(),
                    jpeg,
                }),
                dismissed_at: None,
                dismissed_looks: vec![],
                rejections: vec![],
            },
            last: None,
        };
        let dir = root.join("entities").join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(STATE), serde_json::to_vec(&state).unwrap()).unwrap();
    }

    #[tokio::test]
    async fn glow_words_revalidates_compressed_list_until_words_change() {
        let dir = root();
        let app = solstone_core_convey_http::serve::common_layers(app(
            dir.path(),
            SpyNotifier::succeeding(),
        ));
        let entries: Vec<_> = (0..64)
            .map(|i| {
                let word = format!("theme{i}");
                json!({"word": word, "display": word, "kind": "theme"})
            })
            .collect();
        let publish = |words: &[Value]| {
            publish_words(
                dir.path(),
                json!([]),
                Some(json!({"v": 1, "entries": words}).to_string()),
                None,
            );
        };
        publish(&entries);
        let (status, headers, bytes) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(status, 200);
        assert_eq!(headers[header::CONTENT_ENCODING], "gzip");
        let tag = headers[header::ETAG].to_str().unwrap();
        assert!(tag.ends_with("-gzip\""));
        let (status, held, body) = get_words_raw(&app, basis(CID_A), Some(tag), false).await;
        assert_eq!(held[header::ETAG], tag);
        assert_eq!(held[header::VARY], headers[header::VARY]);
        assert_eq!(held[header::CACHE_CONTROL], "no-store");
        assert_eq!(status, 304);
        assert!(body.is_empty());

        publish(&entries[1..]);
        let (status, changed, body) = get_words_raw(&app, basis(CID_A), Some(tag), false).await;
        assert_eq!(status, 200);
        assert_ne!(changed[header::ETAG], tag);
        assert!(!body.is_empty());
        assert_ne!(body, bytes);
    }

    #[tokio::test]
    async fn glow_words_wire_shape_etag_corrupt_table_and_bundle_unchanged() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());

        // Absent words dir -> 200 empty words with ETag + Cache-Control: no-store.
        let (status, headers, bytes) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(status, 200);
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        let empty_etag = headers[header::ETAG].to_str().unwrap().to_owned();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["v"], 1);
        assert_eq!(body["words"], json!([]));
        assert!(body.get("photos").is_none());

        // Conditional GET with matching strong/weak ETag -> 304 Not Modified.
        for tag in [empty_etag.as_str(), &format!("W/{empty_etag}"), "*"] {
            let (st, hdrs, b) = get_words_raw(&app, basis(CID_A), Some(tag), true).await;
            assert_eq!(st, 304);
            assert!(b.is_empty());
            assert_eq!(hdrs[header::CACHE_CONTROL], "no-store");
            assert_eq!(hdrs[header::ETAG].to_str().unwrap(), empty_etag);
        }

        // Golden fixture matches exact schema and WireWord field-order rev computation.
        #[derive(serde::Deserialize, serde::Serialize)]
        struct GoldenWireWord {
            word: String,
            kind: String,
            display: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            photo: Option<String>,
        }
        let golden = &cases()["typed_words"]["response"];
        let golden_words: Vec<GoldenWireWord> =
            serde_json::from_value(golden["words"].clone()).unwrap();
        let golden_words_bytes = serde_json::to_vec(&golden_words).unwrap();
        let expected_rev = format!("{:x}", sha2::Sha256::digest(&golden_words_bytes));
        assert_eq!(golden["rev"].as_str().unwrap(), expected_rev);

        // Corrupt typed.json / missing files table -> 503 journal_unavailable.
        let words_dir = dir.path().join("config/glow/words");
        std::fs::create_dir_all(&words_dir).unwrap();
        assert_eq!(get_words_raw(&app, basis(CID_A), None, false).await.0, 503);
        let too_many_entries: Vec<Value> = (0..257)
            .map(|i| json!({"word": format!("w{i:03}"), "display": format!("w{i:03}"), "kind": "theme"}))
            .collect();
        for bad in [
            "{bad json".to_owned(),
            json!({"v": 2, "entries": []}).to_string(),
            json!({"v": 1, "entries": too_many_entries}).to_string(),
            json!({"v": 1, "entries": [{"word": " A", "display": " A", "kind": "theme"}]}).to_string(),
            json!({"v": 1, "entries": [{"word": "maya", "display": "Maya", "kind": "person"}, {"word": "maya", "display": "Maya", "kind": "person"}]}).to_string(),
            json!({"v": 1, "entries": [{"word": "a\nb", "display": "a\nb", "kind": "theme"}]}).to_string(),
            json!({"v": 1, "entries": [{"word": "maya", "display": "Different", "kind": "person"}]}).to_string(),
            json!({"v": 1, "entries": [{"word": "🌙".repeat(25), "display": "🌙".repeat(25), "kind": "theme"}]}).to_string(),
            json!({"v": 1, "entries": [{"word": "maya", "display": "Maya", "kind": "bogus"}]}).to_string(),
            json!({"v": 1, "entries": [{"word": "maya", "display": "Maya", "kind": "person", "entity_id": ""}]}).to_string(),
            json!({"v": 1, "entries": [{"word": "santa fe", "display": "Santa Fe", "kind": "place", "entity_id": "p1"}]}).to_string(),
        ] {
            std::fs::write(words_dir.join("typed.json"), bad).unwrap();
            assert_eq!(
                get_words_raw(&app, basis(CID_A), None, false).await.0,
                503
            );
        }
        // Corrupt Day-0 ledger.json fallback cases -> 503 journal_unavailable.
        std::fs::remove_file(words_dir.join("typed.json")).unwrap();
        for bad_ledger in [
            "{bad ledger".to_owned(),
            json!({"version": 2, "entries": []}).to_string(),
            json!({"version": 1, "entries": [{"word": "maya", "kind": "person", "importance": "nan", "days_seen": 1}]}).to_string(),
            json!({"version": 1, "entries": [{"word": " Bad", "kind": "theme", "importance": 0.5, "days_seen": 1}]}).to_string(),
            json!({"version": 1, "entries": [{"word": "santa fe", "kind": "place", "importance": 0.5, "days_seen": 1, "entity_id": "p1"}]}).to_string(),
        ] {
            std::fs::write(words_dir.join("ledger.json"), bad_ledger).unwrap();
            assert_eq!(
                get_words_raw(&app, basis(CID_A), None, false).await.0,
                503
            );
        }
        std::fs::remove_file(words_dir.join("ledger.json")).unwrap();

        // Valid typed.json covering all 6 internal kinds + confirmed person photo.
        write_entity_record(
            dir.path(),
            "maya-lin",
            json!({"id": "maya-lin", "name": "Maya Lin", "type": "Person"}),
            true,
        );
        write_confirmed_face(dir.path(), "maya-lin", make_test_jpeg(200, 140, 7));
        std::fs::write(
            words_dir.join("current.json"),
            serde_json::to_vec(&json!(["maya", "santa fe", "cedar boat", "coffee", "rest", "walk"])).unwrap(),
        )
        .unwrap();
        std::fs::write(
            words_dir.join("typed.json"),
            serde_json::to_vec(&json!({
                "v": 1,
                "entries": [
                    {"word": "maya", "display": "Maya", "kind": "person", "entity_id": "maya-lin"},
                    {"word": "santa fe", "display": "Santa Fe", "kind": "place"},
                    {"word": "cedar boat", "display": "Cedar Boat", "kind": "project"},
                    {"word": "coffee", "display": "coffee", "kind": "moment"},
                    {"word": "rest", "display": "rest", "kind": "theme"},
                    {"word": "walk", "display": "walk", "kind": "health"}
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        let (st_ok, hdrs_ok, body_bytes) = get_words_raw(&app, basis(CID_A), None, true).await;
        assert_eq!(st_ok, 200);
        let parsed: Value = serde_json::from_slice(&body_bytes).unwrap();
        let top_keys: std::collections::BTreeSet<_> =
            parsed.as_object().unwrap().keys().cloned().collect();
        assert_eq!(
            top_keys,
            ["v", "rev", "words"].into_iter().map(str::to_owned).collect()
        );
        let words = parsed["words"].as_array().unwrap();
        assert_eq!(words.len(), 6);
        assert_eq!(words[0]["kind"], "person");
        assert_eq!(words[0]["display"], "Maya");
        assert!(words[0].get("entity_id").is_none());
        assert!(words[0].get("importance").is_none());
        let photo_bytes = STANDARD
            .decode(words[0]["photo"].as_str().unwrap())
            .unwrap();
        assert!((1..=8192).contains(&photo_bytes.len()));
        let decoded_img = image::load_from_memory(&photo_bytes).unwrap();
        assert_eq!((decoded_img.width(), decoded_img.height()), (96, 96));
        assert_eq!(words[1]["kind"], "place");
        assert_eq!(words[2]["kind"], "project");
        assert_eq!(words[3]["kind"], "thing");
        assert_eq!(words[4]["kind"], "thing");
        assert_eq!(words[5]["kind"], "thing");
        for w in &words[1..] {
            assert!(w.get("photo").is_none());
        }

        // Matching ETag returns 304; mismatched returns 200.
        let etag_ok = hdrs_ok[header::ETAG].to_str().unwrap().to_owned();
        assert_eq!(
            get_words_raw(&app, basis(CID_A), Some(&etag_ok), false).await.0,
            304
        );
        assert_eq!(
            get_words_raw(&app, basis(CID_A), Some("\"stale\""), false).await.0,
            200
        );

        // /bundle MUST remain byte-for-byte unchanged with exact keys {"v","stars","garden","words"}.
        let (bst, bjson) = send(&app, basis(CID_A), "bundle", "").await;
        assert_eq!(bst, 200);
        let bkeys: std::collections::BTreeSet<_> =
            bjson.as_object().unwrap().keys().cloned().collect();
        assert_eq!(
            bkeys,
            ["v", "stars", "garden", "words"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        );
    }

    #[tokio::test]
    async fn glow_words_live_privacy_day0_merges_budget_and_readonly_single_scan() {
        let dir = root();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"name":"Samantha Lee","preferred":"Sammy"}}"#,
        )
        .unwrap();
        let app = app(dir.path(), SpyNotifier::succeeding());

        // Day-0 fallback from legacy ledger.json (no typed.json, entity_id: None, display: None):
        // - Unique personal Maya -> upgraded display "Maya" + confirmed photo
        // - Sole work-only Alex -> stays lowercase with NO photo
        // - Owner preferred "sammy" -> dropped even without is_principal entity
        // - Hidden-by-name bare first name "elena" (only "Elena Vance" in hidden-names.json) -> dropped
        write_entity_record(
            dir.path(),
            "maya-lin",
            json!({"id": "maya-lin", "name": "Maya Lin", "type": "Person"}),
            true,
        );
        write_confirmed_face(dir.path(), "maya-lin", make_test_jpeg(160, 160, 11));
        write_entity_record(
            dir.path(),
            "alex-vc",
            json!({"id": "alex-vc", "name": "Alex Rivera", "type": "Person", "description": "Institutional investor at a venture capital firm."}),
            false,
        );
        write_confirmed_face(dir.path(), "alex-vc", make_test_jpeg(160, 160, 12));
        std::fs::create_dir_all(dir.path().join("facets/personal")).unwrap();
        std::fs::write(
            dir.path().join("facets/personal/hidden-names.json"),
            serde_json::to_vec(&json!({"names": [{"name": "Elena Vance", "hidden_at": "2026-12-10T00:00:00Z"}]})).unwrap(),
        )
        .unwrap();

        let words_dir = dir.path().join("config/glow/words");
        std::fs::create_dir_all(&words_dir).unwrap();
        std::fs::write(
            words_dir.join("ledger.json"),
            serde_json::to_vec(&json!({
                "version": 1,
                "last_tended_day": "20261210",
                "entries": [
                    {"word": "maya", "kind": "person", "importance": 0.9, "first_seen": "20261201", "last_seen": "20261210", "days_seen": 5},
                    {"word": "alex", "kind": "person", "importance": 0.8, "first_seen": "20261201", "last_seen": "20261210", "days_seen": 4},
                    {"word": "sammy", "kind": "person", "importance": 0.7, "first_seen": "20261201", "last_seen": "20261210", "days_seen": 3},
                    {"word": "elena", "kind": "person", "importance": 0.6, "first_seen": "20261201", "last_seen": "20261210", "days_seen": 2}
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        let (st, hdrs_day0, body_day0) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(st, 200);
        let parsed: Value = serde_json::from_slice(&body_day0).unwrap();
        let rows = parsed["words"].as_array().unwrap();
        assert_eq!(rows.len(), 2, "owner and hidden bare first names dropped: {rows:?}");
        assert_eq!(rows[0]["word"], "maya");
        assert_eq!(rows[0]["display"], "Maya");
        assert!(rows[0]["photo"].is_string());
        assert_eq!(rows[1]["word"], "alex");
        assert!(rows[1].get("photo").is_none(), "work-only person must never get photo");

        // Turn faces.enabled = false -> Maya stays as word, photo disappears, ETag changes.
        let etag_with_face = hdrs_day0[header::ETAG].to_str().unwrap().to_owned();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"name":"Samantha Lee","preferred":"Sammy"},"faces":{"enabled":false}}"#,
        )
        .unwrap();
        let (st_no_face, hdrs_no_face, body_no_face) =
            get_words_raw(&app, basis(CID_A), Some(&etag_with_face), false).await;
        assert_eq!(st_no_face, 200, "turning faces off must invalidate prior ETag");
        assert_ne!(hdrs_no_face[header::ETAG].to_str().unwrap(), etag_with_face);
        let parsed_nf: Value = serde_json::from_slice(&body_no_face).unwrap();
        assert!(parsed_nf["words"][0].get("photo").is_none());

        // Re-enable faces and test live hidden/work place, corrupt places.json, blocked project,
        // merged entity, deleted entity, and malformed entity.json fail-closed.
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"name":"Samantha Lee","preferred":"Sammy"},"faces":{"enabled":true}}"#,
        )
        .unwrap();
        write_entity_record(
            dir.path(),
            "survivor-nora",
            json!({"id": "survivor-nora", "name": "Nora Chen", "type": "Person"}),
            true,
        );
        write_confirmed_face(dir.path(), "survivor-nora", make_test_jpeg(160, 160, 21));
        std::fs::write(
            dir.path().join("entities/retired.json"),
            serde_json::to_vec(&json!({
                "version": 1,
                "ids": {
                    "old-nora": {"state": "merged", "dir": "old-nora", "successor": "survivor-nora", "at": "2026-12-10T00:00:00Z"},
                    "gone-person": {"state": "deleted", "dir": "gone-person", "at": "2026-12-10T00:00:00Z"}
                }
            }))
            .unwrap(),
        )
        .unwrap();
        write_entity_record(
            dir.path(),
            "blocked-proj",
            json!({"id": "blocked-proj", "name": "Blocked Craft", "type": "Project", "blocked": true}),
            false,
        );
        write_entity_record(
            dir.path(),
            "blocked-place",
            json!({"id": "blocked-place", "name": "Secret Spot", "type": "Place", "blocked": true}),
            false,
        );
        // Word-boundary cue check: "chiropractor" contains substring "actor" but is NOT a media cue.
        write_entity_record(
            dir.path(),
            "chiro-friend",
            json!({"id": "chiro-friend", "name": "Tessa Quinn", "type": "Person", "description": "Friendly chiropractor and neighbor."}),
            true,
        );
        write_confirmed_face(dir.path(), "chiro-friend", make_test_jpeg(160, 160, 31));
        std::fs::create_dir_all(dir.path().join("solstone/apps/map")).unwrap();
        std::fs::write(
            dir.path().join("solstone/apps/map/places.json"),
            serde_json::to_vec(&json!({
                "version": 1,
                "places": [{
                    "id": "p1",
                    "latitude": 35.68,
                    "longitude": -105.93,
                    "name": "Downtown Office, Suite 400",
                    "alias": "work",
                    "hidden": true
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        std::fs::write(
            words_dir.join("typed.json"),
            serde_json::to_vec(&json!({
                "v": 1,
                "entries": [
                    {"word": "nora", "display": "Nora", "kind": "person", "entity_id": "old-nora"},
                    {"word": "tessa", "display": "tessa", "kind": "person"},
                    {"word": "gone", "display": "Gone", "kind": "person", "entity_id": "gone-person"},
                    {"word": "blocked craft", "display": "Blocked Craft", "kind": "project"},
                    {"word": "secret spot", "display": "Secret Spot", "kind": "place"},
                    {"word": "downtown office", "display": "Downtown Office", "kind": "place"},
                    {"word": "santa fe", "display": "Santa Fe", "kind": "place"},
                    {"word": "coffee", "display": "coffee", "kind": "moment"}
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        let (st_live, _, body_live) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(st_live, 200);
        let live_words: Value = serde_json::from_slice(&body_live).unwrap();
        let live_names: Vec<&str> = live_words["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["word"].as_str().unwrap())
            .collect();
        assert_eq!(live_names, vec!["nora", "tessa", "santa fe", "coffee"]);
        assert!(
            live_words["words"][0]["photo"].is_string(),
            "merged entity must follow live_merge_successor_in to survivor photo"
        );
        assert_eq!(live_words["words"][1]["display"], "Tessa");
        assert!(
            live_words["words"][1]["photo"].is_string(),
            "chiropractor must not falsely trigger media cue 'actor'"
        );

        // Blocking the merge survivor immediately drops "nora".
        write_entity_record(
            dir.path(),
            "survivor-nora",
            json!({"id": "survivor-nora", "name": "Nora Chen", "type": "Person", "blocked": true}),
            true,
        );
        let (_, _, body_blocked) = get_words_raw(&app, basis(CID_A), None, false).await;
        let blocked_names: Vec<String> = serde_json::from_slice::<Value>(&body_blocked).unwrap()
            ["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["word"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(blocked_names, vec!["tessa", "santa fe", "coffee"]);

        // With places.json damaged, any word may be a hidden place.
        std::fs::write(dir.path().join("solstone/apps/map/places.json"), b"{ bad").unwrap();
        let (_, _, body_bad_places) = get_words_raw(&app, basis(CID_A), None, false).await;
        let bad_place_names: Vec<String> =
            serde_json::from_slice::<Value>(&body_bad_places).unwrap()["words"]
                .as_array()
                .unwrap()
                .iter()
                .map(|w| w["word"].as_str().unwrap().to_owned())
                .collect();
        assert_eq!(bad_place_names, [""; 0]);
    }

    /// The published word list with what the journal stored about its words.
    fn publish_words(root: &Path, current: Value, typed: Option<String>, ledger: Option<Value>) {
        let dir = root.join("config/glow/words");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("current.json"), current.to_string()).unwrap();
        for (name, contents) in [
            ("typed.json", typed),
            (
                "ledger.json",
                ledger.map(|entries| json!({"version": 1, "entries": entries}).to_string()),
            ),
        ] {
            match contents {
                Some(contents) => std::fs::write(dir.join(name), contents).unwrap(),
                None => {
                    let _ = std::fs::remove_file(dir.join(name));
                }
            }
        }
    }

    fn write_place(root: &Path, name: &str, hidden: bool) {
        let dir = root.join("solstone/apps/map");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("places.json"),
            json!({"version": 1, "places": [{
                "id": "p1", "latitude": 35.68, "longitude": -105.93, "name": name, "hidden": hidden
            }]})
            .to_string(),
        )
        .unwrap();
    }

    async fn bundle_words(app: &axum::Router) -> Vec<String> {
        let (status, body) = send(app, basis(CID_A), "bundle", "").await;
        assert_eq!(status, 200, "{body}");
        let keys: Vec<&str> = body.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys.len(), 4, "{keys:?}");
        serde_json::from_value(body["words"].clone()).unwrap()
    }

    async fn typed_words(app: &axum::Router) -> Vec<String> {
        let (status, _, body) = get_words_raw(app, basis(CID_A), None, false).await;
        assert_eq!(status, 200);
        serde_json::from_slice::<Value>(&body).unwrap()["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|word| word["word"].as_str().unwrap().to_owned())
            .collect()
    }

    #[tokio::test]
    async fn glow_bundle_leaves_out_what_the_owner_hid_after_it_was_written() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        for (id, name) in [("maya-lin", "Maya Lin"), ("omar-diaz", "Omar Diaz")] {
            write_entity_record(
                dir.path(),
                id,
                json!({"id": id, "name": name, "type": "Person"}),
                true,
            );
        }
        write_place(dir.path(), "Old Mill, Riverside", false);
        publish_words(
            dir.path(),
            json!(["maya", "old mill", "omar", "santa fe", "coffee"]),
            Some(
                json!({"v": 1, "entries": [
                    {"word": "maya", "display": "Maya", "kind": "person", "entity_id": "maya-lin"},
                    {"word": "old mill", "display": "Old Mill", "kind": "place"},
                    {"word": "omar", "display": "Omar", "kind": "person", "entity_id": "omar-diaz"},
                    {"word": "santa fe", "display": "Santa Fe", "kind": "place"},
                    {"word": "coffee", "display": "coffee", "kind": "moment"}
                ]})
                .to_string(),
            ),
            None,
        );
        let all = ["maya", "old mill", "omar", "santa fe", "coffee"];
        assert_eq!(bundle_words(&app).await, all);
        assert_eq!(typed_words(&app).await, all);

        write_place(dir.path(), "Old Mill, Riverside", true);
        let without_place = ["maya", "omar", "santa fe", "coffee"];
        assert_eq!(bundle_words(&app).await, without_place);
        assert_eq!(typed_words(&app).await, without_place);

        std::fs::write(
            dir.path().join("facets/personal/hidden-names.json"),
            json!({"names": [{"name": "Omar Diaz", "hidden_at": "2026-12-10T00:00:00Z"}]})
                .to_string(),
        )
        .unwrap();
        let without_hidden_person = ["maya", "santa fe", "coffee"];
        assert_eq!(bundle_words(&app).await, without_hidden_person);
        assert_eq!(typed_words(&app).await, without_hidden_person);

        write_entity_record(
            dir.path(),
            "maya-lin",
            json!({"id": "maya-lin", "name": "Maya Lin", "type": "Person", "blocked": true}),
            true,
        );
        let without_blocked_person = ["santa fe", "coffee"];
        assert_eq!(bundle_words(&app).await, without_blocked_person);
        assert_eq!(typed_words(&app).await, without_blocked_person);
    }

    #[tokio::test]
    async fn glow_bundle_keeps_someone_whose_id_only_reads_like_a_hidden_name() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        let person = |id: &str, name: &str, hidden: bool| {
            let person = json!({"id": id, "name": name, "type": "Person", "blocked": hidden});
            write_entity_record(dir.path(), id, person, true);
        };
        person("hung", "Hưng", false);
        person("bo_ren", "Bo Ren", false);
        std::fs::write(
            dir.path().join("facets/personal/hidden-names.json"),
            json!({"names": [{"name": "Hung", "hidden_at": "2026-12-10T00:00:00Z"}]}).to_string(),
        )
        .unwrap();
        let word = |word: &str, display: &str, id: &str| {
            json!({"word": word, "display": display, "kind": "person", "entity_id": id})
        };
        let entries = json!([
            word("hưng", "Hưng", "hung"),
            word("hung", "Hung", "hung_2"),
            word("bo", "Bo", "bo_ren")
        ]);
        publish_words(
            dir.path(),
            json!(["hưng", "hung", "bo"]),
            Some(json!({"v": 1, "entries": entries}).to_string()),
            None,
        );
        assert_eq!(bundle_words(&app).await, ["hưng", "bo"]);
        assert_eq!(typed_words(&app).await, ["hưng", "bo"]);

        // Hùng is hidden: Hung is shown once someone else has that name.
        std::fs::remove_file(dir.path().join("facets/personal/hidden-names.json")).unwrap();
        person("hung", "Hùng", true);
        assert_eq!(bundle_words(&app).await, ["bo"]);
        person("hung_2", "Hung", false);
        assert_eq!(bundle_words(&app).await, ["hung", "bo"]);
        assert_eq!(typed_words(&app).await, ["hung", "bo"]);
    }

    /// The bundle checks a word against everything stored about it, and by its
    /// name alone when nothing is.
    #[tokio::test]
    async fn glow_bundle_leaves_out_a_hidden_name_whatever_is_stored_beside_it() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        write_place(dir.path(), "Old Mill", true);
        write_entity_record(
            dir.path(),
            "maya-lin",
            json!({"id": "maya-lin", "name": "Maya Lin", "type": "Person"}),
            true,
        );
        let typed = |word: &str, kind: &str| {
            json!({"v": 1, "entries": [{"word": word, "display": word, "kind": kind}]}).to_string()
        };
        let ledger = |word: &str, kind: &str| {
            json!([{"word": word, "kind": kind, "importance": 0.5, "days_seen": 1}])
        };
        let current = json!(["old mill", "coffee"]);
        for (case, typed, ledger) in [
            ("nothing stored", None, None),
            ("an older typed list", Some(typed("coffee", "moment")), None),
            ("a damaged typed list", Some("{bad".to_owned()), None),
            (
                "a damaged typed list beside the ledger",
                Some("{bad".to_owned()),
                Some(ledger("old mill", "place")),
            ),
            (
                "a theme that became a place",
                Some(typed("old mill", "theme")),
                Some(ledger("old mill", "place")),
            ),
            (
                "a place that became a theme",
                Some(typed("old mill", "place")),
                Some(ledger("old mill", "theme")),
            ),
        ] {
            publish_words(dir.path(), current.clone(), typed, ledger);
            assert_eq!(bundle_words(&app).await, ["coffee"], "{case}");
        }

        // Only the ledger knows which person a word stood for.
        publish_words(
            dir.path(),
            json!(["maya", "gone", "coffee"]),
            Some("{bad".to_owned()),
            Some(json!([
                {"word": "maya", "kind": "person", "importance": 0.9, "days_seen": 1, "entity_id": "maya-lin"},
                {"word": "gone", "kind": "person", "importance": 0.8, "days_seen": 1, "entity_id": "gone-person"}
            ])),
        );
        assert_eq!(bundle_words(&app).await, ["maya", "coffee"]);
    }

    #[tokio::test]
    async fn glow_bundle_leaves_out_what_damaged_hiding_records_cannot_clear() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        write_entity_record(
            dir.path(),
            "maya-lin",
            json!({"id": "maya-lin", "name": "Maya Lin", "type": "Person"}),
            true,
        );
        publish_words(
            dir.path(),
            json!(["maya", "santa fe", "coffee", "harbor"]),
            Some(
                json!({"v": 1, "entries": [
                    {"word": "maya", "display": "Maya", "kind": "person", "entity_id": "maya-lin"},
                    {"word": "santa fe", "display": "Santa Fe", "kind": "place"},
                    {"word": "coffee", "display": "coffee", "kind": "moment"}
                ]})
                .to_string(),
            ),
            None,
        );
        assert_eq!(
            bundle_words(&app).await,
            ["maya", "santa fe", "coffee", "harbor"]
        );

        write_place(dir.path(), "Old Mill", true);
        let places = dir.path().join("solstone/apps/map/places.json");
        std::fs::write(&places, "{bad").unwrap();
        assert_eq!(bundle_words(&app).await, [""; 0]);
        std::fs::remove_file(&places).unwrap();

        // Any kind of word can have a hidden name in it, so nothing is shown while
        // one of these is damaged. The words are back once it is readable.
        for damaged in [
            "facets/personal/hidden-names.json",
            "facets/friends/facet.json",
            "entities/someone/entity.json",
            "config/journal.json",
        ] {
            let path = dir.path().join(damaged);
            let before = std::fs::read(&path).ok();
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "{bad").unwrap();
            assert_eq!(bundle_words(&app).await, [""; 0], "{damaged}");
            assert_eq!(typed_words(&app).await, [""; 0], "{damaged}");
            match before {
                Some(before) => std::fs::write(&path, before).unwrap(),
                None => std::fs::remove_file(&path).unwrap(),
            }
            assert_eq!(
                bundle_words(&app).await,
                ["maya", "santa fe", "coffee", "harbor"],
                "{damaged}"
            );
        }
    }

    #[tokio::test]
    async fn a_private_name_isnt_shown_as_any_kind_of_word() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            json!({"identity": {"name": "Samantha Lee"}}).to_string(),
        )
        .unwrap();
        for (id, name, blocked) in [
            ("bob-smith", "Bob Smith", true),
            ("austin-lee", "Austin Lee", true),
            ("bob-lee", "Bob Lee", false),
        ] {
            write_entity_record(
                dir.path(),
                id,
                json!({"id": id, "name": name, "type": "Person", "blocked": blocked}),
                true,
            );
        }
        write_place(dir.path(), "Old Mill", true);
        for kind in ["theme", "moment", "health", "project"] {
            let private = ["bob", "bob dinner", "old mill", "old mill picnic", "samantha"];
            let words = [&private[..], &["yard work", "austin powers"], &["coffee"]].concat();
            let entries: Vec<Value> = (words.iter())
                .map(|word| json!({"word": word, "display": word, "kind": kind}))
                .collect();
            publish_words(
                dir.path(),
                json!(words),
                Some(json!({"v": 1, "entries": entries}).to_string()),
                None,
            );
            assert_eq!(bundle_words(&app).await, ["yard work", "coffee"], "{kind}");
            assert_eq!(typed_words(&app).await, ["yard work", "coffee"], "{kind}");
        }

        // The city stays, and so does someone else with the first name.
        let entries = json!([
            {"word": "austin", "display": "Austin", "kind": "place"},
            {"word": "old mill", "display": "Old Mill", "kind": "place"},
            {"word": "bob", "display": "Bob", "kind": "person", "entity_id": "bob-lee"},
            {"word": "austin lee", "display": "Austin Lee", "kind": "person"}
        ]);
        publish_words(
            dir.path(),
            json!(["austin", "old mill", "bob", "austin lee"]),
            Some(json!({"v": 1, "entries": entries}).to_string()),
            None,
        );
        assert_eq!(typed_words(&app).await, ["austin", "bob"]);
        assert_eq!(bundle_words(&app).await, ["austin", "bob"]);
    }

    #[tokio::test]
    async fn glow_words_single_scan_readonly_no_write_and_256k_budget() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        let words_dir = dir.path().join("config/glow/words");
        std::fs::create_dir_all(&words_dir).unwrap();

        let mut entries = Vec::new();
        for i in 0..30u8 {
            let id = format!("person-{i:02}");
            // 48 UTF-16 code units of 3-byte BMP hiragana (144 UTF-8 bytes) so 256 words + 24
            // photos exceed 262,144 bytes and genuinely trigger the photo-budget truncation guard.
            let suffix = format!(
                "{}{}",
                char::from_u32(0x3042 + u32::from(i / 10)).unwrap(),
                char::from_u32(0x3042 + u32::from(i % 10)).unwrap()
            );
            let word = format!("{}{suffix}", "あ".repeat(46));
            write_entity_record(
                dir.path(),
                &id,
                json!({"id": id, "name": word, "type": "Person"}),
                true,
            );
            write_confirmed_face(dir.path(), &id, make_test_jpeg(192, 192, i.wrapping_add(1)));
            entries.push(json!({
                "word": word,
                "display": word,
                "kind": "person",
                "entity_id": id,
            }));
        }
        for i in 0..226usize {
            let suffix = format!(
                "{}{}{}",
                char::from_u32(0x3042 + (i / 100) as u32).unwrap(),
                char::from_u32(0x3042 + ((i / 10) % 10) as u32).unwrap(),
                char::from_u32(0x3042 + (i % 10) as u32).unwrap()
            );
            let label = format!("{}{suffix}", "い".repeat(45));
            entries.push(json!({
                "word": label,
                "display": label,
                "kind": "moment",
            }));
        }
        std::fs::write(
            words_dir.join("typed.json"),
            serde_json::to_vec(&json!({"v": 1, "entries": entries})).unwrap(),
        )
        .unwrap();

        // Make person-00 directory read-only on Unix to prove GET never writes photo.jpg.
        #[cfg(unix)]
        let ro_dir = {
            use std::os::unix::fs::PermissionsExt;
            let p = dir.path().join("entities/person-00");
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o555)).unwrap();
            p
        };

        // Call words::serve directly on this thread so thread-local ENTITIES_DIR_LISTINGS
        // measures the actual listing count (non-vacuous: must equal exactly 1).
        solstone_core_entity::test_instrumentation::reset_test_counters();
        let direct_resp = crate::glow::words::serve_for_test(dir.path(), None);
        let listings = solstone_core_entity::test_instrumentation::entities_dir_listing_count();
        assert_eq!(direct_resp.status().as_u16(), 200);
        assert_eq!(
            listings, 1,
            "expected exactly one entities/ directory listing, got {listings}"
        );

        let (st, _, body) = get_words_raw(&app, basis(CID_A), None, false).await;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&ro_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        assert_eq!(st, 200);
        assert!(
            body.len() <= 256 * 1024,
            "response exceeded 256 KiB cap: {}",
            body.len()
        );
        assert!(
            !dir.path().join("entities/person-00/photo.jpg").exists(),
            "GET /words must never materialize photo.jpg on disk"
        );
        let parsed: Value = serde_json::from_slice(&body).unwrap();
        let photos_count = parsed["words"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|w| w.get("photo").is_some())
            .count();
        assert!(
            photos_count > 0 && photos_count < 24,
            "256 KiB budget guard must truncate photos before 24; got photos={photos_count} body_len={}",
            body.len()
        );

        // Symlinked faces_state.json pointing outside journal must be refused (no photo leaked).
        #[cfg(unix)]
        {
            let outside = tempfile::NamedTempFile::new().unwrap();
            std::fs::write(
                outside.path(),
                std::fs::read(dir.path().join("entities/person-00/faces_state.json")).unwrap(),
            )
            .unwrap();
            let sym_state = dir.path().join("entities/person-01/faces_state.json");
            std::fs::remove_file(&sym_state).unwrap();
            std::os::unix::fs::symlink(outside.path(), &sym_state).unwrap();
            let (st_sym, _, body_sym) = get_words_raw(&app, basis(CID_A), None, false).await;
            assert_eq!(st_sym, 200);
            let parsed_sym: Value = serde_json::from_slice(&body_sym).unwrap();
            let person1_word = entries[1]["word"].as_str().unwrap();
            let p1 = parsed_sym["words"]
                .as_array()
                .unwrap()
                .iter()
                .find(|w| w["word"] == person1_word)
                .unwrap();
            assert!(
                p1.get("photo").is_none(),
                "symlinked faces_state.json must not serve photo"
            );
        }
    }

    #[tokio::test]
    async fn glow_words_corrupt_hidden_names_detached_hide_and_malformed_entity_zero_log() {
        let dir = root();
        let app = app(dir.path(), SpyNotifier::succeeding());
        let words_dir = dir.path().join("config/glow/words");
        std::fs::create_dir_all(&words_dir).unwrap();

        // Deleted-entity detached_by: "hide" link with no entity.json -> drops bare first name "marcus".
        let det_link = dir.path().join("facets/personal/entities/marcus-reed");
        std::fs::create_dir_all(&det_link).unwrap();
        std::fs::write(
            dir.path().join("facets/personal/facet.json"),
            r#"{"title":"Personal","muted":false}"#,
        )
        .unwrap();
        std::fs::write(
            det_link.join("entity.json"),
            serde_json::to_vec(&json!({
                "entity_id": "marcus-reed",
                "name": "Marcus Reed",
                "detached": true,
                "detached_by": "hide"
            }))
            .unwrap(),
        )
        .unwrap();

        // Mismatched folder vs written entity id with a nameless detached_by: "hide" link
        // must drop both the person word and its confirmed portrait JPEG.
        write_entity_record(
            dir.path(),
            "mismatched-elena-dir",
            json!({"id": "written-elena-id", "name": "Elena Park", "type": "Person"}),
            false,
        );
        write_confirmed_face(
            dir.path(),
            "mismatched-elena-dir",
            make_test_jpeg(160, 160, 17),
        );
        let elena_hide_link = dir.path().join("facets/personal/entities/written-elena-id");
        std::fs::create_dir_all(&elena_hide_link).unwrap();
        std::fs::write(
            elena_hide_link.join("entity.json"),
            serde_json::to_vec(&json!({
                "entity_id": "written-elena-id",
                "detached": true,
                "detached_by": "hide"
            }))
            .unwrap(),
        )
        .unwrap();

        write_entity_record(
            dir.path(),
            "maya-lin",
            json!({"id": "maya-lin", "name": "Maya Lin", "type": "Person"}),
            true,
        );
        std::fs::write(
            words_dir.join("typed.json"),
            serde_json::to_vec(&json!({
                "v": 1,
                "entries": [
                    {"word": "marcus", "display": "Marcus", "kind": "person"},
                    {"word": "elena", "display": "Elena", "kind": "person", "entity_id": "written-elena-id"},
                    {"word": "maya", "display": "Maya", "kind": "person", "entity_id": "maya-lin"},
                    {"word": "cedar boat", "display": "Cedar Boat", "kind": "project"},
                    {"word": "santa fe", "display": "Santa Fe", "kind": "place"},
                    {"word": "coffee", "display": "coffee", "kind": "moment"}
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        let (st0, _, body0) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(st0, 200);
        let names0: Vec<String> = serde_json::from_slice::<Value>(&body0).unwrap()["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["word"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names0, vec!["maya", "cedar boat", "santa fe", "coffee"]);

        // Corrupt hidden-names.json -> nothing is shown.
        std::fs::write(dir.path().join("facets/personal/hidden-names.json"), b"{ corrupt").unwrap();
        let (st1, _, body1) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(st1, 200);
        let names1: Vec<String> = serde_json::from_slice::<Value>(&body1).unwrap()["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["word"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names1, [""; 0]);
        std::fs::remove_file(dir.path().join("facets/personal/hidden-names.json")).unwrap();

        // Malformed entity.json -> nothing is shown, emitting zero slug/word logs.
        ACTIVITY_LOGGER_INIT.call_once(|| {
            let _ = log::set_logger(&ACTIVITY_LOGGER);
            log::set_max_level(log::LevelFilter::Warn);
        });
        let log_start = ACTIVITY_LOGGER.messages.lock().unwrap().len();
        log::warn!("control_glow_words_zero_log_denominator");
        let bad_dir = dir.path().join("entities/bad_slug_sentinel");
        std::fs::create_dir_all(&bad_dir).unwrap();
        std::fs::write(bad_dir.join("entity.json"), b"{ damaged").unwrap();
        let (st2, _, body2) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(st2, 200);
        let names2: Vec<String> = serde_json::from_slice::<Value>(&body2).unwrap()["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["word"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names2, [""; 0]);
        let captured = {
            let guard = ACTIVITY_LOGGER.messages.lock().unwrap();
            let start = log_start.min(guard.len());
            guard[start..].join("\n")
        };
        assert!(
            captured.contains("control_glow_words_zero_log_denominator"),
            "log capture denominator missing: {captured}"
        );
        for forbidden in ["bad_slug_sentinel", "maya", "cedar boat", "marcus"] {
            assert!(
                !captured.contains(forbidden),
                "GET /words leaked {forbidden:?} in logs: {captured}"
            );
        }
        std::fs::remove_dir_all(&bad_dir).unwrap();

        // Corrupt non-personal facet.json -> observe_declared_facet_inventory classifies it as
        // malformed, and nothing is shown.
        let corrupt_facet_dir = dir.path().join("facets/friends");
        std::fs::create_dir_all(&corrupt_facet_dir).unwrap();
        std::fs::write(corrupt_facet_dir.join("facet.json"), b"{ corrupt").unwrap();
        let (st3, _, body3) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(st3, 200);
        let names3: Vec<String> = serde_json::from_slice::<Value>(&body3).unwrap()["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["word"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names3, [""; 0]);
        std::fs::remove_dir_all(&corrupt_facet_dir).unwrap();

        // Negative portrait guard: eligible Person with `decision.photo: None`, a populated `last`
        // undo photo, AND a stale `entities/<folder>/photo.jpg` on disk must serve with NO photo.
        {
            use solstone_core_entity::faceprints::{
                ChosenPhoto, Decision, Encoder, Face, FaceKey, FacesState, Metadata, Source, STATE,
                Undo, WIDTH,
            };
            let mut embedding = vec![0.0_f32; WIDTH];
            embedding[0] = 1.0;
            let stale_jpeg = make_test_jpeg(160, 160, 42);
            let undo_state = FacesState {
                schema_version: 1,
                decision: Decision {
                    photo: None,
                    dismissed_at: None,
                    dismissed_looks: vec![],
                    rejections: vec![],
                },
                last: Some(Undo {
                    token: "undo-1".to_owned(),
                    decision: Decision {
                        photo: Some(ChosenPhoto {
                            face: Face {
                                embedding,
                                metadata: Metadata {
                                    schema_version: 1,
                                    key: FaceKey {
                                        day: "20261210".to_owned(),
                                        stream: "photos".to_owned(),
                                        stream_layout: "named".to_owned(),
                                        segment_key: "120000_1".to_owned(),
                                        source_name: "photos".to_owned(),
                                        frame_id: 1,
                                        face_idx: 0,
                                    },
                                    activities: std::collections::BTreeSet::new(),
                                    source: Source::Photo,
                                    label_text: None,
                                    quality: 0.9,
                                    det_score: 0.99,
                                    face_w: 120.0,
                                    category: "photo".to_owned(),
                                    crop: None,
                                    added_at: "2026-12-10T12:00:00Z".to_owned(),
                                    rejected: false,
                                },
                            },
                            encoder: Encoder {
                                id: "test-enc".to_owned(),
                                sha256: "b".repeat(64),
                                width: WIDTH,
                            },
                            chosen_at: "2026-12-10T12:05:00Z".to_owned(),
                            jpeg: stale_jpeg.clone(),
                        }),
                        dismissed_at: None,
                        dismissed_looks: vec![],
                        rejections: vec![],
                    },
                }),
            };
            let maya_dir = dir.path().join("entities/maya-lin");
            std::fs::write(
                maya_dir.join(STATE),
                serde_json::to_vec(&undo_state).unwrap(),
            )
            .unwrap();
            std::fs::write(maya_dir.join("photo.jpg"), &stale_jpeg).unwrap();
        }
        assert_eq!(
            solstone_core_entity::faceprints::read_confirmed_photo_in_dir(dir.path(), "maya-lin")
                .unwrap(),
            None
        );
        let (st4, _, body4) = get_words_raw(&app, basis(CID_A), None, false).await;
        assert_eq!(st4, 200);
        let parsed4: Value = serde_json::from_slice(&body4).unwrap();
        let maya_row = parsed4["words"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["word"] == "maya")
            .unwrap();
        assert!(
            maya_row.get("photo").is_none(),
            "decision.photo: None must omit photo even when undo last photo and stale photo.jpg exist"
        );
    }
}

#[cfg(feature = "glow-dev")]
#[cfg(test)]
mod opus {
    include!("glow_opus_tests.rs");
}
