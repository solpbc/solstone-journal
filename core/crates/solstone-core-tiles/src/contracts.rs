// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authoritative schema and wire-vector generators for the three versioned tile
//! contracts committed under `contracts/tiles/`:
//! 1. `app-api.v1.{schema,vectors}.json`
//! 2. `host-bridge.v1.{schema,vectors}.json` (paired with `contracts/journal-web-host/tile.json`)
//! 3. `vocabulary-envelope.v1.{schema,vectors}.json`

use serde_json::{Value, json};

use crate::envelope::{BUILTIN_OPS, Coverage, EnvelopeErrorCode};
use crate::error::TileReasonCode;
use crate::{
    DEFAULT_PAGE_BYTES, MAX_ASSET_BYTES, MAX_CAR_UPLOAD_BYTES, MAX_LIBRARY_BYTES,
    MAX_LIBRARY_TILES, MAX_MANIFEST_BYTES, MAX_MCP_CHUNK_BYTES, MAX_MCP_DAILY_SAVES_PER_AGENT,
    MAX_MCP_OPEN_UPLOADS_GLOBAL, MAX_MCP_OPEN_UPLOADS_PER_AGENT, MAX_MCP_PENDING_PER_AGENT,
    MAX_MCP_TOTAL_BYTES, MAX_MESSAGE_BYTES, MAX_RESOURCE_COUNT, MAX_SESSIONS, MAX_STORE_KEY_BYTES,
    MAX_STORE_KEYS, MAX_STORE_TOTAL_BYTES, MAX_STORE_VALUE_BYTES, MAX_THUMBNAIL_RAW_BYTES,
    MAX_TOTAL_BYTES, MCP_STAGING_TTL_MS, SESSION_IDLE_TTL_MS, TILE_PROTO, TILE_PROTO_VERSION,
};

