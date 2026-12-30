// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Mutation-route coverage for native speaker attribution and owner screening.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration as StdDuration, SystemTime, UNIX_EPOCH};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_shell::router;
use solstone_core_npy::write_npy;
use solstone_core_time::utc_rfc3339;
use tower::ServiceExt;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::support::{PersonAdmissionMode, build_person_admission_journal, snapshot_files};
use solstone_core_speaker_resolve::OWNER_IDENTITY_INVALID_REASON;

static SEQUENCE: AtomicU64 = AtomicU64::new(0);
const DAY: &str = "20260808";
const STREAM: &str = "main";
const SEGMENT: &str = "120000_1";
const SOURCE: &str = "audio";

pub(super) struct Journal(pub(super) PathBuf);

impl Journal {
    pub(super) fn new() -> Self {
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "solstone-speakers-attribution-{}-{nanos}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("config")).expect("config");
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1}}"#,
        )
        .expect("config");
        Self(root)
    }

    pub(super) fn entity(&self, id: &str, principal: bool) {
        self.entity_value(
            id,
            json!({"id":id,"name":id,"type":"Person","is_principal":principal}),
        );
    }

    pub(super) fn entity_value(&self, id: &str, value: Value) {
        let directory = self.0.join("entities").join(id);
        fs::create_dir_all(&directory).expect("entity directory");
        fs::write(directory.join("entity.json"), value.to_string()).expect("entity");
    }

    fn segment(&self, labels: Value) {
        self.segment_at(SEGMENT, labels, unit(1.0, 0.0));
    }

    fn direct_segment(&self, labels: Value) {
        self.direct_segment_at(DAY, SEGMENT, labels);
    }

    fn direct_segment_at(&self, day: &str, segment_key: &str, labels: Value) {
        let directory = self.0.join("chronicle").join(day).join(segment_key);
        fs::create_dir_all(directory.join("talents")).expect("talents");
        fs::write(
            directory.join("audio.jsonl"),
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"text\":\"test\",\"sentence_id\":1}\n",
        )
        .expect("sentences");
        fs::write(
            directory.join("talents/speaker_labels.json"),
            labels.to_string(),
        )
        .expect("labels");
        write_embeddings(&directory.join("audio.npz"), &[unit(1.0, 0.0)]);
    }

    fn named_default_segment_at(&self, day: &str, segment_key: &str, labels: Value) {
        let directory = self
            .0
            .join("chronicle")
            .join(day)
            .join("_default")
            .join(segment_key);
        fs::create_dir_all(directory.join("talents")).expect("talents");
        fs::write(
            directory.join("audio.jsonl"),
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"text\":\"test\",\"sentence_id\":1}\n",
        )
        .expect("sentences");
        fs::write(
            directory.join("talents/speaker_labels.json"),
            labels.to_string(),
        )
        .expect("labels");
        write_embeddings(&directory.join("audio.npz"), &[unit(1.0, 0.0)]);
    }

    pub(super) fn segment_at(&self, segment_key: &str, labels: Value, embedding: Vec<f32>) {
        let directory = self
            .0
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(segment_key);
        fs::create_dir_all(directory.join("talents")).expect("talents");
        fs::write(
            directory.join("audio.jsonl"),
            "{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"text\":\"test\",\"sentence_id\":1}\n",
        )
        .expect("sentences");
        fs::write(
            directory.join("talents/speaker_labels.json"),
            labels.to_string(),
        )
        .expect("labels");
        write_embeddings(&directory.join("audio.npz"), &[embedding]);
    }

    pub(super) fn owner_centroid(&self) {
        solstone_core_speaker_resolve::owner_centroid::write_owner_centroid(
            &self.0,
            "owner",
            &solstone_core_speaker_resolve::owner_centroid::OwnerCentroidWriteInput {
                centroid: unit(1.0, 0.0),
                cluster_size: 5,
                timestamp: "2026-08-08T00:00:00Z".to_owned(),
                evidence_tier: "standard".to_owned(),
            },
        )
        .expect("owner centroid");
    }

    fn voiceprint_state(&self, voiceprint: Value) {
        fs::create_dir_all(self.0.join("awareness")).expect("awareness");
        fs::write(
            self.0.join("awareness/current.json"),
            json!({"voiceprint":voiceprint}).to_string(),
        )
        .expect("awareness state");
    }

    fn voiceprint(&self, entity_id: &str, embedding: Vec<f32>) {
        solstone_core_entity::save_voiceprints_batch(
            &self.0,
            entity_id,
            &[solstone_core_entity::VoiceprintItem {
                embedding,
                metadata: json!({"day":DAY,"stream":STREAM,"segment_key":"fixture","source":SOURCE,"sentence_id":1}),
            }],
            &solstone_core_entity::EncoderIdentity {
                id: "unresolved".to_owned(),
                sha256: "0".repeat(64),
                width: 256,
            },
        )
        .expect("voiceprint");
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) async fn call(app: axum::Router, path: &str, body: Value) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            Request::post(path)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let value = serde_json::from_slice(
        &to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .expect("json");
    (status, value)
}

pub(super) async fn get(app: axum::Router, path: &str) -> (StatusCode, Value) {
    let response = app
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let value = serde_json::from_slice(
        &to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .expect("json");
    (status, value)
}

fn request() -> Value {
    json!({"day":DAY,"stream_layout":"named","stream":STREAM,"segment_key":SEGMENT,"source":SOURCE,"sentence_id":1})
}

/// `body` naming the line as `speaker` and teaching that voice.
fn teaching(mut body: Value, speaker: &str) -> Value {
    body["speaker"] = json!(speaker);
    body["teach_voice"] = json!(true);
    body
}

/// `body` answering the suggestion in `row`, as the page sends it.
fn reviewing(mut body: Value, row: &Value) -> Value {
    use solstone_core_speaker_id::attribution::{candidate_speaker, review_revision};
    let line = json!({"start":"00:00:01","text":"test"});
    let fingerprint = solstone_core_speaker_id::owner_line_labels::LineFingerprint::of_record(
        line.as_object().expect("line"),
    );
    body["expected_candidate"] = json!(candidate_speaker(row).expect("a suggestion"));
    body["expected_revision"] = json!(review_revision(
        row.as_object().expect("row"),
        SOURCE,
        &fingerprint
    ));
    body
}

/// Who the first line of `segment` reads as, with the owner's answers applied.
fn who_spoke(segment: &Path) -> Option<String> {
    solstone_core_transcripts::load_who_spoke(segment, Some(SOURCE), None)
        .owner_set
        .get(&1)
        .and_then(|answer| answer.speaker.clone())
}

/// Save a found voice the way owner detection does: the candidate lock, then the write.
fn save_owner_candidate(
    root: &std::path::Path,
    candidate: &solstone_core_speaker_resolve::owner_candidate::OwnerCandidate,
) -> Result<(), solstone_core_speaker_resolve::owner_candidate::OwnerCandidateError> {
    let _lock = solstone_core_speaker_resolve::owner_candidate::hold_owner_candidate_lock(root)?;
    solstone_core_speaker_resolve::owner_candidate::write_owner_candidate_in_lock_checked(
        root,
        candidate,
        &|| Ok(()),
    )
}

#[tokio::test]
async fn speakers_status_and_quality_report_the_same_nonzero_observations() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("guest", false);
    journal.owner_centroid();
    let rows = [
        json!({"speaker":"guest","method":"acoustic","confidence":"high"}),
        json!({"candidate":"owner","method":"owner_centroid","confidence":"medium","owner_margin_declined":true}),
        json!({"candidate":"guest","method":"acoustic","confidence":"medium","acoustic_margin_declined":true}),
        json!({"speaker":null,"method":"acoustic","acoustic_margin_declined":true}),
    ];
    for (i, mut row) in rows.into_iter().enumerate() {
        row["sentence_id"] = json!(1);
        row["attribution_policy"] = json!(2);
        journal.segment_at(
            &format!("120{i}00_1"),
            json!({"source":"audio","labels":[row]}),
            unit(1.0, 0.0),
        );
    }
    let app = router(journal.0.clone());
    let (status, cli) = get(app.clone(), "/app/speakers/api/status").await;
    assert_eq!(status, StatusCode::OK);
    let (status, quality) = get(app, "/app/speakers/api/quality").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cli["quality"], quality);
    assert_eq!(
        quality["attribution_states"],
        json!({"matched":1,"maybe":2,"unknown":1})
    );
    assert_eq!(quality["owner_voice"]["evidence_count"], 5);
    assert_eq!(
        quality["demotions_by_class"]["owner_margin_declined"]["total_statements"],
        1
    );
    assert_eq!(
        quality["demotions_by_class"]["acoustic_margin_declined"]["total_statements"],
        2
    );
}

#[tokio::test]
async fn names_saved_before_the_policy_count_as_matched_on_status_and_quality() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("guest", false);
    journal.owner_centroid();
    let rows = [
        json!({"speaker":"guest","method":"acoustic","confidence":"high"}),
        json!({"speaker":"guest","method":"acoustic_cluster"}),
        json!({"speaker":"guest","method":"acoustic","confidence":"medium"}),
        json!({"speaker":"guest","method":"acoustic","confidence":"high","attribution_policy":99}),
    ];
    for (i, mut row) in rows.into_iter().enumerate() {
        row["sentence_id"] = json!(1);
        journal.segment_at(
            &format!("120{i}00_1"),
            json!({"source":"audio","labels":[row]}),
            unit(1.0, 0.0),
        );
    }
    let app = router(journal.0.clone());
    let (status, cli) = get(app.clone(), "/app/speakers/api/status").await;
    assert_eq!(status, StatusCode::OK);
    let (status, quality) = get(app, "/app/speakers/api/quality").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cli["quality"], quality);
    assert_eq!(
        quality["attribution_states"],
        json!({"matched":2,"maybe":1,"unknown":1})
    );
}

