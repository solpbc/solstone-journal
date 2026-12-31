// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    body::{Body, to_bytes},
    extract::Extension,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_entity::{ChosenEntity, faceprints as fp};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
use tower::ServiceExt;

fn write(root: &Path, relative: &str, bytes: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}
fn switch(root: &Path, enabled: bool) {
    write(
        root,
        "config/journal.json",
        json!({"faces":{"enabled":enabled}}).to_string().as_bytes(),
    );
}
fn seed(root: &Path) -> Vec<fp::Face> {
    write(
        root,
        "entities/person/entity.json",
        br#"{"id":"person","name":"Test Person","type":"Person"}"#,
    );
    switch(root, true);
    let faces: Vec<_> = (0..5)
        .map(|i| {
            let mut embedding = vec![0.; 128];
            embedding[0] = 0.8;
            embedding[i + 1] = 0.6;
            let key = fp::FaceKey {
                day: "20261101".into(),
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
            let path = fp::crop_path(root, &key, &crop).unwrap();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"synthetic jpeg").unwrap();
            fp::Face {
                embedding,
                metadata: fp::Metadata {
                    schema_version: 1,
                    key,
                    activities: BTreeSet::new(),
                    source: fp::Source::Anchored,
                    label_text: None,
                    quality: i as f32 / 10.,
                    det_score: 1.,
                    face_w: 100.,
                    category: "meeting".into(),
                    crop: Some(crop),
                    added_at: "now".into(),
                    rejected: false,
                },
            }
        })
        .collect();
    fp::reconcile(
        root,
        &json!(["work", "20261101", "meeting"]).to_string(),
        &fp::Encoder {
            id: "synthetic".into(),
            sha256: "0".repeat(64),
            width: 128,
        },
        &BTreeMap::from([("person".into(), faces.clone())]),
    )
    .unwrap();
    faces
}
async fn call(
    root: &Path,
    method: &str,
    uri: &str,
    body: Value,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::api_router(root).oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    (
        status,
        headers,
        to_bytes(response.into_body(), 100_000)
            .await
            .unwrap()
            .to_vec(),
    )
}
const BASE: &str = "/app/entities/api/journal/entity/person";

#[tokio::test]
async fn photos_routes_offer_only_public_metadata_and_images_and_owner_actions_undo() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let faces = seed(root);
    let (status, _, bytes) = call(root, "GET", &format!("{BASE}/faces"), Value::Null).await;
    assert_eq!(status, 200);
    let panel: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(panel["state"], "suggested");
    assert_eq!(panel["faces"].as_array().unwrap().len(), 5);
    assert!(!String::from_utf8(bytes).unwrap().contains("embedding"));
    let crop = panel["faces"][0]["crop_url"].as_str().unwrap();
    assert_eq!(
        call(root, "GET", crop, Value::Null).await.2,
        b"synthetic jpeg"
    );
    let (status, headers, _) = call(root, "GET", &format!("{BASE}/photo"), Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(headers["x-photo-state"], "suggested");
    assert_eq!(headers["cache-control"], "no-store");
    let key = json!({"key":faces[4].metadata.key});
    let (status, _, bytes) = call(root, "POST", &format!("{BASE}/faces/choose"), key.clone()).await;
    assert_eq!(status, 200);
    let action: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        call(root, "GET", &format!("{BASE}/photo"), Value::Null)
            .await
            .1["x-photo-state"],
        "confirmed"
    );
    assert_eq!(
        call(
            root,
            "POST",
            &format!("{BASE}/faces/undo"),
            json!({"token":action["token"]})
        )
        .await
        .0,
        200
    );
    assert_eq!(
        call(root, "GET", &format!("{BASE}/photo"), Value::Null)
            .await
            .1["x-photo-state"],
        "suggested"
    );
    for (verb, body) in [("reject", key), ("dismiss", json!({}))] {
        let (status, _, bytes) = call(root, "POST", &format!("{BASE}/faces/{verb}"), body).await;
        assert_eq!(status, 200);
        let action: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(action["token"].is_string());
        assert_eq!(
            call(
                root,
                "POST",
                &format!("{BASE}/faces/undo"),
                json!({"token":action["token"]})
            )
            .await
            .0,
            200
        );
    }
    assert_eq!(
        call(
            root,
            "POST",
            "/app/entities/api/journal/faces/clear",
            json!({})
        )
        .await
        .0,
        409
    );
    switch(root, false);
    let (status, _, bytes) = call(root, "GET", &format!("{BASE}/faces"), Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["state"],
        "none"
    );
    assert_eq!(call(root, "GET", crop, Value::Null).await.0, 404);
    assert_eq!(
        call(root, "GET", &format!("{BASE}/photo"), Value::Null)
            .await
            .0,
        404
    );
    for (verb, body) in [
        ("choose", json!({"key":faces[0].metadata.key})),
        ("reject", json!({"key":faces[0].metadata.key})),
        ("dismiss", json!({})),
        ("undo", json!({"token":"old"})),
    ] {
        assert_eq!(
            call(root, "POST", &format!("{BASE}/faces/{verb}"), body)
                .await
                .0,
            409
        );
    }
    assert_eq!(
        call(
            root,
            "POST",
            "/app/entities/api/journal/faces/clear",
            json!({})
        )
        .await
        .0,
        200
    );
    assert!(!root.join("entities/person/faceprints.npz").exists());
}

