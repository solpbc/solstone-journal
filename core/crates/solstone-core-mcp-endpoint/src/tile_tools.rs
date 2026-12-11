// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! MCP agent suggestion tools for DASL Web Tiles (`#[cfg(feature = "tiles-dev")]`).
//!
//! Agents may suggest tiles (`save_tile`), upload sequential chunks for tiles
//! over the `200 KiB` HTTP/1 envelope cap (`stage_tile_resource`, up to `4 MiB`),
//! list only tiles they themselves suggested (`list_my_tiles`), and suggest a
//! newer version for a tile they themselves suggested (`submit_tile_version`).
//!
//! Agents can NEVER add, approve, pin, or remove a tile: both forbidden
//! top-level fields and unadvertised owner-action verbs fail with `-32001`
//! `owner_action_required` pointing the owner to `/app/tiles/`.
//!
//! Raw tile HTML/JS/CSS, CAR bytes, and upload chunks are NEVER written into
//! `mcp.agent` `interaction.json` records (on either active or paused paths).

use std::collections::BTreeMap;
use std::path::Path;

use base64::Engine as _;
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::agent_memory::validate_operation_id;
use solstone_core_mcp_audit::{Admission, Outcome, result_shape};
use solstone_core_tiles::manifest::{
    InlineIconInput, InlineManifestInput, InlineResourceInput, build_inline_masl_package,
    validate_car_package,
};
use solstone_core_tiles::model::{
    AgentOpKind, TileSizing, TileState, is_valid_tile_id, is_valid_upload_id,
};
use solstone_core_tiles::staging::{StagedChunkInput, StagingError, TileStagingStore};
use solstone_core_tiles::store::{AgentCaller, AgentSaveError, AgentSaveOutcome, RegistryStore};
use solstone_core_tiles::{
    MAX_MCP_CHUNK_BYTES, MAX_MCP_TOTAL_BYTES, TILES_DASHBOARD_PATH, TileError, TileReasonCode,
};

use crate::http1::HttpResponse;
use crate::jsonrpc::{JsonRpcRequest, JsonRpcResponse, ToolName, tool_arguments, tool_result};
use crate::registry::SchemaContext;
use crate::server::MemoryAuthority;

pub(crate) const TILE_INSTRUCTIONS: &str = "\n- tiles: use save_tile (or stage_tile_resource + save_tile for tiles over ~160 KiB up to 4 MiB) to suggest a read-only DASL Web Tile for the owner's journal, list_my_tiles to inspect tiles you suggested, and submit_tile_version to suggest an update to a tile you created. tiles stay in the suggested state and nothing runs until the owner reviews and adds them at /app/tiles/. never attempt to add, approve, pin, or remove a tile.";

pub(crate) const OWNER_NEXT_STEP: &str = "Only the owner can add, approve, pin, or remove tiles. Ask the owner to review this tile in their journal at /app/tiles/.";
const SUGGESTED_NEXT_STEP: &str = "Saved as a suggestion. Nothing runs until the owner reviews and adds it in their journal at /app/tiles/.";
const PENDING_UPDATE_NEXT_STEP: &str = "Update staged as pending. Nothing changes until the owner confirms it in their journal at /app/tiles/.";
const WASM_NOTE: &str =
    "this tile appears to use WebAssembly, which isn't supported in the tile view.";

const FORBIDDEN_OWNER_FIELDS: &[&str] = &[
    "state",
    "pin",
    "pinned",
    "approve",
    "approved",
    "install",
    "installed",
];

/// Unadvertised owner-only tile verbs refused with `-32001 owner_action_required`
/// when `tiles-dev` is compiled in (default builds return plain `-32601`).
pub(crate) const DENIED_TILE_VERBS: &[&str] = &[
    "add_tile",
    "install_tile",
    "approve_tile",
    "approve_tile_version",
    "pin_tile",
    "unpin_tile",
    "remove_tile",
    "dismiss_tile",
    "delete_tile",
];

#[must_use]
pub(crate) fn match_denied_tile_verb(name: &str) -> Option<&'static str> {
    DENIED_TILE_VERBS.iter().copied().find(|&v| v == name)
}

pub(crate) fn owner_action_required_response(
    id: Option<&Value>,
    verb_or_field: &str,
) -> JsonRpcResponse {
    JsonRpcResponse::custom_error(
        id,
        -32001,
        format!("{verb_or_field} requires owner action: {OWNER_NEXT_STEP}"),
        json!({
            "reason": "owner_action_required",
            "owner_next_step": OWNER_NEXT_STEP,
            "owner_path": TILES_DASHBOARD_PATH,
        }),
    )
}

fn json_http(response: JsonRpcResponse) -> HttpResponse {
    HttpResponse::json(
        200,
        "OK",
        response
            .to_bytes()
            .expect("bounded tile JSON-RPC response serializes"),
    )
}

fn manifest_schema_prop() -> Value {
    json!({
        "type": "object",
        "description": "MASL tile metadata required with inline resources or staged_upload_id.",
        "properties": {
            "name": { "type": "string", "minLength": 1, "maxLength": 100 },
            "short_name": { "type": "string", "minLength": 1, "maxLength": 40 },
            "description": { "type": "string", "maxLength": 300 },
            "theme_color": { "type": "string", "pattern": "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$" },
            "background_color": { "type": "string", "pattern": "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$" },
            "protocols": { "type": "object" },
            "prev_cid": { "type": "string", "minLength": 59, "maxLength": 59 },
            "sizing": {
                "type": "object",
                "properties": {
                    "width": { "type": "integer", "minimum": 1, "maximum": 8192 },
                    "height": { "type": "integer", "minimum": 1, "maximum": 8192 }
                },
                "additionalProperties": false
            },
            "icons": {
                "type": "array",
                "maxItems": 16,
                "items": {
                    "type": "object",
                    "required": ["src"],
                    "properties": {
                        "src": { "type": "string", "minLength": 1, "maxLength": 512 },
                        "sizes": { "type": "string", "maxLength": 64 },
                        "purpose": { "type": "string", "maxLength": 64 }
                    },
                    "additionalProperties": false
                }
            }
        },
        "required": ["name"],
        "additionalProperties": false
    })
}

fn resources_schema_prop() -> Value {
    json!({
        "type": "array",
        "maxItems": 256,
        "description": "Inline tile files (supply either UTF-8 content or content_base64 per file). Must include path '/'.",
        "items": {
            "type": "object",
            "required": ["path", "content_type"],
            "properties": {
                "path": { "type": "string", "minLength": 1, "maxLength": 512 },
                "content_type": { "type": "string", "minLength": 1, "maxLength": 4096 },
                "content": { "type": "string" },
                "content_base64": { "type": "string" },
                "headers": {
                    "type": "object",
                    "additionalProperties": { "type": "string" }
                }
            },
            "additionalProperties": false
        }
    })
}

/// Flat plain-object root schema (no top-level `oneOf`/`anyOf`/`allOf`).
pub(crate) fn save_tile_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object",
        "properties": {
            "operation_id": { "type": "string", "minLength": 1, "maxLength": 128 },
            "manifest": manifest_schema_prop(),
            "resources": resources_schema_prop(),
            "car_base64": { "type": "string", "description": "Standard base64-encoded CAR v1 (.tile) bytes." },
            "staged_upload_id": { "type": "string", "pattern": "^tu_[0-9a-f]{24}$", "description": "Server-minted upload_id returned by stage_tile_resource." }
        },
        "additionalProperties": false
    })
}

