// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Focused mutation-route contracts for the speakers CLI surface.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use solstone_core_convey_shell::router;
use solstone_core_entity::{EncoderIdentity, VoiceprintItem, save_voiceprints_batch};
use solstone_core_speaker_resolve::OWNER_IDENTITY_INVALID_REASON;
use tower::ServiceExt;

use super::support::{
    PERSON_ADMISSION_DAY, PERSON_ADMISSION_SEGMENT, PERSON_ADMISSION_SOURCE,
    PERSON_ADMISSION_STREAM, PersonAdmissionMode, build_person_admission_journal, snapshot_files,
    write_embeddings_npz,
};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct Journal(PathBuf);

impl Journal {
    fn new() -> Self {
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "solstone-speakers-cli-mutation-{}-{nanos}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("chronicle")).expect("chronicle");
        fs::create_dir_all(root.join("entities")).expect("entities");
        fs::create_dir_all(root.join("config")).expect("config");
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1}}"#,
        )
        .expect("config");
        Self(root)
    }
    fn entity(&self, id: &str, principal: bool) {
        self.named_entity(id, id, principal);
    }
    fn named_entity(&self, id: &str, name: &str, principal: bool) {
        fs::create_dir_all(self.0.join("entities").join(id)).expect("entity dir");
        fs::write(
            self.0.join("entities").join(id).join("entity.json"),
            serde_json::to_vec(
                &json!({"id":id,"name":name,"type":"Person","is_principal":principal}),
            )
            .expect("json"),
        )
        .expect("entity");
    }
    fn voiceprint(&self, id: &str) {
        let mut embedding = vec![0.0; 256];
        embedding[1] = 1.0;
        save_voiceprints_batch(
            &self.0,
            id,
            &[VoiceprintItem {
                embedding,
                metadata: json!({
                    "day":"20260808",
                    "segment_key":id,
                    "source":"audio",
                    "sentence_id":1,
                }),
            }],
            &resolve_names_encoder(),
        )
        .expect("voiceprint");
    }
    fn owner_centroid(&self) {
        let mut centroid = vec![0.0; 256];
        centroid[0] = 1.0;
        solstone_core_speaker_resolve::owner_centroid::write_owner_centroid(
            &self.0,
            "owner",
            &solstone_core_speaker_resolve::owner_centroid::OwnerCentroidWriteInput {
                centroid,
                cluster_size: 5,
                timestamp: "2026-08-08T00:00:00Z".to_owned(),
                evidence_tier: "standard".to_owned(),
            },
        )
        .expect("owner centroid");
    }
}

fn resolve_names_encoder() -> EncoderIdentity {
    EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
        width: 256,
    }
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

impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn call(app: axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            Request::post(uri)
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

async fn call_get(app: axum::Router, uri: &str) -> (StatusCode, Value) {
    let response = app
        .oneshot(Request::get(uri).body(Body::empty()).expect("request"))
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

fn content_snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn collect(root: &Path, directory: &Path, snapshot: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(directory).expect("journal directory reads") {
            let entry = entry.expect("journal entry reads");
            let path = entry.path();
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
async fn ac7_resolve_names_defaults_to_dry_run_and_returns_native_stats() {
    let journal = Journal::new();
    journal.named_entity("alias", "Alex", false);
    journal.named_entity("canonical", "Alex Smith", false);
    journal.voiceprint("alias");
    journal.voiceprint("canonical");
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/resolve-names",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert!(value.get("reason_code").is_none());
    for key in [
        "entities_with_voiceprints",
        "pairs_compared",
        "matches_found",
        "auto_merged",
        "ambiguous",
        "errors",
    ] {
        assert!(value.get(key).is_some(), "missing {key}: {value}");
    }
    assert_eq!(value["auto_merged"][0]["alias"], "Alex");
    assert_eq!(value["auto_merged"][0]["canonical"], "Alex Smith");
    assert!(journal.0.join("entities/alias").exists());
    assert!(journal.0.join("entities/canonical").exists());
}

#[tokio::test]
async fn resolve_names_commit_merges_ready_candidate() {
    let journal = Journal::new();
    journal.named_entity("alias", "Alex", false);
    journal.named_entity("canonical", "Alex Smith", false);
    journal.voiceprint("alias");
    journal.voiceprint("canonical");
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/resolve-names",
        json!({"commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["errors"], json!([]));
    assert_eq!(value["auto_merged"][0]["alias"], "Alex");
    assert!(!journal.0.join("entities/alias").exists());
    let canonical: Value = serde_json::from_slice(
        &fs::read(journal.0.join("entities/canonical/entity.json")).expect("canonical"),
    )
    .expect("identity json");
    assert_eq!(canonical["aka"], json!(["Alex"]));
}

#[tokio::test]
async fn reject_cli_records_the_same_rejection_as_the_browser() {
    let journal = Journal::new();
    journal.entity("owner", true);
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    save_owner_candidate(
        &journal.0,
        &solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
            centroid: vec![1.0; 256],
            cluster_size: 2,
            threshold: 0.5,
            version: "v1".to_owned(),
            evidence_tier: "standard".to_owned(),
        },
    )
    .expect("candidate");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({"voiceprint":{"status":"candidate","detected_at":"v1","candidate_cluster_id":7,"samples":[]}}).to_string(),
    )
    .expect("awareness");

    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/reject-cli",
        json!({"version": "v1"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["status"], "rejected");
    assert_eq!(value["cooldown_days"], 14);
    assert!(value["next_look_after"].is_string(), "{value}");
    assert!(!journal.0.join("awareness/owner_candidate.npz").exists());

    let awareness: Value =
        serde_json::from_slice(&fs::read(journal.0.join("awareness/current.json")).unwrap())
            .unwrap();
    let voiceprint = &awareness["voiceprint"];
    assert_eq!(voiceprint["status"], "rejected", "{awareness}");
    assert!(voiceprint["rejected_at"].is_string(), "{awareness}");
    assert!(voiceprint.get("detected_at").is_none(), "{awareness}");
    assert_eq!(voiceprint["rejected_candidates"][0]["cluster_id"], 7);

    let (status, owner) =
        get_call(router(journal.0.clone()), "/app/speakers/api/owner/status").await;
    assert_eq!(status, StatusCode::OK, "{owner}");
    assert_eq!(owner["reason"], "cooldown", "{owner}");
    assert!(owner["next_look_after"].is_string(), "{owner}");
}

#[tokio::test]
async fn undo_removes_the_saved_voice_and_refuses_when_there_is_none() {
    let journal = Journal::new();
    journal.entity("owner", true);
    let mut centroid = vec![0.0_f32; 256];
    centroid[0] = 1.0;
    solstone_core_speaker_resolve::owner_centroid::write_owner_centroid(
        &journal.0,
        "owner",
        &solstone_core_speaker_resolve::owner_centroid::OwnerCentroidWriteInput {
            centroid,
            cluster_size: 40,
            timestamp: "2026-10-01T12:00:00+00:00".to_owned(),
            evidence_tier: "standard".to_owned(),
        },
    )
    .expect("centroid");

    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/undo",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["status"], "none");
    assert_eq!(value["relabel"]["kind"], "undo", "{value}");
    assert!(
        !solstone_core_speaker_resolve::owner_centroid::owner_centroid_file(&journal.0, "owner")
            .unwrap()
            .exists()
    );

    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/undo",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{value}");
    assert_eq!(value["reason_code"], "speaker_owner_voice_missing");
}

#[tokio::test]
async fn reject_cli_missing_version_refuses_with_bad_request() {
    let journal = Journal::new();
    journal.entity("owner", true);
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/reject-cli",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(value["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn confirm_cli_refuses_in_place_with_review_required() {
    let journal = Journal::new();
    journal.entity("owner", true);
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/confirm-cli",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(value["reason_code"], "review_required");
}

#[tokio::test]
async fn tag_cli_uses_the_admitted_owner_and_refuses_invalid_identity_without_writes() {
    for mode in [
        PersonAdmissionMode::MissingTypePrincipal,
        PersonAdmissionMode::CollisionLoserPrincipal,
    ] {
        let journal = build_person_admission_journal(mode);
        let before = content_snapshot(journal.root());
        let (actual_status, response) = call(
            router(journal.root().to_path_buf()),
            "/app/speakers/api/owner/tag-cli",
            json!({"day":"20260808","stream_layout":"named","stream":"main","segment_key":"120000_1","source":"audio","sentence_id":1}),
        )
        .await;
        assert_eq!(actual_status, StatusCode::CONFLICT, "{response}");
        assert_eq!(response["reason_code"], "speaker_owner_identity_invalid");
        assert_eq!(content_snapshot(journal.root()), before);
    }

    let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
    let (status, response) = call(
        router(journal.root().to_path_buf()),
        "/app/speakers/api/owner/tag-cli",
        json!({"day":"20260808","stream_layout":"named","stream":"main","segment_key":"120000_1","source":"audio","sentence_id":1}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["status"], "assigned");
    assert_eq!(response["speaker"], "owner");
}

#[tokio::test]
async fn backfill_reports_invalid_owner_as_a_structured_error_without_writes() {
    let journal = build_person_admission_journal(PersonAdmissionMode::MissingTypePrincipal);
    let _before = snapshot_files(journal.root());

    let (status, response) = call(
        router(journal.root().to_path_buf()),
        "/app/speakers/api/backfill",
        json!({"commit":true,"reattribute":true}),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{response}");
    let op_id = response["operation_id"]
        .as_str()
        .expect("operation_id")
        .to_owned();

    let mut current_status = response;
    while current_status["status"] == "active_preparing"
        || current_status["status"] == "active_running"
    {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        let (status, resp) = call_get(
            router(journal.root().to_path_buf()),
            &format!("/app/speakers/api/backfill/operations/{op_id}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{resp}");
        current_status = resp;
    }

    assert_eq!(current_status["completed_count"], 0, "{current_status}");
    assert_eq!(current_status["error_count"], 1, "{current_status}");
    assert_eq!(
        current_status["error_segments"][0]["detail"],
        OWNER_IDENTITY_INVALID_REASON
    );
    assert_eq!(
        current_status["error_segments"][0]["segment"]["day"],
        PERSON_ADMISSION_DAY
    );
}

#[tokio::test]
async fn backfill_last_seen_skips_ineligible_speaker_voiceprints() {
    let journal = build_person_admission_journal(PersonAdmissionMode::Valid);
    let encoder = solstone_core_entity::EncoderIdentity {
        id: "test".to_owned(),
        sha256: "0".repeat(64),
        width: 256,
    };
    for entity_id in ["person", "tool"] {
        solstone_core_entity::save_voiceprints_batch(
            journal.root(),
            entity_id,
            &[solstone_core_entity::VoiceprintItem {
                embedding: vec![1.0; 256],
                metadata: json!({"day":PERSON_ADMISSION_DAY,"stream":PERSON_ADMISSION_STREAM,"segment_key":PERSON_ADMISSION_SEGMENT,"source":PERSON_ADMISSION_SOURCE,"sentence_id":1}),
            }],
            &encoder,
        )
        .expect("voiceprint writes");
    }
    fs::write(
        journal.segment().join("talents/speaker_labels.json"),
        json!({"labels":[
            {"sentence_id":1,"speaker":"person"},
            {"sentence_id":2,"speaker":"tool"}
        ]})
        .to_string(),
    )
    .expect("labels write");
    let tool_voiceprints =
        fs::read(journal.root().join("entities/tool/voiceprints.npz")).expect("tool voiceprints");

    let (status, response) = call(
        router(journal.root().to_path_buf()),
        "/app/speakers/api/backfill-last-seen",
        json!({"commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["skipped_ineligible_count"], 1);
    assert_eq!(response["skipped_ineligible"], json!(["tool"]));
    assert_eq!(
        fs::read(journal.root().join("entities/tool/voiceprints.npz")).expect("tool voiceprints"),
        tool_voiceprints
    );
}

#[tokio::test]
async fn wipe_is_safe_by_default_and_moves_to_the_trash_only_on_commit() {
    let journal = Journal::new();
    let file = journal
        .0
        .join("chronicle/20260101/stream/120000_60/mic_audio.npz");
    fs::create_dir_all(file.parent().expect("parent")).expect("segment");
    fs::write(&file, b"synthetic").expect("embedding");
    let (status, dry_run) = call(
        router(journal.0.clone()),
        "/app/speakers/api/wipe",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(dry_run["dry_run"], true);
    assert!(file.exists());
    let (status, committed) = call(
        router(journal.0.clone()),
        "/app/speakers/api/wipe",
        json!({"commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{committed}");
    assert_eq!(committed["dry_run"], false);
    assert_eq!(committed["total_files"], 1);
    assert!(committed["trash"]["id"].is_string(), "{committed}");
    assert!(committed["trash"]["erase_at"].is_string(), "{committed}");
    assert!(!file.exists());

    fs::write(&file, b"synthetic").expect("embedding");
    let (status, erased) = call(
        router(journal.0.clone()),
        "/app/speakers/api/wipe",
        json!({"commit":true,"erase":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{erased}");
    assert_eq!(erased["erased"], true, "{erased}");
    assert!(erased.get("trash").is_none(), "{erased}");
    assert!(!file.exists());
}

#[tokio::test]
async fn merge_names_projects_preflight_failure_reason_codes() {
    let journal = Journal::new();
    journal.entity("one", false);
    let app = router(journal.0.clone());
    let (status, missing) = call(
        app.clone(),
        "/app/speakers/api/merge-names",
        json!({"alias":"missing","canonical":"one"}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing["reason_code"], "speaker_not_found");
    let (status, same) = call(
        app,
        "/app/speakers/api/merge-names",
        json!({"alias":"one","canonical":"one"}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(same["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn merge_names_ready_path_returns_native_counts() {
    let journal = Journal::new();
    journal.entity("alias", false);
    journal.entity("canonical", false);
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/merge-names",
        json!({"alias":"alias","canonical":"canonical"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["status"], "preview");
    assert_eq!(value["preview"]["voiceprints_added"], 0);
    assert!(journal.0.join("entities/alias/entity.json").exists());
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/merge-names",
        json!({"alias":"alias","canonical":"canonical","commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["merged"], true);
    assert!(value["voiceprints_merged"].is_number());
    assert!(value["segments_scanned"].is_number());
}

#[tokio::test]
async fn link_import_keeps_a_label_written_while_it_waited() {
    let journal = Journal::new();
    journal.named_entity("target", "Target Person", false);
    let root = journal.0.clone();
    let (held, wait) = std::sync::mpsc::channel();
    // Another writer has the entities when the link is asked for, and labels
    // this one before letting go.
    let writer = std::thread::spawn(move || {
        let trust = solstone_core_entity::hold_entity_trust_lock(&root).expect("lock");
        held.send(()).expect("held");
        std::thread::sleep(std::time::Duration::from_millis(300));
        fs::write(
            root.join("entities/target/entity.json"),
            json!({"id":"target","name":"Target Person","type":"Person",
                "label":{"text":"neighbor","set_by":"owner","at":1}})
            .to_string(),
        )
        .expect("label");
        drop(trust);
    });
    wait.recv().expect("held");
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/link-import",
        json!({"entity_id":"target","name":"Tee Person"}),
    )
    .await;
    writer.join().expect("writer");
    assert_eq!(status, StatusCode::OK, "{value}");
    let saved: Value =
        serde_json::from_slice(&fs::read(journal.0.join("entities/target/entity.json")).unwrap())
            .unwrap();
    assert_eq!(saved["aka"], json!(["Tee Person"]));
    assert_eq!(saved["label"]["text"], "neighbor");
}

#[tokio::test]
async fn link_import_rejects_ambiguous_alias_conflict() {
    // Polarity guard — green before and after the wave; reddens if this caller is
    // moved to the public find_matching_entity wrapper instead of the detailed entry point.
    let journal = Journal::new();
    journal.named_entity("target", "Target Person", false);
    journal.named_entity("sam-one", "Sam Person", false);
    journal.named_entity("sam-two", "Sam Person", false);
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/link-import",
        json!({"entity_id":"target","name":"Sam Person"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{value}");
    assert_eq!(value["reason_code"], "entity_alias_conflict");
}

#[tokio::test]
async fn tag_cli_mutates_direct_and_named_twins_independently() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.voiceprint("owner");

    let direct_dir = journal.0.join("chronicle/20260808/120000_1");
    fs::create_dir_all(direct_dir.join("talents")).expect("direct talents");
    fs::write(
        direct_dir.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"sentence_id\":1,\"text\":\"direct hello\"}\n",
    )
    .expect("direct transcript");
    write_embeddings_npz(&direct_dir.join("audio.npz"), 1, true, 0);
    fs::write(
        direct_dir.join("talents/speaker_labels.json"),
        json!({"labels":[{"sentence_id":1,"text":"direct"}]}).to_string(),
    )
    .expect("direct labels");

    let named_dir = journal.0.join("chronicle/20260808/_default/120000_1");
    fs::create_dir_all(named_dir.join("talents")).expect("named talents");
    fs::write(
        named_dir.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"sentence_id\":1,\"text\":\"named hello\"}\n",
    )
    .expect("named transcript");
    write_embeddings_npz(&named_dir.join("audio.npz"), 1, true, 1);
    fs::write(
        named_dir.join("talents/speaker_labels.json"),
        json!({"labels":[{"sentence_id":1,"text":"named"}]}).to_string(),
    )
    .expect("named labels");

    let named_snapshot = crate::support::snapshot_files(&named_dir);

    // 1. Direct tag
    let (status, response) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/tag-cli",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment_key": "120000_1",
            "sentence_id": 1,
            "source": "audio",
            "stream_layout": "direct",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["status"], "assigned");
    assert_eq!(response["stream_layout"], "direct");
    assert_eq!(
        crate::support::snapshot_files(&named_dir),
        named_snapshot,
        "named twin was modified by direct tag"
    );
    let direct_labels: Value = serde_json::from_str(
        &fs::read_to_string(direct_dir.join("talents/speaker_labels.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(direct_labels["labels"][0]["speaker"], "owner");
    assert!(
        has_voiceprint_metadata(
            &journal.0, "owner", "20260808", "_default", "120000_1", "direct"
        ),
        "direct voiceprint present after direct tag"
    );
    assert!(
        !has_voiceprint_metadata(
            &journal.0, "owner", "20260808", "_default", "120000_1", "named"
        ),
        "named voiceprint absent before named tag"
    );

    // 2. Named tag
    let direct_snapshot = crate::support::snapshot_files(&direct_dir);
    let (status, response) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/tag-cli",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment_key": "120000_1",
            "sentence_id": 1,
            "source": "audio",
            "stream_layout": "named",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["status"], "assigned");
    assert_eq!(response["stream_layout"], "named");
    assert_eq!(
        crate::support::snapshot_files(&direct_dir),
        direct_snapshot,
        "direct twin was modified by named tag"
    );
    let named_labels: Value = serde_json::from_str(
        &fs::read_to_string(named_dir.join("talents/speaker_labels.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(named_labels["labels"][0]["speaker"], "owner");
    assert!(
        has_voiceprint_metadata(
            &journal.0, "owner", "20260808", "_default", "120000_1", "direct"
        ),
        "direct voiceprint still present after named tag"
    );
    assert!(
        has_voiceprint_metadata(
            &journal.0, "owner", "20260808", "_default", "120000_1", "named"
        ),
        "named voiceprint present after named tag"
    );

    // 3. Collapse refusal in both directions
    let direct_only_dir = journal.0.join("chronicle/20260808/120000_direct_only");
    fs::create_dir_all(direct_only_dir.join("talents")).expect("direct only");
    fs::write(
        direct_only_dir.join("talents/speaker_labels.json"),
        json!({"labels":[{"sentence_id":1}]}).to_string(),
    )
    .expect("labels");
    let before = crate::support::snapshot_files(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/tag-cli",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment_key": "120000_direct_only",
            "sentence_id": 1,
            "source": "audio",
            "stream_layout": "named",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_review_unavailable");
    assert_eq!(crate::support::snapshot_files(&journal.0), before);

    let named_only_dir = journal
        .0
        .join("chronicle/20260808/_default/120000_named_only");
    fs::create_dir_all(named_only_dir.join("talents")).expect("named only");
    fs::write(
        named_only_dir.join("talents/speaker_labels.json"),
        json!({"labels":[{"sentence_id":1}]}).to_string(),
    )
    .expect("labels");
    let before = crate::support::snapshot_files(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/tag-cli",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment_key": "120000_named_only",
            "sentence_id": 1,
            "source": "audio",
            "stream_layout": "direct",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_review_unavailable");
    assert_eq!(crate::support::snapshot_files(&journal.0), before);
}

#[tokio::test]
async fn attribute_segment_mutates_direct_and_named_twins_independently() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.voiceprint("owner");
    journal.owner_centroid();

    let direct_dir = journal.0.join("chronicle/20260808/120000_1");
    fs::create_dir_all(&direct_dir).expect("direct");
    fs::write(
        direct_dir.join("audio.jsonl"),
        "{\"sentence_id\":1,\"text\":\"direct hello\"}\n",
    )
    .expect("direct transcript");
    write_embeddings_npz(&direct_dir.join("audio.npz"), 1, true, 0);

    let named_dir = journal.0.join("chronicle/20260808/_default/120000_1");
    fs::create_dir_all(&named_dir).expect("named");
    fs::write(
        named_dir.join("audio.jsonl"),
        "{\"sentence_id\":1,\"text\":\"named hello\"}\n",
    )
    .expect("named transcript");
    write_embeddings_npz(&named_dir.join("audio.npz"), 1, true, 1);

    let named_snapshot = crate::support::snapshot_files(&named_dir);

    // 1. Direct attribute
    let (status, response) = call(
        router(journal.0.clone()),
        "/app/speakers/api/attribute-segment",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment": "120000_1",
            "stream_layout": "direct",
            "commit": true,
            "save": true,
            "accumulate": true,
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["stream_layout"], "direct");
    assert_eq!(response["segment_key"], "120000_1");
    assert_eq!(
        crate::support::snapshot_files(&named_dir),
        named_snapshot,
        "named twin was modified by direct attribute"
    );
    assert!(direct_dir.join("talents/speaker_labels.json").is_file());

    // 2. Named attribute
    let direct_snapshot = crate::support::snapshot_files(&direct_dir);
    let (status, response) = call(
        router(journal.0.clone()),
        "/app/speakers/api/attribute-segment",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment": "120000_1",
            "stream_layout": "named",
            "commit": true,
            "save": true,
            "accumulate": true,
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["stream_layout"], "named");
    assert_eq!(response["segment_key"], "120000_1");
    assert_eq!(
        crate::support::snapshot_files(&direct_dir),
        direct_snapshot,
        "direct twin was modified by named attribute"
    );
    assert!(named_dir.join("talents/speaker_labels.json").is_file());

    // 3. Collapse refusal in both directions
    let direct_only_dir = journal.0.join("chronicle/20260808/120000_direct_only");
    fs::create_dir_all(&direct_only_dir).expect("direct only");
    fs::write(
        direct_only_dir.join("audio.jsonl"),
        "{\"sentence_id\":1,\"text\":\"direct\"}\n",
    )
    .expect("transcript");
    write_embeddings_npz(&direct_only_dir.join("audio.npz"), 1, true, 0);
    let before = crate::support::snapshot_files(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/attribute-segment",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment": "120000_direct_only",
            "stream_layout": "named",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_review_unavailable");
    assert_eq!(crate::support::snapshot_files(&journal.0), before);

    let named_only_dir = journal
        .0
        .join("chronicle/20260808/_default/120000_named_only");
    fs::create_dir_all(&named_only_dir).expect("named only");
    fs::write(
        named_only_dir.join("audio.jsonl"),
        "{\"sentence_id\":1,\"text\":\"named\"}\n",
    )
    .expect("transcript");
    write_embeddings_npz(&named_only_dir.join("audio.npz"), 1, true, 0);
    let before = crate::support::snapshot_files(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/attribute-segment",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment": "120000_named_only",
            "stream_layout": "direct",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_review_unavailable");
    assert_eq!(crate::support::snapshot_files(&journal.0), before);
}

#[tokio::test]
async fn review_cli_reads_a_direct_segment() {
    let journal = Journal::new();
    let segment = journal.0.join("chronicle/20260808/120000_1");
    fs::create_dir_all(&segment).expect("direct");
    fs::write(
        segment.join("audio.jsonl"),
        "{\"raw\":\"audio.flac\"}\n{\"text\":\"hello\"}\n",
    )
    .expect("transcript");
    let response = router(journal.0.clone())
        .oneshot(
            axum::http::Request::get(
                "/app/speakers/api/review-cli/20260808/_default/120000_1/audio?stream_layout=direct",
            )
            .body(axum::body::Body::empty())
            .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = serde_json::from_slice(
        &to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .expect("json");
    assert_eq!(body["success"], true, "{body}");
    assert_eq!(
        body["sentences"].as_array().map(Vec::len),
        Some(1),
        "{body}"
    );
}

#[tokio::test]
async fn tag_cli_malformed_stream_layout_is_not_named() {
    let journal = Journal::new();
    journal.entity("owner", true);
    for layout in [
        json!("Direct"),
        json!(""),
        json!(true),
        json!(1),
        Value::Null,
    ] {
        let before = crate::support::snapshot_files(&journal.0);
        let (status, refused) = call(
            router(journal.0.clone()),
            "/app/speakers/api/owner/tag-cli",
            json!({
                "day": "20260808",
                "stream": "main",
                "segment_key": "120000_1",
                "sentence_id": 1,
                "source": "audio",
                "stream_layout": layout,
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert_eq!(refused["reason_code"], "invalid_segment_or_stream");
        assert_eq!(crate::support::snapshot_files(&journal.0), before);
    }

    // Missing stream_layout field
    let before = crate::support::snapshot_files(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/tag-cli",
        json!({
            "day": "20260808",
            "stream": "main",
            "segment_key": "120000_1",
            "sentence_id": 1,
            "source": "audio",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(refused["reason_code"], "invalid_segment_or_stream");
    assert_eq!(crate::support::snapshot_files(&journal.0), before);
}

#[tokio::test]
async fn attribute_segment_malformed_stream_layout_is_not_named() {
    let journal = Journal::new();
    journal.entity("owner", true);
    for layout in [
        json!("Direct"),
        json!(""),
        json!(true),
        json!(1),
        Value::Null,
    ] {
        let before = crate::support::snapshot_files(&journal.0);
        let (status, refused) = call(
            router(journal.0.clone()),
            "/app/speakers/api/attribute-segment",
            json!({
                "day": "20260808",
                "stream": "_default",
                "segment": "120000_1",
                "stream_layout": layout,
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert_eq!(refused["reason_code"], "invalid_segment_or_stream");
        assert_eq!(crate::support::snapshot_files(&journal.0), before);
    }

    // Missing stream_layout field
    let before = crate::support::snapshot_files(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/attribute-segment",
        json!({
            "day": "20260808",
            "stream": "_default",
            "segment": "120000_1",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(refused["reason_code"], "invalid_segment_or_stream");
    assert_eq!(crate::support::snapshot_files(&journal.0), before);
}

#[tokio::test]
async fn backfill_last_seen_reads_direct_labels_and_preflights_all_labels_before_writes() {
    let journal = Journal::new();
    fs::write(
        journal.0.join("config/journal.json"),
        br#"{"setup":{"completed_at":1},"identity":{"timezone":"America/Denver"}}"#,
    )
    .expect("config");
    journal.entity("owner", false);
    journal.voiceprint("owner");
    let direct = journal.0.join("chronicle/20260808/120000_1/talents");
    fs::create_dir_all(&direct).expect("direct talents create");
    fs::write(
        direct.join("speaker_labels.json"),
        json!({"labels":[{"sentence_id":1,"speaker":"owner"}]}).to_string(),
    )
    .expect("direct labels write");

    let (status, result) = call(
        router(journal.0.clone()),
        "/app/speakers/api/backfill-last-seen",
        json!({"commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["labels_read"], 1, "{result}");
    assert_eq!(result["rows_written"], 1, "{result}");
    let rows = solstone_core_entity::load_entity_voiceprints_file(&journal.0, "owner")
        .expect("voiceprints remain readable");
    let metadata: Value = serde_json::from_str(&rows.metadata[0]).expect("metadata parses");
    // The segment's wall time is read in the owner's timezone:
    // 20260808 12:00:00 in America/Denver.
    assert_eq!(metadata["last_seen_ts"], 1_786_212_000_000i64);

    let invalid = journal.0.join("chronicle/20260809/main/120000_1/talents");
    fs::create_dir_all(&invalid).expect("invalid segment creates");
    fs::write(invalid.join("speaker_labels.json"), b"not json").expect("invalid labels write");
    let before = crate::support::snapshot_files(&journal.0);
    let (status, refused) = call(
        router(journal.0.clone()),
        "/app/speakers/api/backfill-last-seen",
        json!({"commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{refused}");
    assert_eq!(refused["reason_code"], "speaker_command_failed");
    assert_eq!(crate::support::snapshot_files(&journal.0), before);
}

async fn get_call(app: axum::Router, uri: &str) -> (StatusCode, Value) {
    let response = app
        .oneshot(Request::get(uri).body(Body::empty()).expect("request"))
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

#[tokio::test]
async fn owner_status_unbound_on_identities_only_legacy_samples() {
    let journal = Journal::new();
    journal.entity("owner", true);
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness dir");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "20260808T120000Z",
                "samples": [
                    {
                        "day": "20260808",
                        "stream": "main",
                        "segment_key": "120000_1",
                        "sentence_id": 1,
                        "source": "audio",
                        "stream_layout": "standard"
                    }
                ]
            }
        })
        .to_string(),
    )
    .expect("awareness write");

    let mut centroid = vec![0.0; 256];
    centroid[0] = 1.0;
    let candidate = solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
        centroid,
        cluster_size: 1,
        threshold: 0.5,
        version: "20260808T120000Z".to_owned(),
        evidence_tier: "evidentiary".to_owned(),
    };
    let _lock =
        solstone_core_speaker_resolve::owner_candidate::hold_owner_candidate_lock(&journal.0)
            .unwrap();
    solstone_core_speaker_resolve::owner_candidate::write_owner_candidate_in_lock_checked(
        &journal.0,
        &candidate,
        &|| Ok(()),
    )
    .unwrap();
    drop(_lock);

    let (status, value) =
        get_call(router(journal.0.clone()), "/app/speakers/api/owner/status").await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["status"], "candidate", "{value}");
    let samples = value["samples"].as_array().expect("samples array");
    assert_eq!(samples.len(), 1);
    assert_eq!(samples[0]["evidence_state"], "unbound");
    assert_eq!(samples[0]["artifact_eligible"], false);
}

#[tokio::test]
async fn owner_confirm_empty_body_refuses() {
    let journal = Journal::new();
    journal.entity("owner", true);
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness dir");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "20260808T120000Z",
                "samples": []
            }
        })
        .to_string(),
    )
    .expect("awareness write");

    let mut centroid = vec![0.0; 256];
    centroid[0] = 1.0;
    let candidate = solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
        centroid,
        cluster_size: 1,
        threshold: 0.5,
        version: "20260808T120000Z".to_owned(),
        evidence_tier: "evidentiary".to_owned(),
    };
    let _lock =
        solstone_core_speaker_resolve::owner_candidate::hold_owner_candidate_lock(&journal.0)
            .unwrap();
    solstone_core_speaker_resolve::owner_candidate::write_owner_candidate_in_lock_checked(
        &journal.0,
        &candidate,
        &|| Ok(()),
    )
    .unwrap();
    drop(_lock);

    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/confirm",
        json!({}),
    )
    .await;
    assert!(status.is_client_error(), "{value}");
}

#[tokio::test]
async fn owner_set_aside_stale_version_refuses() {
    let journal = Journal::new();
    journal.entity("owner", true);
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness dir");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "20260808T120000Z",
                "samples": []
            }
        })
        .to_string(),
    )
    .expect("awareness write");

    let mut centroid = vec![0.0; 256];
    centroid[0] = 1.0;
    let candidate = solstone_core_speaker_resolve::owner_candidate::OwnerCandidate {
        centroid,
        cluster_size: 1,
        threshold: 0.5,
        version: "20260808T120000Z".to_owned(),
        evidence_tier: "evidentiary".to_owned(),
    };
    let _lock =
        solstone_core_speaker_resolve::owner_candidate::hold_owner_candidate_lock(&journal.0)
            .unwrap();
    solstone_core_speaker_resolve::owner_candidate::write_owner_candidate_in_lock_checked(
        &journal.0,
        &candidate,
        &|| Ok(()),
    )
    .unwrap();
    drop(_lock);

    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/set-aside",
        json!({"version": "20260807T000000Z_stale"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{value}");
    assert_eq!(value["reason_code"], "speaker_candidate_stale_version");
}

#[tokio::test]
async fn owner_reject_cli_missing_version_refuses() {
    let journal = Journal::new();
    journal.entity("owner", true);
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/owner/reject-cli",
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{value}");
    assert_eq!(value["reason_code"], "missing_required_field");
}

/// The pauses are one set for the whole program, and `reset` lets go of them
/// all, so the tests that use them take turns.
#[cfg(feature = "test-hooks")]
static PAUSES: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[cfg(feature = "test-hooks")]
#[tokio::test]
async fn test_hooks_pause_after_snapshot_concurrent_status_waits() {
    use solstone_core_convey_shell::speakers_owner_write::test_hooks;
    use solstone_core_speaker_resolve::owner_candidate::{
        OwnerCandidate, hold_owner_candidate_lock, write_owner_candidate_in_lock_checked,
    };

    let _turn = PAUSES.lock().await;
    test_hooks::reset();
    test_hooks::set_pause_after_snapshot(true);

    let journal = Journal::new();
    journal.entity("owner", true);

    let j_root = journal.0.clone();
    let writer_handle = std::thread::spawn(move || {
        let _lock = hold_owner_candidate_lock(&j_root).expect("candidate lock");
        let mut centroid = vec![0.0; 256];
        centroid[0] = 1.0;
        let candidate = OwnerCandidate {
            centroid,
            cluster_size: 3,
            threshold: 0.5,
            version: "20260808T120000Z".to_owned(),
            evidence_tier: "evidentiary".to_owned(),
        };
        write_owner_candidate_in_lock_checked(&j_root, &candidate, &|| Ok(()))
            .expect("write candidate");

        test_hooks::wait_if_pause_after_snapshot();

        fs::create_dir_all(j_root.join("awareness")).expect("awareness dir");
        fs::write(
            j_root.join("awareness/current.json"),
            json!({
                "voiceprint": {
                    "status": "candidate",
                    "detected_at": "20260808T120000Z",
                    "cluster_size": 3,
                    "evidence_tier": "evidentiary",
                    "samples": []
                }
            })
            .to_string(),
        )
        .expect("awareness write");
    });

    test_hooks::wait_entered_pause_after_snapshot(1);

    let j_root_get = journal.0.clone();
    let status_handle = tokio::spawn(async move {
        get_call(router(j_root_get), "/app/speakers/api/owner/status").await
    });

    // Give the status request a moment to spawn and attempt to acquire the candidate lock
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    test_hooks::set_pause_after_snapshot(false);
    writer_handle.join().expect("writer thread join");

    let (status, value) = status_handle.await.expect("status task join");
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["status"], "candidate", "{value}");
    assert_eq!(value["version"], "20260808T120000Z", "{value}");
    assert_ne!(value.get("review"), Some(&json!("incomplete")), "{value}");

    test_hooks::reset();
}

#[cfg(feature = "test-hooks")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_hooks_stale_confirm_cannot_clear_replacement() {
    use solstone_core_convey_shell::speakers_owner_write::test_hooks;
    use solstone_core_speaker_resolve::owner_candidate::{
        OwnerCandidate, hold_owner_candidate_lock, load_owner_candidate,
        write_owner_candidate_in_lock_checked,
    };

    let _turn = PAUSES.lock().await;
    test_hooks::reset();

    let journal = Journal::new();
    journal.entity("owner", true);

    // Initial candidate version A
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness dir");
    fs::write(
        journal.0.join("awareness/current.json"),
        json!({
            "voiceprint": {
                "status": "candidate",
                "detected_at": "20260808T100000Z",
                "samples": []
            }
        })
        .to_string(),
    )
    .expect("awareness write");

    let mut centroid_a = vec![0.0; 256];
    centroid_a[0] = 1.0;
    let candidate_a = OwnerCandidate {
        centroid: centroid_a,
        cluster_size: 1,
        threshold: 0.5,
        version: "20260808T100000Z".to_owned(),
        evidence_tier: "evidentiary".to_owned(),
    };
    {
        let _lock = hold_owner_candidate_lock(&journal.0).expect("candidate lock");
        write_owner_candidate_in_lock_checked(&journal.0, &candidate_a, &|| Ok(()))
            .expect("write candidate A");
    }

    test_hooks::set_hold_confirm_or_reject(true);

    let j_root = journal.0.clone();
    let confirm_handle = tokio::spawn(async move {
        call(
            router(j_root),
            "/app/speakers/api/owner/confirm",
            json!({
                "version": "20260808T100000Z",
                "samples": []
            }),
        )
        .await
    });

    test_hooks::wait_entered_hold_confirm_or_reject(1);

    // Install candidate replacement B while confirm is paused before taking the lock
    {
        let _lock = hold_owner_candidate_lock(&journal.0).expect("candidate lock");
        let mut centroid_b = vec![0.0; 256];
        centroid_b[0] = 2.0;
        let candidate_b = OwnerCandidate {
            centroid: centroid_b,
            cluster_size: 2,
            threshold: 0.5,
            version: "20260808T120000Z".to_owned(),
            evidence_tier: "evidentiary".to_owned(),
        };
        write_owner_candidate_in_lock_checked(&journal.0, &candidate_b, &|| Ok(()))
            .expect("write candidate B");
        fs::write(
            journal.0.join("awareness/current.json"),
            json!({
                "voiceprint": {
                    "status": "candidate",
                    "detected_at": "20260808T120000Z",
                    "samples": []
                }
            })
            .to_string(),
        )
        .expect("awareness write B");
    }

    test_hooks::set_hold_confirm_or_reject(false);

    let (status, value) = confirm_handle.await.expect("confirm task join");
    assert_ne!(status, StatusCode::OK, "{value}");
    assert_eq!(status, StatusCode::CONFLICT, "{value}");
    assert_eq!(value["reason_code"], "speaker_candidate_stale_version");

    let loaded = load_owner_candidate(&journal.0)
        .expect("load candidate")
        .expect("candidate exists");
    assert_eq!(loaded.version, "20260808T120000Z");
    assert!(
        !journal
            .0
            .join("state/speakers/owner_centroid.json")
            .exists()
    );

    test_hooks::reset();
}

#[tokio::test]
async fn speakers_repair_report_only_and_commit_route() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();

    // Create a non-person entity with voiceprint
    let np_dir = journal.0.join("entities/acme");
    fs::create_dir_all(&np_dir).unwrap();
    fs::write(
        np_dir.join("entity.json"),
        serde_json::to_vec(
            &json!({"id": "acme", "name": "acme", "type": "Organization", "is_principal": false}),
        )
        .unwrap(),
    )
    .unwrap();

    let mut embedding = vec![0.0; 256];
    embedding[0] = 1.0;
    save_voiceprints_batch(
        &journal.0,
        "acme",
        &[VoiceprintItem {
            embedding,
            metadata: json!({
                "day": "20260808",
                "segment_key": "120000_300",
                "source": "audio",
                "sentence_id": 1,
            }),
        }],
        &resolve_names_encoder(),
    )
    .unwrap();

    // 1. Report-only (commit: false)
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/repair",
        json!({"commit": false}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["mode"], "dry_run");
    assert_eq!(value["complete"], true);
    assert_eq!(value["clean"], false);

    // 2. Commit (commit: true)
    let (status_commit, value_commit) = call(
        router(journal.0.clone()),
        "/app/speakers/api/repair",
        json!({"commit": true, "operation_id": "op_repair_test"}),
    )
    .await;
    assert_eq!(status_commit, StatusCode::OK);
    assert_eq!(value_commit["status"], "running");
    assert_eq!(value_commit["operation_id"], "op_repair_test");
    assert_eq!(value_commit["planned_removals_count"], 1);

    // 3. The attempt keeps going after the route answers; status follows it to the end.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let final_status = loop {
        let (status_code, value) = call_get(
            router(journal.0.clone()),
            "/app/speakers/api/repair/operations/op_repair_test",
        )
        .await;
        assert_eq!(status_code, StatusCode::OK);
        if value["status"] != "running" || std::time::Instant::now() > deadline {
            break value;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    };
    assert_eq!(final_status["status"], "completed");
    assert_eq!(final_status["summary"]["complete"], true);
}

/// A repair needs to know its owner and read their voice. Refused, it says which is wrong,
/// and has changed nothing.
#[tokio::test]
async fn a_repair_refused_for_its_owner_says_why() {
    let refused = |name: Option<&'static str>, voice: bool| async move {
        let journal = Journal::new();
        journal.entity("owner", voice);
        if voice {
            fs::write(
                journal.0.join("entities/owner/owner_centroid.npz"),
                b"damaged",
            )
            .unwrap();
        }
        if let Some(name) = name {
            let path = journal.0.join("config/journal.json");
            let mut config: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            config["identity"] = json!({"name": name});
            fs::write(path, config.to_string()).unwrap();
        }
        let place = journal.0.join("entities/acme");
        fs::create_dir_all(&place).unwrap();
        let place_identity = json!({"id": "acme", "name": "acme", "type": "Organization"});
        fs::write(place.join("entity.json"), place_identity.to_string()).unwrap();
        journal.voiceprint("acme");
        let samples = fs::read(place.join("voiceprints.npz")).unwrap();
        let (status, value) = call(
            router(journal.0.clone()),
            "/app/speakers/api/repair",
            json!({"commit": true, "operation_id": "op_refused"}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{value}");
        assert_eq!(fs::read(place.join("voiceprints.npz")).unwrap(), samples);
        assert!(!journal.0.join("speakers/repair-operations.jsonl").exists());
        (
            value["reason_code"].as_str().unwrap().to_owned(),
            value["error"].as_str().unwrap().to_owned(),
        )
    };
    let identity = "speaker_owner_identity_invalid";
    let (code, words) = refused(None, false).await;
    assert_eq!(code, identity);
    assert!(words.contains("add your name in settings"), "{words}");
    let (code, words) = refused(Some("Somebody Else"), false).await;
    assert_eq!(code, identity);
    assert!(words.contains("owner identity needs attention"), "{words}");
    let (code, words) = refused(None, true).await;
    assert_eq!(code, "speaker_owner_voice_unreadable");
    assert!(words.contains("your saved voice can't be read"), "{words}");
}

#[tokio::test]
async fn reset_voice_requires_one_target_and_explicit_commit() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    for id in ["alice", "bob"] {
        journal.entity(id, false);
        journal.voiceprint(id);
    }
    let app = router(journal.0.clone());
    let route = "/app/speakers/api/reset-voice";
    let voice = journal.0.join("entities/alice/voiceprints.npz");
    let neighbor = journal.0.join("entities/bob/voiceprints.npz");
    let owner = journal.0.join("entities/owner/owner_centroid.npz");
    let saved = |path: &Path| fs::read(path).expect("saved voice");
    let before = (saved(&neighbor), saved(&owner));
    for body in [
        json!({}),
        json!(["alice", true]),
        json!({"commit":true}),
        json!({"entity_id":"alice","commit":1}),
        json!({"entity_id":"alice","commit":true,"erase":true}),
    ] {
        assert_eq!(
            call(app.clone(), route, body).await.0,
            StatusCode::BAD_REQUEST
        );
    }
    for id in ["owner", "", "../bob", "missing"] {
        assert_eq!(
            call(app.clone(), route, json!({"entity_id":id,"commit":true}))
                .await
                .0,
            StatusCode::CONFLICT
        );
    }
    let (status, preview) = call(app.clone(), route, json!({"entity_id":"alice"})).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["dry_run"], true);
    assert_eq!(preview["total_files"], 1);
    assert!(preview.get("trash").is_none());
    assert!(voice.is_file());
    let commit = json!({"entity_id":"alice","commit":true});
    let (status, result) = call(app.clone(), route, commit.clone()).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["dry_run"], false);
    assert_eq!(result["entity_id"], "alice");
    assert_eq!(result["entity_voiceprints"]["count"], 1);
    assert!(result["trash"]["id"].is_string());
    assert!(!voice.exists());
    let (status, empty) = call(app.clone(), route, commit).await;
    assert_eq!(status, StatusCode::OK, "{empty}");
    assert_eq!(empty["total_files"], 0);
    assert!(empty.get("trash").is_none());
    let id = &result["trash"]["id"];
    let (status, recovered) =
        call(app, "/app/settings/api/trash/recover", json!({"ids":[id]})).await;
    assert_eq!(status, StatusCode::OK, "{recovered}");
    assert_eq!(recovered["done"], json!([id]), "{recovered}");
    assert!(voice.is_file());
    assert_eq!((saved(&neighbor), saved(&owner)), before);
}

const RESOLVE_NAMES: &str = "/app/speakers/api/resolve-names";

/// Two people whose names and voices say they are one: a pair ready to merge.
fn ready_pair() -> Journal {
    let journal = Journal::new();
    journal.named_entity("alex", "Alex", false);
    journal.named_entity("alex_smith", "Alex Smith", false);
    journal.voiceprint("alex");
    journal.voiceprint("alex_smith");
    journal
}

async fn answer(journal: &Journal, uri: &str, body: Value) {
    let (status, value) = call(router(journal.0.clone()), uri, body).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {value}");
    assert_eq!(value["status"], "dismissed", "{uri}: {value}");
}

/// The daily pass opens a candidate for every ready pair.
fn open_speaker_candidate(journal: &Journal) {
    let scan = solstone_core_speaker_resolve::name_variant_scan::detect_name_variant_candidates(
        &journal.0,
    )
    .expect("scan");
    assert_eq!(scan.candidates.len(), 1);
    solstone_core_speaker_resolve::speaker_review_candidates::record_name_variant_candidate(
        &journal.0,
        &scan.candidates[0],
    )
    .expect("speaker candidate");
}

fn open_same_person_suggestion(journal: &Journal) -> String {
    let id = format!("sc_{}", "a".repeat(32));
    let record = serde_json::from_value(json!({
        "id": id, "schema": solstone_core_mcp_endpoint::suggestions::SUGGESTION_SCHEMA,
        "status": "pending", "kind": "same_person", "basis": "owner_said", "reason": "test",
        "value": {"keep_id": "alex_smith"}, "operation_id": "op", "request_sha256": "0",
        "similarity_key": "same_person:[\"alex\",\"alex_smith\"]", "authority_id": "test",
        "source": "test", "label": "test", "created_at": "2026-08-08T00:00:00Z",
        "updated_at": "2026-08-08T00:00:00Z",
        "target": {"entity_id": "alex_smith", "facet": "work", "other_entity_id": "alex", "other_facet": "work"},
        "baseline": {"people": [{"name": "Alex Smith"}, {"name": "Alex"}]}, "tool_result": {},
    }))
    .expect("suggestion record");
    solstone_core_mcp_endpoint::suggestions::store::write_new_record(&journal.0, &record)
        .expect("suggestion");
    id
}

/// Naming a new voice "Alex" while saying it isn't the Alex Smith already here.
async fn name_someone_new(journal: &Journal) {
    journal.entity("owner", true);
    let segment = journal.0.join("chronicle/20260808/main/120000_1");
    fs::create_dir_all(segment.join("talents")).expect("segment");
    fs::write(
        segment.join("talents/speaker_labels.json"),
        r#"{"labels":[]}"#,
    )
    .expect("labels");
    write_embeddings_npz(&segment.join("audio.npz"), 1, false, 1);
    fs::create_dir_all(journal.0.join("awareness")).expect("awareness");
    let members = json!([{"day":"20260808","stream":"main","segment_key":"120000_1","source":"audio","sentence_id":1}]);
    let digest =
        solstone_core_speaker_resolve::discovery_cache::lines_digest(members.as_array().unwrap())
            .unwrap();
    fs::write(
        journal.0.join("awareness/discovery_clusters.json"),
        json!({"version":"x","clusters":{"7":members}}).to_string(),
    )
    .unwrap();
    let (status, value) = call(
        router(journal.0.clone()),
        "/app/speakers/api/discovery/identify",
        json!({
            "cluster_id":7,"lines_digest":digest,"name":"Alex","create_new":true,"request_id":"someone-new",
            "reviewed_near_match_entity_ids":["alex_smith"],
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["entity_id"], "alex", "{value}");
}

#[tokio::test]
async fn resolve_names_never_merges_a_pair_the_owner_kept_separate() {
    for store in [
        "speaker candidate",
        "entity candidate",
        "naming",
        "suggestion",
    ] {
        let journal = if store == "naming" {
            let journal = Journal::new();
            journal.named_entity("alex_smith", "Alex Smith", false);
            journal.voiceprint("alex_smith");
            name_someone_new(&journal).await;
            journal
        } else {
            ready_pair()
        };
        match store {
            "speaker candidate" => {
                open_speaker_candidate(&journal);
                answer(
                    &journal,
                    "/app/curation/api/speaker/dismiss",
                    json!({"key":"alex|alex_smith","source_id":"alex","target_id":"alex_smith"}),
                )
                .await;
            }
            "entity candidate" => {
                // The other way round from the scan's pair, as a facet can record it.
                solstone_core_entity::record_merge_candidate(
                    &journal.0,
                    "work",
                    "20260808",
                    "Alex Smith",
                    "alex_smith",
                    "Alex",
                    "alex",
                    "same meetings",
                    None,
                    None,
                    None,
                )
                .expect("entity candidate");
                answer(
                    &journal,
                    "/app/curation/api/entity/dismiss",
                    json!({"facet":"work","source_slug":"alex_smith","target_slug":"alex"}),
                )
                .await;
            }
            "suggestion" => {
                let id = open_same_person_suggestion(&journal);
                let response = solstone_core_mcp_endpoint::suggestions::owner::dismiss_suggestion(
                    axum::Extension(std::sync::Arc::new(journal.0.clone())),
                    axum::extract::Path(id),
                )
                .await;
                assert_eq!(response.status(), StatusCode::OK);
            }
            _ => {}
        }

        let before = content_snapshot(&journal.0.join("entities"));
        for commit in [false, true] {
            let (status, value) = call(
                router(journal.0.clone()),
                RESOLVE_NAMES,
                json!({"commit":commit}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{store}: {value}");
            assert_eq!(value["auto_merged"], json!([]), "{store}: {value}");
            assert_eq!(value["errors"], json!([]), "{store}: {value}");
            assert_eq!(
                value["kept_separate"],
                json!([{"canonical":"Alex Smith","alias":"Alex","similarity":1.0}]),
                "{store}: {value}"
            );
        }
        assert_eq!(
            content_snapshot(&journal.0.join("entities")),
            before,
            "{store}"
        );
    }
}

#[tokio::test]
async fn resolve_names_still_merges_a_pair_the_journal_is_only_asking_about() {
    let journal = ready_pair();
    open_speaker_candidate(&journal);
    open_same_person_suggestion(&journal);
    let (status, value) = call(
        router(journal.0.clone()),
        RESOLVE_NAMES,
        json!({"commit":true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["errors"], json!([]));
    assert_eq!(value["auto_merged"][0]["alias"], "Alex");
    assert_eq!(value["kept_separate"], json!([]));
    assert!(!journal.0.join("entities/alex").exists());
}

#[tokio::test]
async fn resolve_names_merges_nothing_when_the_owners_answers_cannot_be_read() {
    let suggestion = format!(
        "mcp-endpoint/correction-suggestions/records/sc_{}.json",
        "b".repeat(32)
    );
    for (store, content) in [
        ("speakers/review-candidates.jsonl", "{broken\n"),
        ("entities/review-candidates.jsonl", "{broken\n"),
        ("speakers/keep-separate.jsonl", "{broken\n"),
        (suggestion.as_str(), "{broken"),
        (
            suggestion.as_str(),
            r#"{"kind":"same_person","status":"dismissed","target":{"entity_id":"alex"}}"#,
        ),
    ] {
        let journal = ready_pair();
        let path = journal.0.join(store);
        fs::create_dir_all(path.parent().expect("store directory")).expect("store directory");
        fs::write(&path, content).expect("damaged store");
        let (status, value) = call(
            router(journal.0.clone()),
            RESOLVE_NAMES,
            json!({"commit":true}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{store}: {value}");
        assert_eq!(value["auto_merged"], json!([]), "{store}: {value}");
        assert_eq!(value["errors"].as_array().map(Vec::len), Some(1), "{store}");
        assert!(journal.0.join("entities/alex").exists(), "{store}");
    }
}

#[tokio::test]
async fn bootstrap_routes_refuse_without_a_saved_owner_voice() {
    let journal = Journal::new();
    journal.entity("owner", true);
    let before = content_snapshot(&journal.0);
    for uri in [
        "/app/speakers/api/bootstrap",
        "/app/speakers/api/seed-from-imports",
    ] {
        for commit in [false, true] {
            let (status, value) =
                call(router(journal.0.clone()), uri, json!({"commit":commit})).await;
            assert_eq!(status, StatusCode::CONFLICT, "{uri}: {value}");
            assert_eq!(value["reason_code"], "speaker_owner_centroid_required");
            assert_eq!(value["detail"], value["error"], "{uri}");
        }
    }
    assert_eq!(content_snapshot(&journal.0), before);
}

fn orthogonal_voiceprint(journal: &Journal, id: &str, dim: usize) {
    let mut embedding = vec![0.0; 256];
    embedding[dim] = 1.0;
    save_voiceprints_batch(
        &journal.0,
        id,
        &[VoiceprintItem {
            embedding,
            metadata: json!({
                "day":"20260808",
                "segment_key":id,
                "source":"audio",
                "sentence_id":1,
            }),
        }],
        &resolve_names_encoder(),
    )
    .expect("voiceprint");
}

fn setup_merged_keep_separate_voice_journal(source: &str) -> Journal {
    use solstone_core_entity::{
        EntityMergeOptions, commit_entity_merge, dismiss_merge_candidate, record_merge_candidate,
    };
    use solstone_core_speaker_resolve::{
        keep_separate::record_keep_separate_assertion,
        name_variant_scan::NameVariantCandidate,
        speaker_review_candidates::{dismiss_candidate, record_name_variant_candidate},
    };

    let journal = Journal::new();
    journal.named_entity("alex_chen", "Alex Chen", false);
    journal.named_entity("alex_chen_lee", "Alex Chen Lee", false);
    journal.named_entity("alex", "Alex", false);
    journal.named_entity("sam_patel", "Sam Patel", false);
    journal.named_entity("sam", "Sam", false);

    // Mutually unique orthogonal voiceprints: dim 1 for Alex pair, dim 2 for positive control Sam pair.
    orthogonal_voiceprint(&journal, "alex_chen_lee", 1);
    orthogonal_voiceprint(&journal, "alex", 1);
    orthogonal_voiceprint(&journal, "sam_patel", 2);
    orthogonal_voiceprint(&journal, "sam", 2);

    match source {
        "entity" => {
            record_merge_candidate(
                &journal.0,
                "work",
                "20260808",
                "Alex Chen",
                "alex_chen",
                "Alex",
                "alex",
                "synthetic",
                None,
                None,
                None,
            )
            .expect("entity candidate");
            dismiss_merge_candidate(&journal.0, "work", "alex_chen", "alex").expect("dismiss");
        }
        "speaker" => {
            record_name_variant_candidate(
                &journal.0,
                &NameVariantCandidate {
                    source_id: "alex".into(),
                    source_label: "Alex".into(),
                    target_id: "alex_chen".into(),
                    target_label: "Alex Chen".into(),
                    similarity: 0.99,
                    readiness: "ready".into(),
                },
            )
            .expect("speaker candidate");
            dismiss_candidate(&journal.0, "alex", "alex_chen").expect("dismiss speaker");
        }
        "keep_separate" => {
            record_keep_separate_assertion(&journal.0, "alex_chen", "alex", "review", None, 2)
                .expect("keep separate");
        }
        "agent" => {
            let id = format!("sc_{}", "1".repeat(32));
            let record = serde_json::from_value(json!({
                "id": id, "schema": solstone_core_mcp_endpoint::suggestions::SUGGESTION_SCHEMA,
                "status": "dismissed", "kind": "same_person", "basis": "owner_said", "reason": "synthetic",
                "value": {"keep_id": "alex_chen"}, "operation_id": "op-1", "request_sha256": "0",
                "similarity_key": "same_person:[\"alex\",\"alex_chen\"]", "authority_id": "test",
                "source": "test", "label": "test", "created_at": "2026-08-08T00:00:00Z",
                "updated_at": "2026-08-08T00:00:00Z",
                "target": {"entity_id": "alex_chen", "facet": "work", "other_entity_id": "alex", "other_facet": "work"},
                "baseline": {"people": [{"name": "Alex Chen"}, {"name": "Alex"}]}, "tool_result": {},
            }))
            .expect("suggestion record");
            solstone_core_mcp_endpoint::suggestions::store::write_new_record(&journal.0, &record)
                .expect("write suggestion");
        }
        _ => panic!("unknown refusal source {source}"),
    }

    commit_entity_merge(
        &journal.0,
        "alex_chen",
        "alex_chen_lee",
        EntityMergeOptions {
            keep_source_as_aka: true,
        },
        &resolve_names_encoder(),
    )
    .expect("commit merge");
    journal
}

#[tokio::test]
async fn resolve_names_carries_keep_separate_through_confirmed_merge_with_positive_control() {
    for source in ["entity", "speaker", "keep_separate", "agent"] {
        let journal = setup_merged_keep_separate_voice_journal(source);
        for commit in [false, true] {
            let (status, value) = call(
                router(journal.0.clone()),
                RESOLVE_NAMES,
                json!({"commit": commit}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{source} commit={commit}: {value}");
            assert_eq!(value["errors"], json!([]), "{source}: {value}");
            assert_eq!(
                value["kept_separate"],
                json!([{"canonical":"Alex Chen Lee","alias":"Alex","similarity":1.0}]),
                "{source} commit={commit}: {value}"
            );
            assert_eq!(
                value["auto_merged"].as_array().map(Vec::len),
                Some(1),
                "{source} commit={commit}: {value}"
            );
            assert_eq!(value["auto_merged"][0]["canonical"], "Sam Patel");
            assert_eq!(value["auto_merged"][0]["alias"], "Sam");
            if !commit {
                assert!(journal.0.join("entities/alex").exists(), "{source}");
                assert!(journal.0.join("entities/sam").exists(), "{source}");
            }
        }
        assert!(journal.0.join("entities/alex").exists(), "{source}");
        assert!(
            journal.0.join("entities/alex_chen_lee").exists(),
            "{source}"
        );
        assert!(!journal.0.join("entities/sam").exists(), "{source}");
        assert!(journal.0.join("entities/sam_patel").exists(), "{source}");
    }

    // Damaged retired record and pending recovery fail closed without merging.
    for fault in ["corrupt_retired", "pending_recovery"] {
        let journal = setup_merged_keep_separate_voice_journal("entity");
        match fault {
            "corrupt_retired" => {
                fs::write(journal.0.join("entities/retired.json"), "{broken").unwrap();
            }
            "pending_recovery" => {
                fs::create_dir_all(journal.0.join("health/entity-merge-recovery")).unwrap();
            }
            _ => unreachable!(),
        }
        let (status, value) = call(
            router(journal.0.clone()),
            RESOLVE_NAMES,
            json!({"commit": true}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{fault}: {value}");
        assert_eq!(value["auto_merged"], json!([]), "{fault}: {value}");
        assert_eq!(value["errors"].as_array().map(Vec::len), Some(2), "{fault}");
        assert!(journal.0.join("entities/alex").exists(), "{fault}");
        assert!(journal.0.join("entities/sam").exists(), "{fault}");
    }
}

#[test]
fn resolve_names_cli_requires_yes_for_commit() {
    use solstone_core_sol_client::aggregate::handler_for;
    use solstone_core_sol_client::command::{CommandContext, Stdin};
    use solstone_core_sol_client::seam::ScriptedHttpTransport;

    let (_, handler) = handler_for(&["speakers", "resolve-names"]).expect("resolve-names handler");
    let transport = ScriptedHttpTransport::default();
    let args = vec!["--commit".to_owned()];
    let env = BTreeMap::new();
    let output = handler(CommandContext {
        args: &args,
        env: &env,
        stdin: Stdin::Text(""),
        transport: &transport,
        clock: None,
        files: None,
        build_identity: None,
        client_item_ids: None,
        notification_sink: None,
        link_pairing: None,
        link_serve: None,
        link_status_probe: None,
    });
    assert_ne!(output.exit, 0);
    assert!(!output.stderr.is_empty());
}

#[cfg(feature = "full-tests")]
#[tokio::test]
async fn resolve_names_cli_commit_yes_carries_keep_separate_through_confirmed_merge() {
    use solstone_core_sol_client::aggregate::handler_for;
    use solstone_core_sol_client::command::{CommandContext, Stdin};
    use solstone_core_sol_client::transport::UreqHttpTransport;

    let journal = setup_merged_keep_separate_voice_journal("entity");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind loopback");
    let port = listener.local_addr().expect("local addr").port();
    let app = router(journal.0.clone());
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let output = tokio::task::spawn_blocking(move || {
        let (_, handler) =
            handler_for(&["speakers", "resolve-names"]).expect("resolve-names handler");
        let transport = UreqHttpTransport::new(i64::from(port));
        let args = vec![
            "--commit".to_owned(),
            "--yes".to_owned(),
            "--json".to_owned(),
        ];
        let env = BTreeMap::new();
        handler(CommandContext {
            args: &args,
            env: &env,
            stdin: Stdin::Text(""),
            transport: &transport,
            clock: None,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        })
    })
    .await
    .expect("blocking CLI call");
    server.abort();

    assert_eq!(output.exit, 0, "stderr: {}", output.stderr);
    let stats: Value = serde_json::from_str(&output.stdout).expect("json stdout");
    assert_eq!(stats["errors"], json!([]));
    assert_eq!(
        stats["kept_separate"],
        json!([{"canonical":"Alex Chen Lee","alias":"Alex","similarity":1.0}])
    );
    assert_eq!(stats["auto_merged"].as_array().map(Vec::len), Some(1));
    assert_eq!(stats["auto_merged"][0]["canonical"], "Sam Patel");
    assert_eq!(stats["auto_merged"][0]["alias"], "Sam");
    assert!(journal.0.join("entities/alex").exists());
    assert!(journal.0.join("entities/alex_chen_lee").exists());
    assert!(!journal.0.join("entities/sam").exists());
    assert!(journal.0.join("entities/sam_patel").exists());
}
