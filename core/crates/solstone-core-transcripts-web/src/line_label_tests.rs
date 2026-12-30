// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use solstone_core_speaker_resolve::owner_line_labels::{
    LineSpeaker, OwnerLine, current_owner_line_entries, set_owner_line_labels,
};
use tower::ServiceExt;

use crate::Clock;

const DAY: &str = "20260510";
const KEY: &str = "120000_300";

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn segment_dir(root: &Path, stream: &str) -> PathBuf {
    root.join("chronicle").join(DAY).join(stream).join(KEY)
}

fn journal() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    for (id, principal) in [("owner", true), ("ada", false), ("bo", false)] {
        write(
            &root.path().join("entities").join(id).join("entity.json"),
            &json!({"id":id,"name":id,"type":"Person","is_principal":principal}).to_string(),
        );
    }
    drop(solstone_core_entity::hold_entity_trust_lock(root.path()).unwrap());
    for stream in ["mic", "phone"] {
        let rows = [
            json!({"raw":"audio.flac"}),
            json!({"start":"00:00:01","text":"hello","sentence_id":1}),
        ]
        .map(|row| row.to_string() + "\n")
        .concat();
        write(&segment_dir(root.path(), stream).join("audio.jsonl"), &rows);
    }
    for (facet, id, stream) in [
        ("work", "on_mic", "mic"),
        ("home", "also_on_mic", "mic"),
        ("home", "on_phone", "phone"),
    ] {
        if !root.path().join("facets").join(facet).exists() {
            solstone_core_facets::create_facet(root.path(), facet, facet, "", "", "", None)
                .unwrap();
        }
        let row = json!({"id":id,"activity":"meeting","stream":stream,"segments":[KEY]});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            facet,
            DAY,
            row.as_object().unwrap().clone(),
        )
        .unwrap();
    }
    root
}

