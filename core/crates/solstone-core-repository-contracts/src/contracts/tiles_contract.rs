// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Generated-contract drift tests for `contracts/tiles/*.v1.{schema,vectors}.json`.
//!
//! Regenerate committed artifacts with:
//! `cargo test --manifest-path core/Cargo.toml -p solstone-core-repository-contracts --lib tiles_contract::regenerate_tiles_contracts -- --ignored`

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde_json::Value;
use solstone_core_tiles::TileReasonCode;
use solstone_core_tiles::contracts::{
    app_api_schema_json, app_api_vectors_json, host_bridge_schema_json, host_bridge_vectors_json,
    vocabulary_envelope_schema_json, vocabulary_envelope_vectors_json,
};
use solstone_core_tiles::envelope::TileRequest;
use solstone_core_tiles::pins::compute_pins_rev;

const APP_API_SCHEMA: &[u8] =
    include_bytes!("../../../../../contracts/tiles/app-api.v1.schema.json");
const APP_API_VECTORS: &[u8] =
    include_bytes!("../../../../../contracts/tiles/app-api.v1.vectors.json");
const HOST_BRIDGE_SCHEMA: &[u8] =
    include_bytes!("../../../../../contracts/tiles/host-bridge.v1.schema.json");
const HOST_BRIDGE_VECTORS: &[u8] =
    include_bytes!("../../../../../contracts/tiles/host-bridge.v1.vectors.json");
const VOCAB_ENV_SCHEMA: &[u8] =
    include_bytes!("../../../../../contracts/tiles/vocabulary-envelope.v1.schema.json");
const VOCAB_ENV_VECTORS: &[u8] =
    include_bytes!("../../../../../contracts/tiles/vocabulary-envelope.v1.vectors.json");
const WEB_HOST_TILE_SOURCE: &str =
    include_str!("../../../../../contracts/journal-web-host/tile.json");

fn pretty_json(value: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).expect("contract JSON serializes");
    bytes.push(b'\n');
    bytes
}

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root")
        .to_path_buf()
}

#[test]
fn tiles_contracts_do_not_drift() {
    assert_eq!(pretty_json(&app_api_schema_json()), APP_API_SCHEMA);
    assert_eq!(pretty_json(&app_api_vectors_json()), APP_API_VECTORS);
    assert_eq!(pretty_json(&host_bridge_schema_json()), HOST_BRIDGE_SCHEMA);
    assert_eq!(
        pretty_json(&host_bridge_vectors_json()),
        HOST_BRIDGE_VECTORS
    );
    assert_eq!(
        pretty_json(&vocabulary_envelope_schema_json()),
        VOCAB_ENV_SCHEMA
    );
    assert_eq!(
        pretty_json(&vocabulary_envelope_vectors_json()),
        VOCAB_ENV_VECTORS
    );
}

#[test]
fn tiles_contract_vectors_and_reason_codes_match_runtime_invariants() {
    // Distinct refusal wire tokens with 4xx/5xx HTTP statuses.
    let mut seen = BTreeSet::new();
    for &code in TileReasonCode::ALL_REFUSALS {
        assert!(seen.insert(code.as_wire()), "duplicate {}", code.as_wire());
        let status = code.http_status_code();
        assert!((400..600).contains(&status), "{code:?} status {status}");
    }

    // Empty pins vector matches compute_pins_rev(&[]).
    let app_vec: Value = serde_json::from_slice(APP_API_VECTORS).expect("parse app-api vectors");
    assert_eq!(
        app_vec["vectors"]["pins_200"]["body"]["pins_rev"].as_str(),
        Some(compute_pins_rev(&[]).as_str())
    );
    // Blob vector pins attachment + nosniff + application/octet-stream.
    let blob_hdrs = &app_vec["vectors"]["blob_200_headers"]["headers"];
    assert_eq!(blob_hdrs["content-type"], "application/octet-stream");
    assert_eq!(blob_hdrs["x-content-type-options"], "nosniff");
    assert!(
        blob_hdrs["content-disposition"]
            .as_str()
            .is_some_and(|s| s.starts_with("attachment;"))
    );

    // Host bridge tokens match contracts/journal-web-host/tile.json verbatim.
    let source_tile: Value = serde_json::from_str(WEB_HOST_TILE_SOURCE).expect("parse tile.json");
    let bridge_schema: Value =
        serde_json::from_slice(HOST_BRIDGE_SCHEMA).expect("parse host-bridge schema");
    assert_eq!(bridge_schema["tokens"]["open"], source_tile["open"]);
    assert_eq!(bridge_schema["tokens"]["result"], source_tile["result"]);
    assert_eq!(
        bridge_schema["tokens"]["unsupported"],
        source_tile["unsupported"]
    );
    assert_eq!(bridge_schema["statuses"], source_tile["statuses"]);

    // Vocabulary envelope request vectors deserialize cleanly into TileRequest.
    let env_vec: Value =
        serde_json::from_slice(VOCAB_ENV_VECTORS).expect("parse vocabulary envelope vectors");
    for key in [
        "discover_request",
        "store_put_request",
        "open_record_request",
    ] {
        let parsed: TileRequest = serde_json::from_value(env_vec["vectors"][key].clone())
            .unwrap_or_else(|e| panic!("vector {key} failed TileRequest parse: {e}"));
        assert_eq!(parsed.proto, solstone_core_tiles::TILE_PROTO);
        assert_eq!(parsed.v, solstone_core_tiles::TILE_PROTO_VERSION);
    }
}

#[test]
#[ignore = "regenerates committed tiles contract artifacts"]
fn regenerate_tiles_contracts() {
    let dir = repository_root().join("contracts/tiles");
    fs::create_dir_all(&dir).expect("create contracts/tiles");
    for (name, value) in [
        ("app-api.v1.schema.json", app_api_schema_json()),
        ("app-api.v1.vectors.json", app_api_vectors_json()),
        ("host-bridge.v1.schema.json", host_bridge_schema_json()),
        ("host-bridge.v1.vectors.json", host_bridge_vectors_json()),
        (
            "vocabulary-envelope.v1.schema.json",
            vocabulary_envelope_schema_json(),
        ),
        (
            "vocabulary-envelope.v1.vectors.json",
            vocabulary_envelope_vectors_json(),
        ),
    ] {
        fs::write(dir.join(name), pretty_json(&value)).expect(name);
    }
}
