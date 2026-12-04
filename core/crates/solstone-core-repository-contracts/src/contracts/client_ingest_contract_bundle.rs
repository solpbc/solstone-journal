// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Generated-contract oracle for the served linked-device ingest surface.
//!
//! This deliberately projects only the two Rust-served devices/ingest
//! operations: upload and segment listing. Pairing and root SSE are live
//! but orthogonal, while retired legacy routes have no live Rust
//! implementation and must not be projected.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

const BUNDLE_SEMVER: &str = "15.6.0";
const BUNDLE_DIRECTORY: &str = "docs/openapi/client-ingest-contract";
const AUTHORITY_PATH: &str =
    "core/crates/solstone-core-repository-contracts/src/contracts/client_ingest_authority.json";
/// The client-ingest OpenAPI authority is `client_ingest_authority.json`, colocated with this
/// generator. Edit that file directly as verbatim JSON; it is the sole hand-edited authority for
/// this bundle. Regenerate committed contract artifacts with
/// `cargo test --manifest-path core/Cargo.toml -p solstone-core-repository-contracts --lib client_ingest_contract_bundle::regenerate_client_ingest_contract_bundle -- --ignored`.
const CLIENT_INGEST_AUTHORITY: &str = include_str!("client_ingest_authority.json");
const ARTIFACTS: [&str; 7] = [
    "manifest.json",
    "projection.openapi.json",
    "vectors.json",
    "fixtures/wire-behavior.json",
    "fixtures/screenshots-golden.jsonl",
    "fixtures/folder-golden.jsonl",
    "consumer-audit.json",
];
const OPERATION_SPECS: [(&str, &str, &str); 6] = [
    ("/app/devices/ingest", "post", "client.ingestUpload"),
    (
        "/app/devices/ingest/segments/{day}",
        "get",
        "client.ingestSegments",
    ),
    (
        "/app/devices/ingest/obsidian/vaults",
        "get",
        "client.ingestObsidianVaults",
    ),
    (
        "/app/devices/ingest/folder/supported",
        "get",
        "client.ingestFolderSupported",
    ),
    (
        "/app/devices/ingest/folder/estimate",
        "post",
        "client.ingestFolderEstimate",
    ),
    (
        "/app/devices/ingest/folder/facets",
        "get",
        "client.ingestFolderFacets",
    ),
];
const COMPONENT_CLOSURE: [&str; 11] = [
    "Error",
    "FileDescriptor",
    "SegmentFile",
    "ObsidianVaultsEnvelope",
    "RefusedFile",
    "FolderSupportedEnvelope",
    "FolderEstimateRequest",
    "FolderEstimateEnvelope",
    "FolderFacetsEnvelope",
    "SegmentItem",
    "SegmentsEnvelope",
];
/// Upload refusals a device must handle for content it sends, each with an
/// example detail.
const UPLOAD_REFUSALS: [(&str, &str); 6] = [
    ("browser_record_invalid", "row=1 field=blocks cause=limit"),
    (
        "calendar_note_invalid",
        "line 2: changed_at falls outside the segment window",
    ),
    (
        "obsidian_note_invalid",
        "line 2: changed_at falls outside the segment window",
    ),
    (
        "screenshot_invalid",
        "meta.screenshot.captured_at must be RFC 3339 with an offset",
    ),
    (
        "folder_invalid",
        "meta.folder is required and must be an object",
    ),
    (
        "folder_file_invalid",
        "content_hash does not match file bytes",
    ),
];
/// The photos source's answers are pointed to by this authority path.
const PHOTOS_ANSWERS_POINTER: &str = "/paths/~1app~1devices~1ingest/post/x-sources/photos/answers";
/// Fixture ids for the photos answers start with this.
const PHOTOS_FIXTURE_PREFIX: &str = "declared.client.ingestUpload.photos.";
/// The answer fields a photos fixture pins, copied from its authority row.
const PHOTOS_PINNED_FIELDS: [&str; 7] = [
    "status",
    "reason_code",
    "day",
    "segment",
    "existing_day",
    "existing_segment",
    "file_descriptors",
];
/// The reduced copy the journal's own tests upload. Its size and SHA-256 fill
/// the `ok` answer's descriptor.
const PHOTOS_TEST_JPEG: &[u8] =
    include_bytes!("../../../solstone-core-ingest/tests/fixtures/library_photo.jpg");