/// A crash can leave `photo.jpg` out of step with what the owner chose. The
/// photo and the merge preview go by the choice and change neither.
#[tokio::test]
async fn photos_reads_and_a_merge_preview_change_nothing_on_disk() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let faces = seed(root);
    write(
        root,
        "entities/other/entity.json",
        br#"{"id":"other","name":"Other Person","type":"Person"}"#,
    );
    let folder = |id: &str| root.join("entities").join(id);
    let on_disk = || {
        ["person", "other"].map(|id| {
            [fp::STATE, fp::PHOTO, "entity.json"].map(|name| fs::read(folder(id).join(name)).ok())
        })
    };
    for (chosen, leftover) in [(true, false), (true, true), (false, true)] {
        if chosen {
            fp::choose(root, "person", &faces[0].metadata.key).unwrap();
        } else {
            fp::dismiss(root, "person").unwrap();
        }
        // The other one has the same choice and the same copy.
        for name in [fp::STATE, fp::ARCHIVE] {
            fs::copy(folder("person").join(name), folder("other").join(name)).unwrap();
        }
        for id in ["person", "other"] {
            let copy = folder(id).join(fp::PHOTO);
            if leftover {
                fs::write(copy, b"stale").unwrap();
            } else if copy.exists() {
                fs::remove_file(copy).unwrap();
            }
        }
        let was = on_disk();
        let photo = call(root, "GET", &format!("{BASE}/photo"), Value::Null).await;
        if chosen {
            assert_eq!(
                (photo.0, photo.2),
                (StatusCode::OK, b"synthetic jpeg".to_vec())
            );
        } else {
            assert_eq!(photo.0, 404);
        }
        for folders in [
            json!({}),
            json!({"source_folder": "other", "target_folder": "person"}),
        ] {
            let mut body = json!({"source_slug": "other", "target_slug": "person"});
            body.as_object_mut()
                .unwrap()
                .extend(folders.as_object().unwrap().clone());
            let preview = call(root, "POST", "/app/entities/api/merge", body).await;
            assert_eq!(preview.0, 200);
            let preview: Value = serde_json::from_slice(&preview.2).unwrap();
            assert_eq!(preview["both_have_profile_pic"], chosen, "{preview}");
        }
        assert!(on_disk() == was, "chosen {chosen}, leftover {leftover}");
    }
}