/// Flat plain-object root schema for `stage_tile_resource`.
pub(crate) fn stage_tile_resource_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object",
        "required": ["path"],
        "properties": {
            "upload_id": { "type": "string", "pattern": "^tu_[0-9a-f]{24}$" },
            "path": { "type": "string", "minLength": 1, "maxLength": 512 },
            "content_type": { "type": "string", "minLength": 1, "maxLength": 4096 },
            "headers": {
                "type": "object",
                "additionalProperties": { "type": "string" }
            },
            "offset": { "type": "integer", "minimum": 0, "default": 0 },
            "content": { "type": "string", "description": "UTF-8 chunk bytes (mutually exclusive with content_base64)." },
            "content_base64": { "type": "string", "description": "Base64 chunk bytes (mutually exclusive with content)." }
        },
        "additionalProperties": false
    })
}

/// Flat plain-object root schema for `list_my_tiles`.
pub(crate) fn list_my_tiles_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object",
        "properties": {},
        "additionalProperties": false
    })
}

/// Flat plain-object root schema for `submit_tile_version`.
pub(crate) fn submit_tile_version_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object",
        "required": ["tile_id"],
        "properties": {
            "tile_id": { "type": "string", "pattern": "^tl_[0-9a-f]{24}$" },
            "operation_id": { "type": "string", "minLength": 1, "maxLength": 128 },
            "manifest": manifest_schema_prop(),
            "resources": resources_schema_prop(),
            "car_base64": { "type": "string" },
            "staged_upload_id": { "type": "string", "pattern": "^tu_[0-9a-f]{24}$" }
        },
        "additionalProperties": false
    })
}

/// Build a strictly allowlisted, length-bounded audit map for `interaction.json`.
/// Used on BOTH active AND paused paths so raw tile HTML/JS/CSS, CAR bytes,
/// upload chunks, unknown extra keys, and oversized tokens are never logged
/// (and serialized output stays well below `MAX_ARGUMENT_BYTES` so
/// `arguments_omitted` stays `false`).
#[must_use]
pub(crate) fn redacted_tile_audit_arguments(
    tool: ToolName,
    raw_args: Option<&Value>,
) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert(
        "authority".to_owned(),
        Value::String("own_tiles".to_owned()),
    );

    let Some(obj) = raw_args.and_then(Value::as_object) else {
        out.insert("resource_count".to_owned(), json!(0));
        out.insert("byte_count".to_owned(), json!(0));
        out.insert("sha256".to_owned(), Value::String(sha256_hex(b"")));
        return out;
    };

    if let Some(op_id) = obj.get("operation_id").and_then(Value::as_str) {
        out.insert(
            "operation_id".to_owned(),
            Value::String(truncate_utf8(op_id, 128)),
        );
    }
    if let Some(tid) = obj.get("tile_id").and_then(Value::as_str) {
        out.insert("tile_id".to_owned(), Value::String(truncate_utf8(tid, 64)));
    }
    if let Some(uid) = obj
        .get("staged_upload_id")
        .or_else(|| obj.get("upload_id"))
        .and_then(Value::as_str)
    {
        out.insert(
            "upload_id".to_owned(),
            Value::String(truncate_utf8(uid, 64)),
        );
    }
    if tool == ToolName::StageTileResource {
        if let Some(path) = obj.get("path").and_then(Value::as_str) {
            out.insert("path".to_owned(), Value::String(truncate_utf8(path, 256)));
        }
        if let Some(offset) = obj.get("offset").and_then(Value::as_u64) {
            out.insert("offset".to_owned(), json!(offset));
        }
    }

    let mut hasher = Sha256::new();
    let (resource_count, byte_count) = match tool {
        ToolName::ListMyTiles => (0usize, 0usize),
        ToolName::StageTileResource => {
            let bytes = obj
                .get("content")
                .and_then(Value::as_str)
                .map(|s| s.as_bytes())
                .or_else(|| {
                    obj.get("content_base64")
                        .and_then(Value::as_str)
                        .map(str::as_bytes)
                })
                .unwrap_or(b"");
            hasher.update(bytes);
            (1usize, bytes.len())
        }
        ToolName::SaveTile | ToolName::SubmitTileVersion => {
            if let Some(car) = obj.get("car_base64").and_then(Value::as_str) {
                hasher.update(car.as_bytes());
                (1usize, car.len())
            } else if let Some(items) = obj.get("resources").and_then(Value::as_array) {
                let mut total = 0usize;
                for item in items {
                    if let Some(m) = item.as_object() {
                        if let Some(p) = m.get("path").and_then(Value::as_str) {
                            hasher.update(p.as_bytes());
                            hasher.update([0u8]);
                        }
                        if let Some(c) = m.get("content").and_then(Value::as_str) {
                            total = total.saturating_add(c.len());
                            hasher.update(c.as_bytes());
                        } else if let Some(c) = m.get("content_base64").and_then(Value::as_str) {
                            total = total.saturating_add(c.len());
                            hasher.update(c.as_bytes());
                        }
                    }
                }
                (items.len(), total)
            } else if let Some(uid) = obj.get("staged_upload_id").and_then(Value::as_str) {
                hasher.update(uid.as_bytes());
                (0usize, 0usize)
            } else {
                (0usize, 0usize)
            }
        }
        _ => (0usize, 0usize),
    };
    out.insert("resource_count".to_owned(), json!(resource_count));
    out.insert("byte_count".to_owned(), json!(byte_count));
    out.insert(
        "sha256".to_owned(),
        Value::String(hex_digest(hasher.finalize())),
    );
    out
}

fn truncate_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_owned()
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex_digest(Sha256::digest(bytes))
}

fn hex_digest(digest: impl AsRef<[u8]>) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let bytes = digest.as_ref();
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn audit_name_for(tool: ToolName) -> solstone_core_mcp_audit::ToolName {
    match tool {
        ToolName::SaveTile => solstone_core_mcp_audit::ToolName::SaveTile,
        ToolName::StageTileResource => solstone_core_mcp_audit::ToolName::StageTileResource,
        ToolName::ListMyTiles => solstone_core_mcp_audit::ToolName::ListMyTiles,
        ToolName::SubmitTileVersion => solstone_core_mcp_audit::ToolName::SubmitTileVersion,
        _ => unreachable!("non-tile tool routed to tile_tools"),
    }
}