const INGEST_STATUSES: [&str; 5] = ["ok", "duplicate", "collision", "conflict", "failed"];
const SEGMENT_FILE_STATUSES: [&str; 3] = ["present", "missing", "processed"];
const FILE_DISPOSITIONS: [&str; 3] = ["written", "already_held", "received_not_written"];

type ArtifactMap = BTreeMap<&'static str, Vec<u8>>;

fn repository_root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository checkout root")
        .to_path_buf();
    assert!(
        root.join("Makefile").is_file(),
        "repository root has Makefile"
    );
    root
}

fn object<'a>(value: &'a Value, context: &str) -> &'a Map<String, Value> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("{context} must be an object"))
}

fn string<'a>(value: &'a Value, context: &str) -> &'a str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("{context} must be a string"))
}

fn member<'a>(object: &'a Map<String, Value>, key: &str, context: &str) -> &'a Value {
    object
        .get(key)
        .unwrap_or_else(|| panic!("{context} is missing {key}"))
}

fn canonicalize(value: &Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.iter().map(canonicalize).collect()),
        Value::Object(values) => {
            let mut keys = values.keys().collect::<Vec<_>>();
            keys.sort_unstable();
            let mut canonical = Map::new();
            for key in keys {
                canonical.insert(key.clone(), canonicalize(&values[key]));
            }
            Value::Object(canonical)
        }
        _ => value.clone(),
    }
}

fn render_json(value: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(&canonicalize(value)).expect("serialize JSON");
    bytes.push(b'\n');
    bytes
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn selected_projection(authority: &Value) -> Value {
    let root = object(authority, "authority document");
    let source_paths = object(
        member(root, "paths", "authority document"),
        "authority paths",
    );
    let source_schemas = object(
        member(
            object(
                member(root, "components", "authority document"),
                "authority components",
            ),
            "schemas",
            "authority components",
        ),
        "authority schemas",
    );
    let mut paths = Map::new();
    for (path, method, operation_id) in OPERATION_SPECS {
        let path_item = object(member(source_paths, path, "authority paths"), path);
        let operation = object(member(path_item, method, path), path);
        assert_eq!(
            string(member(operation, "operationId", path), "operationId"),
            operation_id,
            "authority operation changed for {path}"
        );
        paths.insert(path.to_owned(), Value::Object(path_item.clone()));
    }
    let mut schemas = Map::new();
    for name in COMPONENT_CLOSURE {
        schemas.insert(
            name.to_owned(),
            member(source_schemas, name, "authority schemas").clone(),
        );
    }

    json!({
        "openapi": string(member(root, "openapi", "authority document"), "openapi"),
        "info": {
            "title": "Linked-device v3 ingest client contract",
            "version": BUNDLE_SEMVER,
            "description": "Generated from client_ingest_authority.json. Covers only the three Rust-served linked-device devices/ingest operations: upload, segment listing and the Obsidian vault list.",
            "x-generated": true,
            "x-generated-by": "solstone-core-repository-contracts"
        },
        "paths": Value::Object(paths),
        "components": {"schemas": Value::Object(schemas)},
        "x-vocabularies": {
            "FileDescriptor.disposition": file_disposition_vocabulary(),
            "SegmentFile.status": segment_file_vocabulary(),
            "client.ingestUpload.status": ingest_status_vocabulary()
        }
    })
}

fn segment_file_vocabulary() -> Value {
    json!({
        "classification": "closed",
        "id": "SegmentFile.status",
        "source_pointer": "/components/schemas/SegmentFile/properties/status",
        "unknown_value_behavior": "reject",
        "values": SEGMENT_FILE_STATUSES,
    })
}

fn file_disposition_vocabulary() -> Value {
    json!({
        "classification": "closed",
        "id": "FileDescriptor.disposition",
        "source_pointer": "/components/schemas/FileDescriptor/properties/disposition",
        "unknown_value_behavior": "reject",
        "values": FILE_DISPOSITIONS,
    })
}

fn ingest_status_vocabulary() -> Value {
    json!({
        "classification": "closed",
        "id": "client.ingestUpload.status",
        "source_pointers": [
            "/paths/~1app~1devices~1ingest/post/responses/200/content/application~1json/schema/properties/status",
            "/paths/~1app~1devices~1ingest/post/responses/409"
        ],
        "unknown_value_behavior": "reject",
        "values": INGEST_STATUSES,
    })
}

struct ConsumerAuditSpec {
    identifier: &'static str,
    revision: &'static str,
    files: &'static [&'static str],
}