#[tokio::test]
async fn photos_routes_distinguish_unknown_entity_key_stale_undo_and_busy_clear() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut faces = seed(root);
    for suffix in ["faces", "photo"] {
        assert_eq!(
            call(
                root,
                "GET",
                &format!("/app/entities/api/journal/entity/absent/{suffix}"),
                Value::Null
            )
            .await
            .0,
            404
        );
    }
    faces[0].metadata.key.frame_id = 999;
    for verb in ["choose", "reject"] {
        assert_eq!(
            call(
                root,
                "POST",
                &format!("{BASE}/faces/{verb}"),
                json!({"key":faces[0].metadata.key})
            )
            .await
            .0,
            404
        );
        assert_eq!(
            call(
                root,
                "POST",
                &format!("/app/entities/api/journal/entity/absent/faces/{verb}"),
                json!({"key":faces[0].metadata.key})
            )
            .await
            .0,
            404
        );
    }
    for verb in ["dismiss", "undo"] {
        assert_eq!(
            call(
                root,
                "POST",
                &format!("/app/entities/api/journal/entity/absent/faces/{verb}"),
                json!({"token":"old"})
            )
            .await
            .0,
            404
        );
    }
    assert_eq!(
        call(
            root,
            "POST",
            &format!("{BASE}/faces/undo"),
            json!({"token":"old"})
        )
        .await
        .0,
        409
    );
    assert_eq!(
        call(
            root,
            "GET",
            &format!(
                "{BASE}/faces/crop/{}",
                crate::photos::encode_key(&faces[0].metadata.key)
            ),
            Value::Null
        )
        .await
        .0,
        404
    );
    switch(root, false);
    let key = &faces[1].metadata.key;
    let segment = root
        .join("chronicle")
        .join(&key.day)
        .join(&key.stream)
        .join(&key.segment_key);
    fs::write(segment.join("screen.jsonl"), b"{}\n").unwrap();
    let held =
        solstone_core_segment::output_attempt::OutputClaims::discover(&segment, Default::default())
            .unwrap();
    let (status, _, bytes) = call(
        root,
        "POST",
        "/app/entities/api/journal/faces/clear",
        json!({}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["reason_code"],
        "faces_busy"
    );
    drop(held);
    assert_eq!(
        call(
            root,
            "POST",
            "/app/entities/api/journal/faces/clear",
            json!({})
        )
        .await
        .0,
        200
    );
}

#[tokio::test]
async fn choosing_a_face_whose_crop_is_gone_answers_not_found_so_the_page_refreshes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let faces = seed(root);
    let choose = |key: &fp::FaceKey| json!({"key": key});
    // The crop file was removed after the page read the panel.
    let gone = &faces[4].metadata;
    fs::remove_file(fp::crop_path(root, &gone.key, gone.crop.as_deref().unwrap()).unwrap())
        .unwrap();
    let (status, _, bytes) = call(
        root,
        "POST",
        &format!("{BASE}/faces/choose"),
        choose(&gone.key),
    )
    .await;
    assert_eq!(status, 404);
    let refusal: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(refusal["reason_code"], "face_not_found");
    // A face recorded without a crop is refused the same way.
    let mut bare = faces[3].clone();
    bare.metadata.key.frame_id = 99;
    bare.metadata.crop = None;
    fp::reconcile(
        root,
        &json!(["work", "20261101", "meeting"]).to_string(),
        &fp::Encoder {
            id: "synthetic".into(),
            sha256: "0".repeat(64),
            width: 128,
        },
        &BTreeMap::from([("person".into(), {
            let mut all = faces.clone();
            all.push(bare.clone());
            all
        })]),
    )
    .unwrap();
    let (status, _, bytes) = call(
        root,
        "POST",
        &format!("{BASE}/faces/choose"),
        choose(&bare.metadata.key),
    )
    .await;
    assert_eq!(status, 404);
    let refusal: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(refusal["reason_code"], "face_not_found");
    // Neither refusal chose anything.
    let (_, headers, _) = call(root, "GET", &format!("{BASE}/photo"), Value::Null).await;
    assert_eq!(headers["x-photo-state"], "suggested");
}