/// Execute an authenticated, non-paused MCP tile suggestion tool call.
pub(crate) fn execute(
    journal: &Path,
    authority: &MemoryAuthority<'_>,
    request: &JsonRpcRequest,
    tool: ToolName,
    now: Timestamp,
    list_changed: bool,
) -> HttpResponse {
    let raw_args = tool_arguments(request);
    let redacted = redacted_tile_audit_arguments(tool, raw_args);

    // Fail closed if the per-connection toggle is off or agent-state.json is unreadable.
    let enabled = match crate::agent_state::tile_suggestions_enabled(journal, authority.id()) {
        Ok(flag) => flag,
        Err(_) => {
            return json_http(maybe_changed(
                JsonRpcResponse::permission_denied(request.id.as_ref(), "no_permission"),
                list_changed,
            ));
        }
    };

    // Always write the redacted admission record BEFORE executing (fail closed).
    let admission = Admission {
        connection: authority.id(),
        agent_identity: authority.agent_identity(),
        tool_name: audit_name_for(tool),
        arguments: redacted,
        permission: None,
    };
    let coords = match crate::audit::write_admitted_interaction(journal, now, &admission) {
        Ok(c) => c,
        Err(_) => {
            return json_http(maybe_changed(
                JsonRpcResponse::internal_error(
                    request.id.as_ref(),
                    "the call could not be recorded in the owner's activity log, so nothing was saved; try again",
                ),
                list_changed,
            ));
        }
    };

    if !enabled {
        let _ = crate::audit::write_outcome(
            journal,
            &coords,
            now,
            Outcome::Refused,
            Some("tile suggestions are disabled for this connection"),
            None,
        );
        return json_http(maybe_changed(
            JsonRpcResponse::custom_error(
                request.id.as_ref(),
                -32001,
                "tile suggestions are turned off for this connection. ask the owner to enable them in their journal's agents settings.",
                json!({
                    "reason": "tile_suggestions_disabled",
                    "owner_next_step": "Ask the owner to enable tile suggestions for this connection in their journal.",
                }),
            ),
            list_changed,
        ));
    }

    // Check forbidden owner-only fields on save_tile / submit_tile_version before anything else.
    if matches!(tool, ToolName::SaveTile | ToolName::SubmitTileVersion)
        && let Some(obj) = raw_args.and_then(Value::as_object)
        && let Some(&forbidden) = FORBIDDEN_OWNER_FIELDS
            .iter()
            .find(|&&k| obj.contains_key(k))
    {
        let _ = crate::audit::write_outcome(
            journal,
            &coords,
            now,
            Outcome::Refused,
            Some("forbidden owner-only tile field"),
            None,
        );
        return json_http(maybe_changed(
            owner_action_required_response(request.id.as_ref(), forbidden),
            list_changed,
        ));
    }

    let response = match tool {
        ToolName::ListMyTiles => handle_list(journal, authority, request, &coords, now),
        ToolName::StageTileResource => handle_stage(journal, authority, request, &coords, now),
        ToolName::SaveTile => {
            handle_save_or_version(journal, authority, request, &coords, now, false)
        }
        ToolName::SubmitTileVersion => {
            handle_save_or_version(journal, authority, request, &coords, now, true)
        }
        _ => unreachable!(),
    };
    json_http(maybe_changed(response, list_changed))
}

fn maybe_changed(response: JsonRpcResponse, list_changed: bool) -> JsonRpcResponse {
    if list_changed {
        response.with_tools_list_changed()
    } else {
        response
    }
}

fn handle_list(
    journal: &Path,
    authority: &MemoryAuthority<'_>,
    request: &JsonRpcRequest,
    coords: &solstone_core_mcp_audit::AuditCoordinates,
    now: Timestamp,
) -> JsonRpcResponse {
    if let Some(args) = tool_arguments(request) {
        let Some(obj) = args.as_object() else {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid params"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "list_my_tiles arguments must be an empty object".to_owned(),
            );
        };
        if !obj.is_empty() {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("unexpected argument"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "list_my_tiles accepts no arguments".to_owned(),
            );
        }
    }
    let store = RegistryStore::new(journal);
    let tiles = match store.list_agent_tiles(authority.id()) {
        Ok(list) => list,
        Err(err) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some(err.code.as_wire()),
                None,
            );
            return map_tile_error_rpc(request.id.as_ref(), err);
        }
    };
    let targets: Vec<String> = tiles
        .iter()
        .map(|t| format!("tiles/{}", t.tile_id))
        .collect();
    let rows: Vec<Value> = tiles
        .into_iter()
        .map(|t| {
            let pinned = matches!(t.state, TileState::Installed { pinned: true, .. });
            json!({
                "tile_id": t.tile_id,
                "name": t.active.name,
                "state": t.state_token(),
                "pinned": pinned,
                "active_manifest_cid": t.active.manifest_cid,
                "pending_manifest_cid": t.pending.as_ref().map(|p| p.package.manifest_cid.as_str()),
                "has_wasm_asset": t.active.has_wasm_asset,
                "created_at_ms": t.created_at_ms,
                "updated_at_ms": t.updated_at_ms,
            })
        })
        .collect();
    let count = rows.len();
    let body = json!({ "tiles": rows });
    let digest = sha256_hex(&serde_json::to_vec(&body).unwrap_or_default());
    let outcome = if count == 0 {
        Outcome::Empty
    } else {
        Outcome::Served
    };
    if crate::audit::write_outcome(
        journal,
        coords,
        now,
        outcome,
        None,
        Some(result_shape(count, targets, digest)),
    )
    .is_err()
    {
        return JsonRpcResponse::internal_error(
            request.id.as_ref(),
            "the call outcome could not be recorded in the owner's activity log; try again",
        );
    }
    let note = (count == 0).then_some(
        "no tiles suggested by this connection yet. call save_tile to suggest one for the owner at /app/tiles/.",
    );
    JsonRpcResponse::success(request.id.as_ref(), tool_result(body, note))
}

