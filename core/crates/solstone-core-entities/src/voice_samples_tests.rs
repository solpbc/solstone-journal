// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::json;
use solstone_core_entity::{
    EncoderIdentity, VoiceprintItem, load_entity_voiceprints_file, save_entity_identity,
    save_voiceprints_batch,
};

#[test]
fn sample_review_removes_only_the_selected_provenance_and_updates_the_archive_count() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    save_entity_identity(
        root,
        "person",
        &json!({"id":"person","name":"Person","type":"Person"}),
        None,
    )
    .unwrap();
    let encoder = EncoderIdentity {
        id: "test".into(),
        sha256: "a".repeat(64),
        width: 256,
    };
    let items: Vec<_> = (0..2).map(|id| VoiceprintItem {
        embedding: vec![1.; 256],
        metadata: json!({"day":"20261112", "stream":"mic", "stream_layout":"named", "segment_key":"120000_300", "source":"audio", "sentence_id":id, "added_at":"2026-11-16T12:00:00Z"}),
    }).collect();
    save_voiceprints_batch(root, "person", &items, &encoder).unwrap();
    let before = crate::voice_samples::list(root, "person", 0).unwrap();
    assert_eq!(before["total"], 2);
    assert_eq!(before["items"][0]["day"], "20261112");
    assert!(before["items"][0].get("embedding").is_none());
    let key = before["items"][0]["key"].as_str().unwrap();
    assert_eq!(
        crate::voice_samples::remove(root, "person".into(), key).unwrap()["removed"],
        1
    );
    assert_eq!(
        crate::voice_samples::remove(root, "person".into(), key).unwrap()["removed"],
        0
    );
    let remaining = crate::voice_samples::list(root, "person", 0).unwrap();
    assert_eq!(remaining["total"], 1);
    assert_eq!(remaining["items"][0]["sentence_id"], 0);
    assert_eq!(
        load_entity_voiceprints_file(root, "person").unwrap().rows,
        1
    );
    assert!(crate::voice_samples::remove(root, "person".into(), "invalid!").is_err());
}

/// An older row names no device for a recording that has one. Both rows are of
/// one line, so it is listed, counted and removed as one, the newest first.
#[test]
fn a_line_kept_twice_is_listed_once_and_removed_whole() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    save_entity_identity(
        root,
        "person",
        &json!({"id":"person","name":"Person","type":"Person"}),
        None,
    )
    .unwrap();
    let encoder = EncoderIdentity {
        id: "test".into(),
        sha256: "a".repeat(64),
        width: 256,
    };
    let recording = |place: &str, first: &str| {
        let dir = root.join("chronicle").join(place);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("audio.flac"), b"audio").unwrap();
        let line = |id: u8, text: &str| {
            json!({"sentence_id":id, "text":text, "timing":{"start":1.0, "end":2.0}}).to_string()
        };
        let lines = [
            json!({"created_at":1}).to_string(),
            line(1, first),
            line(2, "the same words"),
        ];
        std::fs::write(dir.join("audio.jsonl"), lines.join("\n") + "\n").unwrap();
    };
    recording("20250310/mic/090000_300", "what the microphone has");
    recording("20250310/090000_300", "something else");
    recording("20261112/mic/120000_300", "later");
    let sample = |day: &str, segment: &str, stream: Option<&str>, id: u8| {
        let mut metadata = json!({"day":day, "segment_key":segment, "source":"audio",
            "sentence_id":id, "added_at":"2026-11-16T12:00:00Z"});
        // As rows were written before they said where a recording is filed.
        if let Some(stream) = stream {
            metadata["stream"] = json!(stream);
            metadata["stream_layout"] = json!("named");
        }
        VoiceprintItem {
            embedding: vec![1.; 256],
            metadata,
        }
    };
    let samples = [
        sample("20250310", "090000_300", None, 1),
        sample("20250310", "090000_300", None, 2),
        sample("20261112", "120000_300", Some("mic"), 1),
        sample("20250310", "090000_300", Some("mic"), 1),
        sample("20250310", "090000_300", Some("mic"), 2),
    ];
    save_voiceprints_batch(root, "person", &samples, &encoder).unwrap();

    let listed = crate::voice_samples::list(root, "person", 0).unwrap();
    let rows: Vec<_> = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            (
                item["day"].as_str().unwrap(),
                item["stream"].as_str().unwrap(),
                item["sentence_id"].as_i64().unwrap(),
            )
        })
        .collect();
    // Sentence 1 reads differently in the two recordings, so it stays two lines.
    assert_eq!(rows[..2], [("20261112", "mic", 1), ("20250310", "mic", 2)]);
    assert_eq!(rows.len(), 4);
    assert!(
        rows[2..]
            .iter()
            .all(|row| row.0 == "20250310" && row.2 == 1)
    );
    assert_eq!(listed["total"], 4);
    assert_eq!(crate::voice_samples::count(root, "person"), 4);

    let key = listed["items"][1]["key"].as_str().unwrap();
    assert_eq!(
        crate::voice_samples::remove(root, "person".into(), key).unwrap()["removed"],
        2
    );
    assert_eq!(
        load_entity_voiceprints_file(root, "person").unwrap().rows,
        3
    );
    let key = listed["items"][2]["key"].as_str().unwrap();
    assert_eq!(
        crate::voice_samples::remove(root, "person".into(), key).unwrap()["removed"],
        1
    );
}