#[tokio::test]
async fn reviewing_a_candidate_changes_one_line_and_requests_a_refresh_without_training() {
    let journal = Journal::new();
    journal.entity("ada", false);
    journal.entity("bea", false);
    let row = json!({"sentence_id":1,"speaker":null,"candidate":"ada","method":"acoustic","confidence":"medium"});
    journal.segment(json!({"labels":[row]}));
    let dir = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT);
    let labels = dir.join("talents/speaker_labels.json");
    let before = fs::read(&labels).unwrap();
    let mut body = reviewing(request(), &row);
    let revision = body["expected_revision"].take();
    body["expected_revision"] = json!("stale");
    let endpoint = "/app/speakers/api/confirm-attribution";
    let (status, stale) = call(router(journal.0.clone()), endpoint, body.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(stale["error"], "that speaker suggestion is out of date.");
    body["expected_revision"] = json!(revision);
    let (status, response) = call(router(journal.0.clone()), endpoint, body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(fs::read(&labels).unwrap(), before);
    assert!(!dir.join("talents/speaker_corrections.json").exists());
    assert!(solstone_core_entity::load_entity_voiceprints_file(&journal.0, "ada").is_none());
    let (status, _) = call(router(journal.0.clone()), endpoint, body).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let who = solstone_core_transcripts::load_who_spoke(&dir, Some(SOURCE), None);
    assert_eq!(who.owner_set[&1].speaker.as_deref(), Some("ada"));
    assert_eq!(
        solstone_core_system::owner_ask::read(&journal.0)
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn speaker_post_routes_refuse_unsafe_source_components() {
    let journal = Journal::new();
    for source in [
        "",
        "..",
        "../outside",
        "..%2Foutside",
        "..%5Coutside",
        "/outside",
        r"..\outside",
        "C:outside",
        "a\0b",
        "a%00b",
    ] {
        for path in [
            "/app/speakers/api/assign-attribution",
            "/app/speakers/api/confirm-attribution",
            "/app/speakers/api/correct-attribution",
            "/app/speakers/api/owner/tag-cli",
            "/app/speakers/api/owner/classify",
        ] {
            let mut body = request();
            body["source"] = json!(source);
            if path.ends_with("assign-attribution") || path.ends_with("owner/tag-cli") {
                body["speaker"] = json!("owner");
            }
            if path.ends_with("correct-attribution") {
                body["new_speaker"] = json!("owner");
            }
            let (status, response) = call(router(journal.0.clone()), path, body).await;
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "{path} {source:?}: {response}"
            );
            assert_eq!(
                response["reason_code"], "invalid_request_value",
                "{path} {source:?}: {response}"
            );
        }
    }
}

pub(super) fn unit(first: f32, second: f32) -> Vec<f32> {
    let mut values = vec![0.0; 256];
    values[0] = first;
    values[1] = second;
    values
}

fn f32_bytes(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn i32_bytes(values: &[i32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn archive(members: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, bytes) in members {
        writer.start_file(name, options).expect("member");
        writer.write_all(&bytes).expect("member bytes");
    }
    writer.finish().expect("archive").into_inner()
}

fn write_embeddings(path: &Path, rows: &[Vec<f32>]) {
    let values = rows.iter().flatten().copied().collect::<Vec<_>>();
    let ids = (1..=rows.len()).map(|id| id as i32).collect::<Vec<_>>();
    fs::write(
        path,
        archive(vec![
            (
                "embeddings.npy",
                write_npy(
                    "<f4",
                    &format!("({}, 256)", rows.len()),
                    &f32_bytes(&values),
                ),
            ),
            (
                "statement_ids.npy",
                write_npy("<i4", &format!("({},)", ids.len()), &i32_bytes(&ids)),
            ),
            (
                "encoder.npy",
                solstone_core_npy::write_npy(
                    "<U22",
                    "()",
                    &"wespeaker-resnet34-256"
                        .chars()
                        .flat_map(|c| u32::from(c).to_le_bytes())
                        .collect::<Vec<_>>(),
                ),
            ),
        ]),
    )
    .expect("embeddings");
}

fn content_snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn collect(root: &Path, directory: &Path, snapshot: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(directory).expect("journal directory reads") {
            let entry = entry.expect("journal entry reads");
            let path = entry.path();
            if path.strip_prefix(root).expect("journal-relative path") == Path::new("health") {
                continue;
            }
            if path.is_dir() {
                collect(root, &path, snapshot);
            } else if path.is_file() {
                snapshot.insert(
                    path.strip_prefix(root)
                        .expect("journal-relative path")
                        .to_path_buf(),
                    fs::read(path).expect("journal file reads"),
                );
            }
        }
    }

    let mut snapshot = BTreeMap::new();
    collect(root, root, &mut snapshot);
    snapshot
}

fn set_labels(root: &Path, labels: Value) {
    fs::write(
        root.join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(SEGMENT)
            .join("talents/speaker_labels.json"),
        labels.to_string(),
    )
    .expect("labels write");
}

#[tokio::test]
async fn naming_a_voice_writes_the_person_into_every_unnamed_sentence_of_it() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("ryan", false);
    journal.owner_centroid();
    journal.segment_at("120000_1", json!({"labels":[]}), unit(0.0, 1.0));
    journal.segment_at("120500_1", json!({"labels":[]}), unit(0.0, 1.0));
    let source = |segment_key: &str| json!({"day":DAY,"stream_layout":"named","stream":STREAM,"segment_key":segment_key,"source":SOURCE,"cluster_label":1,"sentence_ids":[1]});
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    fs::write(
        journal.0.join("awareness/speaker_candidates.json"),
        json!({"next_id":4,"candidates":[
            {"cand_id":3,"centroid":unit(0.0, 1.0),"n_segments":2,"n_intervals":2,"total_duration_s":2.0,
             "source_segments":[source("120000_1"),source("120500_1")],"confirmed_entity":null,"status":"pending","merge_events":[]}
        ],"consolidation_summary":{"merge_count_total":0,"last_merge":null}})
        .to_string(),
    )
    .expect("pool");
    let tapped =
        json!({"day":DAY,"stream":STREAM,"segment_key":"120000_1","source":SOURCE,"sentence_id":1});
    let with = |extra: Value| {
        let mut body = tapped.clone();
        for (key, value) in extra.as_object().expect("object") {
            body[key] = value.clone();
        }
        body
    };
    let route = "/app/speakers/api/voice/identify";

    let (status, missing) = call(
        router(journal.0.clone()),
        route,
        json!({"voice_id":3,"entity_id":"ryan","request_id":"r0"}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{missing}");
    let (status, owner) = call(
        router(journal.0.clone()),
        route,
        with(json!({"voice_id":3,"entity_id":"owner","request_id":"r1"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{owner}");
    assert_eq!(owner["reason_code"], "speaker_voice_principal");
    let (status, unknown) = call(
        router(journal.0.clone()),
        route,
        with(json!({"voice_id":9,"entity_id":"ryan","request_id":"r2"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{unknown}");

    let (status, named) = call(
        router(journal.0.clone()),
        route,
        with(json!({"voice_id":3,"entity_id":"ryan","request_id":"r3"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{named}");
    assert_eq!(named["status"], "identified");
    assert_eq!(named["sentences_attributed"], 2);
    for segment_key in ["120000_1", "120500_1"] {
        let labels: Value = serde_json::from_slice(
            &fs::read(
                journal
                    .0
                    .join("chronicle")
                    .join(DAY)
                    .join(STREAM)
                    .join(segment_key)
                    .join("talents/speaker_labels.json"),
            )
            .expect("labels"),
        )
        .expect("labels json");
        assert_eq!(labels["labels"][0]["speaker"], "ryan", "{segment_key}");
        assert_eq!(
            labels["labels"][0]["method"], "user_identified",
            "{segment_key}"
        );
    }

    let (status, again) = call(
        router(journal.0.clone()),
        route,
        with(json!({"voice_id":3,"entity_id":"ryan","request_id":"r4"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["status"], "nothing_to_name");
}

#[tokio::test]
async fn first_owner_assignment_creates_labels_from_real_sentence() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.segment(json!({"labels":[]}));
    let segment = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT);
    fs::remove_dir_all(segment.join("talents")).expect("fresh transcript has no labels");
    let assign = teaching(request(), "owner");
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        assign.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "assigned");
    let labels: Value = serde_json::from_slice(
        &fs::read(segment.join("talents/speaker_labels.json")).expect("labels"),
    )
    .expect("valid labels");
    assert_eq!(labels["labels"][0]["speaker"], "owner");
    assert_eq!(labels["labels"][0]["method"], "user_assigned");
    let corrections = solstone_core_speaker_id::corrections::read_corrections(&segment).unwrap();
    assert_eq!(corrections.len(), 1);
    assert_eq!(corrections[0]["sentence_id"], 1);
    assert_eq!(corrections[0]["corrected_speaker"], "owner");
    let voiceprints =
        solstone_core_entity::load_entity_voiceprints_file(&journal.0, "owner").unwrap();
    assert_eq!(voiceprints.rows, 1);
    assert_eq!(voiceprints.embeddings, unit(1.0, 0.0));
    assert!(has_voiceprint_metadata(
        &journal.0, "owner", DAY, STREAM, SEGMENT, "named"
    ));
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        assign,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "already_assigned");
}

#[tokio::test]
async fn first_assignment_refuses_damaged_labels_without_training() {
    for bytes in ["{", "[]", "{\"labels\":{}}", "{\"labels\":[false]}"] {
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.segment(json!({"labels":[]}));
        let path = journal
            .0
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(SEGMENT)
            .join("talents/speaker_labels.json");
        fs::write(&path, bytes).expect("damaged fixture");
        let before = content_snapshot(&journal.0);
        let assign = teaching(request(), "owner");
        let (status, body) = call(
            router(journal.0.clone()),
            "/app/speakers/api/assign-attribution",
            assign,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{bytes}: {body}");
        assert_eq!(body["reason_code"], "speaker_review_unavailable");
        assert_eq!(content_snapshot(&journal.0), before, "{bytes}");
    }
}

#[tokio::test]
async fn first_assignment_keeps_entity_sentence_embedding_and_contamination_gates() {
    for case in ["entity", "sentence", "embedding", "contamination"] {
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.entity("guest", false);
        journal.segment(json!({"labels":[]}));
        let segment = journal
            .0
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(SEGMENT);
        fs::remove_dir_all(segment.join("talents")).unwrap();
        let mut assign = teaching(request(), "owner");
        let expected = match case {
            "entity" => {
                assign["speaker"] = json!("missing");
                StatusCode::NOT_FOUND
            }
            "sentence" => {
                assign["sentence_id"] = json!(2);
                StatusCode::NOT_FOUND
            }
            "embedding" => {
                fs::remove_file(segment.join("audio.npz")).unwrap();
                StatusCode::NOT_FOUND
            }
            "contamination" => {
                assign["speaker"] = json!("guest");
                StatusCode::CONFLICT
            }
            _ => unreachable!(),
        };
        let before = content_snapshot(&journal.0);
        let (status, body) = call(
            router(journal.0.clone()),
            "/app/speakers/api/assign-attribution",
            assign,
        )
        .await;
        assert_eq!(status, expected, "{case}: {body}");
        let reason = match case {
            "entity" => "speaker_not_found",
            "sentence" | "embedding" => "speaker_sentence_missing",
            "contamination" => "speaker_owner_centroid_required",
            _ => unreachable!(),
        };
        assert_eq!(body["reason_code"], reason, "{case}: {body}");
        assert_eq!(content_snapshot(&journal.0), before, "{case}");
    }
}

#[tokio::test]
async fn teaching_a_line_of_the_other_audio_source_changes_nothing() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.segment(json!({"source":SOURCE,"labels":[{"sentence_id":1}]}));
    let directory = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT);
    for extension in ["jsonl", "npz"] {
        fs::copy(
            directory.join(format!("{SOURCE}.{extension}")),
            directory.join(format!("sys_audio.{extension}")),
        )
        .expect("second source");
    }
    let before = content_snapshot(&journal.0);
    let mut other = teaching(request(), "owner");
    other["source"] = json!("sys_audio");
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        other,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["reason_code"], "owner_line_wrong_source", "{body}");
    assert_eq!(content_snapshot(&journal.0), before);
}

#[tokio::test]
async fn teaching_beside_labels_from_an_older_transcript_changes_nothing() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.segment(
        json!({"source":SOURCE,"source_sha256":"0".repeat(64),"labels":[{"sentence_id":1}]}),
    );
    let before = content_snapshot(&journal.0);
    let line = teaching(request(), "owner");
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        line,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["reason_code"], "speaker_review_unavailable", "{body}");
    assert_eq!(content_snapshot(&journal.0), before);
}

#[tokio::test]
async fn owner_target_successfully_exercises_all_four_routes() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("other", false);

    journal.segment(json!({"labels":[{"sentence_id":1}]}));
    let assign = teaching(request(), "owner");
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        assign,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "assigned");
    assert_eq!(body["owner_bootstrap_outcome"], "too_few");

    let row = json!({"sentence_id":1,"speaker":"owner","confidence":"medium","method":"acoustic"});
    journal.segment(json!({"labels":[row]}));
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/confirm-attribution",
        reviewing(request(), &row),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "confirmed");

    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("other", false);
    let row = json!({"sentence_id":1,"speaker":"other","confidence":"medium","method":"acoustic"});
    journal.segment(json!({"labels":[row]}));
    let mut correct = reviewing(request(), &row);
    correct["new_speaker"] = json!("owner");
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/correct-attribution",
        correct,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "corrected");

    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/propagate-correction",
        json!({"old_speaker":"other","new_speaker":"owner","commit":false}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "preview");
}

#[tokio::test]
async fn owner_write_routes_cover_ready_detect_build_rebuild_confirm_reject_and_classify() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.segment(json!({"labels":[{"sentence_id":1}]}));

    let (status, ready) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/ready",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ready}");
    assert_eq!(ready["reason"], "no_candidate");

    let (status, detect) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/detect",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{detect}");
    assert_eq!(detect["status"], "no_cluster");

    let (status, rebuild) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/rebuild",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{rebuild}");
    assert_eq!(rebuild["status"], "refused");

    let (status, build) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/build-from-tags",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{build}");
    assert_eq!(build["status"], "low_quality");

    let (status, classify) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/classify",
        json!({"day":DAY,"stream":STREAM,"segment_key":SEGMENT,"source":SOURCE}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{classify}");
    assert_eq!(classify["sentences"], json!([]));

    let emb = unit(1.0, 0.0);
    let mut le = Vec::new();
    for v in &emb {
        le.extend_from_slice(&v.to_le_bytes());
    }
    let emb_sha = format!("{:x}", Sha256::digest(&le));
    let audio_bytes = b"RIFFaudiofakebytes";
    let audio_sha = format!("{:x}", Sha256::digest(audio_bytes));

    let seg_dir = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT);
    fs::create_dir_all(&seg_dir).expect("seg dir");
    fs::write(
        seg_dir.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"sentence_id\":1,\"text\":\"test\"}\n",
    )
    .expect("jsonl");
    fs::write(seg_dir.join("audio.flac"), audio_bytes).expect("flac");
    write_embeddings(&seg_dir.join("audio.npz"), std::slice::from_ref(&emb));

    save_owner_candidate(
        &journal.0,
        &solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
            centroid: emb.clone(),
            cluster_size: 5,
            threshold: 0.43,
            version: "owner-candidate-v1".to_owned(),
            evidence_tier: "standard".to_owned(),
        },
    )
    .expect("candidate");
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "owner-candidate-v1",
                "recommendation": "ready",
                "cluster_size": 5,
                "streams_represented": 2,
                "samples": [{
                    "day": DAY,
                    "stream_layout": "named",
                    "stream": STREAM,
                    "segment_key": SEGMENT,
                    "source": "audio",
                    "sentence_id": 1,
                    "version": "owner-candidate-v1",
                    "embedding_sha256": emb_sha,
                    "audio_sha256": audio_sha,
                }]
            }
        })
        .to_string(),
    )
    .expect("state");
    let (status, candidate_ready) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/ready",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{candidate_ready}");
    assert_eq!(candidate_ready["reason"], "candidate_found");

    let (status, confirmed) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/confirm",
        json!({
            "version": "owner-candidate-v1",
            "day": DAY,
            "stream_layout": "named",
            "stream": STREAM,
            "segment_key": SEGMENT,
            "source": "audio",
            "sentence_id": 1,
            "audio_sha256": audio_sha,
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{confirmed}");
    assert_eq!(confirmed["status"], "confirmed", "{confirmed}");
    assert_eq!(confirmed["principal_id"], "owner", "{confirmed}");
    // Confirming starts updating past speaker labels.
    assert_eq!(confirmed["relabel"]["kind"], "confirm", "{confirmed}");

    let (status, after_confirm) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/ready",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{after_confirm}");
    assert_eq!(after_confirm["reason"], "centroid_exists");

    // Re-create candidate to test reject
    save_owner_candidate(
        &journal.0,
        &solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
            centroid: emb.clone(),
            cluster_size: 5,
            threshold: 0.43,
            version: "owner-candidate-v2".to_owned(),
            evidence_tier: "standard".to_owned(),
        },
    )
    .expect("candidate 2");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "owner-candidate-v2",
                "recommendation": "ready",
                "cluster_size": 5,
                "streams_represented": 2,
                "samples": []
            }
        })
        .to_string(),
    )
    .expect("state 2");

    let (status, rejected) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/reject",
        json!({"version": "owner-candidate-v2"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{rejected}");
    assert_eq!(rejected["status"], "rejected");
    assert_eq!(rejected["cooldown_days"], 14);
}

#[tokio::test]
async fn owner_identity_invalid_refuses_every_owner_surface_without_writes() {
    for mode in [
        PersonAdmissionMode::MissingTypePrincipal,
        PersonAdmissionMode::CollisionLoserPrincipal,
    ] {
        let journal = build_person_admission_journal(mode);
        for (path, body) in [
            ("/app/speakers/api/owner/detect", json!({})),
            ("/app/speakers/api/owner/ready", json!({})),
            ("/app/speakers/api/owner/confirm", json!({})),
            ("/app/speakers/api/owner/build-from-tags", json!({})),
            ("/app/speakers/api/owner/rebuild", json!({})),
            ("/app/speakers/api/owner/reject", json!({})),
            ("/app/speakers/api/owner/set-aside", json!({})),
            ("/app/speakers/api/owner/undo", json!({})),
            (
                "/app/speakers/api/owner/classify",
                json!({"day":DAY,"stream":STREAM,"segment_key":SEGMENT,"source":SOURCE}),
            ),
        ] {
            let before = content_snapshot(journal.root());
            let (status, response) = call(router(journal.root().to_path_buf()), path, body).await;
            assert_eq!(status, StatusCode::CONFLICT, "{path}: {response}");
            assert_eq!(response["reason_code"], "speaker_owner_identity_invalid");
            assert_eq!(content_snapshot(journal.root()), before, "{path}");
        }

        // The dashboard's two reads report that no owner is admitted as a
        // state, and still read no owner artifacts.
        for (path, state) in [
            ("/app/speakers/api/owner/status", "/status"),
            ("/app/speakers/api/quality", "/owner_voice/bootstrap_state"),
        ] {
            let before = content_snapshot(journal.root());
            let (status, response) = get(router(journal.root().to_path_buf()), path).await;
            assert_eq!(status, StatusCode::OK, "{path}: {response}");
            assert_eq!(
                response.pointer(state),
                Some(&json!("identity_needed")),
                "{path}: {response}"
            );
            assert_eq!(content_snapshot(journal.root()), before, "{path}");
        }

        let before = content_snapshot(journal.root());
        let (status, response) = get(
            router(journal.root().to_path_buf()),
            "/app/speakers/api/status",
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{response}");
        assert_eq!(response["reason_code"], "speaker_owner_identity_invalid");
        assert_eq!(content_snapshot(journal.root()), before);
    }
}

#[tokio::test]
async fn bootstrap_routes_refuse_invalid_owner_identity_without_writes() {
    for mode in [
        PersonAdmissionMode::MissingTypePrincipal,
        PersonAdmissionMode::CollisionLoserPrincipal,
    ] {
        let journal = build_person_admission_journal(mode);
        for path in [
            "/app/speakers/api/bootstrap",
            "/app/speakers/api/seed-from-imports",
        ] {
            let before = content_snapshot(journal.root());
            let (status, response) =
                call(router(journal.root().to_path_buf()), path, json!({})).await;
            assert_eq!(status, StatusCode::CONFLICT, "{path}: {response}");
            assert_eq!(response["reason_code"], "speaker_owner_identity_invalid");
            assert_eq!(content_snapshot(journal.root()), before, "{path}");
        }
    }
}

#[tokio::test]
async fn owner_detect_generates_candidate_from_the_native_candidate_pool() {
    let journal = Journal::new();
    journal.entity("owner", true);
    let directory = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT);
    fs::create_dir_all(&directory).expect("segment");
    let mut transcript = String::from("{\"raw\":\"audio.flac\"}\n");
    for second in 0..=30 {
        let start = second * 2;
        transcript.push_str(&format!(
            "{{\"sentence_id\":{},\"start\":\"00:00:{start:02}\"}}\n",
            second + 1
        ));
    }
    fs::write(directory.join("audio.jsonl"), transcript).expect("transcript");
    write_embeddings(
        &directory.join("audio.npz"),
        &(0..30).map(|_| unit(1.0, 0.0)).collect::<Vec<_>>(),
    );
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    fs::write(
        journal.0.join("awareness/speaker_candidates.json"),
        json!({"next_id":2,"candidates":[{
            "cand_id":1,"centroid":unit(1.0,0.0),"n_segments":1,"n_intervals":30,
            "total_duration_s":60.0,"status":"pending","confirmed_entity":null,"merge_events":[],
            "source_segments":[{"day":DAY,"stream":STREAM,"segment_key":SEGMENT,"source":SOURCE,"cluster_label":1,"sentence_ids":(1..=30).collect::<Vec<_>>() }]
        }],"consolidation_summary":{"merge_count_total":0,"last_merge":null}}).to_string(),
    )
    .expect("candidate pool");

    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/detect",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "candidate");
    assert_eq!(body["cluster_size"], 30);
    assert_eq!(body["recommendation"], "single_stream");
    assert!(journal.0.join("awareness/owner_candidate.npz").is_file());
}

#[tokio::test]
async fn owner_detect_reports_candidate_pool_low_quality_before_expansion() {
    let journal = Journal::new();
    journal.entity("owner", true);
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    fs::write(
        journal.0.join("awareness/speaker_candidates.json"),
        json!({"next_id":2,"candidates":[{"cand_id":1,"centroid":unit(1.0,0.0),"n_segments":1,"n_intervals":4,"total_duration_s":8.0,"status":"pending","confirmed_entity":null,"merge_events":[],"source_segments":[]}],"consolidation_summary":{"merge_count_total":0,"last_merge":null}}).to_string(),
    )
    .expect("candidate pool");
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/detect",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "low_quality");
    assert_eq!(body["low_quality_reason"], "too_few_stmts");
    assert_eq!(body["segments_available"], 1);
    assert_eq!(body["embeddings_available"], 4);
}

#[tokio::test]
async fn owner_ready_and_detect_cover_confirmed_state() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    journal.voiceprint_state(json!({
        "status":"confirmed",
        "cluster_size":5,
        "evidence_tier":"standard",
    }));

    let (status, ready) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/ready",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ready}");
    assert_eq!(ready, json!({"ready":false,"reason":"centroid_exists"}));

    let (status, detect) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/detect",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{detect}");
    assert_eq!(detect["status"], "confirmed");
    assert_eq!(detect["recommendation"], "confirmed");
    assert_eq!(detect["cluster_size"], 5);
    assert_eq!(detect["evidence_tier"], "standard");
}

