// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! MCP agent suggestion tools for DASL Web Tiles (`#[cfg(feature = "tiles-dev")]`).
//!
//! Package reads and copy-on-write suggestions share a per-connection setting.
//!
//! Agents can NEVER add, approve, pin, or remove a tile: both forbidden
//! top-level fields and unadvertised owner-action verbs fail with `-32001`
//! `owner_action_required` pointing the owner to `/app/tiles/`.
//!
//! Raw tile HTML/JS/CSS, CAR bytes, and patch text are NEVER written into
//! `mcp.agent` `interaction.json` records (on either active or paused paths).

use std::collections::BTreeMap;
use std::path::Path;

use base64::Engine as _;
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::agent_memory::validate_operation_id;
use solstone_core_mcp_audit::{Admission, Outcome, result_shape};
use solstone_core_tiles::edit::{Changes, Patch, Resource, manifest_json};
use solstone_core_tiles::model::is_valid_tile_id;
use solstone_core_tiles::store::{
    AgentCaller, AgentEdit, AgentSaveError, AgentTarget, RegistryStore,
};
use solstone_core_tiles::{
    MAX_RESOURCE_COUNT, TILES_DASHBOARD_PATH, TileError, TileOrigin, TileReasonCode, TileRecord,
};

use crate::http1::HttpResponse;
use crate::jsonrpc::{
    JsonRpcRequest, JsonRpcResponse, ToolName, literal_tool_result, tool_arguments,
};
use crate::registry::SchemaContext;
use crate::server::MemoryAuthority;

pub(crate) const OWNER_NEXT_STEP: &str = "Only the owner can add, approve, pin, or remove tiles. Ask the owner to review this tile in their journal at /app/tiles/.";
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
    "add",
    "unpin",
    "dismiss",
    "remove",
    "delete",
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
        "description": "top-level fields to set last. include name for a new tile. omitted fields stay unchanged.",
        "properties": {
            "name": { "type": "string", "minLength": 1, "maxLength": 100, "description": "1-100 characters" },
            "short_name": { "type": "string", "minLength": 1, "maxLength": 40, "description": "1-40 characters" },
            "description": { "type": "string", "maxLength": 300, "description": "up to 300 characters" },
            "theme_color": { "type": "string", "pattern": "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$", "description": "hex color (#RGB or #RRGGBB)" },
            "background_color": { "type": "string", "pattern": "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$", "description": "hex color (#RGB or #RRGGBB)" },
            "protocols": { "type": "object" },
            "prev": { "type": "string", "minLength": 59, "maxLength": 59, "description": "59-character CID" },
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
                        "src": { "type": "string", "minLength": 1, "maxLength": 512, "description": "1-512 characters" },
                        "sizes": { "type": "string", "maxLength": 64, "description": "up to 64 characters" },
                        "purpose": { "type": "string", "maxLength": 64, "description": "up to 64 characters" }
                    },
                    "additionalProperties": false
                }
            }
        },
        "additionalProperties": true
    })
}