fn handle_stage(
    journal: &Path,
    authority: &MemoryAuthority<'_>,
    request: &JsonRpcRequest,
    coords: &solstone_core_mcp_audit::AuditCoordinates,
    now: Timestamp,
) -> JsonRpcResponse {
    let Some(obj) = tool_arguments(request).and_then(Value::as_object) else {
        let _ = crate::audit::write_outcome(
            journal,
            coords,
            now,
            Outcome::Error,
            Some("invalid params"),
            None,
        );
        return JsonRpcResponse::invalid_arguments(
            request.id.as_ref(),
            "stage_tile_resource requires an argument object".to_owned(),
        );
    };
    for key in obj.keys() {
        if !matches!(
            key.as_str(),
            "upload_id"
                | "path"
                | "content_type"
                | "headers"
                | "offset"
                | "content"
                | "content_base64"
        ) {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("unknown field"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                format!("unknown argument '{key}'"),
            );
        }
    }
    let upload_id = match obj.get("upload_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(_) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid upload_id"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "upload_id must be a string returned by stage_tile_resource".to_owned(),
            );
        }
    };
    let Some(path) = obj.get("path").and_then(Value::as_str) else {
        let _ = crate::audit::write_outcome(
            journal,
            coords,
            now,
            Outcome::Error,
            Some("missing path"),
            None,
        );
        return JsonRpcResponse::invalid_arguments(
            request.id.as_ref(),
            "stage_tile_resource requires string 'path' starting with '/'".to_owned(),
        );
    };
    let content_type = match obj.get("content_type") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(_) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid content_type"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "content_type must be a string".to_owned(),
            );
        }
    };
    let headers = match obj.get("headers") {
        None | Some(Value::Null) => None,
        Some(Value::Object(m)) => {
            let mut clean = BTreeMap::new();
            for (k, v) in m {
                let Some(vs) = v.as_str() else {
                    let _ = crate::audit::write_outcome(
                        journal,
                        coords,
                        now,
                        Outcome::Error,
                        Some("invalid headers"),
                        None,
                    );
                    return JsonRpcResponse::invalid_arguments(
                        request.id.as_ref(),
                        format!("header '{k}' must be a string"),
                    );
                };
                clean.insert(k.clone(), vs.to_owned());
            }
            Some(clean)
        }
        Some(_) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid headers"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "headers must be an object mapping header names to strings".to_owned(),
            );
        }
    };
    let offset = match obj.get("offset") {
        None | Some(Value::Null) => 0u64,
        Some(v) => match v.as_u64() {
            Some(n) => n,
            None => {
                let _ = crate::audit::write_outcome(
                    journal,
                    coords,
                    now,
                    Outcome::Error,
                    Some("invalid offset"),
                    None,
                );
                return JsonRpcResponse::invalid_arguments(
                    request.id.as_ref(),
                    "offset must be a non-negative integer".to_owned(),
                );
            }
        },
    };
    let chunk = match decode_content_pair(obj.get("content"), obj.get("content_base64")) {
        Ok(bytes) => bytes,
        Err(msg) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid content"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(request.id.as_ref(), msg);
        }
    };
    if chunk.len() > MAX_MCP_CHUNK_BYTES {
        let _ = crate::audit::write_outcome(
            journal,
            coords,
            now,
            Outcome::Error,
            Some("chunk_too_large"),
            None,
        );
        return JsonRpcResponse::tool_error(
            request.id.as_ref(),
            "chunk_too_large",
            "chunk exceeds 128 KiB decoded; split the file into smaller sequential chunks using offset",
        );
    }

    let staging = TileStagingStore::new(journal);
    match staging.stage_chunk(StagedChunkInput {
        authority_id: authority.id(),
        upload_id,
        path,
        content_type,
        headers,
        offset,
        chunk: &chunk,
        now_ms: now.as_millisecond(),
    }) {
        Ok(receipt) => {
            let val = serde_json::to_value(&receipt).expect("receipt serializes");
            let digest = sha256_hex(&serde_json::to_vec(&val).unwrap_or_default());
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Stored,
                None,
                Some(result_shape(
                    1,
                    vec![format!("tiles/staging/{}", receipt.upload_id)],
                    digest,
                )),
            );
            JsonRpcResponse::success(request.id.as_ref(), tool_result(val, None))
        }
        Err(err) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some(staging_reason(&err)),
                None,
            );
            map_staging_error_rpc(request.id.as_ref(), err)
        }
    }
}

enum PayloadMode {
    Inline {
        manifest: InlineManifestInput,
        resources: Vec<InlineResourceInput>,
        digest: String,
    },
    Car {
        car_bytes: Vec<u8>,
        digest: String,
    },
    Staged {
        manifest: InlineManifestInput,
        upload_id: String,
        digest: String,
    },
}

fn handle_save_or_version(
    journal: &Path,
    authority: &MemoryAuthority<'_>,
    request: &JsonRpcRequest,
    coords: &solstone_core_mcp_audit::AuditCoordinates,
    now: Timestamp,
    is_version: bool,
) -> JsonRpcResponse {
    let Some(obj) = tool_arguments(request).and_then(Value::as_object) else {
        let _ = crate::audit::write_outcome(
            journal,
            coords,
            now,
            Outcome::Error,
            Some("invalid params"),
            None,
        );
        return JsonRpcResponse::invalid_arguments(
            request.id.as_ref(),
            "arguments must be a JSON object".to_owned(),
        );
    };
    for key in obj.keys() {
        let allowed = matches!(
            key.as_str(),
            "operation_id" | "manifest" | "resources" | "car_base64" | "staged_upload_id"
        ) || (is_version && key == "tile_id");
        if !allowed {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("unknown field"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                format!("unknown argument '{key}'"),
            );
        }
    }

    let tile_id = if is_version {
        let Some(tid) = obj.get("tile_id").and_then(Value::as_str) else {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("missing tile_id"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "submit_tile_version requires string 'tile_id'".to_owned(),
            );
        };
        if !is_valid_tile_id(tid) {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid tile_id"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "tile_id must match tl_<24-hex>; call list_my_tiles to retrieve a valid id"
                    .to_owned(),
            );
        }
        Some(tid)
    } else {
        None
    };

    let operation_id = match obj.get("operation_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => {
            if validate_operation_id(s).is_err() {
                let _ = crate::audit::write_outcome(
                    journal,
                    coords,
                    now,
                    Outcome::Error,
                    Some("invalid operation_id"),
                    None,
                );
                return JsonRpcResponse::invalid_arguments(
                    request.id.as_ref(),
                    "operation_id must be a valid 1..=128 byte identifier".to_owned(),
                );
            }
            Some(s.as_str())
        }
        Some(_) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid operation_id"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(
                request.id.as_ref(),
                "operation_id must be a string".to_owned(),
            );
        }
    };

    let op_kind = if is_version {
        AgentOpKind::SubmitTileVersion
    } else {
        AgentOpKind::SaveTile
    };
    let mode = match parse_payload_mode(obj, op_kind, tile_id) {
        Ok(m) => m,
        Err(msg) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some("invalid payload"),
                None,
            );
            return JsonRpcResponse::invalid_arguments(request.id.as_ref(), msg);
        }
    };

    let caller = AgentCaller {
        authority_id: authority.id(),
        source_key: authority.source().as_str(),
        label: authority.label(),
    };
    let store = RegistryStore::new(journal);

    let outcome_res: Result<AgentSaveOutcome, CombinedError> = match mode {
        PayloadMode::Inline {
            manifest,
            resources,
            digest,
        } => {
            let build = || build_inline_masl_package(manifest, resources, MAX_MCP_TOTAL_BYTES);
            if let Some(tid) = tile_id {
                store
                    .submit_agent_version_with(&caller, tid, operation_id, &digest, now, build)
                    .map_err(CombinedError::Save)
            } else {
                store
                    .save_agent_tile_with(&caller, operation_id, &digest, now, build)
                    .map_err(CombinedError::Save)
            }
        }
        PayloadMode::Car { car_bytes, digest } => {
            let build = || validate_car_package(&car_bytes, MAX_MCP_TOTAL_BYTES);
            if let Some(tid) = tile_id {
                store
                    .submit_agent_version_with(&caller, tid, operation_id, &digest, now, build)
                    .map_err(CombinedError::Save)
            } else {
                store
                    .save_agent_tile_with(&caller, operation_id, &digest, now, build)
                    .map_err(CombinedError::Save)
            }
        }
        PayloadMode::Staged {
            manifest,
            upload_id,
            digest,
        } => {
            // Fixed lock order: staging.lock FIRST, then registry.json.lock inside.
            // Check idempotency BEFORE touching <upload_id>/ so retries after commit
            // (when <upload_id>/ was already deleted) return replay: true cleanly.
            let staging = TileStagingStore::new(journal);
            staging.with_finalize_lock(&upload_id, authority.id(), now.as_millisecond(), |load| {
                if let Some(op_id) = operation_id
                    && let Some(replay) = store
                        .lookup_agent_idempotency_locked(
                            authority.id(),
                            op_id,
                            op_kind,
                            tile_id,
                            &digest,
                        )
                        .map_err(CombinedError::Save)?
                {
                    return Ok((replay, false));
                }
                let staged_data = load().map_err(CombinedError::Staging)?;
                let build = || {
                    build_inline_masl_package(manifest, staged_data.resources, MAX_MCP_TOTAL_BYTES)
                };
                let outcome = if let Some(tid) = tile_id {
                    store
                        .submit_agent_version_with(&caller, tid, operation_id, &digest, now, build)
                        .map_err(CombinedError::Save)?
                } else {
                    store
                        .save_agent_tile_with(&caller, operation_id, &digest, now, build)
                        .map_err(CombinedError::Save)?
                };
                // Consume staged upload directory only after durable commit succeeds.
                let consume = !outcome.replay;
                Ok((outcome, consume))
            })
        }
    };

    match outcome_res {
        Ok(outcome) => {
            let next_step = if outcome.unchanged {
                "Submitted version matches the tile's active checksum; nothing changed."
            } else if is_version && outcome.state == "installed" {
                PENDING_UPDATE_NEXT_STEP
            } else {
                SUGGESTED_NEXT_STEP
            };
            let mut body = json!({
                "tile_id": outcome.tile_id,
                "manifest_cid": outcome.manifest_cid,
                "state": outcome.state,
                "has_wasm_asset": outcome.has_wasm_asset,
                "replay": outcome.replay,
                "owner_next_step": next_step,
            });
            if outcome.unchanged {
                body["status"] = json!("unchanged");
            } else if is_version && outcome.state == "installed" {
                body["status"] = json!("pending");
            }
            if outcome.has_wasm_asset {
                body["wasm_note"] = json!(WASM_NOTE);
            }
            let audit_outcome = if outcome.replay {
                Outcome::Replayed
            } else {
                Outcome::Stored
            };
            let digest = sha256_hex(&serde_json::to_vec(&body).unwrap_or_default());
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                audit_outcome,
                None,
                Some(result_shape(
                    1,
                    vec![format!("tiles/{}", outcome.tile_id)],
                    digest,
                )),
            );
            JsonRpcResponse::success(request.id.as_ref(), tool_result(body, None))
        }
        Err(CombinedError::Staging(err)) => {
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                Outcome::Error,
                Some(staging_reason(&err)),
                None,
            );
            map_staging_error_rpc(request.id.as_ref(), err)
        }
        Err(CombinedError::Save(err)) => {
            let audit_out = match &err {
                AgentSaveError::Tile(te) if te.code == TileReasonCode::MakerMismatch => {
                    Outcome::Refused
                }
                _ => Outcome::Error,
            };
            let _ = crate::audit::write_outcome(
                journal,
                coords,
                now,
                audit_out,
                Some(save_error_reason(&err)),
                None,
            );
            map_save_error_rpc(request.id.as_ref(), err)
        }
    }
}