#[tokio::test]
async fn photos_routes_require_owner_access() {
    let temp = tempfile::tempdir().unwrap();
    seed(temp.path());
    let app = crate::api_router(temp.path()).layer(Extension(AccessBasis::PairingPeer {
        carrier: solstone_core_convey_http::identity::Carrier::Direct,
    }));
    let response = app
        .oneshot(
            Request::get(format!("{BASE}/faces"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_ne!(response.status(), 200);
}

#[tokio::test]
async fn photos_cross_rules_use_the_durable_id_for_every_read_surface() {
    for flags in [
        fp::panel::CrossEntity {
            contested: true,
            exclusivity_drop: false,
        },
        fp::panel::CrossEntity {
            contested: false,
            exclusivity_drop: true,
        },
    ] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let faces = seed(root);
        // The owner's page says the folder it showed too; derived rules use
        // the durable id.
        fs::rename(
            root.join("entities/person"),
            root.join("entities/person-folder"),
        )
        .unwrap();
        let page = ChosenEntity {
            id: "person",
            folder: Some("person-folder"),
        };
        for entity in ["person".into(), page] {
            assert_eq!(
                crate::photos::panel(root, entity).unwrap().state,
                crate::photos::State::Suggested
            );
        }
        let mut derived = fp::cross::Derived::default();
        derived.rules.entities.insert("person".into(), flags);
        write(
            root,
            &format!("entities/{}", fp::cross::FILE),
            &serde_json::to_vec(&derived).unwrap(),
        );
        for (entity, shown) in [("person".into(), ""), (page, "?folder=person-folder")] {
            let base = "/app/entities/api/journal/entity/person";
            let faces_url = format!("{base}/faces{shown}");
            let (status, _, bytes) = call(root, "GET", &faces_url, Value::Null).await;
            assert_eq!(status, 200);
            let panel: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(panel["state"], "none");
            assert_eq!(panel["faces"], json!([]));
            assert!(panel["default"].is_null());
            assert_eq!(
                call(root, "GET", &format!("{base}/photo{shown}"), Value::Null)
                    .await
                    .0,
                404
            );
            assert_eq!(
                call(
                    root,
                    "GET",
                    &format!(
                        "{base}/faces/crop/{}",
                        crate::photos::encode_key(&faces[0].metadata.key)
                    ),
                    Value::Null
                )
                .await
                .0,
                404
            );
            // Connected tools use this same context and retain the facet boundary.
            let photo = crate::photos::photo(root, entity, Some("work")).unwrap();
            assert_eq!(photo.state, crate::photos::State::None);
            assert!(photo.jpeg.is_none());
        }
    }
}

#[tokio::test]
async fn photos_panel_exposes_photo_match_enabled_by_default_and_omits_when_off() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let _faces = seed(root);

    let (status, _, bytes) = call(root, "GET", &format!("{BASE}/faces"), Value::Null).await;
    assert_eq!(status, 200);
    let default_panel: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(default_panel["photo_match_enabled"], json!(true));

    write(
        root,
        "config/journal.json",
        json!({"faces": {"enabled": true, "photo_match_enabled": false}})
            .to_string()
            .as_bytes(),
    );
    let (status, _, bytes) = call(root, "GET", &format!("{BASE}/faces"), Value::Null).await;
    assert_eq!(status, 200);
    let off_panel: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(off_panel.get("photo_match_enabled").is_none());

    write(
        root,
        "config/journal.json",
        json!({"faces": {"enabled": false, "photo_match_enabled": true}})
            .to_string()
            .as_bytes(),
    );
    let (status, _, bytes) = call(root, "GET", &format!("{BASE}/faces"), Value::Null).await;
    assert_eq!(status, 200);
    let faces_off_panel: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(faces_off_panel.get("photo_match_enabled").is_none());
}

#[cfg(feature = "glow-dev")]
#[tokio::test]
async fn erasing_face_data_counts_and_forgets_a_face_only_a_glow_taught() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir_all(root.join("entities")).unwrap();
    switch(root, true);
    let enc = fp::Encoder {
        id: "synthetic-glow".into(),
        sha256: "b".repeat(64),
        width: fp::WIDTH,
    };
    let frame = solstone_core_segment::glow::fixture_camera(root, "front", b"selfie-frame");
    let mut embedding = vec![0.0_f32; fp::WIDTH];
    embedding[0] = 1.0;
    fp::glow::record(
        root,
        &frame,
        true,
        enc.clone(),
        &[fp::photo_match::PhotoFaceCandidate {
            face_idx: 0,
            bbox: [10.0, 10.0, 80.0, 80.0],
            det_score: 0.96,
            sharpness: 300.0,
            quality: 0.9,
            embedding,
            crop_jpeg: None,
        }],
    )
    .unwrap();
    assert!(fp::glow::owner_faceprint_active(root, &enc));

    switch(root, false);
    for removed in [1, 0] {
        let (status, _, bytes) = call(
            root,
            "POST",
            "/app/entities/api/journal/faces/clear",
            json!({}),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["removed"],
            removed
        );
    }
    switch(root, true);
    assert!(!fp::glow::owner_faceprint_active(root, &enc));
    assert_eq!(fs::read(&frame).unwrap(), b"selfie-frame");
}