/// JSON Schema + authoritative endpoint & limit descriptor for `app-api.v1`.
#[must_use]
pub fn app_api_schema_json() -> Value {
    let reason_codes: Vec<&str> = TileReasonCode::ALL_REFUSALS
        .iter()
        .map(|c| c.as_wire())
        .collect();
    let mut doc = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "contract": "solstone.tiles.app-api",
        "version": 1,
        "status_integration": {
            "route": "GET /api/system/status",
            "capability_token": "tiles",
            "revision_field": "tiles_pins_rev",
            "revision_on_corrupt": null,
            "dashboard_lock_revision_field": "dashboard_lock_revision",
            "dashboard_lock_revision_when_unlocked": "off",
            "dashboard_lock_revision_on_unreadable": null,
            "dashboard_lock_revision_null_client_rule": "treat_as_locked",
            "absent_when_dark": true
        },
        "auth": {
            "allowed_access_basis": ["localhost", "linked_device"],
            "denied_access_basis": ["pairing_peer"],
            "denied_status": 403,
            "read_only_status": 405,
            "read_only_reason_code": "read_only"
        },
        "bounds": {
            "max_manifest_bytes": MAX_MANIFEST_BYTES,
            "max_resource_count": MAX_RESOURCE_COUNT,
            "max_asset_bytes": MAX_ASSET_BYTES,
            "max_total_bytes": MAX_TOTAL_BYTES,
            "max_car_upload_bytes": MAX_CAR_UPLOAD_BYTES,
            "max_mcp_total_bytes": MAX_MCP_TOTAL_BYTES,
            "max_mcp_chunk_bytes": MAX_MCP_CHUNK_BYTES,
            "max_mcp_open_uploads_per_agent": MAX_MCP_OPEN_UPLOADS_PER_AGENT,
            "max_mcp_open_uploads_global": MAX_MCP_OPEN_UPLOADS_GLOBAL,
            "mcp_staging_ttl_ms": MCP_STAGING_TTL_MS,
            "max_mcp_pending_per_agent": MAX_MCP_PENDING_PER_AGENT,
            "max_mcp_daily_saves_per_agent": MAX_MCP_DAILY_SAVES_PER_AGENT,
            "max_message_bytes": MAX_MESSAGE_BYTES,
            "default_page_bytes": DEFAULT_PAGE_BYTES,
            "max_thumbnail_raw_bytes": MAX_THUMBNAIL_RAW_BYTES,
            "max_store_key_bytes": MAX_STORE_KEY_BYTES,
            "max_store_value_bytes": MAX_STORE_VALUE_BYTES,
            "max_store_keys": MAX_STORE_KEYS,
            "max_store_total_bytes": MAX_STORE_TOTAL_BYTES,
            "max_library_tiles": MAX_LIBRARY_TILES,
            "max_library_bytes": MAX_LIBRARY_BYTES,
            "max_sessions": MAX_SESSIONS,
            "session_idle_ttl_ms": SESSION_IDLE_TTL_MS
        },
        "routes": [
            { "method": "GET", "path": "/app/tiles/api/list" },
            { "method": "GET", "path": "/app/tiles/api/pins", "etag": true },
            { "method": "GET", "path": "/app/tiles/api/tiles/{id}" },
            { "method": "POST", "path": "/app/tiles/api/import/file", "raw_car_body": true, "accepted_content_types": ["application/vnd.ipld.car", "application/octet-stream"] },
            { "method": "POST", "path": "/app/tiles/api/import/atproto" },
            { "method": "POST", "path": "/app/tiles/api/tiles/{id}/approve" },
            { "method": "POST", "path": "/app/tiles/api/tiles/{id}/dismiss" },
            { "method": "PUT", "path": "/app/tiles/api/tiles/{id}/pin" },
            { "method": "POST", "path": "/app/tiles/api/tiles/{id}/update/check" },
            { "method": "POST", "path": "/app/tiles/api/tiles/{id}/update/file", "raw_car_body": true, "accepted_content_types": ["application/vnd.ipld.car", "application/octet-stream"] },
            { "method": "POST", "path": "/app/tiles/api/tiles/{id}/update/approve" },
            { "method": "POST", "path": "/app/tiles/api/tiles/{id}/update/dismiss" },
            { "method": "DELETE", "path": "/app/tiles/api/tiles/{id}" },
            { "method": "GET", "path": "/app/tiles/api/tiles/{id}/package" },
            { "method": "GET", "path": "/app/tiles/api/manifests/{cid}", "etag": true, "content_type": "application/cbor", "x_content_type_options": "nosniff" },
            { "method": "GET", "path": "/app/tiles/api/blobs/{cid}", "etag": true, "content_type": "application/octet-stream", "x_content_type_options": "nosniff", "content_disposition": "attachment" },
            { "method": "POST", "path": "/app/tiles/api/sessions/open" },
            { "method": "POST", "path": "/app/tiles/api/sessions/{sid}/close" },
            { "method": "POST", "path": "/app/tiles/api/sessions/{sid}/data" },
            { "method": "GET", "path": "/app/tiles/api/sessions/{sid}/store" },
            { "method": "PUT", "path": "/app/tiles/api/sessions/{sid}/store" },
            { "method": "DELETE", "path": "/app/tiles/api/sessions/{sid}/store" },
            { "method": "GET", "path": "/app/tiles/api/sessions/{sid}/store/{key}" },
            { "method": "PUT", "path": "/app/tiles/api/sessions/{sid}/store/{key}" },
            { "method": "DELETE", "path": "/app/tiles/api/sessions/{sid}/store/{key}" }
        ],
        "error_envelope": {
            "type": "object",
            "required": ["error", "reason_code", "detail"],
            "properties": {
                "error": { "type": "string" },
                "reason_code": { "type": "string", "enum": reason_codes },
                "detail": { "type": "string" },
                "meta": { "type": "object" }
            },
            "additionalProperties": false
        },
        "reason_codes": reason_codes,
        "client_requirements": {
            "strip_host_action_before_webview": true,
            "close_tile_on_app_lock_or_dashboard_lock_revision": true,
            "cache_packages_by_cid_only": true,
            "never_cache_journal_data": true,
            "reject_intra_tile_query_strings": true
        }
    });
    doc.sort_all_objects();
    doc
}

/// Canonical wire vectors for `app-api.v1`.
#[must_use]
pub fn app_api_vectors_json() -> Value {
    let mut doc = json!({
        "contract": "solstone.tiles.app-api",
        "version": 1,
        "vectors": {
            "pins_200": {
                "status": 200,
                "headers": {
                    "etag": "\"4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945\""
                },
                "body": {
                    "pins_rev": "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945",
                    "items": []
                }
            },
            "blob_200_headers": {
                "status": 200,
                "headers": {
                    "content-type": "application/octet-stream",
                    "x-content-type-options": "nosniff",
                    "content-disposition": "attachment; filename=\"bafkreie2grvv6epokcwlxyj3dexqf2hkhuwxop2pg4p7koagzmg3frn4xi.bin\"",
                    "cache-control": "private, max-age=31536000, immutable",
                    "etag": "\"bafkreie2grvv6epokcwlxyj3dexqf2hkhuwxop2pg4p7koagzmg3frn4xi\""
                }
            },
            "duplicate_tile_409": {
                "status": 409,
                "body": {
                    "error": "this tile is already in your journal.",
                    "reason_code": "duplicate_tile",
                    "detail": "tile already present as tl_000000000000000000000001",
                    "meta": {
                        "existing_tile_id": "tl_000000000000000000000001"
                    }
                }
            },
            "read_only_405": {
                "status": 405,
                "body": {
                    "error": "read-only mode",
                    "reason_code": "read_only",
                    "detail": ""
                }
            },
            "session_open_request": {
                "tile_id": "tl_000000000000000000000001"
            },
            "session_open_200": {
                "status": 200,
                "body": {
                    "session_id": "ts_0123456789abcdef0123456789abcdef",
                    "tile_id": "tl_000000000000000000000001",
                    "manifest_cid": "bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4",
                    "ready": {
                        "proto": TILE_PROTO,
                        "v": TILE_PROTO_VERSION,
                        "capabilities": {
                            "ops": BUILTIN_OPS,
                            "max_message_bytes": MAX_MESSAGE_BYTES,
                            "max_page_bytes": DEFAULT_PAGE_BYTES,
                            "max_thumbnail_raw_bytes": MAX_THUMBNAIL_RAW_BYTES,
                            "store": {
                                "max_key_bytes": MAX_STORE_KEY_BYTES,
                                "max_value_bytes": MAX_STORE_VALUE_BYTES,
                                "max_keys": MAX_STORE_KEYS,
                                "max_total_bytes": MAX_STORE_TOTAL_BYTES
                            }
                        },
                        "context": {
                            "timezone": "UTC",
                            "today": "2026-12-06"
                        }
                    }
                }
            },
            "status_corrupt_registry_200": {
                "status": 200,
                "body_excerpt": {
                    "capabilities_includes": "tiles",
                    "tiles_pins_rev": null
                }
            }
        }
    });
    doc.sort_all_objects();
    doc
}

