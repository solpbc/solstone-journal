// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use solstone_core_convey_shell::router;
use solstone_core_npy::write_npy;
use tower::ServiceExt;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);
static DISCOVERY_HELPER: Once = Once::new();
const DAY: &str = "20260808";
const STREAM: &str = "main";
const SOURCE: &str = "audio";

struct Journal(PathBuf);
impl Journal {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "solstone-discovery-write-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("config")).expect("config");
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1}}"#,
        )
        .expect("config");
        Self(root)
    }
    fn cache(&self, members: Value) {
        self.found(json!({"7":members}));
    }

    fn found(&self, clusters: Value) {
        fs::create_dir_all(self.0.join("awareness")).expect("awareness");
        fs::write(
            self.0.join("awareness/discovery_clusters.json"),
            json!({"version":"x","clusters":clusters}).to_string(),
        )
        .expect("cache");
    }

    /// Who the first line of `candidate_segment(index)` is.
    fn speaker(&self, index: usize) -> Value {
        let labels = self
            .0
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(format!("120000_{index}/talents/speaker_labels.json"));
        let labels: Value =
            serde_json::from_slice(&fs::read(labels).expect("labels")).expect("labels json");
        labels["labels"][0]["speaker"].clone()
    }

    fn cache_markers(&self) {
        self.cache(json!([{
            "day": DAY,
            "stream": STREAM,
            "segment_key": "120000_1",
            "source": SOURCE,
            "sentence_id": 1,
        }]));
        fs::write(
            self.0.join("awareness/discovery_clusters.resolved.json"),
            "resolved",
        )
        .expect("resolved marker");
    }

    fn entity(&self, id: &str, principal: bool) {
        let directory = self.0.join("entities").join(id);
        fs::create_dir_all(&directory).expect("entity directory");
        fs::write(
            directory.join("entity.json"),
            json!({"id":id,"name":id,"type":"Person","is_principal":principal}).to_string(),
        )
        .expect("entity");
    }

    fn owner_centroid(&self) {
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

    fn candidate_segment(&self, index: usize, labels: Value, embeddings: &[Vec<f32>]) {
        let directory = self
            .0
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(format!("120000_{index}"));
        fs::create_dir_all(directory.join("talents")).expect("talents");
        fs::write(
            directory.join("talents/speaker_labels.json"),
            labels.to_string(),
        )
        .expect("labels");
        write_embeddings(&directory.join("audio.npz"), embeddings);
    }

    fn direct_candidate_segment(&self, key: &str, labels: Value, embeddings: &[Vec<f32>]) {
        let directory = self.0.join("chronicle").join(DAY).join(key);
        fs::create_dir_all(directory.join("talents")).expect("direct talents");
        fs::write(
            directory.join("talents/speaker_labels.json"),
            labels.to_string(),
        )
        .expect("labels");
        write_embeddings(&directory.join("audio.npz"), embeddings);
    }

    fn named_default_candidate_segment(&self, key: &str, labels: Value, embeddings: &[Vec<f32>]) {
        let directory = self
            .0
            .join("chronicle")
            .join(DAY)
            .join("_default")
            .join(key);
        fs::create_dir_all(directory.join("talents")).expect("named default talents");
        fs::write(
            directory.join("talents/speaker_labels.json"),
            labels.to_string(),
        )
        .expect("labels");
        write_embeddings(&directory.join("audio.npz"), embeddings);
    }
}
impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Supply the code a current page would have obtained for these route fixtures.
// Tests of missing, malformed and stale codes use call directly.
async fn reviewed_call(root: &Path, path: &str, mut body: Value) -> (StatusCode, Value) {
    if matches!(path, NAMING_ROUTE | DISMISS_ROUTE)
        && body.get("lines_digest").is_none()
        && body.get("resolve_only") != Some(&Value::Bool(true))
        && let Some(id) = body.get("cluster_id")
    {
        let cache: Value = serde_json::from_slice(
            &fs::read(root.join("awareness/discovery_clusters.json")).unwrap(),
        )
        .unwrap();
        let key = id.to_string();
        body["lines_digest"] = cache["clusters"][key.trim_matches('"')]
            .as_array()
            .map(|rows| solstone_core_speaker_resolve::discovery_cache::lines_digest(rows).unwrap())
            .unwrap_or_else(|| "previous".to_owned())
            .into();
    }
    call(root, path, body).await
}

async fn call(root: &Path, path: &str, body: Value) -> (StatusCode, Value) {
    let response = router(root.to_path_buf())
        .oneshot(
            Request::post(path)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, serde_json::from_slice(&body).expect("json"))
}

async fn discovery_cache(root: &Path) -> (StatusCode, Value) {
    read(root, "/app/speakers/api/discovery/cache").await
}

async fn read(root: &Path, path: &str) -> (StatusCode, Value) {
    let response = router(root.to_path_buf())
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, serde_json::from_slice(&body).expect("json"))
}

fn members() -> Value {
    json!([
        {"source":"audio","sentence_id":10,"stream":"b","day":"20260102","segment_key":"2_1","ignored":true},
        {"day":"20260101","stream":"a","segment_key":"1_1","source":"audio","sentence_id":2},
        {"day":"20260102","stream":"b","segment_key":"2_1","source":"audio","sentence_id":10}
    ])
}

fn candidate_members(count: usize) -> Value {
    Value::Array(
        (1..=count)
            .map(|index| {
                json!({
                    "day": DAY,
                    "stream": STREAM,
                    "segment_key": format!("120000_{index}"),
                    "source": SOURCE,
                    "sentence_id": 1,
                })
            })
            .collect(),
    )
}

fn unit(first: f32, second: f32) -> Vec<f32> {
    let mut values = vec![0.0; 256];
    values[0] = first;
    values[1] = second;
    values
}

