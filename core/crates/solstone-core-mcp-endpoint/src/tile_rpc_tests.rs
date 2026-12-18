// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{SessionTable, VerifiedToken, post_json_rpc};
use crate::agent_state::{set_owner_pause, set_tile_suggestions_enabled};
use crate::http1::{Http1Connection, HttpMethod, HttpRequest};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use solstone_core_tiles::{RegistryStore, TileOrigin, TileReasonCode};
use std::path::Path;

const ALICE: &str = "bearer:alice";
const BOB: &str = "bearer:bob";
fn journal() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    set_tile_suggestions_enabled(tmp.path(), ALICE, true).unwrap();
    tmp
}
fn dispatch(dir: &Path, conn: &str, request: HttpRequest) -> Value {
    let verified = VerifiedToken {
        id: conn.to_owned(),
        agent_identity: conn.to_owned(),
    };
    let resp = post_json_rpc(&request, &SessionTable::new(), &verified, dir);
    assert_eq!(resp.status, 200);
    serde_json::from_slice(&resp.body).unwrap()
}
fn rpc(dir: &Path, conn: &str, method: &str, params: Value) -> Value {
    dispatch(
        dir,
        conn,
        HttpRequest::from_test_parts(
            HttpMethod::Post,
            vec![("content-type".into(), "application/json".into())],
            serde_json::to_vec(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}))
                .unwrap(),
        ),
    )
}
fn call(dir: &Path, conn: &str, name: &str, args: Value) -> Value {
    rpc(
        dir,
        conn,
        "tools/call",
        json!({"name":name,"arguments":args}),
    )
}
fn success(response: Value) -> Value {
    assert!(
        response["result"]["structuredContent"].is_object(),
        "{response}"
    );
    response["result"]["structuredContent"].clone()
}
fn edit(dir: &Path, args: Value) -> Value {
    success(call(dir, ALICE, "edit_tile", args))
}
fn read(dir: &Path, args: Value) -> Value {
    success(call(dir, ALICE, "read_tiles", args))
}
fn create(op: &str, body: &str) -> Value {
    json!({"operation_id":op,"manifest":{"name":"demo","protocols":{"one":{}},"x-extra":{"$bytes":"AP8="}},
        "resources":[{"path":"/","content_type":"text/html","content":body}]})
}
#[test]
fn discovery_and_authority_are_connection_bound() {
    let tmp = journal();
    let dir = tmp.path();
    let names = |conn| {
        rpc(dir, conn, "tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["name"].as_str().unwrap().contains("tile"))
            .cloned()
            .collect::<Vec<_>>()
    };
    let tools = names(ALICE);
    assert_eq!(tools.len(), 2);
    for (tool, name) in tools.iter().zip(["read_tiles", "edit_tile"]) {
        assert_eq!(tool["name"], name);
        let hints = &tool["annotations"];
        assert_eq!(hints["readOnlyHint"], name == "read_tiles");
        assert_eq!(hints["idempotentHint"], true);
        assert_eq!(hints["destructiveHint"], false);
        assert_eq!(hints["openWorldHint"], false);
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    }
    // Post-upgrade connections with no tile choice get no tile tools until granted.
    assert!(names(BOB).is_empty());
    assert_eq!(names(ALICE), tools);
    for tool in ["read_tiles", "edit_tile"] {
        assert_eq!(
            call(dir, BOB, tool, json!({}))["error"]["data"]["reason"],
            "tile_suggestions_disabled"
        );
    }
    set_tile_suggestions_enabled(dir, BOB, true).unwrap();
    assert_eq!(names(BOB), tools);
    set_tile_suggestions_enabled(dir, BOB, false).unwrap();
    assert!(names(BOB).is_empty());
    assert_eq!(names(ALICE), tools);
    for verb in crate::tile_tools::DENIED_TILE_VERBS {
        let error = call(dir, ALICE, verb, json!({}));
        assert_eq!(error["error"]["code"], -32001);
        assert_eq!(error["error"]["data"]["owner_path"], "/app/tiles/");
    }
    for field in [
        "state",
        "pin",
        "pinned",
        "approve",
        "approved",
        "install",
        "installed",
        "remove",
        "delete",
    ] {
        let error = call(dir, ALICE, "edit_tile", json!({(field):true}));
        assert_eq!(error["error"]["data"]["reason"], "owner_action_required");
    }
    for old in [
        "save_tile",
        "list_my_tiles",
        "stage_tile_resource",
        "submit_tile_version",
    ] {
        assert_eq!(call(dir, ALICE, old, json!({}))["error"]["code"], -32601);
    }
    set_tile_suggestions_enabled(dir, ALICE, false).unwrap();
    assert!(names(ALICE).is_empty());
    for who in [ALICE, BOB] {
        for tool in ["read_tiles", "edit_tile"] {
            assert_eq!(
                call(dir, who, tool, json!({}))["error"]["data"]["reason"],
                "tile_suggestions_disabled"
            );
        }
    }
    let path = crate::agent_state::agent_state_path(dir);
    std::fs::write(&path, b"{").unwrap();
    assert!(!crate::registry::include_tiles(dir, ALICE));
    assert!(rpc(dir, ALICE, "tools/list", json!({}))["error"].is_object());
    assert!(call(dir, ALICE, "read_tiles", json!({}))["error"].is_object());
    assert!(call(dir, ALICE, "edit_tile", create("blocked", "x"))["error"].is_object());
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(!crate::registry::include_tiles(dir, ALICE));
    assert!(!dir.join("tiles").exists());
}

#[test]
fn versions_conflict_replay_and_owner_approval() {
    let tmp = journal();
    let dir = tmp.path();
    let store = RegistryStore::new(dir);
    let first = edit(dir, create("first", "initial"));
    let id = first["tile_id"].as_str().unwrap();
    let update = |op: &str, base: &Value, from: &str, to: &str| json!({"operation_id":op,"tile_id":id,"base_manifest_cid":base["manifest_cid"],"patches":[{"path":"/","old_text":from,"new_text":to}]});
    let args = update("second", &first, "initial", "second");
    let second = edit(dir, args.clone());
    assert_eq!(second["tile_id"], id);
    assert_eq!(edit(dir, args)["replay"], true);
    let retry = json!({"patches":[{"new_text":"second","old_text":"initial","path":"/"}],
        "base_manifest_cid":first["manifest_cid"],"tile_id":id,"operation_id":"second"});
    assert_eq!(edit(dir, retry)["replay"], true);
    assert_eq!(
        call(
            dir,
            ALICE,
            "edit_tile",
            update("second", &first, "initial", "other")
        )["error"]["data"]["reason"],
        "tile_operation_conflict"
    );
    assert_eq!(
        store
            .approve_suggested(id, true, first["manifest_cid"].as_str().unwrap(), 1)
            .unwrap_err()
            .code,
        TileReasonCode::InvalidState
    );
    assert_eq!(
        store
            .dismiss_suggested(id, first["manifest_cid"].as_str().unwrap())
            .unwrap_err()
            .code,
        TileReasonCode::InvalidState
    );
    assert!(store.get_tile(id).unwrap().is_suggested());
    let mut sessions = solstone_core_tiles::TileSessionTable::new();
    assert_eq!(
        sessions.open(dir, id, 1).unwrap_err().code,
        TileReasonCode::InvalidState
    );
    store
        .approve_suggested(id, true, second["manifest_cid"].as_str().unwrap(), 2)
        .unwrap();
    assert_eq!(
        sessions.open(dir, id, 2).unwrap().manifest_cid,
        second["manifest_cid"]
    );
    let pending = edit(dir, update("third", &second, "second", "third"));
    assert_eq!(pending["status"], "pending_update");
    let fourth = edit(dir, update("fourth", &pending, "third", "fourth"));
    let stale = call(
        dir,
        ALICE,
        "edit_tile",
        update("stale", &second, "second", "stale"),
    );
    let conflict = &stale["error"]["data"];
    assert_eq!(conflict["reason"], "conflict");
    assert_eq!(conflict["active_manifest_cid"], second["manifest_cid"]);
    assert_eq!(conflict["pending_manifest_cid"], fourth["manifest_cid"]);
    assert!(
        call(
            dir,
            ALICE,
            "edit_tile",
            update("undo", &fourth, "fourth", "second")
        )["error"]
            .is_object()
    );
    assert!(
        store
            .approve_update(id, pending["manifest_cid"].as_str(), 3)
            .is_err()
    );
    assert!(store.approve_update(id, None, 3).is_err());
    assert_eq!(
        store
            .dismiss_update(id, pending["manifest_cid"].as_str(), 3)
            .unwrap_err()
            .code,
        TileReasonCode::InvalidState
    );
    assert_eq!(
        read(dir, json!({"tile_id":id,"path":"/"}))["content"],
        "second"
    );
    for version in [json!("pending"), fourth["manifest_cid"].clone()] {
        assert_eq!(
            read(dir, json!({"tile_id":id,"path":"/","version":version}))["content"],
            "fourth"
        );
    }
    let live = store
        .approve_update(id, fourth["manifest_cid"].as_str(), 4)
        .unwrap()
        .value;
    assert_eq!(live.active.manifest_cid, fourth["manifest_cid"]);
    assert!(live.is_pinned() && live.pending.is_none());
    let fifth = edit(dir, update("fifth", &fourth, "fourth", "fifth"));
    assert!(
        store
            .dismiss_update(id, fifth["manifest_cid"].as_str(), 5)
            .unwrap()
            .value
            .pending
            .is_none()
    );
    let other = edit(dir, create("other", "other"));
    store
        .dismiss_suggested(
            other["tile_id"].as_str().unwrap(),
            other["manifest_cid"].as_str().unwrap(),
        )
        .unwrap();
    assert_eq!(read(dir, json!({}))["tiles"].as_array().unwrap().len(), 1);
}

#[test]
fn deltas_and_slices_are_bounded_and_atomic() {
    let tmp = journal();
    let dir = tmp.path();
    let mut args = create("once", "aaa");
    args["resources"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path":"/old","content_type":"text/plain","content":"gone"}));
    let draft = edit(dir, args);
    let id = &draft["tile_id"];
    let cid = &draft["manifest_cid"];
    let mut delta = json!({"operation_id":"edit","tile_id":id,"base_manifest_cid":cid,
        "delete_paths":["/old"],"manifest":{"protocols":{"two":{"version":2}}},
        "resources":[{"path":"/new","content_type":"text/plain","content":"a\nb\nc","headers":{"content-language":"en"}},{"path":"/bin","content_type":"application/octet-stream","content_base64":"/wE="}],
        "patches":[{"path":"/new","old_text":"b","new_text":"文"}]});
    for old in ["aa", "missing", ""] {
        let mut bad = delta.clone();
        bad["patches"]
            .as_array_mut()
            .unwrap()
            .push(json!({"path":"/","old_text":old,"new_text":"x"}));
        assert!(call(dir, ALICE, "edit_tile", bad)["error"].is_object());
    }
    let before = read(dir, json!({"tile_id":id}));
    assert_eq!(before["manifest_cid"], *cid);
    assert!(!before.to_string().contains("gone"));
    delta["dry_run"] = json!(true);
    let preview = edit(dir, delta.clone());
    assert_eq!(read(dir, json!({"tile_id":id})), before);
    delta["dry_run"] = json!(false);
    let saved = edit(dir, delta);
    assert_eq!(saved["manifest_cid"], preview["manifest_cid"]);
    let index = read(dir, json!({"tile_id":id}));
    assert_eq!(index["manifest"]["x-extra"], json!({"$bytes":"AP8="}));
    assert_eq!(index["manifest"]["protocols"]["two"]["version"], 2);
    assert_eq!(index["resources"][0]["cid"], before["resources"][0]["cid"]);
    assert_eq!(index["resources"][1]["is_utf8_text"], false);
    assert_eq!(index["resources"][2]["headers"]["content-language"], "en");
    let line = read(
        dir,
        json!({"tile_id":id,"path":"/new","start_line":2,"line_count":1}),
    );
    assert_eq!(line["content"], "文\n");
    assert_eq!(line["offset"], 2);
    assert_eq!(line["next_offset"], 6);
    assert_eq!(
        read(dir, json!({"tile_id":id,"path":"/new","max_bytes":3}))["next_offset"],
        2
    );
    let bin = read(dir, json!({"tile_id":id,"path":"/bin","offset":1}));
    assert_eq!(bin["content_base64"], "AQ==");
    assert_eq!(bin["eof"], true);
    for bad in [
        json!({"tile_id":id,"path":"/old"}),
        json!({"tile_id":id,"version":cid}),
        json!({"tile_id":id,"path":"/new","offset":3}),
        json!({"tile_id":id,"path":"/bin","encoding":"utf8"}),
        json!({"tile_id":id,"path":"/","max_bytes":131073}),
        json!({"offset":1}),
    ] {
        assert!(call(dir, ALICE, "read_tiles", bad)["error"].is_object());
    }
}

#[tokio::test]
async fn chained_http_edits_cross_the_body_limit() {
    let tmp = journal();
    let dir = tmp.path();
    let mut reply = Value::Null;
    for i in 0..3 {
        let text = ["a", "b", "c"][i].repeat(110 * 1024);
        let mut args = if i == 0 {
            create("start", &text)
        } else {
            json!({"operation_id":format!("step{i}"),"tile_id":reply["tile_id"],"base_manifest_cid":reply["manifest_cid"],
            "resources":[{"path":format!("/{i}"),"content_type":"text/plain","content_base64":STANDARD.encode(text)}]})
        };
        let rpc = |args: &Value| {
            json!({"jsonrpc":"2.0","method":"tools/call","id":1,"params":{"name":"edit_tile","arguments":args}}).to_string()
        };
        let frame = |body: String| {
            std::io::Cursor::new(format!("POST /mcp HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",body.len(),body).into_bytes())
        };
        let body = rpc(&args);
        assert!(body.len() < 200 * 1024);
        let req = Http1Connection::new(frame(body))
            .read_request(false)
            .await
            .unwrap()
            .unwrap();
        reply = success(dispatch(dir, ALICE, req));
        args["resources"][0]["content"] = json!("x".repeat(201 * 1024));
        assert!(matches!(
            Http1Connection::new(frame(rpc(&args)))
                .read_request(false)
                .await,
            Err(crate::http1::Http1Error::BodyTooLarge)
        ));
    }
    let id = &reply["tile_id"];
    let index = read(dir, json!({"tile_id":id}));
    assert_eq!(index["total_bytes"], 330 * 1024);
    for (path, ch) in [("/", "a"), ("/1", "b"), ("/2", "c")] {
        let first = read(dir, json!({"tile_id":id,"path":path}));
        assert_eq!(first["next_offset"], 65536);
        let second = read(
            dir,
            json!({"tile_id":id,"path":path,"offset":first["next_offset"]}),
        );
        assert_eq!(second["eof"], true);
        assert_eq!(
            format!(
                "{}{}",
                first["content"].as_str().unwrap(),
                second["content"].as_str().unwrap()
            ),
            ch.repeat(110 * 1024)
        );
    }
}

#[test]
fn all_sources_are_readable_but_only_the_maker_can_edit() {
    use solstone_core_tiles::manifest::{
        InlineManifestInput, InlineResourceInput, build_inline_masl_package,
    };
    let tmp = journal();
    let dir = tmp.path();
    let store = RegistryStore::new(dir);
    store.ensure_diagnostic(1).unwrap();
    for (name, origin) in [
        (
            "owner",
            TileOrigin::OwnerFile {
                filename_hint: None,
            },
        ),
        (
            "public",
            TileOrigin::AtprotoRecord {
                uri: "at://did:plc:example/ing.dasl.masl/abc".into(),
                did: "did:plc:example".into(),
                handle_hint: None,
                rkey: "abc".into(),
                record_cid: solstone_core_tiles::dasl::drisl_cid(b"record").to_canonical_string(),
                fetched_at_ms: 1,
            },
        ),
    ] {
        let pkg = build_inline_masl_package(
            InlineManifestInput {
                name: name.into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                bytes: name.as_bytes().to_vec(),
                headers: Default::default(),
            }],
            4096,
        )
        .unwrap();
        store
            .import_owner_package(pkg, origin, false, false, 1)
            .unwrap();
    }
    set_tile_suggestions_enabled(dir, BOB, true).unwrap();
    success(call(dir, BOB, "edit_tile", create("bob", "bob")));
    let all = read(dir, json!({}));
    assert_eq!(all["tiles"].as_array().unwrap().len(), 4);
    for origin in ["owner_file", "other_agent", "bundled", "public_record"] {
        let filtered = read(dir, json!({"origin":origin}));
        let tile = &filtered["tiles"][0];
        assert_eq!(tile["origin"], origin);
        let id = &tile["tile_id"];
        let cid = &tile["active_manifest_cid"];
        let before = read(dir, json!({"tile_id":id,"path":"/"}));
        let denied = call(
            dir,
            ALICE,
            "edit_tile",
            json!({"operation_id":origin,"tile_id":id,"base_manifest_cid":cid,"manifest":{"name":"rewrite"}}),
        );
        assert_eq!(denied["error"]["code"], -32001);
        assert!(
            denied["error"]["message"]
                .as_str()
                .unwrap()
                .contains("fork_from")
        );
        let fork = edit(
            dir,
            json!({"operation_id":origin,"fork_from":{"tile_id":id,"manifest_cid":cid}}),
        );
        assert_ne!(fork["tile_id"], *id);
        assert_eq!(fork["state"], "suggested");
        let copy = read(dir, json!({"tile_id":fork["tile_id"],"path":"/"}));
        assert_eq!(copy["sha256"], before["sha256"]);
        assert_ne!(copy["manifest_cid"], *cid);
        assert_eq!(read(dir, json!({"tile_id":id,"path":"/"})), before);
    }
    assert_eq!(
        read(dir, json!({"state":"suggested","origin":"this_agent"}))["tiles"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
}

#[test]
fn paused_and_active_records_keep_metadata_only() {
    let tmp = journal();
    let dir = tmp.path();
    let mut args = create(
        "active",
        "<script>WebAssembly.instantiate(secret_payload)</script>",
    );
    let first = edit(dir, args.clone());
    assert_eq!(first["has_wasm_asset"], true);
    assert!(!first["warnings"].as_array().unwrap().is_empty());
    args["operation_id"] = json!("invalid");
    args["patches"] = json!([{"path":"/","old_text":"secret_payload","new_text":"secret_patch"}]);
    args["car_base64"] = json!("secret_archive");
    args["fork_from"] =
        json!({"tile_id":"secret_bad_id","manifest_cid":"secret_bad_cid","extra":"secret_extra"});
    assert!(call(dir, ALICE, "edit_tile", args.clone())["error"].is_object());
    let now = "2026-12-06T12:00:00Z".parse().unwrap();
    set_owner_pause(dir, ALICE, now, &crate::tokens::SystemRandomSource).unwrap();
    args["operation_id"] = json!("paused");
    args["resources"][0]["content"] = json!("secret_long".repeat(2000));
    assert_eq!(
        call(dir, ALICE, "edit_tile", args)["result"]["paused"],
        true
    );
    let mut ops = vec![];
    for day in std::fs::read_dir(dir.join("chronicle")).unwrap() {
        let stream = day.unwrap().path().join("mcp.agent");
        if !stream.exists() {
            continue;
        }
        for seg in std::fs::read_dir(stream).unwrap() {
            let seg = seg.unwrap();
            let p = seg.path().join("interaction.json");
            if !p.exists() {
                continue;
            }
            let text = std::fs::read_to_string(p).unwrap();
            assert!(!text.contains("secret_"));
            let record: solstone_core_mcp_audit::InteractionRecord =
                serde_json::from_str(&text).unwrap();
            let req = record.request.unwrap();
            assert!(!req.arguments_omitted);
            assert!(
                serde_json::to_vec(&req.arguments).unwrap().len()
                    < solstone_core_mcp_audit::MAX_ARGUMENT_BYTES
            );
            assert_eq!(req.arguments["paths"][0], "/");
            let op = req.arguments["operation_id"].as_str().unwrap();
            let outcome = std::fs::read_to_string(seg.path().join("outcome.json")).unwrap();
            assert!(!outcome.contains("secret_"));
            let outcome: solstone_core_mcp_audit::OutcomeRecord =
                serde_json::from_str(&outcome).unwrap();
            use solstone_core_mcp_audit::Outcome;
            assert_eq!(outcome.paused, op == "paused");
            assert_eq!(
                outcome.outcome,
                match op {
                    "active" => Outcome::Stored,
                    "invalid" => Outcome::Error,
                    "paused" => Outcome::Refused,
                    _ => panic!("unexpected operation"),
                }
            );
            ops.push(op.to_owned());
        }
    }
    ops.sort();
    assert_eq!(ops, ["active", "invalid", "paused"]);
}

#[test]
fn archive_replacement_and_validation_use_the_final_package() {
    use solstone_core_tiles::manifest::{
        InlineManifestInput, InlineResourceInput, encode_car_v1_from_inline,
    };
    let tmp = journal();
    let dir = tmp.path();
    let archive = |name: &str| {
        let (bytes, _) = encode_car_v1_from_inline(
            InlineManifestInput {
                name: name.into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                bytes: name.as_bytes().to_vec(),
                headers: Default::default(),
            }],
        )
        .unwrap();
        STANDARD.encode(bytes)
    };
    let first = edit(
        dir,
        json!({"operation_id":"one","car_base64":archive("one")}),
    );
    let id = &first["tile_id"];
    let second = edit(
        dir,
        json!({"operation_id":"two","car_base64":archive("two"),"tile_id":id,"base_manifest_cid":first["manifest_cid"]}),
    );
    assert_eq!(
        read(dir, json!({"tile_id":id,"path":"/"}))["content"],
        "two"
    );
    let invalid = json!({"dry_run":true,"tile_id":id,"base_manifest_cid":second["manifest_cid"],"manifest":{"icons":[{"src":"/missing.png"}]}});
    assert!(call(dir, ALICE, "edit_tile", invalid)["error"].is_object());
    let wasm = edit(
        dir,
        json!({"dry_run":true,"tile_id":id,"base_manifest_cid":second["manifest_cid"],
        "resources":[{"path":"/mod.wasm","content_type":"application/wasm","content_base64":"AGFzbQEAAAA="}]}),
    );
    assert_eq!(wasm["has_wasm_asset"], true);
    assert!(!wasm["warnings"].as_array().unwrap().is_empty());
    assert_eq!(
        read(dir, json!({"tile_id":id}))["manifest_cid"],
        second["manifest_cid"]
    );
}

#[cfg(feature = "full-tests")]
#[test]
fn competing_edits_cannot_both_replace_the_same_base() {
    let tmp = journal();
    let dir = tmp.path();
    let first = edit(dir, create("first", "initial"));
    let start = std::sync::Barrier::new(2);
    let replies = std::thread::scope(|scope| {
        let send = |op| {
            start.wait();
            call(
                dir,
                ALICE,
                "edit_tile",
                json!({"operation_id":op,"tile_id":first["tile_id"],
                "base_manifest_cid":first["manifest_cid"],"manifest":{"name":op}}),
            )
        };
        let left = scope.spawn(move || send("left"));
        let right = send("right");
        [left.join().unwrap(), right]
    });
    let saved = replies.iter().find(|r| r["result"].is_object()).unwrap();
    let refused = replies.iter().find(|r| r["error"].is_object()).unwrap();
    assert_eq!(refused["error"]["data"]["reason"], "conflict");
    assert_eq!(
        refused["error"]["data"]["active_manifest_cid"],
        saved["result"]["structuredContent"]["manifest_cid"]
    );
}

#[test]
fn live_switch_changes_invalidate_the_advertised_list() {
    let tmp = journal();
    let dir = tmp.path();
    let sessions = SessionTable::new();
    let sid = sessions.create(ALICE).unwrap();
    let verified = VerifiedToken {
        id: ALICE.into(),
        agent_identity: ALICE.into(),
    };
    let send = |method: &str, params: Value| -> Value {
        let request = HttpRequest::from_test_parts(
            HttpMethod::Post,
            vec![
                ("content-type".into(), "application/json".into()),
                ("mcp-session-id".into(), sid.clone()),
            ],
            serde_json::to_vec(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}))
                .unwrap(),
        );
        let reply = post_json_rpc(&request, &sessions, &verified, dir);
        assert_eq!(reply.status, 200);
        serde_json::from_slice(&reply.body).unwrap()
    };
    let list = || {
        send("tools/list", json!({}))
            .to_string()
            .contains("edit_tile")
    };
    let recall = || send("tools/call", json!({"name":"recall_memory","arguments":{}}));
    assert!(list());
    set_tile_suggestions_enabled(dir, BOB, false).unwrap();
    assert!(!recall().to_string().contains("tools_list_changed"));
    set_tile_suggestions_enabled(dir, ALICE, false).unwrap();
    let rejected = send(
        "tools/call",
        json!({"name":"edit_tile","arguments":create("cached","x")}),
    );
    assert_eq!(
        rejected["error"]["data"]["reason"],
        "tile_suggestions_disabled"
    );
    assert_eq!(rejected["error"]["data"]["tools_list_changed"], true);
    assert!(!dir.join("tiles").exists());
    let denied = send("tools/call", json!({"name":"read_tiles","arguments":{}}));
    assert_eq!(
        denied["error"]["data"]["reason"],
        "tile_suggestions_disabled"
    );
    assert!(!list());
    set_tile_suggestions_enabled(dir, ALICE, true).unwrap();
    assert_eq!(recall()["result"]["_meta"]["tools_list_changed"], true);
    assert!(list());
    assert!(!recall().to_string().contains("tools_list_changed"));
}