const CONSUMER_SPECS: [ConsumerAuditSpec; 4] = [
    ConsumerAuditSpec {
        identifier: "solstone-linux",
        revision: "f33878fb6c608bf43654777c4a3b7772d7375e7c",
        files: &[
            "crates/solstone-linux/src/private_link.rs",
            "crates/solstone-linux/src/upload.rs",
        ],
    },
    ConsumerAuditSpec {
        identifier: "solstone-macos",
        revision: "6565338fa4a573065c25080d3da2bf75b973f254",
        files: &[
            "Sources/solstone/IngestProtocolV3.swift",
            "Sources/solstone/UploadClient.swift",
            "Sources/solstone/SyncService.swift",
        ],
    },
    ConsumerAuditSpec {
        identifier: "solstone-tmux",
        revision: "c229b4ae034a5b10f5aeda73b71bf1ab961c0833",
        files: &["native/solstone-tmux/src/journal.rs"],
    },
    ConsumerAuditSpec {
        identifier: "solstone-windows",
        revision: "83a85437427e96cbdc7d68cc43d6c4c98cf986c7",
        files: &[
            "crates/pl-transport-win/src/client.rs",
            "crates/pl-transport-win/src/coordinator.rs",
        ],
    },
];

fn consumer_audit() -> Value {
    let mut searched_files = Vec::new();
    let mut audited_commits = Vec::new();
    for spec in &CONSUMER_SPECS {
        audited_commits.push(json!({"consumer": spec.identifier, "commit": spec.revision}));
        for source_file in spec.files {
            searched_files.push(json!({
                "consumer": spec.identifier,
                "path": source_file,
                "revision": spec.revision,
                "role": "production"
            }));
        }
    }
    json!({
        "schema": "solstone.client-ingest-contract-consumer-audit.v2",
        "audited_commits": audited_commits,
        "direct_paths": [],
        "searched_files": searched_files,
        "settings_drift_findings": [],
    })
}

fn behavior_vectors() -> Value {
    let statuses = [
        ("ok", 200, true),
        ("duplicate", 200, true),
        ("collision", 200, true),
        ("conflict", 409, false),
        ("failed", 500, false),
    ];
    let mut vectors = statuses
        .into_iter()
        .map(|(status, http_status, accepted)| {
            json!({
                "decision": {
                    "accepted": accepted,
                    "http_status": http_status,
                    "kind": "ingest_status",
                    "status": status,
                },
                "fixture_id": format!("declared.client.ingestUpload.status.{status}"),
                "id": format!("client.ingestUpload.status.{status}"),
                "kind": "declared",
                "pointers": ["/status"],
            })
        })
        .collect::<Vec<_>>();
    for reason_code in UPLOAD_REFUSALS.map(|(reason_code, _)| reason_code) {
        vectors.push(json!({
            "decision": {
                "accepted": false,
                "http_status": 400,
                "kind": "refusal",
                "reason_code": reason_code,
            },
            "fixture_id": format!("declared.client.ingestUpload.refusal.{reason_code}"),
            "id": format!("client.ingestUpload.refusal.{reason_code}"),
            "kind": "declared",
            "pointers": ["/reason_code"],
        }));
    }
    vectors.push(json!({
        "decision": {
            "accepted": true,
            "kind": "listing_collision_identity",
            "selected": [
                {"key": "120000_10~browser_a", "segment": "120000_10", "stream": "browser_a"},
                {"key": "120000_10~browser_b", "segment": "120000_10", "stream": "browser_b"}
            ]
        },
        "fixture_id": "declared.client.ingestSegments.collision.same_basename_distinct_streams",
        "id": "client.ingestSegments.collision.same_basename_distinct_streams",
        "input": collision_listing_payload(),
        "kind": "declared",
        "pointers": ["/items/0/key", "/items/1/key", "/items/0/stream", "/items/1/stream"]
    }));
    vectors.push(json!({
        "decision": {
            "accepted": false,
            "kind": "consumer_refusal",
            "reason_code": "duplicate_listing_key",
            "selected_keys": []
        },
        "fixture_id": "declared.client.ingestSegments.collision.duplicate_wire_key_refused",
        "id": "client.ingestSegments.collision.duplicate_wire_key_refused",
        "input": duplicate_wire_key_listing_payload(),
        "kind": "declared",
        "pointers": ["/items/0/key", "/items/1/key"]
    }));
    json!({"schema": "solstone.client-ingest-contract-vectors.v2", "vectors": vectors})
}