fn threshold_boundary() -> Vec<f32> {
    unit(0.43, (1.0_f32 - 0.43_f32.powi(2)).sqrt())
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

fn add_candidates(journal: &Journal, count: usize) {
    for index in 1..=count {
        journal.candidate_segment(index, json!({"labels":[]}), &[unit(0.0, 1.0)]);
    }
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, path: &Path, output: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let mut entries = fs::read_dir(path)
            .expect("snapshot directory")
            .map(|entry| entry.expect("snapshot entry"))
            .collect::<Vec<_>>();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, output);
            } else {
                output.insert(
                    path.strip_prefix(root)
                        .expect("relative snapshot")
                        .to_path_buf(),
                    fs::read(&path).expect("snapshot file"),
                );
            }
        }
    }
    let mut output = BTreeMap::new();
    walk(root, root, &mut output);
    output
}

fn install_discovery_helper() {
    DISCOVERY_HELPER.call_once(|| {
        let path = std::env::current_exe()
            .expect("current test executable")
            .parent()
            .expect("test executable parent")
            .join("solstone-core-speakers-analyze");
        fs::write(
            &path,
            r##"#!/bin/sh
request=$(cat)
case "$request" in
  *'"shape":[5,256]'*)
    printf '%s\n' '{"schema":"solstone-speaker-discovery-cluster-response-v1","labels":[0,0,0,0,0],"parameters":{"min_cluster_size":5,"min_samples":3},"algorithm":"hdbscan-eom-euclidean-f64-prim-mst","noise_count":0,"cluster_count":1}'
    ;;
  *'"shape":[6,256]'*) exit 17 ;;
  *'"shape":[7,256]'*) printf '%s\n' 'not-json' ;;
  *'"shape":[8,256]'*)
    printf '%s\n' '{"schema":"solstone-speaker-discovery-cluster-response-v1","labels":[-1,-1,-1,-1,-1,-1,-1,-1],"parameters":{"min_cluster_size":5,"min_samples":3},"algorithm":"hdbscan-eom-euclidean-f64-prim-mst","noise_count":8,"cluster_count":0}'
    ;;
  *) exit 18 ;;
esac
"##,
        )
        .expect("helper script");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("helper mode");
        }
    });
}