enum CombinedError {
    Staging(StagingError),
    Save(AgentSaveError),
}

impl From<StagingError> for CombinedError {
    fn from(value: StagingError) -> Self {
        Self::Staging(value)
    }
}

fn parse_payload_mode(
    obj: &Map<String, Value>,
    op_kind: AgentOpKind,
    tile_id: Option<&str>,
) -> Result<PayloadMode, String> {
    let has_resources = obj.get("resources").is_some_and(|v| !v.is_null());
    let has_car = obj.get("car_base64").is_some_and(|v| !v.is_null());
    let has_staged = obj.get("staged_upload_id").is_some_and(|v| !v.is_null());
    let count = usize::from(has_resources) + usize::from(has_car) + usize::from(has_staged);
    if count != 1 {
        return Err(
            "supply exactly one payload mode: (manifest + resources), car_base64, or (manifest + staged_upload_id)"
                .to_owned(),
        );
    }

    let op_tag = match op_kind {
        AgentOpKind::SaveTile => "save_tile",
        AgentOpKind::SubmitTileVersion => "submit_tile_version",
    };

    if has_car {
        if obj.get("manifest").is_some_and(|v| !v.is_null()) {
            return Err("do not pass manifest together with car_base64".to_owned());
        }
        let b64 = obj
            .get("car_base64")
            .and_then(Value::as_str)
            .ok_or_else(|| "car_base64 must be a base64 string".to_owned())?;
        let car_bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|_| "car_base64 is not valid standard base64".to_owned())?;
        let mut h = Sha256::new();
        h.update(b"car_v1\0");
        h.update(op_tag.as_bytes());
        h.update([0]);
        if let Some(tid) = tile_id {
            h.update(tid.as_bytes());
        }
        h.update([0]);
        h.update(&car_bytes);
        return Ok(PayloadMode::Car {
            car_bytes,
            digest: hex_digest(h.finalize()),
        });
    }

    let manifest_val = obj.get("manifest").ok_or_else(|| {
        "manifest object is required with resources or staged_upload_id".to_owned()
    })?;
    let manifest = parse_manifest_input(manifest_val)?;
    let mut canonical_manifest = manifest_val.clone();
    canonical_manifest.sort_all_objects();
    let manifest_json = serde_json::to_vec(&canonical_manifest).map_err(|e| e.to_string())?;

    if has_staged {
        let uid = obj
            .get("staged_upload_id")
            .and_then(Value::as_str)
            .ok_or_else(|| "staged_upload_id must be a string".to_owned())?;
        if !is_valid_upload_id(uid) {
            return Err("staged_upload_id must be a server-minted tu_<24-hex> token".to_owned());
        }
        // Keyed on server-minted CSPRNG upload_id + canonical manifest so retries
        // still succeed after <upload_id>/ is deleted on commit.
        let mut h = Sha256::new();
        h.update(b"staged_v1\0");
        h.update(op_tag.as_bytes());
        h.update([0]);
        if let Some(tid) = tile_id {
            h.update(tid.as_bytes());
        }
        h.update([0]);
        h.update(uid.as_bytes());
        h.update([0]);
        h.update(&manifest_json);
        return Ok(PayloadMode::Staged {
            manifest,
            upload_id: uid.to_owned(),
            digest: hex_digest(h.finalize()),
        });
    }

    let arr = obj
        .get("resources")
        .and_then(Value::as_array)
        .ok_or_else(|| "resources must be an array of resource objects".to_owned())?;
    let mut resources = Vec::with_capacity(arr.len());
    for item in arr {
        let m = item
            .as_object()
            .ok_or_else(|| "each resource entry must be an object".to_owned())?;
        for k in m.keys() {
            if !matches!(
                k.as_str(),
                "path" | "content_type" | "content" | "content_base64" | "headers"
            ) {
                return Err(format!("unknown field '{k}' in resource entry"));
            }
        }
        let path = m
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| "resource entry missing string 'path'".to_owned())?
            .to_owned();
        let content_type = m
            .get("content_type")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("resource '{path}' missing string 'content_type'"))?
            .to_owned();
        let bytes = decode_content_pair(m.get("content"), m.get("content_base64"))?;
        let mut headers = BTreeMap::new();
        if let Some(hval) = m.get("headers")
            && !hval.is_null()
        {
            let hobj = hval
                .as_object()
                .ok_or_else(|| format!("resource '{path}' headers must be an object"))?;
            for (hk, hv) in hobj {
                let s = hv
                    .as_str()
                    .ok_or_else(|| format!("header '{hk}' on '{path}' must be a string"))?;
                headers.insert(hk.clone(), s.to_owned());
            }
        }
        resources.push(InlineResourceInput {
            path,
            content_type,
            headers,
            bytes,
        });
    }

    let mut digest_rows: Vec<&InlineResourceInput> = resources.iter().collect();
    digest_rows.sort_by(|a, b| a.path.cmp(&b.path));
    let mut h = Sha256::new();
    h.update(b"inline_v1\0");
    h.update(op_tag.as_bytes());
    h.update([0]);
    if let Some(tid) = tile_id {
        h.update(tid.as_bytes());
    }
    h.update([0]);
    h.update(&manifest_json);
    for r in digest_rows {
        h.update([0]);
        h.update(r.path.as_bytes());
        h.update([0]);
        h.update(r.content_type.as_bytes());
        for (hk, hv) in &r.headers {
            h.update([0]);
            h.update(hk.as_bytes());
            h.update(b"=");
            h.update(hv.as_bytes());
        }
        h.update([0]);
        h.update((r.bytes.len() as u64).to_be_bytes());
        h.update(&r.bytes);
    }

    Ok(PayloadMode::Inline {
        manifest,
        resources,
        digest: hex_digest(h.finalize()),
    })
}