#[tokio::test]
async fn owner_ready_treats_expired_rejection_as_plain_needs_detection() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.voiceprint_state(json!({
        "status":"rejected",
        "rejected_at":utc_rfc3339(Timestamp::now() - SignedDuration::from_hours(24 * 15)),
    }));

    let (status, ready) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/ready",
        json!({}),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{ready}");
    assert_eq!(ready, json!({"ready":false,"reason":"no_candidate"}));
}

#[tokio::test]
async fn owner_ready_and_detect_refuse_during_rejection_cooldown() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.voiceprint_state(json!({
        "status":"rejected",
        "rejected_at":utc_rfc3339(Timestamp::now()),
    }));

    let (status, ready) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/ready",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ready}");
    assert_eq!(ready["ready"], false);
    assert_eq!(ready["reason"], "cooldown");
    assert_eq!(ready["days_remaining"], 14);

    let (status, detect) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/detect",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{detect}");
    assert_eq!(detect["status"], "no_cluster");
    assert_eq!(detect["reason"], "cooldown");
    assert_eq!(detect["days_remaining"], 14);
}

#[tokio::test]
async fn a_line_in_the_owners_voice_is_named_without_joining_the_persons_voice() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("target", false);
    journal.owner_centroid();
    let labels = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT)
        .join("talents/speaker_labels.json");
    let target_voice = journal.0.join("entities/target/voiceprints.npz");
    let unnamed = json!({"labels":[{"sentence_id":1}]});
    let name_the_line = async || {
        let (status, assigned) = call(
            router(journal.0.clone()),
            "/app/speakers/api/assign-attribution",
            teaching(request(), "target"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{assigned}");
        assert_eq!(assigned["status"], "assigned");
        let saved: Value = serde_json::from_slice(&fs::read(&labels).expect("labels")).unwrap();
        assert_eq!(saved["labels"][0]["speaker"], "target", "{saved}");
        assigned["voiceprint"].clone()
    };

    journal.segment(unnamed.clone());
    assert_eq!(name_the_line().await, "withheld_owner_voice");
    assert!(
        !target_voice.exists(),
        "the owner's line never joins another voice"
    );

    // The twin: a line clear of the owner's voice still teaches the person's.
    journal.segment_at(SEGMENT, unnamed.clone(), unit(0.0, 1.0));
    assert_eq!(name_the_line().await, "added");
    assert!(target_voice.exists());

    // An earlier row of the same line leaves the person's voice when the line,
    // now in the owner's voice, is hand-labelled: the label would let it count.
    journal.segment(unnamed);
    assert_eq!(name_the_line().await, "withheld_owner_voice");
    assert!(
        !target_voice.exists(),
        "an earlier row of an owner-voiced line stays out of another voice"
    );
}

#[tokio::test]
async fn confirming_or_correcting_a_line_never_changes_a_voice() {
    let row = json!({"sentence_id":1,"speaker":"old","confidence":"medium","method":"acoustic"});
    for (path, new_speaker, spoke) in [
        ("/app/speakers/api/confirm-attribution", None, "old"),
        ("/app/speakers/api/correct-attribution", Some("new"), "new"),
    ] {
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.entity("old", false);
        journal.entity("new", false);
        journal.owner_centroid();
        journal.voiceprint("old", unit(0.0, 1.0));
        journal.segment_at(SEGMENT, json!({"labels":[row]}), unit(0.0, 1.0));
        let segment = journal
            .0
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(SEGMENT);
        let voices = content_snapshot(&journal.0.join("entities"));
        let mut body = reviewing(request(), &row);
        if let Some(new_speaker) = new_speaker {
            body["new_speaker"] = json!(new_speaker);
        }
        // Asking to teach changes nothing: only naming a line teaches.
        body["teach_voice"] = json!(true);
        let (status, response) = call(router(journal.0.clone()), path, body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {response}");
        assert_eq!(response["speaker"], spoke, "{path}: {response}");
        assert_eq!(response["asked"], false, "only a day, no activity");
        assert_eq!(who_spoke(&segment).as_deref(), Some(spoke), "{path}");
        assert_eq!(
            solstone_core_system::owner_ask::read(&journal.0)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            content_snapshot(&journal.0.join("entities")),
            voices,
            "{path}"
        );
    }
}

#[tokio::test]
async fn every_route_rejects_its_required_fields() {
    let journal = Journal::new();
    for (path, body) in [
        ("/app/speakers/api/assign-attribution", json!({})),
        ("/app/speakers/api/confirm-attribution", json!({})),
        ("/app/speakers/api/correct-attribution", json!({})),
        ("/app/speakers/api/propagate-correction", json!({})),
    ] {
        let (status, refused) = call(router(journal.0.clone()), path, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {refused}");
        assert_eq!(refused["reason_code"], "missing_required_field");
    }
}

#[tokio::test]
async fn confirm_and_correct_preserve_the_reference_non_string_regex_failure_class() {
    let journal = Journal::new();
    for path in [
        "/app/speakers/api/confirm-attribution",
        "/app/speakers/api/correct-attribution",
    ] {
        let mut body = request();
        body["day"] = json!({"not":"a string"});
        if path.ends_with("correct-attribution") {
            body["new_speaker"] = json!("target");
        }
        let (status, refused) = call(router(journal.0.clone()), path, body).await;
        assert_eq!(
            status,
            StatusCode::INTERNAL_SERVER_ERROR,
            "{path}: {refused}"
        );
        assert_eq!(refused["reason_code"], "internal_error");
    }
}

#[tokio::test]
async fn assign_cleanly_refuses_non_string_route_fields() {
    let journal = Journal::new();
    for (field, expected) in [
        ("day", "invalid_day"),
        ("segment_key", "invalid_segment_or_stream"),
        ("stream", "invalid_segment_or_stream"),
    ] {
        let mut body = request();
        body["speaker"] = json!("target");
        body[field] = json!({"not":"a string"});
        let (status, refused) = call(
            router(journal.0.clone()),
            "/app/speakers/api/assign-attribution",
            body,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{field}: {refused}");
        assert_eq!(refused["reason_code"], expected, "{field}: {refused}");
    }
}

#[tokio::test]
async fn invalid_stream_is_refused_by_every_attribution_write_route() {
    for path in [
        "/app/speakers/api/assign-attribution",
        "/app/speakers/api/confirm-attribution",
        "/app/speakers/api/correct-attribution",
    ] {
        let journal = Journal::new();
        let mut body = request();
        body["stream"] = json!("Upper case");
        if path.ends_with("assign-attribution") {
            body["speaker"] = json!("target");
        }
        if path.ends_with("correct-attribution") {
            body["new_speaker"] = json!("target");
        }
        let (status, refused) = call(router(journal.0.clone()), path, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {refused}");
        assert_eq!(refused["reason_code"], "invalid_segment_or_stream");
    }
}

#[tokio::test]
async fn propagation_neither_counts_nor_changes_a_line_named_by_hand() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("old", false);
    journal.entity("new", false);
    journal.owner_centroid();
    journal.voiceprint("new", unit(0.0, 1.0));
    for (segment_key, method) in [("120100_1", "acoustic"), ("120200_1", "user_assigned")] {
        journal.segment_at(
            segment_key,
            json!({"labels":[{"sentence_id":1,"speaker":"old","confidence":"high","method":method}]}),
            unit(0.0, 1.0),
        );
    }
    let by_hand = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join("120200_1");
    let before = content_snapshot(&by_hand);
    for (commit, outcome) in [(false, "preview"), (true, "applied")] {
        let (status, response) = call(
            router(journal.0.clone()),
            "/app/speakers/api/propagate-correction",
            json!({"old_speaker":"old","new_speaker":"new","commit":commit}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{response}");
        assert_eq!(response["status"], outcome, "{response}");
        assert_eq!(response["statement_count"], 1, "{response}");
        assert_eq!(response["segment_count"], 1, "{response}");
        assert_eq!(content_snapshot(&by_hand), before, "commit {commit}");
    }
}

#[tokio::test]
async fn propagate_allows_legacy_old_speakers_but_requires_an_admitted_new_speaker() {
    for (old_speaker, legacy_entity) in [
        (
            "tool",
            Some(json!({"id":"tool","name":"tool","type":"Tool"})),
        ),
        (
            "blocked",
            Some(json!({"id":"blocked","name":"blocked","type":"Person","blocked":true})),
        ),
        (
            "missing_type",
            Some(json!({"id":"missing_type","name":"missing type","is_principal":false})),
        ),
        ("missing", None),
    ] {
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.entity("new", false);
        if let Some(entity) = legacy_entity {
            journal.entity_value(old_speaker, entity);
        }
        journal.owner_centroid();
        journal.voiceprint("new", unit(0.0, 1.0));
        journal.segment(json!({"labels":[{"sentence_id":1,"speaker":old_speaker,"confidence":"high","method":"acoustic"}]}));

        let (status, response) = call(
            router(journal.0.clone()),
            "/app/speakers/api/propagate-correction",
            json!({"old_speaker":old_speaker,"new_speaker":"new","commit":false}),
        )
        .await;

        assert_eq!(status, StatusCode::OK, "{old_speaker}: {response}");
        assert_eq!(response["status"], "preview", "{old_speaker}: {response}");
        assert!(
            response["statement_count"].as_u64().unwrap_or(0) > 0,
            "{old_speaker}: {response}"
        );
        assert!(
            !journal
                .0
                .join("entities")
                .join(old_speaker)
                .join("voiceprints.npz")
                .exists(),
            "propagation must not create a voiceprint for the historical selection key"
        );
    }

    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("new", false);
    journal.owner_centroid();
    journal.segment_at(
        SEGMENT,
        json!({"labels":[{"sentence_id":1,"speaker":"legacy","confidence":"medium","method":"acoustic"}]}),
        unit(0.0, 1.0),
    );

    let (status, response) = call(
        router(journal.0.clone()),
        "/app/speakers/api/propagate-correction",
        json!({"old_speaker":"legacy","new_speaker":"new","commit":false}),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["status"], "preview", "{response}");
    assert_eq!(
        response["changes"][0]["to_speaker"],
        Value::Null,
        "propagation must re-resolve an unmatched legacy label instead of relabeling it to new"
    );
    assert!(
        !journal.0.join("entities/legacy/voiceprints.npz").exists(),
        "propagation must not create a voiceprint for the legacy value"
    );

    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity_value("tool", json!({"id":"tool","name":"tool","type":"Tool"}));
    journal.entity_value(
        "project",
        json!({"id":"project","name":"project","type":"Project"}),
    );
    journal.segment(json!({"labels":[{"sentence_id":1,"speaker":"tool","confidence":"high","method":"user_assigned"}]}));
    let before = content_snapshot(&journal.0);

    let (status, response) = call(
        router(journal.0.clone()),
        "/app/speakers/api/propagate-correction",
        json!({"old_speaker":"tool","new_speaker":"project","commit":false}),
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST, "{response}");
    assert_eq!(response["reason_code"], "speaker_not_person");
    assert_eq!(content_snapshot(&journal.0), before);
}

#[tokio::test]
async fn propagate_refuses_an_invalid_owner_without_writes_in_preview_or_commit() {
    for commit in [false, true] {
        let journal = build_person_admission_journal(PersonAdmissionMode::MissingTypePrincipal);
        fs::write(
            journal.segment().join("talents/speaker_labels.json"),
            json!({"labels":[{"sentence_id":1,"speaker":"legacy","confidence":"high","method":"user_assigned"}]}).to_string(),
        )
        .expect("labels");
        // Materialize the lock file before snapshotting so the route's lock is not a mutation.
        let trust = solstone_core_entity::hold_entity_trust_lock(journal.root())
            .expect("initialize entity trust lock");
        drop(trust);
        let before = snapshot_files(journal.root());

        let (status, refused) = call(
            router(journal.root().to_path_buf()),
            "/app/speakers/api/propagate-correction",
            json!({"old_speaker":"legacy","new_speaker":"person","commit":commit}),
        )
        .await;

        assert_eq!(status, StatusCode::CONFLICT, "commit={commit}: {refused}");
        assert_eq!(
            refused["reason_code"], OWNER_IDENTITY_INVALID_REASON,
            "commit={commit}: {refused}"
        );
        for field in [
            "status",
            "statement_count",
            "segment_count",
            "changes",
            "segments",
        ] {
            assert!(
                refused.get(field).is_none(),
                "commit={commit} returned a non-top-level refusal field {field}: {refused}"
            );
        }
        assert_eq!(
            snapshot_files(journal.root()),
            before,
            "commit={commit} mutated the journal"
        );
    }
}

#[test]
fn propagation_commit_waits_for_the_entity_trust_lock() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("new", false);
    journal.owner_centroid();
    journal.voiceprint("new", unit(0.0, 1.0));
    journal.segment_at(
        SEGMENT,
        json!({"labels":[{"sentence_id":1,"speaker":"legacy","confidence":"medium","method":"acoustic"}]}),
        unit(0.0, 1.0),
    );
    let trust =
        solstone_core_entity::hold_entity_trust_lock(&journal.0).expect("hold entity trust lock");
    let root = journal.0.clone();
    let (started_sender, started_receiver) = mpsc::channel();
    let (result_sender, result_receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        started_sender.send(()).expect("worker starts");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("worker runtime");
        result_sender
            .send(runtime.block_on(call(
                router(root),
                "/app/speakers/api/propagate-correction",
                json!({"old_speaker":"legacy","new_speaker":"new","commit":true}),
            )))
            .expect("worker reports propagation result");
    });
    started_receiver
        .recv_timeout(StdDuration::from_secs(1))
        .expect("worker starts before the lock assertion");
    assert_eq!(
        result_receiver.recv_timeout(StdDuration::from_millis(100)),
        Err(mpsc::RecvTimeoutError::Timeout),
        "commit propagation must wait for the entity trust lock"
    );

    drop(trust);
    let (status, result) = result_receiver
        .recv_timeout(StdDuration::from_secs(2))
        .expect("commit finishes after the lock releases");
    worker.join().expect("propagation worker joins");
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], "applied", "{result}");
}

#[tokio::test(flavor = "current_thread")]
async fn propagation_keeps_owner_reconfiguration_outside_the_operation_boundary() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("new", false);
    journal.owner_centroid();
    journal.voiceprint("new", unit(0.0, 1.0));
    journal.segment_at(
        SEGMENT,
        json!({"labels":[{"sentence_id":1,"speaker":"legacy","confidence":"medium","method":"acoustic"}]}),
        unit(0.0, 1.0),
    );
    let labels_path = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT)
        .join("talents/speaker_labels.json");

    // Hold the segment's labels lock so committed propagation pauses mid-operation
    // while its own blocking thread holds the real entity trust lock.
    let labels_lock = solstone_core_journal_io::hold_lock(
        &labels_path,
        solstone_core_journal_io::LockOptions::default(),
    )
    .expect("hold labels lock");
    let propagate_root = journal.0.clone();
    let propagate_task = tokio::spawn(async move {
        call(
            router(propagate_root),
            "/app/speakers/api/propagate-correction",
            json!({"old_speaker":"legacy","new_speaker":"new","commit":true}),
        )
        .await
    });

    let trust_lock_path = journal.0.join("health/locks/entity-trust");
    let probe_options = solstone_core_journal_io::LockOptions {
        timeout: StdDuration::from_millis(1),
        poll_interval: StdDuration::from_millis(1),
        mode: None,
    };
    let acquired_deadline = std::time::Instant::now() + StdDuration::from_secs(5);
    loop {
        if solstone_core_journal_io::hold_lock(&trust_lock_path, probe_options).is_err() {
            break;
        }
        assert!(
            std::time::Instant::now() < acquired_deadline,
            "committed propagation did not acquire entity trust lock within 5 s"
        );
        tokio::time::sleep(StdDuration::from_millis(5)).await;
    }

    let root = journal.0.clone();
    let (started_sender, started_receiver) = mpsc::channel();
    let (changed_sender, changed_receiver) = mpsc::channel();
    let reconfigure = thread::spawn(move || {
        started_sender.send(()).expect("reconfiguration starts");
        let _trust = solstone_core_entity::hold_entity_trust_lock(&root)
            .expect("reconfiguration holds entity trust lock");
        fs::write(
            root.join("entities/owner/entity.json"),
            json!({"id":"owner","name":"owner","is_principal":true}).to_string(),
        )
        .expect("owner reconfiguration writes identity");
        changed_sender
            .send(())
            .expect("reconfiguration reports change");
    });
    started_receiver
        .recv_timeout(StdDuration::from_secs(1))
        .expect("reconfiguration starts during propagation");
    assert_eq!(
        changed_receiver.recv_timeout(StdDuration::from_millis(100)),
        Err(mpsc::RecvTimeoutError::Timeout),
        "owner reconfiguration must remain blocked through the operation boundary"
    );

    drop(labels_lock);
    let (status, applied) = propagate_task.await.expect("propagation task joins");
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["status"], "applied", "{applied}");
    assert_eq!(applied["statement_count"], 1, "{applied}");
    let labels: Value = serde_json::from_slice(&fs::read(&labels_path).expect("propagated labels"))
        .expect("propagated labels parse");
    assert_eq!(
        labels["labels"][0]["speaker"], applied["changes"][0]["to_speaker"],
        "the completed write must be exactly the resolver's result"
    );

    changed_receiver
        .recv_timeout(StdDuration::from_secs(2))
        .expect("owner reconfiguration completes after propagation");
    reconfigure.join().expect("reconfiguration worker joins");
    let before_next_operation = snapshot_files(&journal.0);

    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/propagate-correction",
        json!({"old_speaker":"legacy","new_speaker":"new","commit":false}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["reason_code"], OWNER_IDENTITY_INVALID_REASON);
    assert_eq!(
        snapshot_files(&journal.0),
        before_next_operation,
        "the next identity-invalid operation must not leave a stale partial write"
    );
}

