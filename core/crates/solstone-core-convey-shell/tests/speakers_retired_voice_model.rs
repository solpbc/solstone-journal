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
pub(super) enum Model {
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

pub(super) fn write_recording(root: &Path, day: &str, speaker: &str, count: usize, model: Model) {
    write_recording_on(root, day, STREAM, SEGMENT, speaker, count, model);
}

fn write_recording_on(
    root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    speaker: &str,
    count: usize,
    model: Model,
) {
    let dir = root.join("chronicle").join(day).join(stream).join(segment);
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
            line(model, speaker, &format!("{day}-{stream}-{segment}-{sid}"))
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

/// Marks one line as the owner on the page, retrying while a background relabel
/// holds the journal.
pub(super) async fn mark(root: &Path, day: &str, sentence_id: usize) -> Value {
    mark_on(root, day, STREAM, SEGMENT, sentence_id).await
}

async fn mark_on(root: &Path, day: &str, stream: &str, segment: &str, sentence_id: usize) -> Value {
    mark_through(
        root,
        "/app/speakers/api/assign-attribution",
        json!({"day":day,"stream_layout":"named","stream":stream,"segment_key":segment,
               "source":SOURCE,"sentence_id":sentence_id,"speaker":"owner","teach_voice":true}),
    )
    .await
}

/// The same mark, from the terminal's `tag-owner`.
async fn tag(root: &Path, day: &str, sentence_id: usize) -> Value {
    mark_through(
        root,
        "/app/speakers/api/owner/tag-cli",
        json!({"day":day,"stream_layout":"named","stream":STREAM,"segment_key":SEGMENT,
               "source":SOURCE,"sentence_id":sentence_id}),
    )
    .await
}

pub(super) async fn mark_through(root: &Path, path: &str, body: Value) -> Value {
    let mut last = Value::Null;
    for _ in 0..400 {
        let (status, answer) = post(root, path, body.clone()).await;
        if status == 200 {
            return answer;
        }
        assert!(
            status == 409 || status == 503,
            "mark refused: {status} {answer}"
        );
        last = answer;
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
    let mut days = solstone_core_system::owner_ask::read(root)
        .unwrap()
        .into_values()
        .map(|ask| ask.day)
        .collect::<Vec<_>>();
    days.sort();
    assert_eq!(days, ["20260414", "20261130"]);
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mark_from_the_terminal_saves_the_voice_at_the_same_count_as_the_page() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    let day = "20261130";
    write_recording(root, day, "owner", 30, Model::Current);
    let voice = root.join("entities/owner/owner_centroid.npz");
    for sentence_id in 1..=29 {
        let answer = tag(root, day, sentence_id).await;
        assert_eq!(answer["owner_bootstrap_outcome"], "too_few", "{answer}");
        assert!(answer.get("owner_voice_relabel").is_none(), "{answer}");
    }
    assert!(!voice.exists(), "29 marks save no voice");
    let asks = || solstone_core_system::owner_ask::read(root).unwrap().len();
    assert_eq!(asks(), 0);

    let thirtieth = tag(root, day, 30).await;
    assert_eq!(thirtieth["status"], "assigned", "{thirtieth}");
    assert_eq!(thirtieth["owner_bootstrap_outcome"], "built", "{thirtieth}");
    assert!(
        thirtieth["owner_voice_relabel"]["state"].is_string(),
        "saving the voice starts updating past recordings: {thirtieth}"
    );
    assert!(voice.exists());

    // The journal has a saved voice now: a further mark leaves it alone. The
    // line is in a recording that arrived after the update of past ones.
    let mut status = Value::Null;
    for _ in 0..400 {
        status = get(root, "/app/speakers/api/owner/status").await;
        if status["relabel"]["state"] == "done" {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(status["relabel"]["state"], "done", "{status}");
    assert_eq!(asks(), 1);
    let saved = fs::read(&voice).unwrap();
    let later = "20261201";
    write_recording(root, later, "owner", 1, Model::Current);
    let next = tag(root, later, 1).await;
    assert_eq!(next["status"], "assigned", "{next}");
    assert_eq!(next["owner_bootstrap_outcome"], "already_built", "{next}");
    assert!(next.get("owner_voice_relabel").is_none(), "{next}");
    assert_eq!(asks(), 2);
    assert_eq!(fs::read(&voice).unwrap(), saved);

    // Each mark is in the recording's history and in the journal's action log,
    // and a repeat adds nothing to either.
    let history = |day: &str| {
        let segment = root.join("chronicle").join(day).join(STREAM).join(SEGMENT);
        solstone_core_speaker_id::corrections::read_corrections(&segment).unwrap()
    };
    let logged = |day: &str| {
        let mut lines = fs::read_dir(root.join("config/actions"))
            .unwrap()
            .flat_map(|entry| {
                let text = fs::read_to_string(entry.unwrap().path()).unwrap();
                text.lines()
                    .map(|line| serde_json::from_str::<Value>(line).unwrap())
                    .collect::<Vec<_>>()
            })
            .filter(|entry| {
                entry["action"] == "attribution_assign" && entry["params"]["day"] == day
            })
            .map(|entry| entry["params"]["sentence_id"].as_i64().unwrap())
            .collect::<Vec<_>>();
        lines.sort_unstable();
        lines
    };
    assert_eq!(history(day).len(), 30);
    assert_eq!(logged(day), (1..=30).collect::<Vec<_>>());
    assert_eq!(history(later).len(), 1);
    assert_eq!(logged(later), [1]);
    let again = tag(root, later, 1).await;
    assert_eq!(again["status"], "already_assigned", "{again}");
    assert_eq!(asks(), 2);
    assert_eq!(again["stream_layout"], "named", "{again}");
    assert_eq!(history(later).len(), 1);
    assert_eq!(logged(later), [1]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mark_from_the_terminal_stands_when_the_voice_is_refused() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    let mut last = Value::Null;
    for index in 1..=30 {
        let day = format!("202611{index:02}");
        write_recording(root, &day, &format!("voice-{index}"), 2, Model::Current);
        last = tag(root, &day, 1).await;
    }
    assert_eq!(last["status"], "assigned", "{last}");
    assert_eq!(last["owner_bootstrap_outcome"], "refused", "{last}");
    let asks = solstone_core_system::owner_ask::read(root).unwrap();
    assert_eq!(asks.len(), 1);
    assert_eq!(asks.values().next().unwrap().day, "20261130");
    assert!(!root.join("entities/owner/owner_centroid.npz").exists());
    let labels: Value = serde_json::from_slice(
        &fs::read(
            root.join("chronicle/20261130")
                .join(STREAM)
                .join(SEGMENT)
                .join("talents/speaker_labels.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let marked = labels["labels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["sentence_id"] == 1)
        .expect("the marked line");
    assert_eq!(marked["speaker"], "owner");
    assert_eq!(marked["method"], "user_assigned");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mark_from_the_terminal_waits_for_the_lock_and_writes_nothing_without_it() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    write_recording(root, "20261130", "owner", 1, Model::Current);
    let segment = root.join("chronicle/20261130").join(STREAM).join(SEGMENT);
    let before = crate::support::snapshot_files(&segment);
    let held = solstone_core_entity::hold_entity_trust_lock_raw_for_test(root)
        .expect("hold trust lock outside the route");
    let (status, refused) = post(
        root,
        "/app/speakers/api/owner/tag-cli",
        json!({"day":"20261130","stream_layout":"named","stream":STREAM,"segment_key":SEGMENT,
               "source":SOURCE,"sentence_id":1}),
    )
    .await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_labels_busy");
    assert_eq!(crate::support::snapshot_files(&segment), before);
    assert!(!root.join("entities/owner/voiceprints.npz").exists());
    drop(held);
    assert_eq!(tag(root, "20261130", 1).await["status"], "assigned");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn marks_at_the_same_minute_on_two_devices_all_build_the_owner_voice() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    for stream in ["mic", "phone"] {
        write_recording_on(
            root,
            "20261130",
            stream,
            SEGMENT,
            "owner",
            15,
            Model::Current,
        );
        for sentence_id in 1..=15 {
            mark_on(root, "20261130", stream, SEGMENT, sentence_id).await;
        }
    }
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
async fn marks_on_lines_with_no_voice_data_are_not_counted() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    for (day, count) in [("20261129", 3), ("20261130", 4)] {
        write_recording(root, day, "owner", count, Model::Current);
        for sentence_id in 1..=count {
            mark(root, day, sentence_id).await;
        }
    }
    let status = get(root, "/app/speakers/api/owner/status").await;
    assert_eq!(status["manual_tags_count"], 7, "{status}");
    fs::remove_file(
        root.join("chronicle/20261129")
            .join(STREAM)
            .join(SEGMENT)
            .join(format!("{SOURCE}.npz")),
    )
    .unwrap();
    let status = get(root, "/app/speakers/api/owner/status").await;
    assert_eq!(status["manual_tags_count"], 4, "{status}");
}

#[tokio::test]
async fn a_voice_file_that_cannot_be_read_counts_no_marks() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    write_recording(root, "20261130", "owner", 4, Model::Current);
    for sentence_id in 1..=4 {
        mark(root, "20261130", sentence_id).await;
    }
    let voice = root.join("entities/owner/voiceprints.npz");
    let sound = fs::read(&voice).unwrap();
    let count =
        async || get(root, "/app/speakers/api/owner/status").await["manual_tags_count"].clone();

    // Every member holds something else.
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for member in ["embeddings.npy", "metadata.npy"] {
        writer
            .start_file(member, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"damaged").unwrap();
    }
    fs::write(&voice, writer.finish().unwrap().into_inner()).unwrap();
    assert_eq!(count().await, 0);

    // A member's bytes no longer match their checksum.
    let mut archive = zip::ZipArchive::new(Cursor::new(sound.clone())).unwrap();
    let start = archive
        .by_name("embeddings.npy")
        .unwrap()
        .data_start()
        .unwrap();
    let mut damaged = sound.clone();
    damaged[usize::try_from(start).unwrap() + 200] ^= 0xff;
    fs::write(&voice, damaged).unwrap();
    assert_eq!(count().await, 0);

    fs::write(&voice, sound).unwrap();
    assert_eq!(count().await, 4);
}

/// The saved voice remembers which lines it was built from, so a redo over the
/// same lines changes nothing. A new order would read as new lines.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn redoing_the_voice_from_the_same_lines_changes_nothing() {
    let journal = Journal::new();
    let root = journal.0.as_path();
    for (day, stream, segment) in [
        ("20261130", "phone", "100000_300"),
        ("20261130", "mic", "110000_300"),
        ("20261129", "phone", "120000_300"),
    ] {
        write_recording_on(root, day, stream, segment, "owner", 10, Model::Current);
        for sentence_id in 1..=10 {
            mark_on(root, day, stream, segment, sentence_id).await;
        }
    }
    let mut built = Value::Null;
    for _ in 0..400 {
        built = post(root, "/app/speakers/api/owner/rebuild", json!({}))
            .await
            .1;
        if built["status"] == "rebuilt" {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(built["status"], "rebuilt", "{built}");
    assert_eq!(built["cluster_size"], 30, "{built}");
    let status = get(root, "/app/speakers/api/owner/status").await;
    assert_eq!(
        status["centroid_metadata"]["evidence_hash"],
        "c8d68716b8bb37c4028166203aa0884d19809e8aa9dab506669dfb93875e835e",
        "{status}"
    );
    let again = post(root, "/app/speakers/api/owner/rebuild", json!({}))
        .await
        .1;
    assert_eq!(again["status"], "unchanged", "{again}");
}