/// JSON Schema for the dashboard -> native app `tile.open` bridge (`solstoneJournalHost` v2).
#[must_use]
pub fn host_bridge_schema_json() -> Value {
    let mut doc = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "contract": "solstone.tiles.host-bridge",
        "version": 1,
        "host_capability": "solstoneJournalHost",
        "host_version": 2,
        "top_frame_only": true,
        "tokens": {
            "open": "tile.open",
            "result": "tile.result",
            "unsupported": "unsupported"
        },
        "statuses": ["opened", "unsupported", "unavailable"],
        "messages": {
            "open": {
                "type": "object",
                "required": ["type", "id", "tileId"],
                "properties": {
                    "type": { "const": "tile.open" },
                    "id": { "type": "string", "minLength": 1, "maxLength": 128 },
                    "tileId": { "type": "string", "pattern": "^tl_[0-9a-f]{24}$" }
                },
                "additionalProperties": false
            },
            "result": {
                "type": "object",
                "required": ["type", "id", "status"],
                "properties": {
                    "type": { "const": "tile.result" },
                    "id": { "type": "string", "minLength": 1, "maxLength": 128 },
                    "status": { "type": "string", "enum": ["opened", "unsupported", "unavailable"] },
                    "reason": { "type": "string" }
                },
                "additionalProperties": false
            },
            "unsupported": {
                "type": "object",
                "required": ["type", "id"],
                "properties": {
                    "type": { "const": "unsupported" },
                    "id": { "type": "string", "minLength": 1, "maxLength": 128 }
                },
                "additionalProperties": false
            }
        }
    });
    doc.sort_all_objects();
    doc
}

/// Canonical wire vectors for `host-bridge.v1`.
#[must_use]
pub fn host_bridge_vectors_json() -> Value {
    let mut doc = json!({
        "contract": "solstone.tiles.host-bridge",
        "version": 1,
        "vectors": {
            "open_request": {
                "type": "tile.open",
                "id": "req-1",
                "tileId": "tl_000000000000000000000001"
            },
            "result_opened": {
                "type": "tile.result",
                "id": "req-1",
                "status": "opened"
            },
            "result_unsupported": {
                "type": "tile.result",
                "id": "req-1",
                "status": "unsupported",
                "reason": "platform_gate"
            },
            "result_unavailable": {
                "type": "tile.result",
                "id": "req-1",
                "status": "unavailable",
                "reason": "journal_offline"
            },
            "host_unsupported": {
                "type": "unsupported",
                "id": "req-1"
            }
        }
    });
    doc.sort_all_objects();
    doc
}