#[tokio::test]
async fn attribution_trust_lock_timeout_is_the_python_compatible_labels_busy_refusal() {
    let journal = Journal::new();
    journal.segment(json!({"labels":[{"sentence_id":1}]}));
    let _held = solstone_core_entity::hold_entity_trust_lock_raw_for_test(&journal.0)
        .expect("hold trust lock outside the route coordinator");
    let body = teaching(request(), "target");
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        body,
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_labels_busy");
}

#[tokio::test]
async fn indeterminate_owner_screen_refuses_to_teach_without_writes() {
    // With no admitted owner a line cannot be screened against the owner's
    // voice, so it teaches no one.
    let journal = Journal::new();
    journal.entity("target", false);
    journal.segment(json!({"labels":[{"sentence_id":1}]}));
    let before = content_snapshot(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        teaching(request(), "target"),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_owner_identity_invalid");
    assert_eq!(content_snapshot(&journal.0), before);
}

fn direct_request() -> Value {
    let mut body = request();
    body["stream"] = json!("_default");
    body["stream_layout"] = json!("direct");
    body
}

fn named_default_request() -> Value {
    let mut body = request();
    body["stream"] = json!("_default");
    body["stream_layout"] = json!("named");
    body
}

fn has_voiceprint_metadata(
    journal: &std::path::Path,
    entity: &str,
    day: &str,
    stream: &str,
    segment_key: &str,
    stream_layout: &str,
) -> bool {
    let Some(voiceprints) = solstone_core_entity::load_entity_voiceprints_file(journal, entity)
    else {
        return false;
    };
    voiceprints.metadata.iter().any(|m| {
        let Ok(v) = serde_json::from_str::<Value>(m) else {
            return false;
        };
        v.get("day").and_then(Value::as_str) == Some(day)
            && v.get("stream").and_then(Value::as_str) == Some(stream)
            && v.get("segment_key").and_then(Value::as_str) == Some(segment_key)
            && v.get("stream_layout").and_then(Value::as_str) == Some(stream_layout)
    })
}

#[tokio::test]
async fn assign_confirm_and_correct_mutate_direct_and_named_twins_independently() {
    let suggested = |speaker: &str| json!({"sentence_id":1,"speaker":speaker,"confidence":"medium","method":"acoustic"});
    for (path, row, expected_status) in [
        (
            "/app/speakers/api/assign-attribution",
            json!({"sentence_id":1}),
            "assigned",
        ),
        (
            "/app/speakers/api/confirm-attribution",
            suggested("owner"),
            "confirmed",
        ),
        (
            "/app/speakers/api/correct-attribution",
            suggested("other"),
            "corrected",
        ),
    ] {
        let labels = json!({"labels":[row]});
        let teaches = expected_status == "assigned";
        let ask = |body: Value| match expected_status {
            "assigned" => teaching(body, "owner"),
            "confirmed" => reviewing(body, &row),
            _ => {
                let mut body = reviewing(body, &row);
                body["new_speaker"] = json!("owner");
                body
            }
        };
        let direct_body = ask(direct_request());
        let named_body = ask(named_default_request());
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.entity("other", false);
        journal.owner_centroid();

        // The saved row where the line was named, the owner's answer where one
        // was reviewed.
        let spoke = |segment: &Path| {
            who_spoke(segment).or_else(|| {
                let saved = fs::read(segment.join("talents/speaker_labels.json")).ok()?;
                let saved: Value = serde_json::from_slice(&saved).ok()?;
                (teaches).then(|| saved["labels"][0]["speaker"].as_str().map(str::to_owned))?
            })
        };
        let direct_dir = journal.0.join("chronicle").join(DAY).join(SEGMENT);
        let named_dir = journal
            .0
            .join("chronicle")
            .join(DAY)
            .join("_default")
            .join(SEGMENT);
        journal.direct_segment_at(DAY, SEGMENT, labels.clone());
        journal.named_default_segment_at(DAY, SEGMENT, labels.clone());

        // 1. Mutate Direct twin
        let named_snapshot = crate::support::snapshot_files(&named_dir);
        let (status, response) = call(router(journal.0.clone()), path, direct_body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {response}");
        assert_eq!(response["status"], expected_status, "{path}: {response}");
        assert_eq!(response["stream_layout"], "direct", "{path}: {response}");
        assert_eq!(
            crate::support::snapshot_files(&named_dir),
            named_snapshot,
            "{path}: named twin was modified by direct mutation"
        );
        assert_eq!(spoke(&direct_dir).as_deref(), Some("owner"), "{path}");
        assert_eq!(
            has_voiceprint_metadata(&journal.0, "owner", DAY, "_default", SEGMENT, "direct"),
            teaches,
            "{path}: direct voiceprint after direct mutation"
        );
        assert!(
            !has_voiceprint_metadata(&journal.0, "owner", DAY, "_default", SEGMENT, "named"),
            "{path}: named voiceprint absent before named mutation"
        );

        // 2. Mutate Named twin
        let direct_snapshot = crate::support::snapshot_files(&direct_dir);
        let (status, response) = call(router(journal.0.clone()), path, named_body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {response}");
        assert_eq!(response["status"], expected_status, "{path}: {response}");
        assert_eq!(response["stream_layout"], "named", "{path}: {response}");
        assert_eq!(
            crate::support::snapshot_files(&direct_dir),
            direct_snapshot,
            "{path}: direct twin was modified by named mutation"
        );
        assert_eq!(spoke(&named_dir).as_deref(), Some("owner"), "{path}");
        assert_eq!(
            has_voiceprint_metadata(&journal.0, "owner", DAY, "_default", SEGMENT, "direct"),
            teaches,
            "{path}: direct voiceprint still after named mutation"
        );
        assert_eq!(
            has_voiceprint_metadata(&journal.0, "owner", DAY, "_default", SEGMENT, "named"),
            teaches,
            "{path}: named voiceprint after named mutation"
        );

        // 3. Collapse refusal in both directions
        let direct_only_key = "120000_direct_only";
        journal.direct_segment_at(DAY, direct_only_key, labels.clone());
        let before = crate::support::snapshot_files(&journal.0);
        let mut collapse_named = ask(named_default_request());
        collapse_named["segment_key"] = json!(direct_only_key);
        let (status, refused) = call(router(journal.0.clone()), path, collapse_named).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {refused}");
        assert_eq!(
            refused["reason_code"], "speaker_review_unavailable",
            "{path}"
        );
        assert_eq!(crate::support::snapshot_files(&journal.0), before);

        let named_only_key = "120000_named_only";
        journal.named_default_segment_at(DAY, named_only_key, labels.clone());
        let before = crate::support::snapshot_files(&journal.0);
        let mut collapse_direct = ask(direct_request());
        collapse_direct["segment_key"] = json!(named_only_key);
        let (status, refused) = call(router(journal.0.clone()), path, collapse_direct).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {refused}");
        assert_eq!(
            refused["reason_code"], "speaker_review_unavailable",
            "{path}"
        );
        assert_eq!(crate::support::snapshot_files(&journal.0), before);
    }
}

#[tokio::test]
async fn propagation_applies_across_direct_and_named_targets() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("old", false);
    journal.entity("new", false);
    journal.owner_centroid();

    // 1. Direct target matching "old"
    journal.direct_segment_at(
        "20260809",
        "120000_1",
        json!({"labels":[{"sentence_id":1,"speaker":"old"}]}),
    );
    // 2. Named target matching "old"
    journal.named_default_segment_at(
        "20260809",
        "120000_2",
        json!({"labels":[{"sentence_id":1,"speaker":"old"}]}),
    );
    // 3. Unaddressed Named twin of 120000_1
    journal.named_default_segment_at(
        "20260809",
        "120000_1",
        json!({"labels":[{"sentence_id":1,"speaker":"other"}]}),
    );
    // 4. Unaddressed Direct twin of 120000_2
    journal.direct_segment_at(
        "20260809",
        "120000_2",
        json!({"labels":[{"sentence_id":1,"speaker":"other"}]}),
    );

    let unaddressed_named_dir = journal.0.join("chronicle/20260809/_default/120000_1");
    let unaddressed_direct_dir = journal.0.join("chronicle/20260809/120000_2");
    let unaddressed_named_snapshot = crate::support::snapshot_files(&unaddressed_named_dir);
    let unaddressed_direct_snapshot = crate::support::snapshot_files(&unaddressed_direct_dir);

    let (status, response) = call(
        router(journal.0.clone()),
        "/app/speakers/api/propagate-correction",
        json!({"old_speaker":"old","new_speaker":"new","commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["status"], "applied", "{response}");
    assert_eq!(response["statement_count"], 2, "{response}");

    // Assert per-row actual layout in segments
    let segments = response["segments"].as_array().expect("segments array");
    let res1 = segments
        .iter()
        .find(|r| r["segment_key"] == "120000_1")
        .expect("res 120000_1");
    assert_eq!(res1["stream_layout"], "direct", "{res1}");
    let res2 = segments
        .iter()
        .find(|r| r["segment_key"] == "120000_2")
        .expect("res 120000_2");
    assert_eq!(res2["stream_layout"], "named", "{res2}");

    // Assert per-row actual layout in changes
    let changes = response["changes"].as_array().expect("changes array");
    let ch1 = changes
        .iter()
        .find(|c| c["segment_key"] == "120000_1")
        .expect("ch 120000_1");
    assert_eq!(ch1["stream_layout"], "direct", "{ch1}");
    let ch2 = changes
        .iter()
        .find(|c| c["segment_key"] == "120000_2")
        .expect("ch 120000_2");
    assert_eq!(ch2["stream_layout"], "named", "{ch2}");

    // Assert unaddressed twins are byte-identical
    assert_eq!(
        crate::support::snapshot_files(&unaddressed_named_dir),
        unaddressed_named_snapshot
    );
    assert_eq!(
        crate::support::snapshot_files(&unaddressed_direct_dir),
        unaddressed_direct_snapshot
    );
}

#[tokio::test]
async fn attribution_direct_trust_lock_timeout_is_the_python_compatible_labels_busy_refusal() {
    let journal = Journal::new();
    journal.direct_segment(json!({"labels":[{"sentence_id":1}]}));
    let _held = solstone_core_entity::hold_entity_trust_lock_raw_for_test(&journal.0)
        .expect("hold trust lock outside the route coordinator");
    let body = teaching(direct_request(), "target");
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        body,
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_labels_busy");
}

#[tokio::test]
async fn attribution_malformed_stream_layout_is_not_named() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.segment(json!({"labels":[{"sentence_id":1}]}));
    for layout in [
        json!("Direct"),
        json!(""),
        json!(true),
        json!(1),
        Value::Null,
    ] {
        let mut body = request();
        body["speaker"] = json!("owner");
        body["stream_layout"] = layout.clone();
        let (status, refused) = call(
            router(journal.0.clone()),
            "/app/speakers/api/assign-attribution",
            body,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{layout}: {refused}");
        assert_eq!(
            refused["reason_code"], "invalid_segment_or_stream",
            "{layout}: {refused}"
        );
    }

    // Missing stream_layout field
    let mut body = request();
    body["speaker"] = json!("owner");
    body.as_object_mut().unwrap().remove("stream_layout");
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        body,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "missing layout: {refused}");
    assert_eq!(
        refused["reason_code"], "invalid_segment_or_stream",
        "missing layout: {refused}"
    );
}

#[tokio::test]
async fn classify_reads_a_direct_segment() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    journal.direct_segment(json!({"labels":[{"sentence_id":1}]}));
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/classify",
        json!({
            "day": DAY,
            "stream": "_default",
            "segment_key": SEGMENT,
            "source": SOURCE,
            "stream_layout": "direct",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["sentences"].as_array().map(Vec::len),
        Some(1),
        "{body}"
    );
}

#[tokio::test]
async fn person_admission_refusals_precede_idempotency_and_leave_the_journal_unchanged() {
    for (speaker, labels, status, reason) in [
        (
            "tool",
            json!({"labels":[{"sentence_id":1,"speaker":"tool","confidence":"high","method":"user_assigned"}]}),
            StatusCode::BAD_REQUEST,
            "speaker_not_person",
        ),
        (
            "project",
            json!({"labels":[{"sentence_id":1}]}),
            StatusCode::BAD_REQUEST,
            "speaker_not_person",
        ),
        (
            "company",
            json!({"labels":[{"sentence_id":1}]}),
            StatusCode::BAD_REQUEST,
            "speaker_not_person",
        ),
        (
            "blocked_person",
            json!({"labels":[{"sentence_id":1}]}),
            StatusCode::BAD_REQUEST,
            "entity_blocked",
        ),
        (
            "malformed",
            json!({"labels":[{"sentence_id":1}]}),
            StatusCode::NOT_FOUND,
            "speaker_not_found",
        ),
        (
            "missing",
            json!({"labels":[{"sentence_id":1}]}),
            StatusCode::NOT_FOUND,
            "speaker_not_found",
        ),
    ] {
        let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
        set_labels(journal.root(), labels);
        let before = content_snapshot(journal.root());
        let body = teaching(request(), speaker);
        let (actual_status, response) = call(
            router(journal.root().to_path_buf()),
            "/app/speakers/api/assign-attribution",
            body,
        )
        .await;
        assert_eq!(actual_status, status, "{speaker}: {response}");
        assert_eq!(response["reason_code"], reason, "{speaker}: {response}");
        assert_eq!(content_snapshot(journal.root()), before, "{speaker}");
    }

    let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
    let row = json!({"sentence_id":1,"speaker":"tool","confidence":"medium","method":"acoustic"});
    set_labels(journal.root(), json!({"labels":[row]}));
    let before = content_snapshot(journal.root());
    let (status, response) = call(
        router(journal.root().to_path_buf()),
        "/app/speakers/api/confirm-attribution",
        reviewing(request(), &row),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{response}");
    assert_eq!(response["reason_code"], "owner_line_person_unavailable");
    assert_eq!(content_snapshot(journal.root()), before);

    let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
    let before = content_snapshot(journal.root());
    let mut body = request();
    body["new_speaker"] = json!("project");
    let (status, response) = call(
        router(journal.root().to_path_buf()),
        "/app/speakers/api/correct-attribution",
        body,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{response}");
    assert_eq!(response["reason_code"], "owner_line_person_unavailable");
    assert_eq!(content_snapshot(journal.root()), before);

    let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
    let body = teaching(request(), "person");
    let (status, response) = call(
        router(journal.root().to_path_buf()),
        "/app/speakers/api/assign-attribution",
        body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["status"], "assigned");
}

#[tokio::test]
async fn correct_repairs_legacy_invalid_old_speakers_into_an_admitted_person() {
    for old_speaker in ["tool", "blocked_person", "malformed", "deleted"] {
        let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
        let row = json!({"sentence_id":1,"speaker":old_speaker,"confidence":"medium","method":"acoustic"});
        set_labels(journal.root(), json!({"labels":[row]}));
        let mut body = reviewing(request(), &row);
        body["new_speaker"] = json!("person");
        let (status, response) = call(
            router(journal.root().to_path_buf()),
            "/app/speakers/api/correct-attribution",
            body,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{old_speaker}: {response}");
        assert_eq!(response["status"], "corrected");
        assert_eq!(response["speaker"], "person");
        assert_eq!(who_spoke(&journal.segment()).as_deref(), Some("person"));
    }
}

#[tokio::test]
async fn owner_confirm_evidentiary_rejections() {
    let journal = Journal::new();
    journal.entity("owner", true);

    let emb = unit(1.0, 0.0);
    let mut le = Vec::new();
    for v in &emb {
        le.extend_from_slice(&v.to_le_bytes());
    }
    let emb_sha = format!("{:x}", Sha256::digest(&le));
    let audio_bytes = b"RIFFaudiofakebytes";
    let audio_sha = format!("{:x}", Sha256::digest(audio_bytes));

    let seg_dir = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT);
    fs::create_dir_all(&seg_dir).expect("seg dir");
    fs::write(
        seg_dir.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"sentence_id\":0,\"text\":\"test\"}\n",
    )
    .expect("jsonl");
    fs::write(seg_dir.join("audio.flac"), audio_bytes).expect("flac");
    write_embeddings(&seg_dir.join("audio.npz"), std::slice::from_ref(&emb));

    save_owner_candidate(
        &journal.0,
        &solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
            centroid: emb.clone(),
            cluster_size: 5,
            threshold: 0.43,
            version: "v-candidate-1".to_owned(),
            evidence_tier: "standard".to_owned(),
        },
    )
    .expect("candidate");

    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "v-candidate-1",
                "recommendation": "ready",
                "cluster_size": 5,
                "streams_represented": 2,
                "samples": [{
                    "day": DAY,
                    "stream_layout": "named",
                    "stream": STREAM,
                    "segment_key": SEGMENT,
                    "source": "audio",
                    "sentence_id": 0,
                    "version": "v-candidate-1",
                    "embedding_sha256": emb_sha,
                    "audio_sha256": audio_sha,
                }]
            }
        })
        .to_string(),
    )
    .expect("state");

    // 1. Hash mismatch
    let (status, resp) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/confirm",
        json!({
            "version": "v-candidate-1",
            "day": DAY,
            "stream_layout": "named",
            "stream": STREAM,
            "segment_key": SEGMENT,
            "source": "audio",
            "sentence_id": 0,
            "audio_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(resp["reason_code"], "speaker_candidate_unverified");

    // 2. Version mismatch
    let (status, resp) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/confirm",
        json!({
            "version": "v-candidate-wrong",
            "day": DAY,
            "stream_layout": "named",
            "stream": STREAM,
            "segment_key": SEGMENT,
            "source": "audio",
            "sentence_id": 0,
            "audio_sha256": audio_sha,
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(resp["reason_code"], "speaker_candidate_stale_version");
}

#[tokio::test]
async fn owner_set_aside_clears_candidate_and_sets_no_cluster() {
    let journal = Journal::new();
    journal.entity("owner", true);

    save_owner_candidate(
        &journal.0,
        &solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
            centroid: unit(1.0, 0.0),
            cluster_size: 5,
            threshold: 0.43,
            version: "v-aside-1".to_owned(),
            evidence_tier: "standard".to_owned(),
        },
    )
    .expect("candidate");

    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "v-aside-1",
                "recommendation": "ready",
                "cluster_size": 5,
                "streams_represented": 2,
                "samples": []
            }
        })
        .to_string(),
    )
    .expect("state");

    let (status, resp) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/set-aside",
        json!({"version": "v-aside-1"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{resp}");
    assert_eq!(resp["status"], "no_cluster");
    assert!(!journal.0.join("awareness/owner_candidate.npz").exists());

    let awareness: Value = serde_json::from_str(
        &fs::read_to_string(journal.0.join("awareness/current.json")).expect("awareness read"),
    )
    .expect("awareness parse");
    assert_eq!(awareness["voiceprint"]["status"], "no_cluster");
    assert!(awareness["voiceprint"]["detected_at"].is_null());
}

#[tokio::test]
async fn speaker_evidence_regression_known_and_status_follow_current_labels() {
    for (embedding, automatic) in [(unit(1.0, 0.0), true), (unit(0.0, 1.0), false)] {
        let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
        let root = journal.root();
        solstone_core_entity::save_voiceprints_batch(
            root, "person",
            &[solstone_core_entity::VoiceprintItem {
                embedding,
                metadata: json!({"day":DAY,"stream":STREAM,"segment_key":SEGMENT,"source":SOURCE,"sentence_id":1}),
            }],
            &solstone_core_entity::EncoderIdentity {
                id: "unresolved".to_owned(), sha256: "0".repeat(64), width: 256,
            },
        ).unwrap();
        fs::rename(
            root.join("entities/person"),
            root.join("entities/guest-folder"),
        )
        .unwrap();
        fs::rename(
            root.join("entities/owner"),
            root.join("entities/owner-folder"),
        )
        .unwrap();
        let app = router(root.to_path_buf());
        for (policy, method, usable) in [
            (1, "acoustic", false),
            (2, "acoustic", automatic),
            (2, "user_assigned", true),
            (2, "candidate", false),
        ] {
            set_labels(
                root,
                json!({"source":SOURCE,"attribution_policy":policy,
                    "candidate_evidence":[{"entity_id":"person","sources":["speakers"]}],
                    "labels":[{"sentence_id":1,"method":method,"confidence":"high","speaker":"person","attribution_policy":policy}]
                }),
            );
            assert_guest_status(&app, usable).await;
        }
        set_labels(
            root,
            json!({"labels":[{"sentence_id":1,"method":"user_assigned","speaker":"person"}]}),
        );
        assert_guest_status(&app, true).await;
        fs::remove_file(root.join("entities/owner-folder/owner_centroid.npz")).unwrap();
        assert_guest_status(&app, false).await;
        publish_owner_glow(root);
        assert_guest_status(
            &app,
            cfg!(feature = "glow-dev") || solstone_core_segment::glow::ENABLED,
        )
        .await;
        assert!(!root.join("awareness/voiceprint_evidence.json").exists());
    }
}

async fn assert_guest_status(app: &axum::Router, usable: bool) {
    for path in [
        "/app/speakers/api/speakers/known",
        "/app/speakers/api/status",
    ] {
        let (status, data) = get(app.clone(), path).await;
        assert_eq!(status, StatusCode::OK, "{data}");
        let speaker = data["speakers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["entity_id"] == "person")
            .unwrap();
        assert_eq!(speaker["embedding_count"], 1);
        assert_eq!(speaker["usable"], usable, "{path}: {speaker}");
    }
}

fn publish_owner_glow(root: &Path) {
    let id = "12345678-abcd-abcd-abcd-123456789012";
    let key = "150000_60";
    let dir = root.join("chronicle").join(DAY).join(STREAM).join(key);
    let receipts = root.join("config/glow/received");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(&receipts).unwrap();
    let manifest=json!({"id":id,"owner":true,"source":"glow","opened_at":"2026-08-08T15:00:00Z","duration_ms":1000,
        "text":"","typing_ms":[],"media":[{"kind":"voice","file":"glow-0.gwav","at_ms":0}]}).to_string();
    fs::write(dir.join("glow.json"), &manifest).unwrap();
    fs::write(dir.join("events.jsonl"),json!({"record_type":"device_ingest","source":"glow","day":DAY,
        "stream":STREAM,"segment":key,"cid":"test","files":[{"written":"glow.json","size":manifest.len(),
        "sha256":format!("{:x}",Sha256::digest(manifest.as_bytes()))}]}).to_string()).unwrap();
    fs::write(
        receipts.join(id),
        json!({"done":true,"day":DAY,"stream":STREAM,"key":key,"cid":"test"}).to_string(),
    )
    .unwrap();
    let header = json!({"raw":"glow-0.gwav","speaker_evidence_version":"windowed-slots-v1",
       "speaker_evidence":"single","speaker_evidence_multi_fraction":0.0,"_solstone_processing":{"state":"analyzed"}});
    fs::write(
        dir.join("glow-0.gtext"),
        format!("{header}\n{}", json!({"sentence_id":1})),
    )
    .unwrap();
    write_embeddings(&dir.join("glow-0.gnpz"), &[unit(0., 1.)]);
}

/// A line in no one's voice, with two people it could be, and its folder.
fn teachable() -> (Journal, PathBuf) {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("old", false);
    journal.entity("new", false);
    journal.owner_centroid();
    journal.segment_at(SEGMENT, json!({"labels":[]}), unit(0.0, 1.0));
    let segment = journal
        .0
        .join("chronicle")
        .join(DAY)
        .join(STREAM)
        .join(SEGMENT);
    (journal, segment)
}

async fn assign(journal: &Journal, speaker: &str) -> (StatusCode, Value) {
    call(
        router(journal.0.clone()),
        "/app/speakers/api/assign-attribution",
        teaching(request(), speaker),
    )
    .await
}

fn say(journal: &Journal, segment: &Path, speaker: Option<&str>) {
    use solstone_core_speaker_resolve::owner_line_labels::{
        LineSpeaker, OwnerLine, set_owner_line_labels,
    };
    let line = OwnerLine {
        segment_dir: segment.to_path_buf(),
        source: SOURCE.to_owned(),
        sentence_id: 1,
    };
    let speaker = speaker.map_or(LineSpeaker::Unknown, |id| {
        LineSpeaker::Person(id.to_owned())
    });
    set_owner_line_labels(&journal.0, &[line], &speaker).expect("the owner's answer");
}

/// How many samples `id` has.
fn sample_count(journal: &Journal, id: &str) -> usize {
    solstone_core_entity::try_load_entity_voiceprints_file(&journal.0, id)
        .expect("samples")
        .map_or(0, |archive| archive.rows)
}

fn label_speaker(segment: &Path) -> Value {
    let bytes = fs::read(segment.join("talents/speaker_labels.json")).expect("labels");
    let labels: Value = serde_json::from_slice(&bytes).expect("valid labels");
    labels["labels"][0]["speaker"].clone()
}

/// The answer on the line: none, "I don't know", or a person.
fn answered(segment: &Path) -> Option<Option<String>> {
    solstone_core_transcripts::load_who_spoke(segment, Some(SOURCE), None)
        .owner_set
        .remove(&1)
        .map(|answer| answer.speaker)
}

#[tokio::test]
async fn correcting_a_taught_line_takes_its_sample_back_and_teaches_no_one() {
    let (journal, segment) = teachable();
    let (status, body) = assign(&journal, "old").await;
    assert_eq!(
        (status, &body["status"]),
        (StatusCode::OK, &json!("assigned")),
        "{body}"
    );
    assert_eq!(sample_count(&journal, "old"), 1);

    let mut correct = request();
    correct["new_speaker"] = json!("new");
    let (status, body) = call(
        router(journal.0.clone()),
        "/app/speakers/api/correct-attribution",
        correct,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(who_spoke(&segment).as_deref(), Some("new"));
    assert_eq!(sample_count(&journal, "old"), 0);
    assert_eq!(sample_count(&journal, "new"), 0);
    assert_eq!(label_speaker(&segment), Value::Null);

    // The line can be taught to the person it now names, and to no one else.
    let before = content_snapshot(&journal.0);
    let (status, body) = assign(&journal, "old").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(
        body["reason_code"], "speaker_attribution_state_invalid",
        "{body}"
    );
    assert_eq!(content_snapshot(&journal.0), before);
    let (status, body) = assign(&journal, "new").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(sample_count(&journal, "new"), 1);
    assert_eq!(label_speaker(&segment), "new");
    assert_eq!(who_spoke(&segment).as_deref(), Some("new"));
}

#[tokio::test]
async fn teaching_a_line_answered_i_dont_know_replaces_that_answer() {
    let (journal, segment) = teachable();
    say(&journal, &segment, None);
    assert_eq!(answered(&segment), Some(None));

    // While any of the files can't be saved, the answer stays and nothing is
    // taught.
    let talents = segment.join("talents");
    for lock in [
        talents.join("owner_line_labels.json.lock"),
        journal.0.join("entities/old/voiceprints.npz.lock"),
        talents.join("speaker_corrections.json.lock"),
        talents.join("speaker_labels.json.lock"),
    ] {
        let _ = fs::remove_file(&lock);
        fs::create_dir(&lock).expect("a folder where the lock goes");
        let (status, body) = assign(&journal, "old").await;
        assert!(!status.is_success(), "{lock:?}: {body}");
        assert_eq!(answered(&segment), Some(None), "{lock:?}");
        assert_eq!(sample_count(&journal, "old"), 0, "{lock:?}");
        assert_eq!(label_speaker(&segment), Value::Null, "{lock:?}");
        let log = solstone_core_speaker_id::corrections::read_corrections(&segment);
        assert_eq!(log.expect("corrections"), Vec::<Value>::new(), "{lock:?}");
        fs::remove_dir(&lock).expect("the lock is free");
    }

    let (status, body) = assign(&journal, "old").await;
    assert_eq!(
        (status, &body["status"]),
        (StatusCode::OK, &json!("assigned")),
        "{body}"
    );
    assert_eq!(answered(&segment), None);
    assert_eq!(label_speaker(&segment), "old");
    assert_eq!(sample_count(&journal, "old"), 1);
}

/// Answers given before a correction took teaching back can sit over a label
/// that still teaches.
#[tokio::test]
async fn an_older_answer_over_a_taught_line_is_not_taken_for_agreement() {
    let taught = json!({"labels":[
        {"sentence_id":1,"speaker":"old","confidence":"high","method":"user_assigned"}
    ]});
    for (answer, status, reason, left) in [
        (None, StatusCode::OK, None, None),
        (
            Some("new"),
            StatusCode::BAD_REQUEST,
            Some("speaker_attribution_state_invalid"),
            Some(Some("new".to_owned())),
        ),
    ] {
        let (journal, segment) = teachable();
        say(&journal, &segment, answer);
        set_labels(&journal.0, taught.clone());
        let (got, body) = assign(&journal, "old").await;
        assert_eq!(got, status, "{answer:?}: {body}");
        match reason {
            Some(reason) => assert_eq!(body["reason_code"], reason, "{body}"),
            None => assert_eq!(body["status"], "already_assigned", "{body}"),
        }
        assert_eq!(answered(&segment), left, "{answer:?}");
    }
}

#[tokio::test]
async fn a_line_whose_answers_cannot_be_read_is_not_taught() {
    let (journal, segment) = teachable();
    fs::write(segment.join("talents/owner_line_labels.json"), "{").expect("damaged answers");
    let before = content_snapshot(&journal.0);
    let (status, body) = assign(&journal, "old").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(
        body["reason_code"], "owner_line_answers_unreadable",
        "{body}"
    );
    assert_eq!(content_snapshot(&journal.0), before);
}