#[tokio::test]
async fn dismiss_is_a_canonical_locked_jsonl_route() {
    let journal = Journal::new();
    journal.cache(members());
    let (status, body) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/dismiss",
        json!({"cluster_id":7,"disposition":"quiet"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "dismissed");
    assert!(
        body["dismiss_event_id"]
            .as_str()
            .is_some_and(|id| id.starts_with("cdev_"))
    );
    let line =
        fs::read_to_string(journal.0.join("speakers/cluster-dismissals.jsonl")).expect("event");
    let event: Value = serde_json::from_str(line.trim()).expect("event json");
    assert_eq!(event["member_count"], 2);
    assert_eq!(event["members"][0]["day"], "20260101");
    assert_eq!(event["dismiss_event_id"], body["dismiss_event_id"]);
}

/// The "who is this" sheet sends `cluster_id` as the string it keys its URLs by.
#[tokio::test]
async fn identify_and_dismiss_accept_the_sheet_string_cluster_id() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.direct_candidate_segment("120000_1", json!({"labels":[]}), &[unit(0.0, 1.0)]);
    journal.cache(json!([{
        "day": DAY,
        "stream_layout": "direct",
        "stream": "_default",
        "segment_key": "120000_1",
        "source": SOURCE,
        "sentence_id": 1,
    }]));

    let (status, body) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/identify",
        json!({"cluster_id":"7","name":"target","create_new":true,"resolve_only":true,"entity_type":"Person"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/identify",
        json!({"cluster_id":"7","request_id":"spkwit_test","entity_type":"Person","name":"target","create_new":true,"reviewed_near_match_entity_ids":[]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "identified", "{body}");

    journal.cache(members());
    let (status, body) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/dismiss",
        json!({"cluster_id":"7","disposition":"quiet"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "dismissed");
}

#[tokio::test]
async fn dismiss_validates_and_requires_a_cached_cluster() {
    let journal = Journal::new();
    let (status, _) =
        reviewed_call(&journal.0, "/app/speakers/api/discovery/dismiss", json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    journal.cache(members());
    let (status, _) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/dismiss",
        json!({"cluster_id":7,"disposition":"nope"}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/dismiss",
        json!({"cluster_id":8,"disposition":"quiet"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn identify_uses_the_standard_voiceprint_busy_response_for_a_held_trust_lock() {
    let journal = Journal::new();
    journal.candidate_segment(1, json!({"labels":[]}), &[unit(0.0, 1.0)]);
    journal.cache(candidate_members(1));
    let _held = solstone_core_entity::hold_entity_trust_lock_raw_for_test(&journal.0)
        .expect("hold trust lock outside the route coordinator");

    let (status, body) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/identify",
        json!({"cluster_id":7,"name":"target","request_id":"held-lock"}),
    )
    .await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["reason_code"], "speaker_voiceprint_busy");
    assert_eq!(
        body["error"],
        "that voice couldn't be updated because another update is running."
    );
}

#[tokio::test]
async fn identify_succeeds_on_direct_and_mixed_members() {
    {
        let route = NAMING_ROUTE;
        // 1. Direct-only cluster with unaddressed Named _default twin
        {
            let journal = Journal::new();
            journal.entity("owner", true);
            journal.direct_candidate_segment("120000_1", json!({"labels":[]}), &[unit(0.0, 1.0)]);
            journal.named_default_candidate_segment(
                "120000_1",
                json!({"labels":[{"sentence_id":1,"speaker":"untouched"}]}),
                &[unit(0.0, 1.0)],
            );
            journal.cache(json!([{
                "day": DAY,
                "stream_layout": "direct",
                "stream": "_default",
                "segment_key": "120000_1",
                "source": SOURCE,
                "sentence_id": 1,
            }]));

            let unaddressed_named_dir = journal
                .0
                .join("chronicle")
                .join(DAY)
                .join("_default")
                .join("120000_1");
            let unaddressed_named_snapshot = crate::support::snapshot_files(&unaddressed_named_dir);

            let (status, body) = reviewed_call(
                &journal.0,
                route,
                json!({"cluster_id":7,"name":"target","create_new":true,"request_id":"members"}),
            )
            .await;

            assert_eq!(status, StatusCode::OK, "{route}: {body}");
            assert_eq!(body["status"], "identified", "{route}: {body}");
            assert_eq!(body["segments_updated"], 1, "{route}: {body}");
            assert_eq!(body["voiceprints_saved"], 1, "{route}: {body}");
            // Assert public body does NOT carry singular operation-wide stream_layout or member coordinates
            assert!(body.get("stream_layout").is_none(), "{route}: {body}");
            assert!(body.get("day").is_none(), "{route}: {body}");
            assert!(body.get("segment_key").is_none(), "{route}: {body}");

            let direct_labels: Value = serde_json::from_str(
                &fs::read_to_string(
                    journal
                        .0
                        .join("chronicle")
                        .join(DAY)
                        .join("120000_1/talents/speaker_labels.json"),
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(direct_labels["labels"][0]["speaker"], "target", "{route}");

            assert_eq!(
                crate::support::snapshot_files(&unaddressed_named_dir),
                unaddressed_named_snapshot,
                "{route}: unaddressed named twin was modified by direct identify"
            );
        }

        // 2. Mixed cluster with Direct and Named _default members, plus unaddressed twins
        {
            let journal = Journal::new();
            journal.entity("owner", true);
            // Member 1: Direct 120000_2
            journal.direct_candidate_segment("120000_2", json!({"labels":[]}), &[unit(0.0, 1.0)]);
            // Member 2: Named _default 120000_3
            journal.named_default_candidate_segment(
                "120000_3",
                json!({"labels":[]}),
                &[unit(0.0, 1.0)],
            );
            // Unaddressed twins:
            journal.named_default_candidate_segment(
                "120000_2",
                json!({"labels":[{"sentence_id":1,"speaker":"untouched"}]}),
                &[unit(0.0, 1.0)],
            );
            journal.direct_candidate_segment(
                "120000_3",
                json!({"labels":[{"sentence_id":1,"speaker":"untouched"}]}),
                &[unit(0.0, 1.0)],
            );

            journal.cache(json!([
                {
                    "day": DAY,
                    "stream_layout": "direct",
                    "stream": "_default",
                    "segment_key": "120000_2",
                    "source": SOURCE,
                    "sentence_id": 1,
                },
                {
                    "day": DAY,
                    "stream_layout": "named",
                    "stream": "_default",
                    "segment_key": "120000_3",
                    "source": SOURCE,
                    "sentence_id": 1,
                }
            ]));

            let unaddressed_named_dir = journal
                .0
                .join("chronicle")
                .join(DAY)
                .join("_default")
                .join("120000_2");
            let unaddressed_direct_dir = journal.0.join("chronicle").join(DAY).join("120000_3");
            let unaddressed_named_snapshot = crate::support::snapshot_files(&unaddressed_named_dir);
            let unaddressed_direct_snapshot =
                crate::support::snapshot_files(&unaddressed_direct_dir);

            let (status, body) = reviewed_call(
                &journal.0,
                route,
                json!({"cluster_id":7,"name":"target","create_new":true,"request_id":"members"}),
            )
            .await;

            assert_eq!(status, StatusCode::OK, "{route}: {body}");
            assert_eq!(body["status"], "identified", "{route}: {body}");
            assert_eq!(body["segments_updated"], 2, "{route}: {body}");
            assert_eq!(body["voiceprints_saved"], 2, "{route}: {body}");
            assert!(body.get("stream_layout").is_none(), "{route}: {body}");

            let direct_labels: Value = serde_json::from_str(
                &fs::read_to_string(
                    journal
                        .0
                        .join("chronicle")
                        .join(DAY)
                        .join("120000_2/talents/speaker_labels.json"),
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(direct_labels["labels"][0]["speaker"], "target", "{route}");

            let named_labels: Value = serde_json::from_str(
                &fs::read_to_string(
                    journal
                        .0
                        .join("chronicle")
                        .join(DAY)
                        .join("_default/120000_3/talents/speaker_labels.json"),
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(named_labels["labels"][0]["speaker"], "target", "{route}");

            assert_eq!(
                crate::support::snapshot_files(&unaddressed_named_dir),
                unaddressed_named_snapshot,
                "{route}: unaddressed named twin was modified by identify"
            );
            assert_eq!(
                crate::support::snapshot_files(&unaddressed_direct_dir),
                unaddressed_direct_snapshot,
                "{route}: unaddressed direct twin was modified by identify"
            );
        }
    }
}

#[tokio::test]
async fn identify_direct_member_uses_the_standard_voiceprint_busy_response_for_a_held_trust_lock() {
    let journal = Journal::new();
    journal.direct_candidate_segment("120000_1", json!({"labels":[]}), &[unit(0.0, 1.0)]);
    journal.cache(json!([{
        "day": DAY,
        "stream_layout": "direct",
        "stream": "_default",
        "segment_key": "120000_1",
        "source": SOURCE,
        "sentence_id": 1,
    }]));
    let _held = solstone_core_entity::hold_entity_trust_lock_raw_for_test(&journal.0)
        .expect("hold trust lock outside the route coordinator");

    let (status, body) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/identify",
        json!({"cluster_id":7,"name":"target","request_id":"held-lock"}),
    )
    .await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["reason_code"], "speaker_voiceprint_busy");
    assert_eq!(
        body["error"],
        "that voice couldn't be updated because another update is running."
    );
}

#[cfg(unix)]
#[tokio::test]
async fn scan_catalog_failure_preserves_both_cache_files() {
    use std::os::unix::fs::symlink;

    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    journal.cache_markers();
    let real = journal.0.join("outside-segment");
    fs::create_dir_all(&real).expect("real segment");
    let stream = journal.0.join("chronicle").join(DAY).join(STREAM);
    fs::create_dir_all(&stream).expect("stream");
    symlink(&real, stream.join("120000_1")).expect("segment symlink");
    let before = snapshot(&journal.0);

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["reason_code"], "speaker_command_failed");
    assert_eq!(
        snapshot(&journal.0),
        before,
        "failed scan changed the cache"
    );
}

#[tokio::test]
async fn scan_invalid_attributed_evidence_preserves_both_cache_files() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    journal.candidate_segment(
        1,
        json!({"labels":[{"speaker":"someone"}]}),
        &[unit(0.0, 1.0)],
    );
    journal.cache_markers();
    let before = snapshot(&journal.0);

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["reason_code"], "speaker_command_failed");
    assert_eq!(
        snapshot(&journal.0),
        before,
        "invalid evidence changed the cache"
    );
}

#[tokio::test]
async fn scan_invalid_owner_identity_preserves_both_cache_files() {
    let journal = Journal::new();
    journal.cache_markers();
    let before = snapshot(&journal.0);

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["reason_code"], "speaker_owner_identity_invalid");
    assert_eq!(snapshot(&journal.0), before);
}

#[tokio::test]
async fn identify_logs_the_app_action_after_a_successful_identification() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.candidate_segment(1, json!({"labels":[]}), &[unit(0.0, 1.0)]);
    journal.cache(candidate_members(1));

    let (status, body) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/identify",
        json!({
            "cluster_id":7,
            "name":"target",
            "create_new":true,
            "request_id":"identify-action-log",
        }),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "identified");
    let actions = fs::read_dir(journal.0.join("config/actions"))
        .expect("action directory")
        .flatten()
        .flat_map(|entry| {
            fs::read_to_string(entry.path())
                .expect("action log")
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .map(|line| serde_json::from_str::<Value>(&line).expect("action json"))
        .collect::<Vec<_>>();
    let action = actions
        .iter()
        .find(|entry| entry["action"] == "speaker_identified")
        .expect("speaker identify action");
    assert_eq!(action["params"]["entity_id"], body["entity_id"]);
    assert_eq!(action["params"]["cluster_id"], 7);
    assert_eq!(
        action["params"]["voiceprints_saved"],
        body["voiceprints_saved"]
    );
    assert_eq!(
        action["params"]["segments_updated"],
        body["segments_updated"]
    );
}

#[tokio::test]
async fn scan_without_a_confirmed_owner_leaves_cache_untouched() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.cache_markers();
    let cache = fs::read(journal.0.join("awareness/discovery_clusters.json")).expect("cache");
    let resolved =
        fs::read(journal.0.join("awareness/discovery_clusters.resolved.json")).expect("resolved");

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "degraded");
    assert_eq!(
        body["issues"][0]["reason_code"],
        "speaker_discovery_owner_voice_unavailable"
    );
    assert_eq!(
        fs::read(journal.0.join("awareness/discovery_clusters.json")).expect("cache"),
        cache
    );
    assert_eq!(
        fs::read(journal.0.join("awareness/discovery_clusters.resolved.json")).expect("resolved"),
        resolved
    );
}

#[tokio::test]
async fn scan_with_too_few_candidates_clears_both_cache_files() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    add_candidates(&journal, 4);
    journal.cache_markers();

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["clusters"], json!([]));
    assert!(!journal.0.join("awareness/discovery_clusters.json").exists());
    assert!(
        !journal
            .0
            .join("awareness/discovery_clusters.resolved.json")
            .exists()
    );
}

#[tokio::test]
async fn scan_helper_invoke_failure_is_retryable_and_preserves_cache() {
    install_discovery_helper();
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    add_candidates(&journal, 6);
    journal.cache_markers();
    let cache = fs::read(journal.0.join("awareness/discovery_clusters.json")).expect("cache");

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["reason_code"], "speaker_discovery_failed");
    assert_eq!(body["retryable"], true);
    assert_eq!(
        fs::read(journal.0.join("awareness/discovery_clusters.json")).expect("cache"),
        cache
    );
    assert!(
        journal
            .0
            .join("awareness/discovery_clusters.resolved.json")
            .exists()
    );
}

#[tokio::test]
async fn scan_helper_response_failure_is_not_retryable_and_preserves_cache() {
    install_discovery_helper();
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    add_candidates(&journal, 7);
    journal.cache_markers();
    let cache = fs::read(journal.0.join("awareness/discovery_clusters.json")).expect("cache");

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["reason_code"], "speaker_discovery_failed");
    assert_eq!(body["retryable"], false);
    assert_eq!(
        fs::read(journal.0.join("awareness/discovery_clusters.json")).expect("cache"),
        cache
    );
    assert!(
        journal
            .0
            .join("awareness/discovery_clusters.resolved.json")
            .exists()
    );
}

#[tokio::test]
async fn scan_all_noise_clears_both_cache_files() {
    install_discovery_helper();
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    add_candidates(&journal, 8);
    journal.cache_markers();

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["clusters"], json!([]));
    assert!(!journal.0.join("awareness/discovery_clusters.json").exists());
    assert!(
        !journal
            .0
            .join("awareness/discovery_clusters.resolved.json")
            .exists()
    );
}