fn decode_content_pair(
    content: Option<&Value>,
    content_base64: Option<&Value>,
) -> Result<Vec<u8>, String> {
    let has_text = content.is_some_and(|v| !v.is_null());
    let has_b64 = content_base64.is_some_and(|v| !v.is_null());
    match (has_text, has_b64) {
        (true, false) => content
            .and_then(Value::as_str)
            .map(|s| s.as_bytes().to_vec())
            .ok_or_else(|| "content must be a UTF-8 string".to_owned()),
        (false, true) => {
            let raw = content_base64
                .and_then(Value::as_str)
                .ok_or_else(|| "content_base64 must be a string".to_owned())?;
            base64::engine::general_purpose::STANDARD
                .decode(raw)
                .map_err(|_| "content_base64 is not valid standard base64".to_owned())
        }
        _ => Err("supply exactly one of 'content' (UTF-8) or 'content_base64'".to_owned()),
    }
}

fn parse_manifest_input(val: &Value) -> Result<InlineManifestInput, String> {
    let obj = val
        .as_object()
        .ok_or_else(|| "manifest must be a JSON object".to_owned())?;
    for k in obj.keys() {
        if !matches!(
            k.as_str(),
            "name"
                | "short_name"
                | "description"
                | "theme_color"
                | "background_color"
                | "sizing"
                | "icons"
                | "protocols"
                | "prev_cid"
        ) {
            return Err(format!("unknown field '{k}' in manifest"));
        }
    }
    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| "manifest.name must be a non-empty string".to_owned())?
        .to_owned();
    let short_name = opt_string(obj, "short_name")?;
    let description = opt_string(obj, "description")?;
    let theme_color = opt_string(obj, "theme_color")?;
    let background_color = opt_string(obj, "background_color")?;
    let prev_cid = opt_string(obj, "prev_cid")?;
    let sizing = match obj.get("sizing") {
        None | Some(Value::Null) => None,
        Some(Value::Object(m)) => {
            for k in m.keys() {
                if k != "width" && k != "height" {
                    return Err(format!("unknown field '{k}' in manifest.sizing"));
                }
            }
            let width = opt_u32(m, "width")?;
            let height = opt_u32(m, "height")?;
            Some(TileSizing { width, height })
        }
        Some(_) => return Err("manifest.sizing must be an object".to_owned()),
    };
    let mut icons = Vec::new();
    if let Some(ival) = obj.get("icons")
        && !ival.is_null()
    {
        let arr = ival
            .as_array()
            .ok_or_else(|| "manifest.icons must be an array".to_owned())?;
        for item in arr {
            let im = item
                .as_object()
                .ok_or_else(|| "each manifest.icons entry must be an object".to_owned())?;
            for k in im.keys() {
                if !matches!(k.as_str(), "src" | "sizes" | "purpose") {
                    return Err(format!("unknown field '{k}' in manifest.icons entry"));
                }
            }
            let src = im
                .get("src")
                .and_then(Value::as_str)
                .ok_or_else(|| "manifest.icons entry missing string 'src'".to_owned())?
                .to_owned();
            icons.push(InlineIconInput {
                src,
                sizes: opt_string(im, "sizes")?,
                purpose: opt_string(im, "purpose")?,
            });
        }
    }
    Ok(InlineManifestInput {
        protocols: obj
            .get("protocols")
            .map(|value| {
                value
                    .as_object()
                    .cloned()
                    .ok_or("manifest.protocols must be an object")
            })
            .transpose()?,
        name,
        short_name,
        description,
        theme_color,
        background_color,
        sizing,
        icons,
        prev_cid,
    })
}

fn opt_string(obj: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("manifest.{key} must be a string")),
    }
}

fn opt_u32(obj: &Map<String, Value>, key: &str) -> Result<Option<u32>, String> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| format!("manifest.sizing.{key} must be a positive integer")),
    }
}

fn staging_reason(err: &StagingError) -> &'static str {
    match err {
        StagingError::Invalid(_) => "invalid_staging_arguments",
        StagingError::UploadNotFound => "upload_not_found",
        StagingError::OffsetMismatch { .. } => "offset_mismatch",
        StagingError::StagingLimitReached { .. } => "staging_limit_reached",
        StagingError::TooLarge(_) => "package_too_large",
        StagingError::TooManyResources => "too_many_resources",
        StagingError::Corrupt(_) => "staging_corrupt",
        StagingError::Tile(te) => te.code.as_wire(),
    }
}

fn map_staging_error_rpc(id: Option<&Value>, err: StagingError) -> JsonRpcResponse {
    match err {
        StagingError::Invalid(msg) => JsonRpcResponse::invalid_arguments(id, msg),
        StagingError::UploadNotFound => JsonRpcResponse::custom_error(
            id,
            -32000,
            "staged upload was not found or expired after 30 minutes of inactivity; start a new upload by calling stage_tile_resource without upload_id.",
            json!({ "reason": "upload_not_found" }),
        ),
        StagingError::OffsetMismatch { expected_offset } => JsonRpcResponse::custom_error(
            id,
            -32000,
            format!(
                "offset does not match staged file length; resend the next chunk starting at offset {expected_offset}."
            ),
            json!({
                "reason": "offset_mismatch",
                "expected_offset": expected_offset,
            }),
        ),
        StagingError::StagingLimitReached { reason } => JsonRpcResponse::custom_error(
            id,
            -32000,
            format!(
                "{reason}; finalize an open upload with save_tile or wait for idle uploads to expire after 30 minutes."
            ),
            json!({ "reason": "staging_limit_reached" }),
        ),
        StagingError::TooLarge(msg) => JsonRpcResponse::tool_error(
            id,
            "package_too_large",
            &format!(
                "{msg}; keep MCP tile uploads at or under 4 MiB total, or ask the owner to upload a .tile file at /app/tiles/"
            ),
        ),
        StagingError::TooManyResources => JsonRpcResponse::tool_error(
            id,
            "too_many_resources",
            "tile exceeds the 256-file limit; bundle or combine assets and start a new upload",
        ),
        StagingError::Corrupt(msg) => JsonRpcResponse::tool_error(
            id,
            "staging_corrupt",
            &format!("{msg}; start a fresh upload without upload_id"),
        ),
        StagingError::Tile(te) => map_tile_error_rpc(id, te),
    }
}

