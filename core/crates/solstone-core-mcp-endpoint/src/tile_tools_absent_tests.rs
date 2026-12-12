// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Default-build dark-switch proof: without `tiles-dev`, MCP hides all tile
//! tools, omits tile instructions, and returns plain `-32601 "tool not found"`
//! for both the tile tools and the 9 owner-only verbs.

use serde_json::json;

use crate::jsonrpc::{classify_method, initialize_result, parse_request};
use crate::permissions::PermissionDecision;

#[test]
fn default_build_exposes_zero_mcp_tile_tools_or_denied_verbs() {
    assert_eq!(crate::registry::TOOLS.len(), 13);
    let init = initialize_result();
    let instructions = init["instructions"].as_str().unwrap();
    assert!(!instructions.contains("read_tiles"));
    assert!(!instructions.contains("edit_tile"));
    assert!(!instructions.contains("stage_tile_resource"));

    let tmp = tempfile::tempdir().unwrap();
    let denied = PermissionDecision::Denied {
        reason: "no_permission",
    };
    let (listed, _) =
        crate::registry::advertised_tools_list_for_connection(tmp.path(), "bearer:test", &denied);
    assert_eq!(listed["tools"].as_array().unwrap().len(), 2);

    for name in [
        "read_tiles",
        "edit_tile",
        "save_tile",
        "stage_tile_resource",
        "list_my_tiles",
        "submit_tile_version",
        "add_tile",
        "install_tile",
        "approve_tile",
        "approve_tile_version",
        "pin_tile",
        "unpin_tile",
        "remove_tile",
        "dismiss_tile",
        "delete_tile",
    ] {
        let body = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": name, "arguments": {} }
        }))
        .unwrap();
        let req = parse_request(&body).unwrap();
        let err = classify_method(&req).expect_err(name);
        let serialized: serde_json::Value =
            serde_json::from_slice(&err.to_bytes().unwrap()).unwrap();
        assert_eq!(serialized["error"]["code"], -32601, "verb={name}");
        assert_eq!(
            serialized["error"]["message"], "tool not found",
            "verb={name}"
        );
    }
}
