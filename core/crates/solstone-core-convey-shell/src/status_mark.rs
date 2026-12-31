// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Value, json};

const SOURCE: &str = include_str!("../assets/static/websocket.js");

fn status_map() -> Vec<Value> {
    const START: &str = "const STATUS_MAP = [";
    let start = SOURCE.find(START).unwrap_or_else(|| {
        panic!("the production table could not be extracted: missing `const STATUS_MAP = [`")
    });
    let json_start = start + "const STATUS_MAP = ".len();
    let rest = &SOURCE[json_start..];
    let end = rest
        .match_indices('\n')
        .find_map(|(at, _)| {
            let after_newline = rest.get(at + 1..)?;
            let trimmed = after_newline.trim_start_matches(' ');
            trimmed.starts_with("];").then(|| {
                let spaces = after_newline.len() - trimmed.len();
                at + 1 + spaces
            })
        })
        .unwrap_or_else(|| {
            panic!("the production table could not be extracted: missing closing `];`")
        });
    let json = &rest[..=end];
    let parsed: Value = serde_json::from_str(json)
        .unwrap_or_else(|error| panic!("the production table could not be extracted: {error}"));
    match parsed {
        Value::Array(rows) => rows,
        other => panic!(
            "the production table could not be extracted: expected a JSON array, got {other}"
        ),
    }
}

#[test]
fn status_labels_follow_connection_and_unread_notices_only() {
    assert_eq!(
        status_map(),
        vec![
            json!({"ws": "connecting", "unviewed": "*", "label_message": "journal.window.shared.websocket.label.connecting"}),
            json!({"ws": "disconnected", "unviewed": "*", "label_message": "journal.window.shared.websocket.label.disconnected"}),
            json!({"ws": "connected", "unviewed": true, "label_message": "journal.window.shared.websocket.label.attention"}),
            json!({"ws": "connected", "unviewed": "*", "label_message": "journal.window.shared.websocket.message.live.updates.connected"}),
        ]
    );
}