async fn post(root: &Path, path: &str, owner: bool, body: Value) -> (StatusCode, Value) {
    let app = crate::router(root.to_path_buf(), Clock::system(), || {
        axum::response::Response::new(Body::empty())
    });
    let mut request = Request::builder()
        .method("POST")
        .uri(format!(
            "/app/transcripts/api/line-label/{DAY}/mic/{KEY}{path}"
        ))
        .header(header::CONTENT_TYPE, "application/json");
    if owner {
        request = request.header("x-solstone-actor", "owner");
    }
    let response = app
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn answer(root: &Path) -> Option<Option<String>> {
    current_owner_line_entries(&segment_dir(root, "mic"))
        .unwrap()
        .into_iter()
        .find(|entry| entry.key() == ("audio", 1))
        .map(|entry| entry.speaker)
}

fn asks(root: &Path) -> Vec<solstone_core_system::owner_ask::OwnerAsk> {
    solstone_core_system::owner_ask::read(root)
        .unwrap()
        .into_values()
        .collect()
}

#[tokio::test]
async fn the_owner_answers_a_line_and_its_streams_activities_are_asked_again() {
    let root = journal();
    let (status, body) = post(
        root.path(),
        "",
        true,
        json!({"source":"audio","sentence_id":1,"speaker":{"kind":"person","id":"ada"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, json!({"ok":true,"asked":true}));
    assert_eq!(answer(root.path()), Some(Some("ada".into())));
    let asks = asks(root.path());
    assert_eq!(asks.len(), 1);
    assert!(asks[0].thaw);
    let named = asks[0]
        .to_seed
        .iter()
        .map(|asked| asked.activity.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(named, BTreeSet::from(["also_on_mic", "on_mic"]));
}

#[tokio::test]
async fn back_to_the_journals_guess_removes_whatever_answer_the_line_has() {
    let root = journal();
    // An answer given from an activity.
    set_owner_line_labels(
        root.path(),
        &[OwnerLine {
            segment_dir: segment_dir(root.path(), "mic"),
            source: "audio".into(),
            sentence_id: 1,
        }],
        &LineSpeaker::Person("bo".into()),
    )
    .unwrap();
    let line = json!({"source":"audio","sentence_id":1});
    let (status, body) = post(root.path(), "/remove", true, line.clone()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["asked"], true);
    assert_eq!(answer(root.path()), None);
    // Nothing left to remove: nothing is written or asked.
    let (status, body) = post(root.path(), "/remove", true, line).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"ok":true,"asked":false}));
    assert_eq!(asks(root.path()).len(), 1);
}

#[tokio::test]
async fn refusals_change_nothing() {
    let root = journal();
    let owner_file =
        || fs::read(segment_dir(root.path(), "mic").join("talents/owner_line_labels.json")).ok();
    let ada = json!({"kind":"person","id":"ada"});
    for (path, owner, body, status, reason) in [
        (
            "",
            false,
            json!({"source":"audio","sentence_id":1,"speaker":ada}),
            StatusCode::FORBIDDEN,
            "owner_line_owner_only",
        ),
        (
            "/remove",
            false,
            json!({"source":"audio","sentence_id":1}),
            StatusCode::FORBIDDEN,
            "owner_line_owner_only",
        ),
        (
            "",
            true,
            json!({"sentence_id":1,"speaker":ada}),
            StatusCode::BAD_REQUEST,
            "owner_line_invalid",
        ),
        (
            "",
            true,
            json!({"source":"audio","sentence_id":1,"speaker":{"kind":"person"}}),
            StatusCode::BAD_REQUEST,
            "owner_line_speaker_invalid",
        ),
        (
            "",
            true,
            json!({"source":"audio","sentence_id":1,"speaker":{"kind":"person","id":"zed"}}),
            StatusCode::CONFLICT,
            "owner_line_person_unavailable",
        ),
        (
            "",
            true,
            json!({"source":"audio","sentence_id":7,"speaker":ada}),
            StatusCode::CONFLICT,
            "owner_line_not_found",
        ),
    ] {
        let (got, reply) = post(root.path(), path, owner, body.clone()).await;
        assert_eq!(got, status, "{body}");
        assert_eq!(reply["reason_code"], reason, "{body}");
        assert_eq!(owner_file(), None, "{body}");
        assert!(asks(root.path()).is_empty(), "{body}");
    }
}

#[tokio::test]
async fn answering_a_taught_line_takes_its_sample_back() {
    let root = journal();
    let mic = segment_dir(root.path(), "mic");
    write(
        &mic.join("talents/speaker_labels.json"),
        &json!({"labels":[
            {"sentence_id":1,"speaker":"bo","confidence":"high","method":"user_assigned"}
        ]})
        .to_string(),
    );
    // Two samples: one from this line, one from the same line of another stream.
    for stream in ["mic", "phone"] {
        solstone_core_entity::save_voiceprints_batch(
            root.path(),
            "bo",
            &[solstone_core_entity::VoiceprintItem {
                embedding: vec![1.0; 256],
                metadata: json!({"day":DAY,"stream":stream,"segment_key":KEY,"source":"audio","sentence_id":1}),
            }],
            &solstone_core_entity::unresolved_encoder(),
        )
        .unwrap();
    }
    let samples = |id: &str| {
        solstone_core_entity::try_load_entity_voiceprints_file(root.path(), id)
            .unwrap()
            .map_or_else(Vec::new, |archive| archive.metadata)
    };
    let line = json!({"source":"audio","sentence_id":1,"speaker":{"kind":"person","id":"ada"}});
    let (status, body) = post(root.path(), "", true, line).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(answer(root.path()), Some(Some("ada".into())));
    assert_eq!(samples("bo").len(), 1);
    assert!(samples("bo")[0].contains("phone"), "{:?}", samples("bo"));
    assert!(samples("ada").is_empty());

    // Taking the answer away brings back neither the name nor the sample.
    let line = json!({"source":"audio","sentence_id":1});
    let (status, body) = post(root.path(), "/remove", true, line).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let labels: Value =
        serde_json::from_slice(&fs::read(mic.join("talents/speaker_labels.json")).unwrap())
            .unwrap();
    assert_eq!(labels["labels"][0]["speaker"], Value::Null);
    assert_eq!(samples("bo").len(), 1);
}

#[tokio::test]
async fn a_repeated_answer_does_not_request_another_refresh() {
    let root = journal();
    for expected in [true, false] {
        let (status, body) = post(
            root.path(),
            "",
            true,
            json!({"source":"audio","sentence_id":1,"speaker":{"kind":"person","id":"ada"}}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["asked"], expected);
    }
    assert_eq!(asks(root.path()).len(), 1);
}

#[tokio::test]
async fn a_reviewed_answer_requests_a_refresh() {
    let root = journal();
    let row = json!({"sentence_id":1,"speaker":null,"candidate":"ada","method":"acoustic","confidence":"medium"});
    write(
        &segment_dir(root.path(), "mic").join("talents/speaker_labels.json"),
        &json!({"labels":[row]}).to_string(),
    );
    let line = json!({"start":"00:00:01","text":"hello","sentence_id":1});
    let fingerprint = solstone_core_speaker_id::owner_line_labels::LineFingerprint::of_record(
        line.as_object().unwrap(),
    );
    let revision = solstone_core_speaker_id::attribution::review_revision(
        row.as_object().unwrap(),
        "audio",
        &fingerprint,
    );
    let (status, body) = post(root.path(), "", true, json!({"source":"audio","sentence_id":1,"speaker":{"kind":"person","id":"ada"},"expected_candidate":"ada","expected_revision":revision})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(answer(root.path()), Some(Some("ada".into())));
    assert_eq!(body["asked"], true);
    assert_eq!(asks(root.path())[0].to_seed.len(), 2);
}