fn resources_schema_prop() -> Value {
    json!({
        "type": "array",
        "maxItems": MAX_RESOURCE_COUNT,
        "description": "files to add or replace after deletions. give content or content_base64 for each. the root path '/' needs text/html.",
        "items": {
            "type": "object",
            "required": ["path", "content_type"],
            "properties": {
                "path": { "type": "string", "minLength": 1, "maxLength": 512, "description": "leading-slash path up to 512 bytes using only ASCII letters, digits, slashes, dots, underscores, hyphens, and tildes, with no trailing slash except '/'" },
                "content_type": { "type": "string", "minLength": 1, "maxLength": 4096, "description": "MIME type (1-4096 bytes)" },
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

pub(crate) fn read_schema(_: &SchemaContext<'_>) -> Value {
    json!({"type":"object","additionalProperties":false,"properties":{
        "tile_id":{"type":"string"},
        "origin":{"type":"string","enum":ORIGINS},
        "state":{"type":"string","enum":["suggested","installed"]},
        "version":{"type":"string","description":"active (default), pending, or a manifest CID from this tile"},
        "path":{"type":"string"},
        "start_line":{"type":"integer","minimum":1,"description":"first line of UTF-8 text, counting from 1"},
        "line_count":{"type":"integer","minimum":1},
        "offset":{"type":"integer","minimum":0,"description":"byte position from 0 or next_offset, instead of a line range"},
        "max_bytes":{"type":"integer","minimum":1,"maximum":131072,"default":65536,"description":"maximum bytes to return (default 65536)"},
        "encoding":{"type":"string","enum":["utf8","base64"],"description":"defaults to utf8 for text and base64 otherwise"}
    }})
}
pub(crate) fn edit_schema(_: &SchemaContext<'_>) -> Value {
    json!({"type":"object","additionalProperties":false,"properties":{
        "tile_id":{"type":"string"},
        "base_manifest_cid":{"type":"string","description":"pending CID from read_tiles if present, otherwise the active CID"},
        "fork_from":{"type":"object","additionalProperties":false,"required":["tile_id","manifest_cid"],"properties":{"tile_id":{"type":"string"},"manifest_cid":{"type":"string"}}},
        "operation_id":{"type":"string","pattern":"^[a-zA-Z0-9._:-]{1,128}$","description":"1-128 ASCII letters, digits, ., _, :, or -. required to save. reuse it only to retry the same edit"},
        "resources":resources_schema_prop(),
        "delete_paths":{"type":"array","maxItems":MAX_RESOURCE_COUNT,"items":{"type":"string"}},
        "patches":{"type":"array","maxItems":MAX_RESOURCE_COUNT,"description":"applied in order after file replacements. old_text must match exactly once in the UTF-8 file.",
            "items":{"type":"object","additionalProperties":false,"required":["path","old_text","new_text"],"properties":{"path":{"type":"string"},"old_text":{"type":"string","minLength":1,"description":"non-empty UTF-8 substring to replace"},"new_text":{"type":"string"}}}},
        "manifest":manifest_schema_prop(),
        "car_base64":{"type":"string","description":"a whole .tile archive instead of a fork or file and manifest changes"},
        "dry_run":{"type":"boolean","description":"validate without saving"}
    }})
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Project untrusted arguments before validation, including on the paused path.
pub(crate) fn redacted_tile_audit_arguments(
    _tool: ToolName,
    raw: Option<&Value>,
) -> Map<String, Value> {
    let mut result = Map::new();
    let Some(args) = raw else { return result };
    let valid_cid = |s: &&str| {
        solstone_core_tiles::dasl::parse_cid_with_codec(
            s,
            solstone_core_tiles::dasl::CidCodec::Drisl,
        )
        .is_ok()
    };
    if let Some(id) = args["tile_id"].as_str().filter(|id| is_valid_tile_id(id)) {
        result.insert("tile_id".into(), json!(id));
    }
    if let Some(cid) = args["base_manifest_cid"].as_str().filter(valid_cid) {
        result.insert("base_manifest_cid".into(), json!(cid));
    }
    let fork = &args["fork_from"];
    if let Some(id) = fork["tile_id"].as_str().filter(|id| is_valid_tile_id(id))
        && let Some(cid) = fork["manifest_cid"].as_str().filter(valid_cid)
    {
        result.insert("fork_from".into(), json!({"tile_id":id,"manifest_cid":cid}));
    }
    if let Some(op) = args["operation_id"]
        .as_str()
        .filter(|s| validate_operation_id(s).is_ok())
    {
        result.insert("operation_id".into(), json!(op));
    }
    if let Some(flag) = args["dry_run"].as_bool() {
        result.insert("dry_run".into(), json!(flag));
    }
    let paths = std::iter::once(&args["path"])
        .chain(["resources", "patches"].iter().flat_map(|k| {
            args[*k]
                .as_array()
                .into_iter()
                .flatten()
                .map(|v| &v["path"])
        }))
        .chain(args["delete_paths"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .filter(|path| {
            path.len() <= 128
                && solstone_core_tiles::manifest::validate_resource_path(path).is_ok()
                && !path.contains(['<', '>'])
        })
        .take(12)
        .collect::<Vec<_>>();
    if !paths.is_empty() {
        result.insert("paths".into(), json!(paths));
    }
    result.insert("argument_bytes".into(), json!(args.to_string().len()));
    result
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
        tool_name: match tool {
            ToolName::ReadTiles => solstone_core_mcp_audit::ToolName::ReadTiles,
            ToolName::EditTile => solstone_core_mcp_audit::ToolName::EditTile,
            _ => unreachable!(),
        },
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
        let recorded = crate::audit::write_outcome(
            journal,
            &coords,
            now,
            Outcome::Refused,
            Some("tile suggestions are disabled for this connection"),
            None,
        );
        let response = JsonRpcResponse::custom_error(
            request.id.as_ref(),
            -32001,
            "tile access is off for this connection. ask the owner to turn on read and suggest tiles for this connection in the agents view (/app/agents/) before retrying.",
            json!({
                "reason": "tile_suggestions_disabled",
                "owner_next_step": "turn on read and suggest tiles for this connection in the agents view (/app/agents/).",
            }),
        );
        return json_http(maybe_changed(
            if recorded.is_err() {
                response.with_flag("audit_incomplete")
            } else {
                response
            },
            list_changed,
        ));
    }

    let id = request.id.as_ref();
    let empty = json!({});
    let args = raw_args.unwrap_or(&empty);
    let outcome = if let Some(k) = FORBIDDEN_OWNER_FIELDS.iter().find(|&&key| {
        args.get(key).is_some()
            && !(tool == ToolName::ReadTiles && key == "state" && args.get("tile_id").is_none())
    }) {
        Err(Failure::Owner(k))
    } else if !args.is_object()
        || args
            .as_object()
            .is_some_and(|m| m.values().any(Value::is_null))
    {
        Err(Failure::Invalid(
            "expected an object with no null arguments",
        ))
    } else {
        let store = RegistryStore::new(journal);
        match tool {
            ToolName::ReadTiles => read(&store, authority.id(), args),
            ToolName::EditTile => edit(&store, authority, args, now),
            _ => unreachable!(),
        }
    };
    let response = match outcome {
        Ok((mut body, event)) => {
            let rows = body["tiles"].as_array().map_or(1, Vec::len);
            let shape = result_shape(
                rows,
                targets(&body),
                sha256_hex(body.to_string().as_bytes()),
            );
            if crate::audit::write_outcome(journal, &coords, now, event, None, Some(shape)).is_err()
            {
                body["audit_incomplete"] = json!(true);
            }
            JsonRpcResponse::success(id, literal_tool_result(body, None))
        }
        Err(err) => {
            let event = if matches!(err, Failure::Owner(_))
                || matches!(&err,Failure::Save(AgentSaveError::Tile(e)) if e.code==TileReasonCode::MakerMismatch)
            {
                Outcome::Refused
            } else {
                Outcome::Error
            };
            let recorded =
                crate::audit::write_outcome(journal, &coords, now, event, Some(err.reason()), None);
            let response = err.response(id);
            if recorded.is_err() {
                response.with_flag("audit_incomplete")
            } else {
                response
            }
        }
    };
    json_http(maybe_changed(response, list_changed))
}

enum Failure {
    Invalid(&'static str),
    Owner(&'static str),
    Save(AgentSaveError),
}

impl From<TileError> for Failure {
    fn from(err: TileError) -> Self {
        Self::Save(err.into())
    }
}

impl Failure {
    fn reason(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "invalid_arguments",
            Self::Owner(_) => "owner_action_required",
            Self::Save(AgentSaveError::Conflict { .. }) => "conflict",
            Self::Save(AgentSaveError::OperationConflict) => "tile_operation_conflict",
            Self::Save(AgentSaveError::PendingLimitReached { .. }) => "pending_limit_reached",
            Self::Save(AgentSaveError::DailyLimitReached { .. }) => "daily_limit_reached",
            Self::Save(AgentSaveError::Tile(e)) => e.code.as_wire(),
        }
    }

    fn response(self, id: Option<&Value>) -> JsonRpcResponse {
        let reason = self.reason();
        let cleanup_pending = matches!(&self, Self::Save(AgentSaveError::Tile(e)) if e.meta.as_ref().is_some_and(|m|m["cleanup_pending"]==true));
        let message = match self {
            Self::Owner(k) => return owner_action_required_response(id, k),
            Self::Invalid(msg) => return JsonRpcResponse::invalid_arguments(id, msg.to_owned()),
            Self::Save(AgentSaveError::Conflict { active, pending }) => {
                return JsonRpcResponse::custom_error(
                    id, -32000,
                    "this version is no longer current. check read_tiles before editing again.",
                    json!({
                        "reason": reason,
                        "active_manifest_cid": active,
                        "pending_manifest_cid": pending,
                    }),
                );
            }
            Self::Save(AgentSaveError::OperationConflict) => {
                "this operation_id already identifies a different edit".into()
            }
            Self::Save(AgentSaveError::PendingLimitReached { limit }) => format!(
                "this connection already has {limit} suggestions waiting for review at /app/tiles/"
            ),
            Self::Save(AgentSaveError::DailyLimitReached { limit }) => {
                format!("this connection has reached its daily limit of {limit} tile saves")
            }
            Self::Save(AgentSaveError::Tile(e)) => match e.code {
                TileReasonCode::MakerMismatch => {
                    return JsonRpcResponse::custom_error(
                        id, -32001,
                        "only the original connection can edit this tile. use fork_from to suggest a copy.",
                        json!({"reason": reason}),
                    );
                }
                TileReasonCode::PackageTooLarge => {
                    "this tile exceeds the size limit (up to 4 MiB total across all paths, 1 MiB per file, 1 MiB manifest, and 128 files).".into()
                }
                TileReasonCode::StoreUnavailable | TileReasonCode::RegistryCorrupt => {
                    "the tile library could not be read or saved".into()
                }
                _ => e.detail,
            },
        };
        let response = JsonRpcResponse::tool_error(id, reason, &message);
        if cleanup_pending {
            response.with_flag("cleanup_pending")
        } else {
            response
        }
    }
}

type Reply = Result<(Value, Outcome), Failure>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fork {
    tile_id: String,
    manifest_cid: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EditArgs {
    tile_id: Option<String>,
    base_manifest_cid: Option<String>,
    fork_from: Option<Fork>,
    operation_id: Option<String>,
    manifest: Option<Map<String, Value>>,
    car_base64: Option<String>,
    #[serde(default)]
    resources: Vec<Resource>,
    #[serde(default)]
    patches: Vec<Patch>,
    #[serde(default)]
    delete_paths: Vec<String>,
    #[serde(default)]
    dry_run: bool,
}

fn edit(store: &RegistryStore, auth: &MemoryAuthority<'_>, args: &Value, now: Timestamp) -> Reply {
    // JSON object order is immaterial to a retry. Array order is significant,
    // especially when one patch edits the result of a preceding patch.
    let mut canonical = args.clone();
    canonical.sort_all_objects();
    let digest = sha256_hex(canonical.to_string().as_bytes());
    let input: EditArgs = serde_json::from_value(canonical)
        .map_err(|_| Failure::Invalid("invalid edit_tile arguments or file changes"))?;
    let target = match (
        input.tile_id.as_deref(),
        input.base_manifest_cid.as_deref(),
        input.fork_from.as_ref(),
    ) {
        (None, None, None) => AgentTarget::Create,
        (Some(tile_id), Some(base_manifest_cid), None) => AgentTarget::Edit {
            tile_id,
            base_manifest_cid,
        },
        (None, None, Some(f)) => AgentTarget::Fork {
            tile_id: &f.tile_id,
            manifest_cid: &f.manifest_cid,
        },
        _ => {
            return Err(Failure::Invalid(
                "give tile_id and base_manifest_cid together, or fork_from, or neither to create a tile",
            ));
        }
    };
    if input
        .operation_id
        .as_deref()
        .map_or(!input.dry_run, |s| validate_operation_id(s).is_err())
    {
        return Err(Failure::Invalid(
            "saving requires an operation_id of 1 to 128 letters, digits, dots, underscores, colons or hyphens",
        ));
    }
    let caller = AgentCaller {
        authority_id: auth.id(),
        source_key: auth.source().as_str(),
        label: auth.label(),
    };
    let request = AgentEdit {
        target,
        operation_id: input.operation_id.as_deref(),
        request_digest: &digest,
        dry_run: input.dry_run,
    };
    let changes = Changes {
        manifest: input.manifest,
        resources: input.resources,
        patches: input.patches,
        delete_paths: input.delete_paths,
        car_base64: input.car_base64,
    };
    let result = store
        .edit_agent_tile(&caller, request, now, |base| {
            changes.build(store, base, input.fork_from.is_some())
        })
        .map_err(Failure::Save)?;
    let (status, event) = if input.dry_run {
        ("validated", Outcome::Served)
    } else {
        (
            if result.unchanged {
                "unchanged"
            } else if result.state == "installed" {
                "pending_update"
            } else {
                "suggested"
            },
            if result.replay {
                Outcome::Replayed
            } else {
                Outcome::Stored
            },
        )
    };
    let mut body = json!({"status":status,"manifest_cid":result.manifest_cid,"dry_run":input.dry_run,
        "replay":result.replay,"has_wasm_asset":result.has_wasm_asset,"warnings":warnings(result.has_wasm_asset)});
    if !input.dry_run {
        body["tile_id"] = json!(result.tile_id);
        body["state"] = json!(result.state);
        body["owner_path"] = json!(TILES_DASHBOARD_PATH);
        if result.cleanup_pending {
            body["cleanup_pending"] = json!(true);
        }
    }
    Ok((body, event))
}

fn warnings(wasm: bool) -> Vec<&'static str> {
    if wasm { vec![WASM_NOTE] } else { vec![] }
}
fn targets(body: &Value) -> Vec<String> {
    let rows = body["tiles"]
        .as_array()
        .map_or(std::slice::from_ref(body), Vec::as_slice);
    rows.iter()
        .filter_map(|r| r["tile_id"].as_str())
        .map(|id| format!("tiles/{id}"))
        .collect()
}

fn maybe_changed(response: JsonRpcResponse, list_changed: bool) -> JsonRpcResponse {
    if list_changed {
        response.with_tools_list_changed()
    } else {
        response
    }
}

const ORIGINS: &[&str] = &[
    "this_agent",
    "other_agent",
    "owner_file",
    "public_record",
    "bundled",
];
fn origin(tile: &TileRecord, authority: &str) -> &'static str {
    match &tile.origin {
        TileOrigin::Agent { authority_id, .. } if authority_id == authority => "this_agent",
        TileOrigin::Agent { .. } => "other_agent",
        TileOrigin::OwnerFile { .. } => "owner_file",
        TileOrigin::AtprotoRecord { .. } => "public_record",
        TileOrigin::Bundled { .. } => "bundled",
    }
}
fn summary(tile: &TileRecord, authority: &str) -> Value {
    json!({"tile_id":tile.tile_id,"name":tile.active.name,"state":tile.state_token(),
        "origin":origin(tile,authority),"pinned":tile.is_pinned(),
        "active_manifest_cid":tile.active.manifest_cid,
        "pending_manifest_cid":tile.pending.as_ref().map(|p|&p.package.manifest_cid),
        "has_wasm_asset":tile.active.has_wasm_asset,"total_bytes":tile.active.total_bytes,
        "resource_count":tile.active.resources.len(),"updated_at_ms":tile.updated_at_ms})
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadArgs {
    state: Option<String>,
    origin: Option<String>,
    tile_id: Option<String>,
    version: Option<String>,
    path: Option<String>,
    start_line: Option<usize>,
    line_count: Option<usize>,
    offset: Option<usize>,
    max_bytes: Option<usize>,
    encoding: Option<String>,
}

fn read(store: &RegistryStore, authority: &str, args: &Value) -> Reply {
    let request: ReadArgs = serde_json::from_value(args.clone())
        .map_err(|_| Failure::Invalid("invalid read_tiles arguments"))?;
    if request.path.is_none()
        && (request.start_line.is_some()
            || request.line_count.is_some()
            || request.offset.is_some()
            || request.max_bytes.is_some()
            || request.encoding.is_some())
    {
        return Err(Failure::Invalid("file options require tile_id and path"));
    }
    let Some(id) = &request.tile_id else {
        if request.version.is_some() || request.path.is_some() {
            return Err(Failure::Invalid("version and path require tile_id"));
        }
        if request
            .origin
            .as_deref()
            .is_some_and(|o| !ORIGINS.contains(&o))
            || !matches!(
                request.state.as_deref(),
                None | Some("suggested" | "installed")
            )
        {
            return Err(Failure::Invalid("unknown tile origin or state"));
        }
        let tiles = store
            .read_registry_strict()?
            .tiles
            .iter()
            .filter(|t| {
                request
                    .state
                    .as_deref()
                    .is_none_or(|s| s == t.state_token())
                    && request
                        .origin
                        .as_deref()
                        .is_none_or(|o| o == origin(t, authority))
            })
            .map(|t| summary(t, authority))
            .collect::<Vec<_>>();
        return Ok((
            json!({"tiles":tiles}),
            if tiles.is_empty() {
                Outcome::Empty
            } else {
                Outcome::Served
            },
        ));
    };
    if request.state.is_some() || request.origin.is_some() {
        return Err(Failure::Invalid("filters apply only when listing tiles"));
    }
    let tile = store.get_tile(id)?;
    let package = match request.version.as_deref().unwrap_or("active") {
        "active" => Some(&tile.active),
        "pending" => tile.pending.as_ref().map(|p| &p.package),
        cid => tile.package_by_cid(cid),
    }
    .ok_or(Failure::Invalid(
        "the requested version is unavailable for this tile",
    ))?;
    if let Some(path) = &request.path {
        let res = package
            .resources
            .iter()
            .find(|r| r.path == *path)
            .ok_or(Failure::Invalid("this version has no file at that path"))?;
        let bytes = store.read_blob_bytes(&res.cid)?;
        let mut body = slice(&request, &bytes)?;
        body["tile_id"] = json!(id);
        body["manifest_cid"] = json!(package.manifest_cid);
        body["path"] = json!(path);
        body["content_type"] = json!(res.content_type);
        body["cid"] = json!(res.cid);
        return Ok((body, Outcome::Served));
    }
    let manifest = manifest_json(&store.read_manifest_bytes(&package.manifest_cid)?)?;
    let mut resources = Vec::new();
    let mut text_by_cid = BTreeMap::new();
    for res in &package.resources {
        if let std::collections::btree_map::Entry::Vacant(slot) = text_by_cid.entry(&res.cid) {
            slot.insert(std::str::from_utf8(&store.read_blob_bytes(&res.cid)?).is_ok());
        }
        resources.push(
            json!({"path":res.path,"content_type":res.content_type,"bytes":res.size,
            "cid":res.cid,"headers":res.headers,"is_utf8_text":text_by_cid[&res.cid]}),
        );
    }
    let mut body = summary(&tile, authority);
    body["name"] = json!(package.name);
    body["total_bytes"] = json!(package.total_bytes);
    body["resource_count"] = json!(resources.len());
    body["manifest_cid"] = json!(package.manifest_cid);
    body["manifest"] = manifest;
    body["resources"] = json!(resources);
    body["has_wasm_asset"] = json!(package.has_wasm_asset);
    body["warnings"] = json!(warnings(package.has_wasm_asset));
    Ok((body, Outcome::Served))
}

fn slice(request: &ReadArgs, bytes: &[u8]) -> Result<Value, Failure> {
    let limit = request.max_bytes.unwrap_or(65536);
    if !(1..=131072).contains(&limit) {
        return Err(Failure::Invalid("max_bytes must be between 1 and 131072"));
    }
    let text = std::str::from_utf8(bytes).ok();
    let encoding =
        request
            .encoding
            .as_deref()
            .unwrap_or(if text.is_some() { "utf8" } else { "base64" });
    let mut offset = request.offset.unwrap_or(0);
    if offset > bytes.len() {
        return Err(Failure::Invalid("offset exceeds file length"));
    }
    let mut end = bytes.len();
    if request.start_line.is_some() || request.line_count.is_some() {
        if request.offset.is_some()
            || encoding != "utf8"
            || request.start_line == Some(0)
            || request.line_count == Some(0)
        {
            return Err(Failure::Invalid(
                "line numbers and counts start at 1 and require UTF-8 without offset",
            ));
        }
        let mut breaks = bytes
            .iter()
            .enumerate()
            .filter_map(|(i, &b)| (b == b'\n').then_some(i + 1));
        let first = request.start_line.unwrap_or(1);
        if first > 1 {
            offset = breaks
                .nth(first - 2)
                .ok_or(Failure::Invalid("line exceeds file length"))?;
        }
        if let Some(n) = request.line_count {
            end = breaks.nth(n - 1).unwrap_or(end);
        }
    }
    end = end.min(offset + limit);
    let mut result = json!({"encoding":encoding,"total_bytes":bytes.len(),"offset":offset,"sha256":sha256_hex(bytes)});
    match encoding {
        "utf8" => {
            let s = text.ok_or(Failure::Invalid("this file requires base64"))?;
            if !s.is_char_boundary(offset) {
                return Err(Failure::Invalid("offset splits a UTF-8 character"));
            }
            while !s.is_char_boundary(end) {
                end -= 1;
            }
            if end == offset && offset < bytes.len() {
                return Err(Failure::Invalid("max_bytes cannot fit the next character"));
            }
            result["content"] = json!(&s[offset..end]);
        }
        "base64" => {
            result["content_base64"] =
                json!(base64::engine::general_purpose::STANDARD.encode(&bytes[offset..end]))
        }
        _ => return Err(Failure::Invalid("encoding must be utf8 or base64")),
    }
    result["next_offset"] = json!(end);
    result["eof"] = json!(end == bytes.len());
    Ok(result)
}