fn save_error_reason(err: &AgentSaveError) -> &'static str {
    match err {
        AgentSaveError::OperationConflict => "tile_operation_conflict",
        AgentSaveError::PendingLimitReached { .. } => "pending_limit_reached",
        AgentSaveError::DailyLimitReached { .. } => "daily_limit_reached",
        AgentSaveError::Tile(te) => te.code.as_wire(),
    }
}

fn map_save_error_rpc(id: Option<&Value>, err: AgentSaveError) -> JsonRpcResponse {
    match err {
        AgentSaveError::OperationConflict => JsonRpcResponse::tool_error(
            id,
            "tile_operation_conflict",
            "this operation_id was already used with a different tile payload or target; pick a new operation_id for a different save, or resend the exact original arguments to retry",
        ),
        AgentSaveError::PendingLimitReached { limit } => JsonRpcResponse::tool_error(
            id,
            "pending_limit_reached",
            &format!(
                "you already have {limit} pending suggested tiles; ask the owner to add or dismiss some at /app/tiles/, or update an existing suggestion with submit_tile_version"
            ),
        ),
        AgentSaveError::DailyLimitReached { limit } => JsonRpcResponse::tool_error(
            id,
            "daily_limit_reached",
            &format!(
                "daily tile save limit ({limit} per journal day) reached; wait until the next day in the owner's time zone or ask the owner to import a .tile file at /app/tiles/"
            ),
        ),
        AgentSaveError::Tile(te) => map_tile_error_rpc(id, te),
    }
}

