// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Teaching the owner's voice by marking lines, when some marks sit on
//! recordings whose voice data came from the speaker model retired on
//! 2026-04-24 (files with no encoder member).

use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use serde_json::{Value, json};
use solstone_core_convey_shell::router;
use solstone_core_npy::write_npy;
use tower::ServiceExt;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);
const STREAM: &str = "mic";
const SOURCE: &str = "audio";
const SEGMENT: &str = "100000_300";
const WIDTH: usize = 256;

#[derive(Clone, Copy, PartialEq)]
enum Model {
    Retired,
    Current,
}

struct Journal(PathBuf);
impl Journal {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "solstone-retired-teach-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1}}"#,
        )
        .unwrap();
        for (id, name, principal) in [("owner", "Owner", true), ("pat", "Pat", false)] {
            let dir = root.join("entities").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("entity.json"),
                json!({"id":id,"name":name,"type":"Person","is_principal":principal}).to_string(),
            )
            .unwrap();
        }
        Self(root)
    }
}
impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn hash(text: &str) -> u64 {
    let mut seed = 1_469_598_103_934_665_603_u64;
    for byte in text.bytes() {
        seed = (seed ^ u64::from(byte)).wrapping_mul(1_099_511_628_211);
    }
    seed
}
fn dense(tag: &str) -> Vec<f32> {
    let mut seed = hash(tag);
    let values = (0..WIDTH)
        .map(|_| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((seed >> 40) as f32 / (1u64 << 24) as f32) - 0.5
        })
        .collect::<Vec<_>>();
    unit(values)
}
fn unit(values: Vec<f32>) -> Vec<f32> {
    let norm = values.iter().map(|value| value * value).sum::<f32>().sqrt();
    values.into_iter().map(|value| value / norm).collect()
}
/// A line's vector. Current model: signed, the same speaker close together.
/// Retired model: never negative, everyone close together.
fn line(model: Model, speaker: &str, salt: &str) -> Vec<f32> {
    let voice = dense(&format!("speaker-{speaker}"));
    let noise = dense(&format!("line-{salt}"));
    match model {
        Model::Current => unit(
            voice
                .iter()
                .zip(&noise)
                .map(|(voice, noise)| voice + 0.65 * noise)
                .collect(),
        ),
        Model::Retired => {
            let base = dense("retired-base")
                .into_iter()
                .map(f32::abs)
                .collect::<Vec<_>>();
            unit(
                base.iter()
                    .zip(&voice)
                    .zip(&noise)
                    .map(|((base, voice), noise)| (base + 0.7 * voice + 0.35 * noise).max(0.0))
                    .collect(),
            )
        }
    }
}

fn write_recording(root: &Path, day: &str, speaker: &str, count: usize, model: Model) {
    let dir = root.join("chronicle").join(day).join(STREAM).join(SEGMENT);
    fs::create_dir_all(dir.join("talents")).unwrap();
    let mut jsonl = String::from("{\"raw\":\"audio.flac\"}\n");
    let mut floats = Vec::new();
    for sid in 1..=count {
        let start = 5 * sid;
        jsonl.push_str(
            &json!({"start":format!("00:{:02}:{:02}", start / 60, start % 60),
                    "text":format!("line {sid}"),"sentence_id":sid,"speaker":0})
            .to_string(),
        );
        jsonl.push('\n');
        floats.extend(
            line(model, speaker, &format!("{day}-{sid}"))
                .into_iter()
                .flat_map(f32::to_le_bytes),
        );
    }
    fs::write(dir.join(format!("{SOURCE}.jsonl")), jsonl).unwrap();
    let ids = (1..=count)
        .flat_map(|id| i32::try_from(id).unwrap().to_le_bytes())
        .collect::<Vec<_>>();
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    writer.start_file("embeddings.npy", options).unwrap();
    writer
        .write_all(&write_npy("<f4", &format!("({count}, 256)"), &floats))
        .unwrap();
    writer.start_file("statement_ids.npy", options).unwrap();
    writer
        .write_all(&write_npy("<i4", &format!("({count},)"), &ids))
        .unwrap();
    if model == Model::Current {
        let durations = vec![4.0_f32; count]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>();
        writer.start_file("durations_s.npy", options).unwrap();
        writer
            .write_all(&write_npy("<f4", &format!("({count},)"), &durations))
            .unwrap();
        let name = "wespeaker-resnet34-256";
        let utf32 = name
            .chars()
            .flat_map(|c| u32::from(c).to_le_bytes())
            .collect::<Vec<_>>();
        writer.start_file("encoder.npy", options).unwrap();
        writer
            .write_all(&write_npy(&format!("<U{}", name.len()), "()", &utf32))
            .unwrap();
    }
    fs::write(
        dir.join(format!("{SOURCE}.npz")),
        writer.finish().unwrap().into_inner(),
    )
    .unwrap();
}