#[tokio::test]
async fn scan_publishes_viable_clusters_and_keeps_null_label_rows_eligible() {
    install_discovery_helper();
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    journal.candidate_segment(
        1,
        json!({"labels":[{"sentence_id":1,"speaker":null}]}),
        &[
            unit(0.0, 3.0),
            threshold_boundary(),
            unit(0.0, 0.0),
            unit(f32::INFINITY, 0.0),
            unit(f32::NAN, 0.0),
            unit(0.5, 0.0),
        ],
    );
    for index in 2..=5 {
        journal.candidate_segment(index, json!({"labels":[]}), &[unit(0.0, 1.0)]);
    }
    journal.cache_markers();

    let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "degraded");
    assert_eq!(
        body["issues"][0]["reason_code"],
        "speaker_discovery_invalid_embeddings"
    );
    assert_eq!(body["issues"][0]["count"], 3);
    assert_eq!(body["clusters"][0]["cluster_id"], 0);
    assert_eq!(body["clusters"][0]["size"], 5);

    let path = journal.0.join("awareness/discovery_clusters.json");
    let raw = fs::read_to_string(&path).expect("cache");
    assert!(raw.starts_with("{\n  \"version\":"), "{raw}");
    let cache: Value = serde_json::from_str(&raw).expect("cache json");
    let members = cache["clusters"]["0"].as_array().expect("members");
    assert!(
        members
            .iter()
            .any(|member| { member["segment_key"] == "120000_1" && member["sentence_id"] == 1 })
    );
    assert!(
        !members
            .iter()
            .any(|member| { member["segment_key"] == "120000_1" && member["sentence_id"] != 1 })
    );
    assert!(
        fs::read_dir(journal.0.join("awareness"))
            .expect("awareness")
            .flatten()
            .all(|entry| !entry.file_name().to_string_lossy().ends_with(".tmp"))
    );
    assert!(
        journal
            .0
            .join("awareness/discovery_clusters.resolved.json")
            .exists(),
        "success must not remove the resolved sentinel"
    );
}