fn collision_listing_payload() -> Value {
    json!({
        "protocol_version": 3,
        "total": 2,
        "items": [
            {
                "key": "120000_10~browser_a",
                "segment": "120000_10",
                "stream": "browser_a",
                "files": [{
                    "name": "browser_pages.jsonl",
                    "size": 17,
                    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    "status": "present"
                }]
            },
            {
                "key": "120000_10~browser_b",
                "segment": "120000_10",
                "stream": "browser_b",
                "files": [{
                    "name": "browser_pages.jsonl",
                    "size": 19,
                    "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                    "status": "present"
                }]
            }
        ]
    })
}

fn duplicate_wire_key_listing_payload() -> Value {
    let mut payload = collision_listing_payload();
    payload["items"][1]["key"] = Value::String("120000_10~browser_a".to_owned());
    payload
}

/// The photos source's answer rows, in authority order.
fn photos_answers(authority: &Value) -> &Vec<Value> {
    authority
        .pointer(PHOTOS_ANSWERS_POINTER)
        .and_then(Value::as_array)
        .expect("photos answers")
}

/// One declared fixture per photos answer row. The payload is the row's pinned
/// fields; a refusal gets an example `error` and `detail`, and the `ok`
/// descriptor gets the test JPEG's size and SHA-256.
fn photos_fixtures(authority: &Value) -> Vec<Value> {
    photos_answers(authority)
        .iter()
        .map(|row| {
            let row = object(row, "photos answer");
            let id = string(member(row, "id", "photos answer"), "photos answer id");
            let mut payload = Map::new();
            for field in PHOTOS_PINNED_FIELDS {
                if let Some(value) = row.get(field) {
                    payload.insert(field.to_owned(), value.clone());
                }
            }
            if payload.contains_key("reason_code") {
                payload.insert("error".to_owned(), json!("Ingest request failed"));
                payload.insert("detail".to_owned(), member(row, "meaning", id).clone());
            }
            if let Some(Value::Array(descriptors)) = payload.get_mut("file_descriptors") {
                for descriptor in descriptors {
                    let descriptor = descriptor
                        .as_object_mut()
                        .unwrap_or_else(|| panic!("{id} descriptor must be an object"));
                    descriptor.insert("size".to_owned(), json!(PHOTOS_TEST_JPEG.len()));
                    descriptor.insert("sha256".to_owned(), json!(sha256(PHOTOS_TEST_JPEG)));
                }
            }
            json!({
                "id": format!("{PHOTOS_FIXTURE_PREFIX}{id}"),
                "kind": "declared",
                "payload": payload,
                "provenance": {
                    "http_status": member(row, "http_status", id),
                    "source": "photos",
                },
                "consumer_decision": {
                    "client_class": member(row, "client_class", id),
                },
                "schema_validation": {"valid": true},
            })
        })
        .collect()
}