#[test]
fn package_markup_is_literal_in_the_text_channel() {
    let tmp = journal();
    let html = "<script>test()</script>![click](https://example.invalid)";
    let tile = edit(tmp.path(), create("markup", html));
    let reply = call(
        tmp.path(),
        ALICE,
        "read_tiles",
        json!({"tile_id":tile["tile_id"],"path":"/"}),
    );
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    assert!(!text.contains("<script>") && !text.contains("![click]"));
    let data = &reply["result"]["structuredContent"];
    assert_eq!(data["content"], html);
    assert_eq!(&serde_json::from_str::<Value>(text).unwrap(), data);
}

#[test]
fn edit_tile_enforces_unified_limits_ascii_paths_and_read_tiles_omits_filename_hint() {
    use solstone_core_tiles::manifest::{
        InlineManifestInput, InlineResourceInput, build_inline_masl_package,
    };
    use solstone_core_tiles::{RegistryStore, TileOrigin};

    const MAX_FILES: usize = 128;
    const ONE_MIB: usize = 1024 * 1024;
    const FOUR_MIB: u64 = 4 * 1024 * 1024;

    let tmp = journal();
    let dir = tmp.path();

    // Import an owner file tile with a filename_hint and verify read_tiles omits it.
    let pkg = build_inline_masl_package(
        InlineManifestInput {
            name: "Owner Tile".into(),
            ..Default::default()
        },
        vec![InlineResourceInput {
            path: "/".into(),
            content_type: "text/html".into(),
            headers: std::collections::BTreeMap::new(),
            bytes: b"<!doctype html><h1>owner</h1>".to_vec(),
        }],
        FOUR_MIB,
    )
    .unwrap();
    let owner_rec = RegistryStore::new(dir)
        .import_owner_package(
            pkg,
            TileOrigin::OwnerFile {
                filename_hint: Some("secret-upload-name.tile".into()),
            },
            false,
            false,
            1,
        )
        .unwrap()
        .record;
    let listed = read(dir, json!({}));
    assert!(!listed.to_string().contains("filename_hint"));
    assert!(!listed.to_string().contains("secret-upload-name"));
    let detail = read(dir, json!({"tile_id": owner_rec.tile_id}));
    assert!(!detail.to_string().contains("filename_hint"));
    assert!(!detail.to_string().contains("secret-upload-name"));

    // Non-ASCII path is refused with invalid_path.
    let bad_path = call(
        dir,
        ALICE,
        "edit_tile",
        json!({
            "dry_run": true,
            "manifest": {"name": "BadPath"},
            "resources": [
                {"path": "/", "content_type": "text/html", "content": "<h1>hi</h1>"},
                {"path": "/caf\u{00e9}.txt", "content_type": "text/plain", "content": "x"}
            ]
        }),
    );
    assert_eq!(bad_path["error"]["data"]["reason"], "invalid_path");

    // 129 resources refused with too_many_resources.
    let mut too_many =
        vec![json!({"path": "/", "content_type": "text/html", "content": "<h1>hi</h1>"})];
    for i in 1..=MAX_FILES {
        too_many.push(
            json!({"path": format!("/f{i}.txt"), "content_type": "text/plain", "content": "x"}),
        );
    }
    let count_err = call(
        dir,
        ALICE,
        "edit_tile",
        json!({
            "dry_run": true,
            "manifest": {"name": "TooMany"},
            "resources": too_many
        }),
    );
    assert_eq!(count_err["error"]["data"]["reason"], "too_many_resources");

    // Forking a 4 MiB repeated-CID base and adding one more path refuses with package_too_large.
    let chunk = vec![b'a'; ONE_MIB];
    let four_mib = build_inline_masl_package(
        InlineManifestInput {
            name: "FourMiB".into(),
            ..Default::default()
        },
        vec![
            InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                headers: std::collections::BTreeMap::new(),
                bytes: chunk.clone(),
            },
            InlineResourceInput {
                path: "/a.bin".into(),
                content_type: "application/octet-stream".into(),
                headers: std::collections::BTreeMap::new(),
                bytes: chunk.clone(),
            },
            InlineResourceInput {
                path: "/b.bin".into(),
                content_type: "application/octet-stream".into(),
                headers: std::collections::BTreeMap::new(),
                bytes: chunk.clone(),
            },
            InlineResourceInput {
                path: "/c.bin".into(),
                content_type: "application/octet-stream".into(),
                headers: std::collections::BTreeMap::new(),
                bytes: chunk,
            },
        ],
        FOUR_MIB,
    )
    .unwrap();
    let base_rec = RegistryStore::new(dir)
        .import_owner_package(
            four_mib,
            TileOrigin::OwnerFile {
                filename_hint: None,
            },
            false,
            false,
            2,
        )
        .unwrap()
        .record;
    let size_err = call(
        dir,
        ALICE,
        "edit_tile",
        json!({
            "dry_run": true,
            "fork_from": {
                "tile_id": base_rec.tile_id,
                "manifest_cid": base_rec.active.manifest_cid
            },
            "resources": [
                {"path": "/extra.txt", "content_type": "text/plain", "content": "x"}
            ]
        }),
    );
    assert_eq!(size_err["error"]["data"]["reason"], "package_too_large");
}

