// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What each page answers when a voice file can't be read. Three kinds of
//! damage look alike and get different answers: member names that can't be
//! trusted, a file that isn't a zip, and a member that won't unpack.

use std::fs;
use std::io::{Cursor, Write};
use std::path::PathBuf;

use axum::http::StatusCode;
use serde_json::{Value, json};
use solstone_core_convey_shell::router;
use solstone_core_npy::write_npy;
use solstone_core_speaker_resolve::owner_centroid::load_owner_centroid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::speakers_attribution_routes::{Journal, call, get, unit};
use super::speakers_retired_voice_model as marks;

const DAY: &str = "20260808";
const KEY: &str = "120000_1";
const UNTRUSTED: &str = "zip member name collision: éééééééé";
const WONT_UNPACK: &str = "zip archive unreadable: Invalid checksum";
const NOT_A_ZIP: &str = "zip archive unreadable: invalid Zip archive: Could not find EOCD";

type Members = Vec<(&'static str, Vec<u8>)>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Damage {
    None,
    Names,
    NotAZip,
    Member(&'static str),
    Missing(&'static str),
    WrongType(&'static str),
}

fn file(mut members: Members, damage: Damage) -> Vec<u8> {
    match damage {
        Damage::NotAZip => return b"not a zip".to_vec(),
        Damage::Missing(name) => members.retain(|member| member.0 != name),
        Damage::WrongType(name) => {
            let member = members.iter_mut().find(|member| member.0 == name).unwrap();
            member.1 = write_npy("<f8", "()", &[0; 8]);
        }
        // Two spellings of one name, once the second is patched below.
        Damage::Names => members.extend([("éééééééé", vec![1]), ("qqqqqqqq", vec![2])]),
        Damage::None | Damage::Member(_) => {}
    }
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (name, bytes) in &members {
        writer.start_file(*name, options).unwrap();
        writer.write_all(bytes).unwrap();
    }
    let mut bytes = writer.finish().unwrap().into_inner();
    if damage == Damage::Names {
        for at in 0..bytes.len() - 8 {
            if &bytes[at..at + 8] == b"qqqqqqqq" {
                bytes[at..at + 8].fill(0x82);
            }
        }
    }
    if let Damage::Member(name) = damage {
        let last = {
            let mut archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
            let member = archive.by_name(name).unwrap();
            member.data_start().unwrap() + member.compressed_size() - 1
        };
        bytes[usize::try_from(last).unwrap()] ^= 1;
    }
    bytes
}

fn floats(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn texts(shape: &str, rows: &[&str]) -> Vec<u8> {
    let width = rows.iter().map(|row| row.len()).max().unwrap();
    let payload = rows
        .iter()
        .flat_map(|row| format!("{row:\0<width$}").into_bytes())
        .flat_map(|byte| u32::from(byte).to_le_bytes())
        .collect::<Vec<_>>();
    write_npy(&format!("<U{width}"), shape, &payload)
}

/// Two lines of one recording.
fn recording(damage: Damage) -> Vec<u8> {
    let vectors = floats(&[unit(1.0, 0.0), unit(0.0, 1.0)].concat());
    file(
        vec![
            ("embeddings.npy", write_npy("<f4", "(2, 256)", &vectors)),
            (
                "statement_ids.npy",
                write_npy("<i4", "(2,)", &[1, 0, 0, 0, 2, 0, 0, 0]),
            ),
            (
                "durations_s.npy",
                write_npy("<f4", "(2,)", &floats(&[1.5, 2.25])),
            ),
            ("encoder.npy", texts("()", &["wespeaker-resnet34-256"])),
        ],
        damage,
    )
}

/// Two samples of a person, from two streams.
fn samples(damage: Damage) -> Vec<u8> {
    let vectors = floats(&[unit(1.0, 0.0), unit(1.0, 0.5)].concat());
    let row = |stream: &str| {
        json!({"day":DAY,"stream":stream,"segment_key":KEY,"source":"audio","sentence_id":1})
            .to_string()
    };
    file(
        vec![
            ("embeddings.npy", write_npy("<f4", "(2, 256)", &vectors)),
            ("metadata.npy", texts("(2,)", &[&row("main"), &row("desk")])),
        ],
        damage,
    )
}

fn saved_voice() -> Members {
    vec![
        (
            "centroid.npy",
            write_npy("<f4", "(256,)", &floats(&unit(1.0, 0.0))),
        ),
        (
            "cluster_size.npy",
            write_npy("<i4", "()", &40_i32.to_le_bytes()),
        ),
        ("threshold.npy", write_npy("<f4", "()", &floats(&[0.5]))),
        ("margin.npy", write_npy("<f4", "()", &floats(&[0.25]))),
        (
            "last_refreshed_at.npy",
            texts("()", &["2026-08-09T00:00:00Z"]),
        ),
        ("evidence_tier.npy", texts("()", &["strong"])),
    ]
}

/// Every file matching the voice refuses, apart from untrusted names.
const REFUSED_VOICES: [Damage; 5] = [
    Damage::NotAZip,
    Damage::Member("centroid.npy"),
    Damage::Member("margin.npy"),
    Damage::Missing("threshold.npy"),
    Damage::WrongType("margin.npy"),
];

fn journal() -> Journal {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("ada", false);
    journal.entity("quinn", false);
    journal
}

/// A recording of two lines whose voice file is damaged this way.
fn add_recording(journal: &Journal, key: &str, damage: Damage) {
    journal.segment_at(key, json!({"source":"audio","labels":[]}), unit(1.0, 0.0));
    let dir = journal.0.join("chronicle").join(DAY).join("main").join(key);
    fs::write(
        dir.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"text\":\"one\",\"sentence_id\":1}\n{\"start\":\"00:00:02\",\"text\":\"two\",\"sentence_id\":2}\n",
    )
    .unwrap();
    fs::write(dir.join("audio.npz"), recording(damage)).unwrap();
}

fn owner_voice_path(journal: &Journal) -> PathBuf {
    journal.0.join("entities/owner/owner_centroid.npz")
}

/// Save this as the owner's confirmed voice.
fn confirm_voice(journal: &Journal, bytes: Vec<u8>) {
    fs::write(owner_voice_path(journal), bytes).unwrap();
    fs::create_dir_all(journal.0.join("awareness")).unwrap();
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({"voiceprint":{"status":"confirmed"}}).to_string(),
    )
    .unwrap();
}

async fn page(journal: &Journal, path: &str) -> (StatusCode, Value) {
    get(router(journal.0.clone()), path).await
}

async fn shown(journal: &Journal, path: &str) -> Value {
    let (status, value) = page(journal, path).await;
    assert_eq!(status, StatusCode::OK, "{path}: {value}");
    value
}

async fn failed(journal: &Journal, path: &str, reason: &str, detail: &str) {
    let (status, value) = page(journal, path).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{path}: {value}");
    assert_eq!(value["reason_code"], reason, "{path}: {value}");
    assert_eq!(value["detail"], detail, "{path}: {value}");
}

#[tokio::test]
async fn the_transcript_page_warns_about_a_voice_file_it_cannot_read() {
    for (damage, warning) in [
        (Damage::None, None),
        (Damage::Names, Some(UNTRUSTED)),
        (Damage::NotAZip, Some(NOT_A_ZIP)),
        (Damage::Member("statement_ids.npy"), Some(WONT_UNPACK)),
        // The page unpacks the line ids alone.
        (Damage::Member("embeddings.npy"), None),
    ] {
        let journal = journal();
        add_recording(&journal, KEY, damage);
        let path = format!("/app/transcripts/api/segment/{DAY}/main/{KEY}?stream_layout=named");
        let mut value = shown(&journal, &path).await;
        for detail in value["warning_details"].as_array_mut().unwrap() {
            detail.as_object_mut().unwrap().remove("ts");
        }
        let expected = warning.map(|message| {
            json!({"type":"speaker_labels","file":format!("chronicle/{DAY}/main/{KEY}/audio.npz"),"message":message})
        });
        assert_eq!(
            value["warning_details"],
            json!(expected.into_iter().collect::<Vec<_>>()),
            "{damage:?}"
        );
        let lines = value["chunks"].as_array().unwrap();
        assert_eq!(lines.len(), 2, "{damage:?}");
        for line in lines {
            assert_eq!(line["has_embedding"], warning.is_none(), "{damage:?}");
        }
    }
}

#[tokio::test]
async fn the_review_pages_fail_only_on_untrusted_names_and_a_member_that_wont_unpack() {
    for (damage, error) in [
        (Damage::None, None),
        (Damage::NotAZip, None),
        (Damage::Names, Some(UNTRUSTED)),
        (Damage::Member("embeddings.npy"), Some(WONT_UNPACK)),
        (Damage::Member("statement_ids.npy"), Some(WONT_UNPACK)),
        (Damage::Member("durations_s.npy"), Some(WONT_UNPACK)),
    ] {
        let journal = journal();
        add_recording(&journal, KEY, damage);
        let review = format!("/app/speakers/api/review/{DAY}/main/{KEY}/audio?stream_layout=named");
        let terminal =
            format!("/app/speakers/api/review-cli/{DAY}/main/{KEY}/audio?stream_layout=named");
        if let Some(error) = error {
            failed(&journal, &review, "speaker_review_unavailable", error).await;
            failed(&journal, &terminal, "speaker_command_failed", error).await;
            continue;
        }
        let readable = damage == Damage::None;
        let durations = shown(&journal, &review).await["sentences"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line["duration_s"].clone())
            .collect::<Vec<_>>();
        let expected = if readable { vec![1.5, 2.25] } else { vec![] };
        assert_eq!(json!(durations), json!(expected), "{damage:?}");
        let lines = shown(&journal, &terminal).await;
        let lines = lines["sentences"].as_array().unwrap();
        assert_eq!(lines.len(), 2, "{damage:?}");
        for line in lines {
            assert_eq!(line["has_embedding"], readable, "{damage:?}");
        }
    }
}

#[tokio::test]
async fn owner_status_counts_the_vectors_each_header_gives_before_a_voice_is_confirmed() {
    let path = "/app/speakers/api/owner/status";
    let journal = journal();
    add_recording(&journal, "120000_1", Damage::None);
    add_recording(&journal, "120100_1", Damage::NotAZip);
    add_recording(&journal, "120200_1", Damage::Member("embeddings.npy"));
    let status = shown(&journal, path).await;
    assert_ne!(status["status"], "confirmed", "{status}");
    assert_eq!(status["segments_available"], 3, "{status}");
    assert_eq!(status["embeddings_available"], 4, "{status}");

    add_recording(&journal, "120300_1", Damage::Names);
    failed(&journal, path, "speaker_command_failed", UNTRUSTED).await;
}

#[tokio::test]
async fn one_persons_unreadable_samples_leave_the_other_known_people_listed() {
    let path = "/app/speakers/api/speakers/known";
    for (damage, listed) in [
        (Damage::None, vec!["ada", "quinn"]),
        (Damage::NotAZip, vec!["quinn"]),
        (Damage::Member("embeddings.npy"), vec!["quinn"]),
        (Damage::Member("metadata.npy"), vec!["quinn"]),
    ] {
        let journal = journal();
        fs::write(
            journal.0.join("entities/ada/voiceprints.npz"),
            samples(damage),
        )
        .unwrap();
        fs::write(
            journal.0.join("entities/quinn/voiceprints.npz"),
            samples(Damage::None),
        )
        .unwrap();
        let value = shown(&journal, path).await;
        let mut people = value["speakers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|person| person["entity_id"].as_str().unwrap())
            .collect::<Vec<_>>();
        people.sort_unstable();
        assert_eq!(people, listed, "{damage:?}");
    }
    let journal = journal();
    fs::write(
        journal.0.join("entities/ada/voiceprints.npz"),
        samples(Damage::Names),
    )
    .unwrap();
    failed(&journal, path, "speaker_command_failed", UNTRUSTED).await;
}

#[tokio::test]
async fn the_owners_panel_shows_a_saved_voice_whose_samples_cannot_be_read() {
    for (damage, streams) in [
        (Damage::None, json!(["desk", "main"])),
        (Damage::NotAZip, json!([])),
        (Damage::Member("embeddings.npy"), json!([])),
        (Damage::Member("metadata.npy"), json!([])),
    ] {
        let journal = journal();
        confirm_voice(&journal, file(saved_voice(), Damage::None));
        fs::write(
            journal.0.join("entities/owner/voiceprints.npz"),
            samples(damage),
        )
        .unwrap();
        let panel = shown(&journal, "/app/speakers/api/owner/status").await;
        assert_eq!(panel["status"], "confirmed", "{damage:?}: {panel}");
        let voice = &panel["centroid_metadata"];
        assert_eq!(voice["cluster_size"], 40, "{damage:?}: {panel}");
        assert_eq!(voice["streams"], streams, "{damage:?}: {panel}");
        assert_eq!(
            voice["intra_cosine_p25"].is_number(),
            damage == Damage::None,
            "{damage:?}: {panel}"
        );
    }
}

#[tokio::test]
async fn every_page_shows_a_saved_voice_matching_refuses_as_none_saved() {
    for damage in REFUSED_VOICES {
        let journal = journal();
        confirm_voice(&journal, file(saved_voice(), damage));
        assert!(
            !matches!(load_owner_centroid(&journal.0, "owner"), Ok(Some(_))),
            "{damage:?}"
        );

        let panel = shown(&journal, "/app/speakers/api/owner/status").await;
        assert_eq!(panel["status"], "confirmed", "{damage:?}: {panel}");
        let voice = &panel["centroid_metadata"];
        assert_eq!(voice["cluster_size"], 0, "{damage:?}: {panel}");
        assert_eq!(voice["streams"], json!([]), "{damage:?}: {panel}");
        assert_eq!(voice["threshold"], Value::Null, "{damage:?}: {panel}");

        let quality = shown(&journal, "/app/speakers/api/quality").await;
        let status = shown(&journal, "/app/speakers/api/status").await;
        for owner in [&quality["owner_voice"], &status["quality"]["owner_voice"]] {
            assert_eq!(owner["bootstrap_state"], "pre_bootstrap", "{damage:?}");
            assert_eq!(owner["centroid_saved"], false, "{damage:?}");
        }
        assert_eq!(
            status["owner"],
            json!({"status":"confirmed","centroid_saved":false}),
            "{damage:?}"
        );
    }

    let journal = journal();
    confirm_voice(&journal, file(saved_voice(), Damage::Names));
    for page in ["owner/status", "quality", "status"] {
        let path = format!("/app/speakers/api/{page}");
        failed(&journal, &path, "speaker_command_failed", UNTRUSTED).await;
    }
}

#[tokio::test]
async fn an_older_saved_voice_shows_the_standard_tier_and_the_time_it_has() {
    let mut dated = saved_voice();
    dated.retain(|member| member.0 != "evidence_tier.npy");
    let mut undated = dated.clone();
    undated.retain(|member| member.0 != "last_refreshed_at.npy");
    for member in &mut dated {
        if member.0 == "last_refreshed_at.npy" {
            member.0 = "version.npy";
        }
    }
    for (members, saved_at) in [(dated, "2026-08-09T00:00:00Z"), (undated, "")] {
        let journal = journal();
        confirm_voice(&journal, file(members, Damage::None));
        let panel = shown(&journal, "/app/speakers/api/owner/status").await;
        let quality = shown(&journal, "/app/speakers/api/quality").await;
        let status = shown(&journal, "/app/speakers/api/status").await;
        for (voice, time) in [
            (&panel["centroid_metadata"], "last_refreshed_at"),
            (&status["owner"]["centroid_metadata"], "last_refreshed_at"),
            (&quality["owner_voice"], "refreshed_at"),
            (&status["quality"]["owner_voice"], "refreshed_at"),
        ] {
            assert_eq!(voice["evidence_tier"], "standard", "{voice}");
            assert_eq!(voice[time], saved_at, "{voice}");
        }
    }
}

#[tokio::test]
async fn undo_removes_a_saved_voice_matching_refuses() {
    for damage in REFUSED_VOICES {
        let journal = journal();
        confirm_voice(&journal, file(saved_voice(), damage));
        let (status, undone) = call(
            router(journal.0.clone()),
            "/app/speakers/api/owner/undo",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{damage:?}: {undone}");
        assert!(!owner_voice_path(&journal).exists(), "{damage:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn enough_marks_write_over_a_saved_voice_matching_refuses() {
    const MARKED: &str = "20261130";
    for damage in [
        Damage::Member("margin.npy"),
        Damage::WrongType("margin.npy"),
    ] {
        let journal = journal();
        confirm_voice(&journal, file(saved_voice(), damage));
        let built = |journal: &Journal| {
            load_owner_centroid(&journal.0, "owner")
                .unwrap()
                .unwrap()
                .cluster_size
        };

        // The mark that reaches the count.
        marks::write_recording(&journal.0, MARKED, "owner", 30, marks::Model::Current);
        for sentence_id in 1..=30 {
            let answer = marks::mark(&journal.0, MARKED, sentence_id).await;
            let expected = if sentence_id < 30 { "too_few" } else { "built" };
            assert_eq!(answer["owner_bootstrap_outcome"], expected, "{answer}");
        }
        assert_eq!(built(&journal), 30, "{damage:?}");

        // The build, over the same marks.
        fs::write(owner_voice_path(&journal), file(saved_voice(), damage)).unwrap();
        let answer = marks::mark_through(
            &journal.0,
            "/app/speakers/api/owner/build-from-tags",
            json!({}),
        )
        .await;
        assert_eq!(answer["status"], "confirmed", "{damage:?}: {answer}");
        assert_eq!(built(&journal), 30, "{damage:?}");
    }
}