fn wire_behavior(authority: &Value) -> Value {
    let statuses = [
        ("ok", 200),
        ("duplicate", 200),
        ("collision", 200),
        ("conflict", 409),
        ("failed", 500),
    ];
    let mut fixtures = statuses
        .into_iter()
        .map(|(status, http_status)| {
            let (payload, schema_validation) = match status {
                "conflict" => (
                    json!({
                        "status": "conflict",
                        "error": "Ingest request failed",
                        "reason_code": "content_conflict",
                        "detail": "held sidecar bytes conflict",
                    }),
                    json!({"valid": true}),
                ),
                "failed" => (
                    json!({"status": "failed"}),
                    json!({
                        "valid": false,
                        "note": "vocabulary-only status value; the full Error payload requires error, reason_code, and detail, and the authority enumerates no HTTP 500 reason code"
                    }),
                ),
                _ => (json!({"status": status}), json!({"valid": true})),
            };
            json!({
                "id": format!("declared.client.ingestUpload.status.{status}"),
                "kind": "declared",
                "payload": payload,
                "provenance": {
                    "http_status": http_status,
                    "vocabulary": "client.ingestUpload.status",
                },
                "schema_validation": schema_validation,
            })
        })
        .collect::<Vec<_>>();
    for (reason_code, detail) in UPLOAD_REFUSALS {
        fixtures.push(json!({
            "id": format!("declared.client.ingestUpload.refusal.{reason_code}"),
            "kind": "declared",
            "payload": {
                "detail": detail,
                "error": "Ingest request failed",
                "reason_code": reason_code,
            },
            "provenance": {
                "http_status": 400,
                "reason_code": reason_code,
            },
            "schema_validation": {
                "valid": true,
            },
        }));
    }
    fixtures.push(json!({
        "id": "declared.client.ingestSegments.collision.same_basename_distinct_streams",
        "kind": "declared",
        "payload": collision_listing_payload(),
        "provenance": {
            "http_status": 200,
            "protocol_version": 3
        },
        "consumer_decision": {
            "accepted": true,
            "selected": [
                {"key": "120000_10~browser_a", "segment": "120000_10", "stream": "browser_a"},
                {"key": "120000_10~browser_b", "segment": "120000_10", "stream": "browser_b"}
            ]
        },
        "schema_validation": {"valid": true}
    }));
    fixtures.push(json!({
        "id": "declared.client.ingestSegments.collision.duplicate_wire_key_refused",
        "kind": "declared",
        "payload": duplicate_wire_key_listing_payload(),
        "provenance": {
            "http_status": 200,
            "protocol_version": 3
        },
        "consumer_decision": {
            "accepted": false,
            "reason_code": "duplicate_listing_key",
            "selected_keys": []
        },
        "schema_validation": {"valid": true}
    }));
    fixtures.push(json!({
        "id":"declared.client.ingestObsidianVaults.current_pairs",
        "kind":"declared",
        "payload":{"vaults":[{"vault":"Notes","device":"Studio","last_synced_at":"2026-11-08T09:44:33-07:00"}]},
        "provenance":{"http_status":200,"protocol_version":3},
        "consumer_decision":{"accepted":true},
        "schema_validation":{"valid":true}
    }));
    fixtures.extend(photos_fixtures(authority));
    json!({"schema": "solstone.client-ingest-contract-fixtures.v2", "fixtures": fixtures})
}

