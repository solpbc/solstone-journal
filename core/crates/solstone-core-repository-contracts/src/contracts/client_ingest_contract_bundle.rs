// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Linked-device ingest contracts. Declared operations require a capability check.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

const BUNDLE_SEMVER: &str = "16.6.0";
const BUNDLE_DIRECTORY: &str = "docs/openapi/client-ingest-contract";
const AUTHORITY_PATH: &str =
    "core/crates/solstone-core-repository-contracts/src/contracts/client_ingest_authority.json";
/// The client-ingest OpenAPI authority is `client_ingest_authority.json`, colocated with this
/// generator. Edit that file directly as verbatim JSON; it is the sole hand-edited authority for
/// this bundle. Regenerate committed contract artifacts with
/// `cargo test --manifest-path core/Cargo.toml -p solstone-core-repository-contracts --lib client_ingest_contract_bundle::regenerate_client_ingest_contract_bundle -- --ignored`.
const CLIENT_INGEST_AUTHORITY: &str = include_str!("client_ingest_authority.json");
const ARTIFACTS: [&str; 9] = [
    "fixtures/glow.json",
    "manifest.json",
    "projection.openapi.json",
    "vectors.json",
    "fixtures/wire-behavior.json",
    "fixtures/screenshots-golden.jsonl",
    "fixtures/folder-golden.jsonl",
    "fixtures/photo-collections.json",
    "consumer-audit.json",
];
const OPERATION_SPECS: [(&str, &str, &str); 18] = [
    (
        "/app/devices/ingest/glow/bundle",
        "get",
        "client.glowBundle",
    ),
    ("/app/devices/ingest/glow/words", "get", "client.glowWords"),
    ("/app/devices/ingest/glow/part", "post", "client.glowPart"),
    (
        "/app/devices/ingest/glow/finish",
        "post",
        "client.glowFinish",
    ),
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
    (
        "/app/devices/ingest/folder/photos/scan/start",
        "post",
        "client.ingestFolderPhotosScanStart",
    ),
    (
        "/app/devices/ingest/folder/photos/scan/batch",
        "post",
        "client.ingestFolderPhotosScanBatch",
    ),
    (
        "/app/devices/ingest/folder/photos/scan/finish",
        "post",
        "client.ingestFolderPhotosScanFinish",
    ),
    (
        "/app/devices/ingest/folder/photos/scan/changes",
        "post",
        "client.ingestFolderPhotosScanChanges",
    ),
    (
        "/app/devices/ingest/folder/photos/status",
        "post",
        "client.ingestFolderPhotosStatus",
    ),
    (
        "/app/devices/ingest/folder/photos/configure",
        "post",
        "client.ingestFolderPhotosConfigure",
    ),
    (
        "/app/devices/ingest/folder/photos/wanted",
        "get",
        "client.ingestFolderPhotosWanted",
    ),
    (
        "/app/devices/ingest/folder/photos/non-copy",
        "post",
        "client.ingestFolderPhotosNonCopy",
    ),
];
const COMPONENT_CLOSURE: &[&str] = &[
    "GlowBundle",
    "GlowWordKind",
    "GlowTypedWord",
    "GlowTypedWords",
    "GlowPart",
    "GlowMedia",
    "GlowOpusVoice",
    "GlowWritingChunk",
    "GlowNotesChunk",
    "GlowTappedWord",
    "GlowTappedNote",
    "GlowWriting",
    "GlowFinish",
    "GlowPartReceipt",
    "GlowFinishReceipt",
    "GlowError",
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
    "PhotoCollectionRef",
    "InventoryOwner",
    "SourceAlias",
    "RenditionIdentity",
    "OriginalDigest",
    "TypedDigest",
    "DigestEvidence",
    "CaptureTimeEvidence",
    "TextFieldWithProvenance",
    "RatedValue",
    "CandidateLocation",
    "FolderPhotoCandidate",
    "CollectionWantedItem",
    "WantedNonCopyReport",
    "PhotoSegmentCoordinate",
    "MetadataAck",
    "PixelReceiptAck",
    "PhotoCollectionCounts",
    "CollectionRangeEstimate",
    "CollectionAttention",
    "PerDeviceAttention",
    "RecognizedExportHint",
    "PhotoCollectionStatus",
    "PhotoReceiptRecordV1",
    "CompatibilityMatrixRow",
    "FolderPhotosScanStartRequest",
    "FolderPhotosScanStartEnvelope",
    "FolderPhotosScanBatchRequest",
    "FolderPhotosScanBatchEnvelope",
    "FolderPhotosScanFinishRequest",
    "FolderPhotosScanChangesRequest",
    "FolderPhotosSelectionStatusEnvelope",
    "FolderPhotosStatusRequest",
    "FolderPhotosStatusEnvelope",
    "FolderPhotosConfigureRequest",
    "FolderPhotosWantedEnvelope",
    "FolderPhotosNonCopyEnvelope",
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
    for &name in COMPONENT_CLOSURE {
        schemas.insert(
            name.to_owned(),
            member(source_schemas, name, "authority schemas").clone(),
        );
    }

    let mut photo_collections_meta = object(
        member(root, "x-photo-collections", "authority document"),
        "x-photo-collections",
    )
    .clone();
    photo_collections_meta.remove("fixtures");

    json!({
        "openapi": string(member(root, "openapi", "authority document"), "openapi"),
        "info": {
            "title": "Linked-device v3 ingest client contract",
            "version": BUNDLE_SEMVER,
            "description": "Linked-device ingest. Check capabilities before calling declared operations.",
            "x-generated": true,
            "x-generated-by": "solstone-core-repository-contracts"
        },
        "paths": Value::Object(paths),
        "components": {"schemas": Value::Object(schemas), "parameters": &authority["components"]["parameters"]},
        "x-glow": &authority["x-glow"],
        "x-photo-collections": Value::Object(photo_collections_meta),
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
    vectors.push(json!({
        "decision": {
            "accepted": true,
            "http_status": 200,
            "kind": "typed_glow_words"
        },
        "fixture_id": "declared.client.glowWords.ok",
        "id": "client.glowWords.ok",
        "kind": "declared",
        "pointers": ["/v", "/rev", "/words/0/kind", "/words/0/photo"]
    }));
    vectors.push(json!({
        "decision": {
            "accepted": false,
            "http_status": 503,
            "kind": "refusal",
            "reason_code": "journal_unavailable"
        },
        "fixture_id": "declared.client.glowWords.unavailable",
        "id": "client.glowWords.unavailable",
        "kind": "declared",
        "pointers": ["/reason_code"]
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
    fixtures.push(json!({
        "id": "declared.client.glowWords.ok",
        "kind": "declared",
        "payload": authority["x-glow-fixtures"]["typed_words"]["response"],
        "provenance": {
            "http_status": 200,
            "protocol_version": 3,
            "capability": "glow_typed_words"
        },
        "consumer_decision": {
            "accepted": true
        },
        "schema_validation": {"valid": true}
    }));
    fixtures.push(json!({
        "id": "declared.client.glowWords.unavailable",
        "kind": "declared",
        "payload": {
            "status": "failed",
            "error": "Ingest request failed",
            "reason_code": "journal_unavailable"
        },
        "provenance": {
            "http_status": 503,
            "protocol_version": 3,
            "reason_code": "journal_unavailable"
        },
        "consumer_decision": {
            "accepted": false,
            "reason_code": "journal_unavailable"
        },
        "schema_validation": {"valid": true}
    }));
    fixtures.extend(photos_fixtures(authority));
    json!({"schema": "solstone.client-ingest-contract-fixtures.v2", "fixtures": fixtures})
}

fn manifest(authority_bytes: &[u8], openapi_spec_version: &str, artifacts: &ArtifactMap) -> Value {
    let files = [
        "consumer-audit.json",
        "fixtures/photo-collections.json",
        "fixtures/glow.json",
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
        "scope_rationale": "Linked-device ingest operations, including capability-gated declarations.",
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
    artifacts.insert(
        "fixtures/photo-collections.json",
        photo_collections_fixtures(authority),
    );
    artifacts.insert(
        "fixtures/glow.json",
        render_json(&authority["x-glow-fixtures"]),
    );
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

/// Shared synthetic fixtures for library and watched-folder photo collections.
fn photo_collections_fixtures(authority: &Value) -> Vec<u8> {
    let fixtures = authority
        .pointer("/x-photo-collections/fixtures")
        .expect("x-photo-collections.fixtures");
    render_json(fixtures)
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
    let mut diffs = Vec::new();
    for path in ARTIFACTS {
        let actual = fs::read(root.join(BUNDLE_DIRECTORY).join(path))
            .unwrap_or_else(|error| panic!("read committed {path}: {error}"));
        if let Err(error) = artifact_mismatch(path, &expected[path], &actual) {
            diffs.push(error);
        }
    }
    assert!(diffs.is_empty(), "{}", diffs.join("\n"));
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

fn collect_refs<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(r)) = map.get("$ref") {
                out.push(r.as_str());
            }
            for v in map.values() {
                collect_refs(v, out);
            }
        }
        Value::Array(items) => {
            for v in items {
                collect_refs(v, out);
            }
        }
        _ => {}
    }
}

fn value_matches_type(value: &Value, expected: &str) -> bool {
    match expected {
        "null" => value.is_null(),
        "boolean" => value.is_boolean(),
        "integer" => value.as_i64().is_some() || value.as_u64().is_some(),
        "number" => value.is_number(),
        "string" => value.is_string(),
        "array" => value.is_array(),
        "object" => value.is_object(),
        other => panic!("unsupported JSON schema type: {other}"),
    }
}

fn validate_against_schema(
    value: &Value,
    schema: &Value,
    all_schemas: &Map<String, Value>,
    path: &str,
) -> Result<(), String> {
    let obj = schema
        .as_object()
        .ok_or_else(|| format!("{path}: schema must be object"))?;
    if let Some(Value::String(ref_str)) = obj.get("$ref") {
        let name = ref_str
            .strip_prefix("#/components/schemas/")
            .ok_or_else(|| format!("{path}: unexpected $ref {ref_str}"))?;
        let target = all_schemas
            .get(name)
            .ok_or_else(|| format!("{path}: unresolved $ref {ref_str}"))?;
        return validate_against_schema(value, target, all_schemas, path);
    }
    if let Some(Value::Array(branches)) = obj.get("oneOf") {
        let matches = branches
            .iter()
            .filter(|b| validate_against_schema(value, b, all_schemas, path).is_ok())
            .count();
        if matches != 1 {
            return Err(format!(
                "{path}: expected exactly 1 oneOf match, got {matches}"
            ));
        }
    }
    if let Some(Value::Array(branches)) = obj.get("anyOf") {
        let matched = branches
            .iter()
            .any(|b| validate_against_schema(value, b, all_schemas, path).is_ok());
        if !matched {
            return Err(format!("{path}: matched 0 anyOf branches"));
        }
    }
    if let Some(type_val) = obj.get("type") {
        let ok = match type_val {
            Value::String(t) => value_matches_type(value, t),
            Value::Array(ts) => ts
                .iter()
                .filter_map(Value::as_str)
                .any(|t| value_matches_type(value, t)),
            _ => false,
        };
        if !ok {
            return Err(format!(
                "{path}: value {value} does not match type {type_val}"
            ));
        }
    }
    if let Some(expected_const) = obj.get("const")
        && value != expected_const
    {
        return Err(format!(
            "{path}: expected const {expected_const}, got {value}"
        ));
    }
    if let Some(Value::Array(allowed)) = obj.get("enum")
        && !allowed.iter().any(|candidate| candidate == value)
    {
        return Err(format!("{path}: value {value} not in enum {allowed:?}"));
    }
    if let Value::String(s) = value {
        if let Some(min_len) = obj.get("minLength").and_then(Value::as_u64)
            && (s.chars().count() as u64) < min_len
        {
            return Err(format!("{path}: string shorter than minLength {min_len}"));
        }
        if let Some(Value::String(pat)) = obj.get("pattern") {
            let re =
                regex::Regex::new(pat).map_err(|e| format!("{path}: invalid regex {pat}: {e}"))?;
            if !re.is_match(s) {
                return Err(format!("{path}: string '{s}' fails pattern {pat}"));
            }
        }
    }
    if let Some(min_num) = obj.get("minimum").and_then(Value::as_f64)
        && let Some(actual) = value.as_f64()
        && actual < min_num
    {
        return Err(format!("{path}: {actual} < minimum {min_num}"));
    }
    if let Value::Array(items) = value
        && let Some(item_schema) = obj.get("items")
    {
        for (idx, item) in items.iter().enumerate() {
            validate_against_schema(item, item_schema, all_schemas, &format!("{path}[{idx}]"))?;
        }
    }
    if let Value::Object(map) = value {
        if let Some(Value::Array(reqs)) = obj.get("required") {
            for req in reqs.iter().filter_map(Value::as_str) {
                if !map.contains_key(req) {
                    return Err(format!("{path}: missing required field '{req}'"));
                }
            }
        }
        let props = obj.get("properties").and_then(Value::as_object);
        let addl = obj.get("additionalProperties");
        for (k, v) in map {
            let child_path = format!("{path}.{k}");
            if let Some(prop_schema) = props.and_then(|p| p.get(k)) {
                validate_against_schema(v, prop_schema, all_schemas, &child_path)?;
            } else if let Some(addl_schema) = addl {
                match addl_schema {
                    Value::Bool(true) => {}
                    Value::Bool(false) => {
                        return Err(format!("{child_path}: additional property not allowed"));
                    }
                    Value::Object(_) => {
                        validate_against_schema(v, addl_schema, all_schemas, &child_path)?;
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

#[test]
fn projection_refs_resolve_and_photo_collections_extension_is_projected() {
    let expected = expected_bundle();
    let projection: Value =
        serde_json::from_slice(&expected["projection.openapi.json"]).expect("parse projection");
    let mut refs = Vec::new();
    collect_refs(&projection, &mut refs);
    assert!(!refs.is_empty(), "projection must contain $ref links");
    for r in refs {
        let pointer = r
            .strip_prefix('#')
            .unwrap_or_else(|| panic!("unexpected external reference: {r}"));
        assert!(
            projection.pointer(pointer).is_some(),
            "dangling $ref in projection.openapi.json: {r}"
        );
    }
    let ext = projection
        .get("x-photo-collections")
        .and_then(Value::as_object)
        .expect("x-photo-collections projected into projection.openapi.json");
    assert_eq!(ext["contract_version"], 1);
    assert_eq!(ext["fixtures_artifact"], "fixtures/photo-collections.json");
    assert!(
        !ext.contains_key("fixtures"),
        "raw fixture payload lives in fixtures/photo-collections.json"
    );
    let lib_gated = ext["capabilities"]["active_when_library_enabled"]
        .as_array()
        .expect("photos_library gated capabilities");
    assert!(lib_gated.iter().any(|v| v == "photos_library_mac"));
    let folder_gated = ext["capabilities"]["active_when_folder_photos_enabled"]
        .as_array()
        .expect("folder_photos gated capabilities");
    assert_eq!(folder_gated.as_slice(), &[json!("folder_photos_v2")]);
    let reserved = ext["capabilities"]["reserved_unadvertised"]
        .as_array()
        .expect("reserved capabilities");
    assert!(!reserved.iter().any(|v| v == "folder_photos_v2"));
    assert!(!reserved.iter().any(|v| v == "photos_library_mac"));
}

#[test]
fn photo_collection_fixtures_validate_against_openapi_schemas_and_rust_types() {
    use std::collections::BTreeSet;

    use solstone_core_format::photo_collection::{
        CollectionWantedItem, CompatibilityMatrixRow, DigestEvidence, DigestTrust,
        FolderPhotoCandidate, IdentityResolutionState, InventoryOwner, MetadataAck,
        PhotoCollectionRef, PhotoCollectionStatus, PixelReceiptAck, RenditionIdentity,
        RenditionKind, SourceAlias, WantedNonCopyReport, WantedNonCopyStatus,
    };

    let expected = expected_bundle();
    let projection: Value =
        serde_json::from_slice(&expected["projection.openapi.json"]).expect("parse projection");
    let schemas = projection["components"]["schemas"]
        .as_object()
        .expect("projection schemas");
    let fixtures: Value =
        serde_json::from_slice(&expected["fixtures/photo-collections.json"]).expect("fixtures");

    let check_schema = |val: &Value, name: &str, ctx: &str| {
        let schema = schemas
            .get(name)
            .unwrap_or_else(|| panic!("missing schema {name}"));
        validate_against_schema(val, schema, schemas, ctx)
            .unwrap_or_else(|err| panic!("schema {name} failed for {ctx}: {err}"));
    };

    // Collections: 2 independent libraries + 3 folders, all distinct keys.
    let mut collection_set = BTreeSet::new();
    let mut library_count = 0usize;
    let mut folder_count = 0usize;
    for (i, v) in fixtures["collections"]
        .as_array()
        .expect("collections")
        .iter()
        .enumerate()
    {
        check_schema(v, "PhotoCollectionRef", &format!("collections[{i}]"));
        let parsed: PhotoCollectionRef = serde_json::from_value(v.clone()).expect("collection");
        parsed.validate().expect("valid collection");
        match parsed {
            PhotoCollectionRef::Library { .. } => library_count += 1,
            PhotoCollectionRef::Folder { .. } => folder_count += 1,
        }
        assert!(collection_set.insert(parsed), "duplicate collection ref");
    }
    assert!(library_count >= 2, "must include two independent libraries");
    assert!(
        folder_count >= 3,
        "must include disjoint folders across devices"
    );

    // Inventories: validate isolation rules and shared-display-name folders.
    for (i, v) in fixtures["inventories"]
        .as_array()
        .expect("inventories")
        .iter()
        .enumerate()
    {
        check_schema(v, "InventoryOwner", &format!("inventories[{i}]"));
        let parsed: InventoryOwner = serde_json::from_value(v.clone()).expect("inventory");
        parsed.validate().expect("valid inventory");
    }

    // Source aliases: reused local_id across distinct inventories yields distinct keys.
    let aliases_obj = fixtures["source_aliases"]
        .as_object()
        .expect("source_aliases");
    let mut alias_set = BTreeSet::new();
    for (k, v) in aliases_obj {
        check_schema(v, "SourceAlias", &format!("source_aliases.{k}"));
        let parsed: SourceAlias = serde_json::from_value(v.clone()).expect("alias");
        parsed.validate().expect("valid alias");
        assert!(alias_set.insert(parsed), "duplicate source alias {k}");
    }
    assert_ne!(
        aliases_obj["apple_local_only_cloud_iphone"],
        aliases_obj["apple_local_only_cloud_mac"]
    );

    // Renditions: verify distinct edits and provider-transformed rendition.
    let mut saw_transformed = false;
    let mut edit_ids = BTreeSet::new();
    for entry in fixtures["renditions"].as_array().expect("renditions") {
        let id = entry["id"].as_str().expect("id");
        check_schema(&entry["rendition"], "RenditionIdentity", id);
        let parsed: RenditionIdentity =
            serde_json::from_value(entry["rendition"].clone()).expect("rendition");
        parsed.validate().expect("valid rendition");
        if parsed.rendition_kind == RenditionKind::ProviderTransformed {
            assert!(parsed.parent_original_sha256.is_none());
            assert!(parsed.transform_reason.is_some());
            saw_transformed = true;
        }
        if parsed.rendition_kind == RenditionKind::Edited {
            edit_ids.insert(parsed.edit_id.expect("edit_id"));
        }
    }
    assert!(
        saw_transformed,
        "missing provider_transformed rendition fixture"
    );
    assert_eq!(edit_ids.len(), 2, "must include two distinct edits");

    // Digest evidence cases (including provider-transformed with absent original).
    let mut saw_xform_digest = false;
    for entry in fixtures["digest_evidence_cases"]
        .as_array()
        .expect("digest_evidence_cases")
    {
        let id = entry["id"].as_str().expect("id");
        let want_suppress = entry["expected_cross_source_suppression"]
            .as_bool()
            .expect("bool");
        check_schema(&entry["evidence"], "DigestEvidence", id);
        let ev: DigestEvidence =
            serde_json::from_value(entry["evidence"].clone()).expect("digest evidence");
        ev.validate().expect("valid digest evidence");
        let can_suppress = ev
            .original
            .as_ref()
            .is_some_and(|o| o.trust.may_extend_cross_source_suppression());
        assert_eq!(can_suppress, want_suppress, "{id}");
        if ev.resolution_state == IdentityResolutionState::UnresolvedTransformedPayload {
            assert!(ev.original.is_none(), "{id}: original must be absent");
            assert_eq!(ev.verified_original_sha256(), None);
            assert_eq!(
                ev.rendition.as_ref().map(|r| r.trust),
                Some(DigestTrust::JournalVerifiedTransformedPayload)
            );
            saw_xform_digest = true;
        }
    }
    assert!(saw_xform_digest, "missing provider_transformed digest case");

    // Folder photo candidates.
    for bucket in ["personal_collection", "mixed_folder"] {
        let cands = fixtures["folder_selection_fixtures"][bucket]["candidates"]
            .as_array()
            .expect("candidates");
        for (i, v) in cands.iter().enumerate() {
            check_schema(v, "FolderPhotoCandidate", &format!("{bucket}[{i}]"));
            let parsed: FolderPhotoCandidate =
                serde_json::from_value(v.clone()).expect("folder candidate");
            parsed.validate().expect("valid folder candidate");
        }
    }

    // Wanted items & non-copy reports (all 7 statuses covered).
    for (i, v) in fixtures["wanted_items"]
        .as_array()
        .expect("wanted_items")
        .iter()
        .enumerate()
    {
        check_schema(v, "CollectionWantedItem", &format!("wanted_items[{i}]"));
        let parsed: CollectionWantedItem = serde_json::from_value(v.clone()).expect("wanted");
        parsed.validate().expect("valid wanted item");
    }
    let mut seen_statuses = BTreeSet::new();
    for (i, v) in fixtures["non_copy_reports"]
        .as_array()
        .expect("non_copy_reports")
        .iter()
        .enumerate()
    {
        check_schema(v, "WantedNonCopyReport", &format!("non_copy_reports[{i}]"));
        let parsed: WantedNonCopyReport = serde_json::from_value(v.clone()).expect("report");
        parsed.validate().expect("valid report");
        seen_statuses.insert(format!("{:?}", parsed.status));
        if parsed.status == WantedNonCopyStatus::IcloudWaiting {
            assert_eq!(parsed.status.canonical(), WantedNonCopyStatus::CloudWaiting);
        }
    }
    assert_eq!(seen_statuses.len(), 7, "all 7 non-copy statuses covered");

    // Metadata ACKs vs Pixel receipt ACKs.
    for (i, v) in fixtures["metadata_acks"]
        .as_array()
        .expect("metadata_acks")
        .iter()
        .enumerate()
    {
        check_schema(v, "MetadataAck", &format!("metadata_acks[{i}]"));
        let parsed: MetadataAck = serde_json::from_value(v.clone()).expect("metadata ack");
        parsed.validate().expect("valid metadata ack");
        assert!(!parsed.releases_pending_pixels);
    }
    let mut saw_release = false;
    let mut saw_keep = false;
    for (i, v) in fixtures["pixel_receipt_acks"]
        .as_array()
        .expect("pixel_receipt_acks")
        .iter()
        .enumerate()
    {
        check_schema(v, "PixelReceiptAck", &format!("pixel_receipt_acks[{i}]"));
        let parsed: PixelReceiptAck = serde_json::from_value(v.clone()).expect("pixel ack");
        parsed.validate().expect("valid pixel ack");
        if parsed.releases_pending_pixels() {
            saw_release = true;
        } else {
            saw_keep = true;
        }
    }
    assert!(saw_release && saw_keep);

    // Legacy v1 receipt JSON schema check (PhotoReceiptRecord Rust round-trip lives in solstone-core-segment).
    for key in ["with_schema", "without_schema"] {
        check_schema(
            &fixtures["legacy_v1_receipts"][key],
            "PhotoReceiptRecordV1",
            &format!("legacy_v1_receipts.{key}"),
        );
    }

    // Status snapshots & zero-money check on history_estimates.
    for (i, v) in fixtures["status_snapshots"]
        .as_array()
        .expect("status_snapshots")
        .iter()
        .enumerate()
    {
        check_schema(
            v,
            "PhotoCollectionStatus",
            &format!("status_snapshots[{i}]"),
        );
        let parsed: PhotoCollectionStatus = serde_json::from_value(v.clone()).expect("status");
        parsed.validate().expect("valid status snapshot");
    }

    // Compatibility matrix.
    for (i, v) in fixtures["compatibility_matrix"]
        .as_array()
        .expect("compatibility_matrix")
        .iter()
        .enumerate()
    {
        check_schema(
            v,
            "CompatibilityMatrixRow",
            &format!("compatibility_matrix[{i}]"),
        );
        let parsed: CompatibilityMatrixRow = serde_json::from_value(v.clone()).expect("compat");
        assert!(parsed.degrades_safely, "{}", parsed.id);
    }
}