/// JSON Schema for the `tp-data` v1 vocabulary envelope (`solstone.journal.tile` v1).
#[must_use]
pub fn vocabulary_envelope_schema_json() -> Value {
    let error_codes: Vec<&str> = EnvelopeErrorCode::ALL.iter().map(|c| c.as_wire()).collect();
    let coverage_values: Vec<Value> = Coverage::ALL
        .iter()
        .map(|c| serde_json::to_value(c).expect("coverage serializes"))
        .collect();
    let mut doc = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "contract": "solstone.tiles.vocabulary-envelope",
        "version": 1,
        "proto": TILE_PROTO,
        "v": TILE_PROTO_VERSION,
        "max_message_bytes": MAX_MESSAGE_BYTES,
        "default_page_bytes": DEFAULT_PAGE_BYTES,
        "max_thumbnail_raw_bytes": MAX_THUMBNAIL_RAW_BYTES,
        "builtin_ops": BUILTIN_OPS,
        "error_codes": error_codes,
        "coverage_enum": coverage_values,
        "request": {
            "type": "object",
            "required": ["proto", "v", "id", "op"],
            "properties": {
                "proto": { "const": TILE_PROTO },
                "v": { "const": TILE_PROTO_VERSION },
                "id": { "type": ["string", "integer"] },
                "op": { "type": "string", "minLength": 1 },
                "params": { "type": "object" }
            },
            "additionalProperties": false
        },
        "reply_ok": {
            "type": "object",
            "required": ["proto", "v", "id", "ok", "result"],
            "properties": {
                "proto": { "const": TILE_PROTO },
                "v": { "const": TILE_PROTO_VERSION },
                "id": { "type": ["string", "integer"] },
                "ok": { "const": true },
                "result": {}
            },
            "additionalProperties": false
        },
        "reply_error": {
            "type": "object",
            "required": ["proto", "v", "id", "ok", "error"],
            "properties": {
                "proto": { "const": TILE_PROTO },
                "v": { "const": TILE_PROTO_VERSION },
                "id": { "type": ["string", "integer"] },
                "ok": { "const": false },
                "error": {
                    "type": "object",
                    "required": ["code", "message"],
                    "properties": {
                        "code": { "type": "string", "enum": error_codes },
                        "message": { "type": "string" }
                    },
                    "additionalProperties": false
                }
            },
            "additionalProperties": false
        },
        "http_relay_response": {
            "type": "object",
            "required": ["tile_reply"],
            "properties": {
                "tile_reply": { "type": "object" },
                "host_action": {
                    "type": "object",
                    "required": ["kind", "target_kind", "dashboard_path"],
                    "properties": {
                        "kind": { "const": "open_record" },
                        "target_kind": { "type": "string", "enum": ["day", "recording", "activity", "person"] },
                        "dashboard_path": { "type": "string", "pattern": "^/app/" }
                    },
                    "additionalProperties": false
                }
            },
            "additionalProperties": false
        },
        "page_result": {
            "type": "object",
            "required": ["items", "returned", "has_more", "coverage"],
            "properties": {
                "items": { "type": "array" },
                "returned": { "type": "integer", "minimum": 0 },
                "has_more": { "type": "boolean" },
                "next_cursor": { "type": "string" },
                "coverage": { "type": "string", "enum": coverage_values }
            },
            "additionalProperties": false
        }
    });
    doc.sort_all_objects();
    doc
}

/// Canonical wire vectors for `vocabulary-envelope.v1`.
#[must_use]
pub fn vocabulary_envelope_vectors_json() -> Value {
    let mut doc = json!({
        "contract": "solstone.tiles.vocabulary-envelope",
        "version": 1,
        "vectors": {
            "discover_request": {
                "proto": TILE_PROTO,
                "v": TILE_PROTO_VERSION,
                "id": "d-1",
                "op": "sys.discover",
                "params": {}
            },
            "store_put_request": {
                "proto": TILE_PROTO,
                "v": TILE_PROTO_VERSION,
                "id": 2,
                "op": "store.put",
                "params": { "key": "step_goal", "value": "8000" }
            },
            "store_put_reply": {
                "tile_reply": {
                    "proto": TILE_PROTO,
                    "v": TILE_PROTO_VERSION,
                    "id": 2,
                    "ok": true,
                    "result": { "ok": true, "used_keys": 1, "used_bytes": 13 }
                }
            },
            "open_record_request": {
                "proto": TILE_PROTO,
                "v": TILE_PROTO_VERSION,
                "id": "o-1",
                "op": "host.openRecord",
                "params": { "handle": "<opaque-aead-handle>" }
            },
            "open_record_ok_relay": {
                "tile_reply": {
                    "proto": TILE_PROTO,
                    "v": TILE_PROTO_VERSION,
                    "id": "o-1",
                    "ok": true,
                    "result": { "opened": true }
                },
                "host_action": {
                    "kind": "open_record",
                    "target_kind": "recording",
                    "dashboard_path": "/app/transcripts/20261206?stream=_default#120000_60"
                }
            },
            "open_record_refused_relay": {
                "tile_reply": {
                    "proto": TILE_PROTO,
                    "v": TILE_PROTO_VERSION,
                    "id": "o-1",
                    "ok": false,
                    "error": {
                        "code": "not_available",
                        "message": "record handle is not available for this tile session"
                    }
                }
            },
            "quota_error_reply": {
                "proto": TILE_PROTO,
                "v": TILE_PROTO_VERSION,
                "id": 3,
                "ok": false,
                "error": {
                    "code": "quota",
                    "message": "store total byte limit (65536) exceeded"
                }
            }
        }
    });
    doc.sort_all_objects();
    doc
}