fn manifest(authority_bytes: &[u8], openapi_spec_version: &str, artifacts: &ArtifactMap) -> Value {
    let files = [
        "consumer-audit.json",
        "fixtures/wire-behavior.json",
        "projection.openapi.json",
        "vectors.json",
    ]
    .into_iter()
    .map(|path| json!({"path": path, "sha256": sha256(&artifacts[path])}))
    .collect::<Vec<_>>();
    let audited_consumer_revisions = CONSUMER_SPECS
        .iter()
        .map(|spec| {
            json!({
                "consumer_identifier": spec.identifier,
                "revision": spec.revision,
            })
        })
        .collect::<Vec<_>>();
    let consumer_identifiers = CONSUMER_SPECS
        .iter()
        .map(|spec| spec.identifier)
        .collect::<Vec<_>>();
    json!({
        "audited_consumer_revisions": audited_consumer_revisions,
        "bundle_schema_identity": "solstone.client-ingest-contract-bundle.schema.v1",
        "bundle_semver": BUNDLE_SEMVER,
        "component_closure": COMPONENT_CLOSURE,
        "consumer_identifiers": consumer_identifiers,
        "files": files,
        "generator_identity": "solstone.repository_contracts.client_ingest_contract_bundle.v1",
        "generator_inputs": [{
            "id": "openapi.client_ingest_authority",
            "path": AUTHORITY_PATH,
            "role": "openapi_source",
            "sha256": sha256(authority_bytes)
        }],
        "client_protocol_version": 3,
        "openapi_document_version": "1.0.0",
        "openapi_spec_version": openapi_spec_version,
        "operation_ids": OPERATION_SPECS.map(|(_, _, id)| id),
        "projection_path": "projection.openapi.json",
        "schema_dialect_uri": "https://json-schema.org/draft/2020-12/schema",
        "scope_rationale": "This bundle projects only the two Rust-served linked-device devices/ingest operations: upload and segment listing. Pairing and root SSE are live but out of scope; retired legacy operations are not projected.",
        "supported_response_variants": [3],
        "vocabularies": [segment_file_vocabulary(), ingest_status_vocabulary()],
        "windows_linux_rollout_targets": []
    })
}

fn generate_bundle(authority: &Value, authority_bytes: &[u8]) -> ArtifactMap {
    let authority_root = object(authority, "authority document");
    let openapi_spec_version = string(
        member(authority_root, "openapi", "authority document"),
        "openapi",
    );
    let mut artifacts = ArtifactMap::new();
    artifacts.insert(
        "projection.openapi.json",
        render_json(&selected_projection(authority)),
    );
    artifacts.insert("vectors.json", render_json(&behavior_vectors()));
    artifacts.insert(
        "fixtures/wire-behavior.json",
        render_json(&wire_behavior(authority)),
    );
    artifacts.insert(
        "fixtures/screenshots-golden.jsonl",
        screenshots_golden(authority),
    );
    artifacts.insert("fixtures/folder-golden.jsonl", folder_golden(authority));
    artifacts.insert("consumer-audit.json", render_json(&consumer_audit()));
    artifacts.insert(
        "manifest.json",
        render_json(&manifest(authority_bytes, openapi_spec_version, &artifacts)),
    );
    artifacts
}

/// The screenshots source's golden envelopes, one compact line each, so a
/// client builds to the same lines the journal admits.
fn screenshots_golden(authority: &Value) -> Vec<u8> {
    let golden = authority
        .pointer("/paths/~1app~1devices~1ingest/post/x-sources/screenshots/golden")
        .and_then(Value::as_array)
        .expect("screenshots golden envelopes");
    let mut bytes = Vec::new();
    for envelope in golden {
        bytes.extend(serde_json::to_vec(&canonicalize(envelope)).expect("serialize envelope"));
        bytes.push(b'\n');
    }
    bytes
}

/// The folder source's golden envelopes, one compact line each, so a client
/// builds to the same lines the journal admits.
fn folder_golden(authority: &Value) -> Vec<u8> {
    let golden = authority
        .pointer("/paths/~1app~1devices~1ingest/post/x-sources/folder/golden")
        .and_then(Value::as_array)
        .expect("folder golden envelopes");
    let mut bytes = Vec::new();
    for envelope in golden {
        bytes.extend(serde_json::to_vec(&canonicalize(envelope)).expect("serialize envelope"));
        bytes.push(b'\n');
    }
    bytes
}

fn expected_bundle() -> ArtifactMap {
    let authority_bytes = CLIENT_INGEST_AUTHORITY.as_bytes();
    let authority: Value =
        serde_json::from_str(CLIENT_INGEST_AUTHORITY).expect("parse authority OpenAPI");
    generate_bundle(&authority, authority_bytes)
}

fn artifact_mismatch(path: &str, expected: &[u8], actual: &[u8]) -> Result<(), String> {
    if expected == actual {
        Ok(())
    } else {
        Err(format!("generated artifact differs: {path}"))
    }
}