#[cfg(feature = "glow-dev")]
#[tokio::test]
async fn glow_unlocked_owner_lifecycle_and_removal_through_routes_and_facets() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    switch(root, true);

    // Seed principal (`owner`) and non-principal (`peer`) entities, plus a facet link for `owner`.
    write(
        root,
        "entities/owner/entity.json",
        br#"{"id":"owner","name":"Owner Person","type":"Person","is_principal":true}"#,
    );
    write(
        root,
        "entities/peer/entity.json",
        br#"{"id":"peer","name":"Peer Person","type":"Person","is_principal":false}"#,
    );
    write(
        root,
        "facets/work/facet.json",
        br#"{"id":"work","name":"Work","type":"work"}"#,
    );
    write(
        root,
        "facets/work/entities/owner/entity.json",
        br#"{"entity_id":"owner","role":"owner"}"#,
    );

    let enc = fp::Encoder {
        id: "synthetic-glow".into(),
        sha256: "b".repeat(64),
        width: fp::WIDTH,
    };
    let make_photo = |entity: &str, idx: usize, seg: &str, bytes: &[u8]| -> fp::Face {
        let mut embedding = vec![0.0_f32; fp::WIDTH];
        embedding[0] = 0.8;
        embedding[idx + 1] = 0.6;
        let key = fp::FaceKey {
            day: "20261110".into(),
            stream: "photos".into(),
            stream_layout: "named".into(),
            segment_key: seg.into(),
            source_name: "original.jpg".into(),
            frame_id: 0,
            face_idx: 0,
        };
        let crop = format!(
            "{}-crops/0-0-{entity}-{idx}.jpg",
            fp::accumulation::source_prefix("original.jpg")
        );
        let path = fp::crop_path(root, &key, &crop).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        fp::Face {
            embedding,
            metadata: fp::Metadata {
                schema_version: 1,
                key,
                activities: BTreeSet::from([json!(["work", "20261110", "photo-act"]).to_string()]),
                source: fp::Source::Photo,
                label_text: None,
                quality: 0.9 - (idx as f32 * 0.1),
                det_score: 0.98,
                face_w: 96.0,
                category: "photo".into(),
                crop: Some(crop),
                added_at: "2026-11-10T12:00:00Z".into(),
                rejected: false,
            },
        }
    };

    let owner_a = make_photo("owner", 0, "100000_0", b"owner-crop-a");
    let owner_b = make_photo("owner", 1, "110000_0", b"owner-crop-b");
    let peer_a = make_photo("peer", 2, "120000_0", b"peer-crop-a");
    let peer_b = make_photo("peer", 3, "130000_0", b"peer-crop-b");

    for (seg, ent, face) in [
        (
            "chronicle/20261110/photos/100000_0",
            "owner",
            owner_a.clone(),
        ),
        (
            "chronicle/20261110/photos/110000_0",
            "owner",
            owner_b.clone(),
        ),
        ("chronicle/20261110/photos/120000_0", "peer", peer_a.clone()),
        ("chronicle/20261110/photos/130000_0", "peer", peer_b.clone()),
    ] {
        fp::record_photo_faces(root, seg, &enc, &BTreeMap::from([(ent.into(), vec![face])]))
            .unwrap();
    }

    // Without Glow, both 0-meeting entities stay `none`.
    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner/faces",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["state"],
        "none"
    );

    // Publish a live Glow with a single-face front-camera `.gfaces` for `enc`.
    let glow_frame = solstone_core_segment::glow::fixture_camera(root, "front", b"selfie-frame");
    let mut selfie_emb = vec![0.0_f32; fp::WIDTH];
    selfie_emb[0] = 1.0;
    fp::glow::record(
        root,
        &glow_frame,
        true,
        enc.clone(),
        &[fp::photo_match::PhotoFaceCandidate {
            face_idx: 0,
            bbox: [10.0, 10.0, 80.0, 80.0],
            det_score: 0.96,
            sharpness: 300.0,
            quality: 0.9,
            embedding: selfie_emb,
            crop_jpeg: None,
        }],
    )
    .unwrap();

    // Principal journal detail & facet detail report `photo_state: "possible"`, `has_photo: false`.
    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    let owner_detail: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(owner_detail["entity"]["photo_state"], "possible");
    assert_eq!(owner_detail["entity"]["has_photo"], false);

    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/work/entity/owner",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    let facet_detail: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(facet_detail["entity"]["is_principal"], true);
    assert_eq!(facet_detail["entity"]["photo_state"], "possible");

    // Non-principal sibling in the same journal stays `none`.
    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/peer",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["entity"]["photo_state"],
        "none"
    );
    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/peer/faces",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["state"],
        "none"
    );

    // Principal `/faces` exposes both photo candidates with `default: null`; `/photo` and MCP read stay empty.
    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner/faces",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    let owner_panel: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(owner_panel["state"], "possible");
    assert!(owner_panel["default"].is_null());
    assert_eq!(owner_panel["faces"].as_array().unwrap().len(), 2);
    assert!(
        owner_panel["faces"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["source"] == "photo")
    );
    assert_eq!(
        call(
            root,
            "GET",
            "/app/entities/api/journal/entity/owner/photo",
            Value::Null
        )
        .await
        .0,
        404
    );
    let mcp_before = crate::photos::photo(root, "owner", Some("work")).unwrap();
    assert_eq!(mcp_before.state, crate::photos::State::Possible);
    assert!(mcp_before.jpeg.is_none());

    let crop_a_url = format!(
        "/app/entities/api/journal/entity/owner/faces/crop/{}",
        crate::photos::encode_key(&owner_a.metadata.key)
    );
    let crop_b_url = format!(
        "/app/entities/api/journal/entity/owner/faces/crop/{}",
        crate::photos::encode_key(&owner_b.metadata.key)
    );
    let (st, _, crop_bytes) = call(root, "GET", &crop_a_url, Value::Null).await;
    assert_eq!(st, 200);
    assert_eq!(crop_bytes, b"owner-crop-a");

    // Choose photo A -> Confirmed (`GET /photo` 200, `has_photo_in_dir == true`).
    let (st, _, choose_bytes) = call(
        root,
        "POST",
        "/app/entities/api/journal/entity/owner/faces/choose",
        json!({"key": owner_a.metadata.key}),
    )
    .await;
    assert_eq!(st, 200);
    let choose_token = serde_json::from_slice::<Value>(&choose_bytes).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let (st, headers, photo_bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner/photo",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(headers["x-photo-state"], "confirmed");
    assert_eq!(photo_bytes, b"owner-crop-a");
    assert!(crate::photos::has_photo_in_dir(root, "owner", true));

    // Removing the Glow while Confirmed keeps photo A at 200, drops unconfirmed photo B from `/faces` and crop route (404).
    let glow_dir = glow_frame.parent().unwrap().to_path_buf();
    let moved_glow = root.join("trashed-glow");
    fs::rename(&glow_dir, &moved_glow).unwrap();
    let (st, _, confirmed_after_glow) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner/photo",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(confirmed_after_glow, b"owner-crop-a");
    let (st, _, panel_after_glow_bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner/faces",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    let panel_after_glow: Value = serde_json::from_slice(&panel_after_glow_bytes).unwrap();
    assert_eq!(panel_after_glow["state"], "confirmed");
    assert!(panel_after_glow["faces"].as_array().unwrap().is_empty());
    assert_eq!(call(root, "GET", &crop_b_url, Value::Null).await.0, 404);

    // Restore Glow, undo `choose` -> returns to `possible` and removes `photo.jpg`.
    fs::rename(&moved_glow, &glow_dir).unwrap();
    assert_eq!(
        call(
            root,
            "POST",
            "/app/entities/api/journal/entity/owner/faces/undo",
            json!({"token": choose_token}),
        )
        .await
        .0,
        200
    );
    assert!(!crate::photos::has_photo_in_dir(root, "owner", true));
    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner/faces",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["state"],
        "possible"
    );

    // Removing Glow while unconfirmed immediately hides `/faces` (`state: "none"`) and returns 404 on crops.
    fs::rename(&glow_dir, &moved_glow).unwrap();
    let (st, _, bytes) = call(
        root,
        "GET",
        "/app/entities/api/journal/entity/owner/faces",
        Value::Null,
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["state"],
        "none"
    );
    assert_eq!(call(root, "GET", &crop_a_url, Value::Null).await.0, 404);
}