fn map_tile_error_rpc(id: Option<&Value>, err: TileError) -> JsonRpcResponse {
    let reason = err.code.as_wire();
    if err.code == TileReasonCode::MakerMismatch {
        return JsonRpcResponse::custom_error(
            id,
            -32001,
            "only the agent connection that originally suggested this tile can call submit_tile_version; call save_tile to suggest a separate tile instead.",
            json!({ "reason": reason }),
        );
    }
    if err.code == TileReasonCode::DuplicateTile {
        let mut data = json!({ "reason": reason });
        if let Some(eid) = err.existing_tile_id() {
            data["existing_tile_id"] = json!(eid);
            return JsonRpcResponse::custom_error(
                id,
                -32000,
                format!(
                    "an identical tile ({eid}) is already in this journal; call submit_tile_version with newer contents or list_my_tiles to inspect it."
                ),
                data,
            );
        }
        return JsonRpcResponse::custom_error(
            id,
            -32000,
            "an identical tile is already in this journal.",
            data,
        );
    }
    JsonRpcResponse::tool_error(id, reason, &err.detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonrpc::{McpMethod, classify_method, parse_request};
    use crate::permissions::PermissionDecision;
    use crate::tokens::{TokenStore, VerifiedToken};

    fn make_verified(id: &str) -> VerifiedToken {
        VerifiedToken {
            id: id.to_owned(),
            agent_identity: id.to_owned(),
        }
    }

    fn run_rpc(journal: &Path, conn_id: &str, body: Value, now: Timestamp) -> Value {
        let raw = serde_json::to_vec(&body).unwrap();
        let req = parse_request(&raw).unwrap();
        let method = classify_method(&req).unwrap();
        let verified = make_verified(conn_id);
        let auth = MemoryAuthority::verified_for_test(journal, &verified);
        let resp = match method {
            McpMethod::ToolsCall(tool) => execute(journal, &auth, &req, tool, now, false),
            McpMethod::DeniedTileAction(verb) => {
                json_http(owner_action_required_response(req.id.as_ref(), verb))
            }
            other => panic!("unexpected method {other:?}"),
        };
        serde_json::from_slice(&resp.body).unwrap()
    }

    fn read_all_interactions(journal: &Path) -> Vec<solstone_core_mcp_audit::InteractionRecord> {
        let mut out = Vec::new();
        let chronicle = journal.join("chronicle");
        if !chronicle.exists() {
            return out;
        }
        for day in std::fs::read_dir(&chronicle).unwrap().flatten() {
            let stream = day.path().join("mcp.agent");
            if !stream.is_dir() {
                continue;
            }
            for seg in std::fs::read_dir(&stream).unwrap().flatten() {
                let p = seg.path().join("interaction.json");
                if p.is_file() {
                    let bytes = std::fs::read(&p).unwrap();
                    out.push(serde_json::from_slice(&bytes).unwrap());
                }
            }
        }
        out
    }

    #[test]
    fn tiles_zero_read_advertisement_toggle_and_annotations() {
        let tmp = tempfile::tempdir().unwrap();
        let denied = PermissionDecision::Denied {
            reason: "no_permission",
        };
        let list =
            crate::registry::advertised_tools_list_for_connection(tmp.path(), "bearer:a", &denied);
        let tools = list["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 6);
        assert_eq!(tools[0]["name"], "save_memory");
        assert_eq!(tools[1]["name"], "recall_memory");
        let by_name: BTreeMap<&str, &Value> = tools
            .iter()
            .map(|t| (t["name"].as_str().unwrap(), t))
            .collect();
        assert_eq!(by_name["save_tile"]["annotations"]["readOnlyHint"], false);
        assert_eq!(by_name["save_tile"]["annotations"]["idempotentHint"], true);
        assert_eq!(
            by_name["stage_tile_resource"]["annotations"]["readOnlyHint"],
            false
        );
        assert_eq!(
            by_name["stage_tile_resource"]["annotations"]["idempotentHint"],
            false
        );
        assert_eq!(
            by_name["submit_tile_version"]["annotations"]["readOnlyHint"],
            false
        );
        assert_eq!(
            by_name["list_my_tiles"]["annotations"]["readOnlyHint"],
            true
        );

        // Toggle off hides all 4 tile tools and blocks calls.
        crate::agent_state::set_tile_suggestions_enabled(tmp.path(), "bearer:a", false).unwrap();
        let off =
            crate::registry::advertised_tools_list_for_connection(tmp.path(), "bearer:a", &denied);
        assert_eq!(off["tools"].as_array().unwrap().len(), 2);
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let refused = run_rpc(
            tmp.path(),
            "bearer:a",
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"list_my_tiles","arguments":{}}}),
            now,
        );
        assert_eq!(refused["error"]["code"], -32001);
        assert_eq!(
            refused["error"]["data"]["reason"],
            "tile_suggestions_disabled"
        );
    }

    #[test]
    fn tiles_staged_upload_over_200kib_idempotency_audit_redaction_and_denied_verbs() {
        let tmp = tempfile::tempdir().unwrap();
        let _ = TokenStore::open(tmp.path());
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();

        // Stage > 200 KiB across two 120 KiB chunks + HTML root carrying secret marker.
        let secret_marker = "SECRET_TILE_HTML_PAYLOAD_DO_NOT_LOG";
        let html = format!("<!doctype html><script>// {secret_marker}</script>");
        let r_html = run_rpc(
            tmp.path(),
            "bearer:alice",
            json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {
                    "name": "stage_tile_resource",
                    "arguments": {
                        "path": "/",
                        "content_type": "text/html; charset=utf-8",
                        "content": html,
                        "offset": 0
                    }
                }
            }),
            now,
        );
        let upload_id = r_html["result"]["structuredContent"]["upload_id"]
            .as_str()
            .unwrap()
            .to_owned();

        let chunk = "z".repeat(120 * 1024);
        let c1 = run_rpc(
            tmp.path(),
            "bearer:alice",
            json!({
                "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": {
                    "name": "stage_tile_resource",
                    "arguments": {
                        "upload_id": upload_id,
                        "path": "/big.js",
                        "content_type": "text/javascript",
                        "content": chunk,
                        "offset": 0
                    }
                }
            }),
            now,
        );
        assert_eq!(
            c1["result"]["structuredContent"]["bytes_staged"],
            120 * 1024
        );

        let c2 = run_rpc(
            tmp.path(),
            "bearer:alice",
            json!({
                "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": {
                    "name": "stage_tile_resource",
                    "arguments": {
                        "upload_id": upload_id,
                        "path": "/big.js",
                        "content": chunk,
                        "offset": 120 * 1024
                    }
                }
            }),
            now,
        );
        assert_eq!(
            c2["result"]["structuredContent"]["bytes_staged"],
            240 * 1024
        );

        // Finalize via save_tile with operation_id.
        let save_call = json!({
            "jsonrpc": "2.0", "id": 4, "method": "tools/call",
            "params": {
                "name": "save_tile",
                "arguments": {
                    "operation_id": "op-big-1",
                    "staged_upload_id": upload_id,
                    "manifest": { "name": "Big Staged Tile" }
                }
            }
        });
        let saved = run_rpc(tmp.path(), "bearer:alice", save_call.clone(), now);
        let sc = &saved["result"]["structuredContent"];
        assert_eq!(sc["state"], "suggested");
        assert_eq!(sc["replay"], false);
        assert_eq!(sc["has_wasm_asset"], false);
        assert!(sc.get("wasm_note").is_none());
        let tile_id = sc["tile_id"].as_str().unwrap().to_owned();
        // Staging directory was removed after commit.
        assert!(!tmp.path().join("tiles/staging").join(&upload_id).exists());

        // Retry with same operation_id + staged_upload_id STILL replays cleanly!
        let replayed = run_rpc(tmp.path(), "bearer:alice", save_call, now);
        assert_eq!(replayed["result"]["structuredContent"]["replay"], true);
        assert_eq!(replayed["result"]["structuredContent"]["tile_id"], tile_id);

        // Cross-agent list_my_tiles isolation & submit_tile_version refusal.
        let bob_list = run_rpc(
            tmp.path(),
            "bearer:bob",
            json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"list_my_tiles","arguments":{}}}),
            now,
        );
        assert_eq!(
            bob_list["result"]["structuredContent"]["tiles"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
        let bob_ver = run_rpc(
            tmp.path(),
            "bearer:bob",
            json!({
                "jsonrpc": "2.0", "id": 6, "method": "tools/call",
                "params": {
                    "name": "submit_tile_version",
                    "arguments": {
                        "tile_id": tile_id,
                        "manifest": { "name": "Hijack" },
                        "resources": [{"path": "/", "content_type": "text/html", "content": "<b>no</b>"}]
                    }
                }
            }),
            now,
        );
        assert_eq!(bob_ver["error"]["code"], -32001);
        assert_eq!(bob_ver["error"]["data"]["reason"], "maker_mismatch");

        // Forbidden top-level fields & all 9 denied verbs -> -32001 owner_action_required.
        for field in FORBIDDEN_OWNER_FIELDS {
            let mut args = serde_json::Map::new();
            args.insert((*field).to_owned(), json!(true));
            args.insert("extra_smuggle".to_owned(), json!(secret_marker));
            let resp = run_rpc(
                tmp.path(),
                "bearer:alice",
                json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"save_tile","arguments":args}}),
                now,
            );
            assert_eq!(resp["error"]["code"], -32001, "field={field}");
            assert_eq!(resp["error"]["data"]["reason"], "owner_action_required");
            assert!(
                resp["error"]["data"]["owner_next_step"]
                    .as_str()
                    .unwrap()
                    .contains("/app/tiles/")
            );
        }
        for verb in DENIED_TILE_VERBS {
            let resp = run_rpc(
                tmp.path(),
                "bearer:alice",
                json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":verb,"arguments":{"tile_id":tile_id}}}),
                now,
            );
            assert_eq!(resp["error"]["code"], -32001, "verb={verb}");
            assert_eq!(resp["error"]["data"]["reason"], "owner_action_required");
            assert!(
                resp["error"]["data"]["owner_next_step"]
                    .as_str()
                    .unwrap()
                    .contains("/app/tiles/")
            );
        }

        // Audit records MUST omit raw payload/smuggled keys AND keep arguments_omitted == false!
        let interactions = read_all_interactions(tmp.path());
        assert!(!interactions.is_empty());
        for rec in &interactions {
            let req = rec.request.as_ref().expect("request recorded");
            assert!(
                !req.arguments_omitted,
                "redacted args must stay under MAX_ARGUMENT_BYTES"
            );
            let serialized = serde_json::to_string(rec).unwrap();
            assert!(
                !serialized.contains(secret_marker),
                "raw tile payload leaked into audit"
            );
            assert!(
                !serialized.contains("zzzzzzzz"),
                "raw staged chunk leaked into audit"
            );
            assert!(
                !serialized.contains("extra_smuggle"),
                "unknown key leaked into audit"
            );
        }
    }

    #[test]
    fn tiles_wasm_hint_positive_and_paused_redaction() {
        let tmp = tempfile::tempdir().unwrap();
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let resp = run_rpc(
            tmp.path(),
            "bearer:alice",
            json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {
                    "name": "save_tile",
                    "arguments": {
                        "manifest": { "name": "Wasm Tile" },
                        "resources": [{
                            "path": "/",
                            "content_type": "text/html",
                            "content": "<script>WebAssembly.instantiate(bytes)</script>"
                        }]
                    }
                }
            }),
            now,
        );
        let sc = &resp["result"]["structuredContent"];
        assert_eq!(sc["has_wasm_asset"], true);
        assert_eq!(sc["wasm_note"], WASM_NOTE);

        // Oversized path & operation_id are truncated in redacted audit map.
        let red = redacted_tile_audit_arguments(
            ToolName::StageTileResource,
            Some(&json!({
                "operation_id": "o".repeat(500),
                "path": format!("/{}", "p".repeat(500)),
                "content": "<b>SECRET_PAUSED_HTML</b>",
                "unknown_key": "<b>SECRET_UNKNOWN</b>"
            })),
        );
        let dumped = serde_json::to_string(&red).unwrap();
        assert!(!dumped.contains("SECRET_PAUSED_HTML"));
        assert!(!dumped.contains("SECRET_UNKNOWN"));
        assert!(dumped.len() < solstone_core_mcp_audit::MAX_ARGUMENT_BYTES);
    }
}