#[test]
fn generated_bundle_matches_committed_files() {
    let root = repository_root();
    let expected = expected_bundle();
    for path in ARTIFACTS {
        let actual = fs::read(root.join(BUNDLE_DIRECTORY).join(path))
            .unwrap_or_else(|error| panic!("read committed {path}: {error}"));
        artifact_mismatch(path, &expected[path], &actual).unwrap_or_else(|error| panic!("{error}"));
    }
}

#[test]
fn under_bumped_manifest_semver_is_rejected() {
    let expected = expected_bundle();
    let expected_manifest = &expected["manifest.json"];
    for wrong_semver in ["9.0.0", "10.0.1"] {
        let mut manifest: Value =
            serde_json::from_slice(expected_manifest).expect("parse manifest");
        manifest["bundle_semver"] = Value::String(wrong_semver.to_owned());
        let actual = render_json(&manifest);
        let error = artifact_mismatch("manifest.json", expected_manifest, &actual)
            .expect_err("under-bumped semver must differ from generated bundle");
        assert_eq!(error, "generated artifact differs: manifest.json");
    }
}

#[test]
#[ignore = "writes committed contract artifacts; run explicitly when regenerating"]
fn regenerate_client_ingest_contract_bundle() {
    let root = repository_root();
    let expected = expected_bundle();
    for path in ARTIFACTS {
        fs::write(root.join(BUNDLE_DIRECTORY).join(path), &expected[path])
            .unwrap_or_else(|error| panic!("write {path}: {error}"));
    }
}

#[test]
fn content_refusals_are_enumerated_in_authority_and_bundle() {
    for reason_code in [
        "browser_record_invalid",
        "calendar_note_invalid",
        "obsidian_note_invalid",
        "screenshot_invalid",
        "folder_invalid",
        "folder_file_invalid",
    ] {
        assert_refusal_enumerated(reason_code);
    }
}

fn assert_refusal_enumerated(reason_code: &str) {
    let authority: Value =
        serde_json::from_str(CLIENT_INGEST_AUTHORITY).expect("parse authority OpenAPI");
    let upload_400_reason_codes = authority
        .pointer("/paths/~1app~1devices~1ingest/post/responses/400/x-reason-codes")
        .and_then(Value::as_array)
        .expect("x-reason-codes array");
    assert!(
        upload_400_reason_codes
            .iter()
            .any(|code| code.as_str() == Some(reason_code)),
        "{reason_code} must be in 400 x-reason-codes"
    );

    let error_enum = authority
        .pointer("/components/schemas/Error/properties/reason_code/enum")
        .and_then(Value::as_array)
        .expect("Error.reason_code enum");
    assert!(
        error_enum
            .iter()
            .any(|code| code.as_str() == Some(reason_code)),
        "{reason_code} must be in Error reason_code enum"
    );

    let vectors = behavior_vectors();
    let vectors_arr = vectors["vectors"].as_array().expect("vectors array");
    assert!(
        vectors_arr.iter().any(|v| {
            v["id"] == format!("client.ingestUpload.refusal.{reason_code}")
                && v["decision"]["reason_code"] == reason_code
        }),
        "{reason_code} refusal vector must be present"
    );

    let wire = wire_behavior(&authority);
    let fixtures_arr = wire["fixtures"].as_array().expect("fixtures array");
    assert!(
        fixtures_arr.iter().any(|f| {
            f["id"] == format!("declared.client.ingestUpload.refusal.{reason_code}")
                && f["payload"]["reason_code"] == reason_code
        }),
        "{reason_code} wire fixture must be present"
    );
}