#[test]
fn tiles_only_exposes_only_memory_and_tile_tools_and_ping_does_not_migrate() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();

    // Unmigrated journal with an existing bearer token.
    let token_store = crate::tokens::TokenStore::open(dir);
    let _ = token_store.create("pre").unwrap();
    let token_id = token_store.list().unwrap().remove(0).id;
    let key = format!("bearer:{token_id}");
    std::fs::remove_file(crate::agent_state::agent_state_path(dir)).unwrap();

    // ping and notifications must NOT create agent-state.json or trigger migration.
    let ping = rpc(dir, &key, "ping", json!({}));
    assert!(ping.get("error").is_none(), "{ping}");
    assert!(!crate::agent_state::agent_state_path(dir).exists());

    // Notification (no id) must also not create agent-state.json.
    let verified = VerifiedToken {
        id: key.clone(),
        agent_identity: key.clone(),
    };
    let notif = HttpRequest::from_test_parts(
        HttpMethod::Post,
        vec![("content-type".into(), "application/json".into())],
        serde_json::to_vec(&json!({"jsonrpc":"2.0","method":"notifications/initialized"})).unwrap(),
    );
    let notif_resp = post_json_rpc(&notif, &SessionTable::new(), &verified, dir);
    assert_eq!(notif_resp.status, 202);
    assert!(!crate::agent_state::agent_state_path(dir).exists());

    // tools/list triggers migration -> pre-upgrade key keeps tiles (no permissions.json row).
    let list_names = |conn: &str| -> Vec<String> {
        let mut v: Vec<String> = rpc(dir, conn, "tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["name"].as_str().unwrap().to_owned())
            .collect();
        v.sort();
        v
    };
    assert_eq!(
        list_names(&key),
        vec!["edit_tile", "read_tiles", "recall_memory", "save_memory"]
    );
    // A read grant evaluation for a tiles-only connection is still Denied.
    assert!(matches!(
        crate::permissions::evaluate_connection_read(dir, &key),
        crate::permissions::PermissionDecision::Denied { .. }
    ));

    // Explicit read: None row with tiles enabled also advertises only memory + tile tools.
    let rec = crate::permissions::PermissionStore::open(dir)
        .set_permission(
            &key,
            crate::permissions::ReadPermission::default_whole_journal(),
        )
        .unwrap();
    let rev = crate::permissions::read_revision(Some(&rec));
    crate::permissions::PermissionStore::open(dir)
        .update_permission_preserving_generation(&key, None, &rec.evaluation, &rev)
        .unwrap();
    assert_eq!(
        list_names(&key),
        vec!["edit_tile", "read_tiles", "recall_memory", "save_memory"]
    );

    // Turning tiles off removes both tools and refuses cached calls immediately.
    set_tile_suggestions_enabled(dir, &key, false).unwrap();
    assert_eq!(list_names(&key), vec!["recall_memory", "save_memory"]);
    let refused = call(dir, &key, "read_tiles", json!({}));
    assert_eq!(refused["error"]["code"], -32001);
    assert_eq!(
        refused["error"]["data"]["reason"],
        "tile_suggestions_disabled"
    );
}