#[tokio::test]
async fn scan_hides_clusters_with_at_least_half_dismissed_provenance() {
    install_discovery_helper();
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.owner_centroid();
    add_candidates(&journal, 5);
    journal.cache(candidate_members(5));

    let (status, dismissed) = reviewed_call(
        &journal.0,
        "/app/speakers/api/discovery/dismiss",
        json!({"cluster_id":7,"disposition":"quiet"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{dismissed}");

    let (status, scan) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{scan}");
    assert_eq!(scan["clusters"], json!([]));
    let cache: Value = serde_json::from_slice(
        &fs::read(journal.0.join("awareness/discovery_clusters.json")).expect("cache"),
    )
    .expect("cache json");
    assert!(cache["clusters"]["0"].is_array(), "{cache}");
}

#[tokio::test]
async fn discovery_cache_and_scan_replay_connected_dismissals_with_layout_identity() {
    install_discovery_helper();
    for layout in ["named", "direct"] {
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.owner_centroid();
        add_candidates(&journal, 5);
        let mut provenance = candidate_members(7);
        for member in provenance.as_array_mut().expect("members") {
            member["stream_layout"] = json!(layout);
        }
        let history_path = journal.0.join("speakers/cluster-dismissals.jsonl");
        let mut prior = String::new();
        for indexes in [&[0, 5][..], &[5, 6], &[6, 3, 4]] {
            journal.cache(Value::Array(
                indexes
                    .iter()
                    .map(|index| provenance[*index].clone())
                    .collect(),
            ));
            let (status, body) = reviewed_call(
                &journal.0,
                "/app/speakers/api/discovery/dismiss",
                json!({"cluster_id":7,"disposition":"quiet"}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let history = fs::read_to_string(&history_path).expect("history");
            assert!(
                history.starts_with(&prior),
                "append rewrote existing history"
            );
            prior = history;
        }
        let (status, scan) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{scan}");
        let before_read = snapshot(&journal.0);
        let (status, cache) = discovery_cache(&journal.0).await;
        assert_eq!(status, StatusCode::OK, "{cache}");
        let expected = usize::from(layout == "direct");
        assert_eq!(
            scan["clusters"].as_array().expect("scan clusters").len(),
            expected
        );
        assert_eq!(
            cache["clusters"].as_array().expect("cache clusters").len(),
            expected
        );
        assert_eq!(
            snapshot(&journal.0),
            before_read,
            "read changed journal state"
        );
    }
}

#[tokio::test]
async fn dismissal_history_preserves_each_callers_admission_and_error_policy() {
    install_discovery_helper();
    let valid = json!({"members":candidate_members(5)}).to_string();
    let mut tolerant = candidate_members(5);
    for member in tolerant.as_array_mut().expect("members") {
        member["sentence_id"] = json!(" 1 ");
    }
    for (history, read_status, scan_status) in [
        (
            format!("{valid}\nnot-json\n"),
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
        (
            format!("{valid}\n \n"),
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::OK,
        ),
        (
            json!({"members":tolerant}).to_string(),
            StatusCode::OK,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
        (
            json!({"members":[{}]}).to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    ] {
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.owner_centroid();
        add_candidates(&journal, 5);
        journal.cache(candidate_members(5));
        fs::create_dir_all(journal.0.join("speakers")).expect("speakers");
        let history_path = journal.0.join("speakers/cluster-dismissals.jsonl");
        fs::write(&history_path, &history).expect("history");
        let before_read = snapshot(&journal.0);
        let (status, body) = discovery_cache(&journal.0).await;
        assert_eq!(status, read_status, "{body}");
        assert_eq!(
            snapshot(&journal.0),
            before_read,
            "read changed journal state"
        );
        let (status, body) = call(&journal.0, "/app/speakers/api/discovery/scan", json!({})).await;
        assert_eq!(status, scan_status, "{body}");
        assert_eq!(fs::read_to_string(&history_path).expect("history"), history);
    }
}

#[tokio::test]
async fn a_naming_needs_a_request_id_and_checking_a_name_does_not() {
    for (route, id) in [
        ("/app/speakers/api/discovery/identify", json!("7")),
        (NAMING_ROUTE, json!(7)),
    ] {
        let journal = Journal::new();
        journal.entity("owner", true);
        journal.candidate_segment(1, json!({"labels":[]}), &[unit(0.0, 1.0)]);
        journal.cache(candidate_members(1));
        let before = snapshot(&journal.0);

        // What the page posts when it checks a name.
        let check = json!({
            "cluster_id":id,"name":"target","create_new":true,"resolve_only":true,"entity_type":"Person",
        });
        let (status, body) = reviewed_call(&journal.0, route, check).await;
        assert_eq!(status, StatusCode::OK, "{route}: {body}");

        for request_id in [Value::Null, json!(""), json!(" ")] {
            let naming = json!({
                "cluster_id":id,"name":"target","create_new":true,"request_id":request_id,
            });
            let (status, body) = reviewed_call(&journal.0, route, naming).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{route}: {body}");
            assert_eq!(body["reason_code"], "missing_required_field", "{route}");
            assert_eq!(body["detail"], "request_id is required", "{route}");
        }
        assert_eq!(snapshot(&journal.0), before, "{route}");
    }
}

#[tokio::test]
async fn two_voices_are_named_one_after_the_other() {
    {
        let route = NAMING_ROUTE;
        let journal = Journal::new();
        journal.entity("owner", true);
        for (index, person) in [(1, "first"), (2, "second")] {
            journal.entity(person, false);
            journal.candidate_segment(index, json!({"labels":[]}), &[unit(0.0, 1.0)]);
            journal.cache(json!([candidate_members(index)[index - 1]]));
            let naming = json!({
                "cluster_id":7,"entity_id":person,"request_id":format!("naming-{index}"),
            });
            let (status, body) = reviewed_call(&journal.0, route, naming).await;
            assert_eq!(status, StatusCode::OK, "{route}: {body}");
            assert_eq!(body["status"], "identified", "{route}: {body}");
            assert_eq!(body["entity_id"], person, "{route}: {body}");
        }
    }
}

/// The terminal offers a retry only for a naming that may have started.
#[tokio::test]
async fn naming_a_voice_that_is_not_in_the_scan_is_refused_before_it_starts() {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("target", false);
    journal.candidate_segment(1, json!({"labels":[]}), &[unit(0.0, 1.0)]);
    journal.cache(candidate_members(1));
    let (status, body) = reviewed_call(
        &journal.0,
        NAMING_ROUTE,
        json!({"cluster_id":99,"entity_id":"target","request_id":"not-in-the-scan"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["reason_code"], "speaker_voice_changed");
    assert!(
        !journal
            .0
            .join("speakers/identify-operations.jsonl")
            .exists()
    );
}

/// "alex" is already here, and the owner names a voice "alexa" as someone new.
fn someone_new() -> (Journal, Value) {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("alex", false);
    journal.candidate_segment(1, json!({"labels":[]}), &[unit(0.0, 1.0)]);
    journal.cache(candidate_members(1));
    let naming = json!({
        "cluster_id":"7","request_id":"someone-new","entity_type":"Person",
        "name":"alexa","create_new":true,"reviewed_near_match_entity_ids":["alex"],
    });
    (journal, naming)
}

/// One "alexa", with the voice sample and the label.
fn assert_someone_new_was_named(journal: &Journal, status: StatusCode, body: &Value) {
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "identified", "{body}");
    assert_eq!(body["entity_id"], "alexa", "{body}");
    assert_eq!(body["voiceprints_saved"], 1, "{body}");

    let people = solstone_core_entity::load_all_journal_entities(&journal.0)
        .expect("people")
        .into_iter()
        .map(|person| person.id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(people, ["alex", "alexa", "owner"].map(str::to_owned).into());
    let samples = solstone_core_entity::load_entity_voiceprints_file(&journal.0, "alexa")
        .expect("voice samples");
    assert_eq!(samples.metadata.len(), 1);
    let labels: Value = serde_json::from_slice(
        &fs::read(
            journal
                .0
                .join("chronicle")
                .join(DAY)
                .join(STREAM)
                .join("120000_1/talents/speaker_labels.json"),
        )
        .expect("labels"),
    )
    .expect("labels json");
    assert_eq!(labels["labels"][0]["speaker"], "alexa");
}

fn assert_kept_separate(journal: &Journal) {
    assert!(
        solstone_core_speaker_resolve::keep_separate::find_assertion(&journal.0, "alex", "alexa")
            .expect("keep separate")
            .is_some()
    );
}

const NAMING_ROUTE: &str = "/app/speakers/api/discovery/identify";

/// The page's name check: the same name, and nothing written.
async fn check_name(journal: &Journal) -> Value {
    let (status, body) = reviewed_call(
        &journal.0,
        NAMING_ROUTE,
        json!({"cluster_id":"7","name":"alexa","create_new":true,"resolve_only":true,"entity_type":"Person"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// A naming that stopped at "keep separate" because its stored plan has a count of 0.
async fn stopped_naming() -> (Journal, Value) {
    let (journal, naming) = someone_new();
    let store = journal.0.join("speakers/keep-separate.jsonl");
    fs::create_dir_all(&store).expect("something in the way of the store");
    let (status, body) = reviewed_call(&journal.0, NAMING_ROUTE, naming.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["reason_code"], "speaker_identify_recoverable");
    fs::remove_dir(&store).expect("clear the store");

    let ledger = journal.0.join("speakers/identify-operations.jsonl");
    let mut stored = 0;
    let rows = fs::read_to_string(&ledger)
        .expect("ledger")
        .lines()
        .map(|line| {
            let mut row: Value = serde_json::from_str(line).expect("ledger row");
            if let Some(entry) = row.pointer_mut("/prepared_plan/keep_separate_assertions/0") {
                entry["detection_count_used"] = json!(0);
                entry["intended_record"]["detection_count"] = json!(0);
                stored += 1;
            }
            format!("{row}\n")
        })
        .collect::<String>();
    assert_eq!(stored, 1);
    fs::write(&ledger, rows).expect("older plan");
    (journal, naming)
}

#[tokio::test]
async fn a_voice_is_named_as_someone_new_beside_other_people() {
    let (journal, naming) = someone_new();
    let checked = check_name(&journal).await;
    assert_eq!(checked["candidates"][0]["id"], "alex", "{checked}");

    let (status, body) = reviewed_call(&journal.0, NAMING_ROUTE, naming).await;
    assert_someone_new_was_named(&journal, status, &body);
    assert_kept_separate(&journal);
}

#[tokio::test]
async fn a_naming_stopped_with_a_zero_count_finishes_on_retry() {
    let (journal, naming) = stopped_naming().await;
    let (status, body) = reviewed_call(&journal.0, NAMING_ROUTE, naming).await;
    assert_someone_new_was_named(&journal, status, &body);
    assert_kept_separate(&journal);
}

/// Undoing a naming takes the new person away, unless something else has since
/// said "keep separate" about them.
#[tokio::test]
async fn undoing_a_naming_takes_the_new_person_away_unless_they_are_kept_separate_since() {
    // Nothing since, the owner's own answer, another naming's.
    for since in [None, Some(None), Some(Some("idop_another"))] {
        let (journal, naming) = someone_new();
        solstone_core_indexer_store::db::open_index(&journal.0).expect("index");
        let (status, body) = reviewed_call(&journal.0, NAMING_ROUTE, naming).await;
        assert_someone_new_was_named(&journal, status, &body);
        if let Some(operation) = since {
            solstone_core_speaker_resolve::keep_separate::record_keep_separate_assertion(
                &journal.0, "alex", "alexa", "owner", operation, 1,
            )
            .expect("a later answer");
        }

        let (status, report) = reviewed_call(
            &journal.0,
            "/app/speakers/api/discovery/identify/undo",
            json!({"operation_id":body["operation_id"]}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{since:?}: {report}");
        let people = solstone_core_entity::load_all_journal_entities(&journal.0)
            .expect("people")
            .into_iter()
            .map(|person| person.id)
            .collect::<Vec<_>>();
        assert_eq!(
            people.contains(&"alexa".to_owned()),
            since.is_some(),
            "{since:?}: {people:?}: {report}"
        );
        assert!(people.contains(&"alex".to_owned()), "{people:?}");
        if since.is_some() {
            assert_kept_separate(&journal);
        }
    }
}

/// Reopening the page makes a new request ID, and the name now finds the person
/// the stopped naming added.
#[tokio::test]
async fn a_stopped_naming_does_not_block_naming_the_voice_again() {
    let (journal, _) = stopped_naming().await;
    let checked = check_name(&journal).await;
    assert_eq!(checked["status"], "resolved", "{checked}");
    assert_eq!(checked["entity_id"], "alexa", "{checked}");

    let (status, body) = reviewed_call(
        &journal.0,
        NAMING_ROUTE,
        json!({"cluster_id":"7","entity_id":"alexa","entity_type":"Person","request_id":"came-back"}),
    )
    .await;
    assert_someone_new_was_named(&journal, status, &body);
}

/// The voice of these recordings, one line of each.
fn voice(indexes: &[usize]) -> Value {
    let lines = candidate_members(4);
    indexes
        .iter()
        .map(|index| lines[index - 1].clone())
        .collect()
}

/// Four recordings, and a voice under number 7 that holds the first two.
fn two_voices() -> Journal {
    let journal = Journal::new();
    journal.entity("owner", true);
    journal.entity("target", false);
    add_candidates(&journal, 4);
    journal.found(json!({"7":voice(&[1, 2]),"8":voice(&[3, 4])}));
    journal
}

/// What the sheet has of the voice it shows.
async fn reviewed(journal: &Journal, number: i64) -> Value {
    let (status, body) = read(
        &journal.0,
        &format!("/app/speakers/api/discovery/cluster/{number}/presence"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["lines_digest"].is_string(), "{body}");
    body["lines_digest"].clone()
}

const DISMISS_ROUTE: &str = "/app/speakers/api/discovery/dismiss";

/// The two changes the sheet makes of a voice.
fn changes(number: i64, lines: &Value) -> [(&'static str, Value); 2] {
    [
        (
            NAMING_ROUTE,
            json!({"cluster_id":number,"lines_digest":lines,"entity_id":"target","request_id":"reviewed"}),
        ),
        (
            DISMISS_ROUTE,
            json!({"cluster_id":number,"lines_digest":lines,"disposition":"quiet"}),
        ),
    ]
}

/// Everything in the journal but its locks.
fn written(journal: &Journal) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = snapshot(&journal.0);
    files.retain(|path, _| path.extension().is_none_or(|extension| extension != "lock"));
    files
}

#[tokio::test]
async fn a_number_that_is_another_voices_by_now_is_neither_named_nor_dismissed() {
    for (what, now) in [
        ("another voice", Some(json!({"7":voice(&[3, 4])}))),
        ("one line more", Some(json!({"7":voice(&[1, 2, 3])}))),
        ("one line less", Some(json!({"7":voice(&[1])}))),
        ("no voice", Some(json!({"8":voice(&[1, 2])}))),
        ("no scan", None),
    ] {
        for change in 0..2 {
            let journal = two_voices();
            let lines = reviewed(&journal, 7).await;
            match &now {
                Some(clusters) => journal.found(clusters.clone()),
                None => fs::remove_file(journal.0.join("awareness/discovery_clusters.json"))
                    .expect("clear the scan"),
            }
            let before = written(&journal);
            let (route, body) = changes(7, &lines)[change].clone();
            let (status, answer) = call(&journal.0, route, body).await;
            assert_eq!(status, StatusCode::CONFLICT, "{what}, {route}: {answer}");
            assert_eq!(answer["reason_code"], "speaker_voice_changed", "{what}");
            assert_eq!(written(&journal), before, "{what}, {route}");
        }
    }
}

#[tokio::test]
async fn reviewed_lines_that_cannot_be_read_are_not_taken_for_none() {
    let journal = two_voices();
    let before = written(&journal);
    for lines in [Value::Null, json!(7)] {
        for (route, body) in changes(7, &lines) {
            let (status, answer) = call(&journal.0, route, body).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{route}: {answer}");
            assert_eq!(answer["reason_code"], "missing_required_field", "{route}");
        }
    }
    assert_eq!(written(&journal), before);
}

#[tokio::test]
async fn a_reviewed_voice_keeps_its_lines_through_a_scan() {
    for (number, clusters) in [
        (7, json!({"7":voice(&[1, 2])})),
        (7, json!({"7":voice(&[2, 1])})),
        (8, json!({"7":voice(&[3, 4]),"8":voice(&[2, 1])})),
    ] {
        for change in 0..2 {
            let journal = two_voices();
            let lines = reviewed(&journal, 7).await;
            journal.found(clusters.clone());
            let (route, body) = changes(number, &lines)[change].clone();
            let (status, answer) = call(&journal.0, route, body).await;
            assert_eq!(status, StatusCode::OK, "{clusters}, {route}: {answer}");
            let speakers = [1, 2, 3, 4].map(|index| journal.speaker(index));
            if route == NAMING_ROUTE {
                assert_eq!(json!(speakers), json!(["target", "target", null, null]));
            } else {
                assert_eq!(json!(speakers), json!([null, null, null, null]));
                assert_eq!(answer["member_count"], 2, "{answer}");
            }
        }
    }
}

/// A naming keeps the lines it started with. Sent again it is never told that
/// nothing was written, and never moves to the voice that has the number now.
#[tokio::test]
async fn a_naming_sent_again_stays_with_its_own_voice() {
    for now in [
        Some(json!({"7":voice(&[2])})),
        Some(json!({"8":voice(&[1])})),
        None,
    ] {
        let (journal, mut naming) = someone_new();
        journal.candidate_segment(2, json!({"labels":[]}), &[unit(0.0, 1.0)]);
        naming["lines_digest"] = reviewed(&journal, 7).await;
        let store = journal.0.join("speakers/keep-separate.jsonl");
        fs::create_dir_all(&store).expect("something in the way of the store");
        let (status, body) = call(&journal.0, NAMING_ROUTE, naming.clone()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["reason_code"], "speaker_identify_recoverable");
        fs::remove_dir(&store).expect("clear the store");

        match &now {
            Some(clusters) => journal.found(clusters.clone()),
            None => fs::remove_file(journal.0.join("awareness/discovery_clusters.json"))
                .expect("clear the scan"),
        }
        let (status, body) = call(&journal.0, NAMING_ROUTE, naming.clone()).await;
        assert_someone_new_was_named(&journal, status, &body);
        let (status, again) = call(&journal.0, NAMING_ROUTE, naming).await;
        assert_eq!(status, StatusCode::OK, "{again}");
        assert_eq!(again["operation_id"], body["operation_id"]);
        assert_eq!(journal.speaker(2), Value::Null, "{now:?}");
    }
}

#[tokio::test]
async fn a_reviewed_voice_can_be_named_again_after_an_undo() {
    let journal = two_voices();
    let lines = reviewed(&journal, 7).await;
    let [(route, mut naming), _] = changes(7, &lines);
    let (status, body) = call(&journal.0, route, naming.clone()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(journal.speaker(1), "target");
    let (status, report) = call(
        &journal.0,
        "/app/speakers/api/discovery/identify/undo",
        json!({"operation_id":body["operation_id"]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(journal.speaker(1), Value::Null);
    naming["request_id"] = json!("once more");
    let (status, body) = call(&journal.0, route, naming).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(journal.speaker(1), "target");
}

#[tokio::test]
async fn a_rescanned_number_without_the_reviewed_lines_cannot_change_a_voice() {
    for change in 0..2 {
        let journal = two_voices();
        let lines = reviewed(&journal, 7).await;
        journal.found(json!({"7":voice(&[3,4]),"8":voice(&[1,2])}));
        let before = written(&journal);
        let (route, mut body) = changes(7, &lines)[change].clone();
        body.as_object_mut().unwrap().remove("lines_digest");
        let (status, answer) = call(&journal.0, route, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{route}: {answer}");
        assert_eq!(written(&journal), before);
    }
}

#[cfg(feature = "full-tests")]
#[tokio::test]
async fn terminal_review_follows_the_voice_through_a_rescan() {
    use solstone_core_sol_client::aggregate::handler_for;
    use solstone_core_sol_client::command::{CommandContext, Stdin};
    use solstone_core_sol_client::transport::UreqHttpTransport;
    for verb in ["dismiss-cluster", "identify"] {
        let journal = two_voices();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let app = router(journal.0.clone());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let run = |cmd: &'static str, args: Vec<String>| {
            tokio::task::spawn_blocking(move || {
                let (_, handler) = handler_for(&["speakers", cmd]).unwrap();
                handler(CommandContext {
                    args: &args,
                    env: &BTreeMap::new(),
                    stdin: Stdin::Text(""),
                    transport: &UreqHttpTransport::new(i64::from(port)),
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
        };
        let digest = reviewed(&journal, 7).await;
        let shown = run("presence", vec!["7".into()]).await.unwrap();
        assert_eq!(shown.exit, 0, "{}", shown.stderr);
        journal.found(json!({"7":voice(&[3,4]),"8":voice(&[1,2])}));
        let before = written(&journal);
        let mut args: Vec<String> = if verb == "identify" {
            ["7", "--entity-id", "target"]
        } else {
            ["7", "--disposition", "quiet"]
        }
        .map(str::to_owned)
        .to_vec();
        let missing = run(verb, args.clone()).await.unwrap();
        assert_ne!(missing.exit, 0, "{verb}: {}", missing.stdout);
        assert!(
            shown.stdout.contains(digest.as_str().unwrap()),
            "{}",
            shown.stdout
        );
        args.extend([
            "--lines-digest".to_owned(),
            digest.as_str().unwrap().to_owned(),
        ]);
        let stale = run(verb, args.clone()).await.unwrap();
        assert_ne!(stale.exit, 0);
        assert!(!stale.stderr.contains("--request-id"));
        assert_eq!(written(&journal), before);
        args[0] = "8".into();
        let fresh = run(verb, args).await.unwrap();
        assert_eq!(fresh.exit, 0, "{verb}: {}", fresh.stderr);
        assert_ne!(written(&journal), before);
        server.abort();
    }
}

#[tokio::test]
async fn old_terminal_gets_an_update_instruction() {
    let journal = two_voices();
    let before = written(&journal);
    let (status, answer) = call(
        &journal.0,
        "/app/speakers/api/discovery/identify-cli",
        json!({"cluster_id":7,"entity_id":"target","request_id":"legacy"}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        answer["error"]
            .as_str()
            .unwrap()
            .contains("update solstone")
    );
    assert_eq!(written(&journal), before);
}