/// Every photos fixture comes from one authority row, and every code it names
/// is enumerated for its status and in the error schema.
#[test]
fn photos_answers_are_enumerated_in_authority_and_bundle() {
    let authority: Value =
        serde_json::from_str(CLIENT_INGEST_AUTHORITY).expect("parse authority OpenAPI");
    let rows = photos_answers(&authority);
    let wire = wire_behavior(&authority);
    let cases = wire["fixtures"]
        .as_array()
        .expect("fixtures array")
        .iter()
        .filter(|case| {
            case["id"]
                .as_str()
                .is_some_and(|id| id.starts_with(PHOTOS_FIXTURE_PREFIX))
        })
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 8, "one photos case per answer row");
    assert_eq!(rows.len(), cases.len());
    let classes = authority
        .pointer("/paths/~1app~1devices~1ingest/post/x-sources/photos/client_classes/values")
        .and_then(Value::as_object)
        .expect("photos client classes");
    let error_enum = authority
        .pointer("/components/schemas/Error/properties/reason_code/enum")
        .and_then(Value::as_array)
        .expect("Error.reason_code enum");
    for (row, case) in rows.iter().zip(&cases) {
        let id = row["id"].as_str().expect("row id");
        assert_eq!(case["id"], format!("{PHOTOS_FIXTURE_PREFIX}{id}"));
        assert_eq!(
            case["provenance"]["http_status"], row["http_status"],
            "{id}"
        );
        let class = case["consumer_decision"]["client_class"]
            .as_str()
            .expect("client class");
        assert!(
            classes.contains_key(class),
            "{id}: {class} is not a client class"
        );
        let Some(reason_code) = case["payload"]["reason_code"].as_str() else {
            continue;
        };
        let status = case["provenance"]["http_status"].to_string();
        let listed = authority
            .pointer(&format!(
                "/paths/~1app~1devices~1ingest/post/responses/{status}/x-reason-codes"
            ))
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("{status} x-reason-codes"));
        assert!(
            listed.iter().any(|code| code == reason_code),
            "{reason_code} must be in {status} x-reason-codes"
        );
        assert!(
            error_enum.iter().any(|code| code == reason_code),
            "{reason_code} must be in Error reason_code enum"
        );
    }
}

/// The photos answers, written out by hand so a change to the authority that
/// changes what a device does fails here too.
#[test]
fn photos_answers_match_their_literal_table() {
    /// id, HTTP status, `status`, `reason_code`, client class.
    type Row = (
        &'static str,
        u16,
        Option<&'static str>,
        Option<&'static str>,
        &'static str,
    );
    const LITERAL: [Row; 8] = [
        ("ok", 200, Some("ok"), None, "delivered"),
        (
            "duplicate_existing",
            200,
            Some("duplicate"),
            None,
            "delivered",
        ),
        ("duplicate_none", 200, Some("duplicate"), None, "delivered"),
        (
            "not_wanted",
            409,
            None,
            Some("photo_not_wanted"),
            "not_wanted",
        ),
        (
            "selection_pending",
            503,
            Some("retryable"),
            Some("photo_selection_pending"),
            "hold",
        ),
        ("invalid", 400, None, Some("envelope_invalid"), "attention"),
        (
            "retry",
            503,
            Some("retryable"),
            Some("journal_write_failed"),
            "hold",
        ),
        (
            "restore_pending",
            409,
            None,
            Some("journal_write_failed"),
            "hold",
        ),
    ];
    let authority: Value =
        serde_json::from_str(CLIENT_INGEST_AUTHORITY).expect("parse authority OpenAPI");
    let generated = photos_fixtures(&authority);
    assert_eq!(generated.len(), LITERAL.len());
    for (case, (id, http_status, status, reason_code, client_class)) in
        generated.iter().zip(LITERAL)
    {
        assert_eq!(case["id"], format!("{PHOTOS_FIXTURE_PREFIX}{id}"));
        assert_eq!(case["provenance"]["http_status"], http_status, "{id}");
        assert_eq!(case["payload"]["status"].as_str(), status, "{id}");
        assert_eq!(case["payload"]["reason_code"].as_str(), reason_code, "{id}");
        assert_eq!(
            case["consumer_decision"]["client_class"], client_class,
            "{id}"
        );
    }
    let ok = &generated[0]["payload"]["file_descriptors"][0];
    assert_eq!(ok["size"], PHOTOS_TEST_JPEG.len());
    assert_eq!(ok["sha256"], sha256(PHOTOS_TEST_JPEG));
    assert_eq!(ok["disposition"], "written");
}