async fn post(root: &Path, path: &str, body: Value) -> (u16, Value) {
    let response = router(root.to_path_buf())
        .oneshot(
            Request::post(path)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn get(root: &Path, path: &str) -> Value {
    let response = router(root.to_path_buf())
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

/// Marks one line as the owner, retrying while a background relabel holds the
/// journal.
async fn mark(root: &Path, day: &str, sentence_id: usize) -> Value {
    let mut last = Value::Null;
    for _ in 0..400 {
        let (status, body) = post(
            root,
            "/app/speakers/api/assign-attribution",
            json!({"day":day,"stream_layout":"named","stream":STREAM,"segment_key":SEGMENT,
                   "source":SOURCE,"sentence_id":sentence_id,"speaker":"owner","teach_voice":true}),
        )
        .await;
        if status == 200 {
            return body;
        }
        assert!(
            status == 409 || status == 503,
            "mark refused: {status} {body}"
        );
        last = body;
        std::thread::sleep(Duration::from_millis(25));
    }
    panic!("mark never landed: {last}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn marks_on_retired_model_recordings_neither_count_nor_block_the_owner_voice() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    // Seven old-model lines marked as the owner (by ear, another person's).
    write_recording(root, "20260414", "pat", 7, Model::Retired);
    write_recording(root, "20261130", "owner", 30, Model::Current);
    for sentence_id in 1..=7 {
        mark(root, "20260414", sentence_id).await;
    }
    for sentence_id in 1..=29 {
        mark(root, "20261130", sentence_id).await;
    }
    let status = get(root, "/app/speakers/api/owner/status").await;
    assert_eq!(status["manual_tags_count"], 29, "{status}");
    assert_ne!(status["status"], "confirmed", "{status}");

    mark(root, "20261130", 30).await;
    let mut status = Value::Null;
    for _ in 0..400 {
        status = get(root, "/app/speakers/api/owner/status").await;
        if status["status"] == "confirmed" {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(status["status"], "confirmed", "{status}");
    assert_eq!(status["manual_tags_count"], 30, "{status}");
    assert_eq!(status["centroid_metadata"]["cluster_size"], 30, "{status}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn thirty_marks_build_the_voice_only_when_they_agree() {
    for (same_voice, last) in [(true, "built"), (false, "refused")] {
        let journal = Journal::new();
        let root = journal.0.as_path();
        for index in 1..=30 {
            let day = format!("202611{index:02}");
            let voice = if same_voice { 1 } else { index };
            // The second line gives the marked one a length.
            write_recording(root, &day, &format!("voice-{voice}"), 2, Model::Current);
            let answer = mark(root, &day, 1).await;
            let expected = if index < 30 { "too_few" } else { last };
            assert_eq!(
                answer["owner_bootstrap_outcome"], expected,
                "{index}: {answer}"
            );
            assert_eq!(
                answer["owner_bootstrap_guidance"].is_string(),
                expected == "refused",
                "{index}: {answer}"
            );
        }
    }
}
