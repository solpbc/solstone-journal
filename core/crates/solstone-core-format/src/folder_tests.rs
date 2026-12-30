// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::content::screen_text::{produce_screen_text_chunks, screen_text_with_clock};
use crate::folder::*;

fn folder_meta(value: Value) -> Map<String, Value> {
    let Value::Object(map) = json!({ "folder": value }) else {
        unreachable!()
    };
    map
}

fn hash_name(bytes: &[u8]) -> String {
    format!("folder_{:x}.jsonl", Sha256::digest(bytes))
}

#[test]
fn valid_folder_meta_and_stream_source() {
    let meta = validate_folder_meta(&folder_meta(json!({
        "v": 1,
        "id": "downloads-a1b2c3d4",
        "name": "Downloads",
        "facet": "work",
        "kinds": ["notes", "documents", "screenshots"]
    })))
    .unwrap();
    assert_eq!(meta.id, "downloads-a1b2c3d4");
    assert_eq!(meta.name, "Downloads");
    assert_eq!(meta.facet.as_deref(), Some("work"));
    assert_eq!(meta.kinds, vec!["notes", "documents", "screenshots"]);

    let stream_src = folder_stream_source(&meta.id);
    assert!(stream_src.starts_with("folder_"));
    assert_eq!(stream_src.len(), 7 + 12);
    assert!(is_folder_source_name("folder"));
    assert!(is_folder_source_name(&stream_src));
    assert!(!is_folder_source_name("folder_nothex123456"));
    assert!(!is_folder_source_name("obsidian"));
    assert!(is_folder_stream_name(&format!("laptop_{stream_src}")));
    assert!(is_folder_stream_name(&format!(
        "laptop_{stream_src}_89abcdef"
    )));
    for other in ["laptop", "folder_notes", "laptop_folder_nothex123456"] {
        assert!(!is_folder_stream_name(other), "{other}");
    }
}

#[test]
fn rejects_bad_folder_meta() {
    for bad in [
        json!(null),
        json!({"v": 2, "id": "dl", "name": "Downloads"}),
        json!({"v": 1, "id": "../evil", "name": "Downloads"}),
        json!({"v": 1, "id": "Upper", "name": "Downloads"}),
        json!({"v": 1, "id": "dl", "name": "   "}),
        json!({"v": 1, "id": "dl", "name": "bad\nname"}),
        json!({"v": 1, "id": "dl", "name": "Downloads", "facet": "Work"}),
        json!({"v": 1, "id": "dl", "name": "Downloads", "kinds": ["video"]}),
    ] {
        assert!(
            validate_folder_meta(&folder_meta(bad.clone())).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn already_there_is_kept_when_it_is_an_answer_and_never_costs_the_line() {
    for (sent, kept) in [
        (Some(json!(true)), Some(true)),
        (Some(json!(false)), Some(false)),
        (Some(Value::Null), None),
        (Some(json!("yes")), None),
        (None, None),
    ] {
        let mut line = json!({
            "v": 1,
            "event": "added",
            "path": "old.zip",
            "at": "2026-11-27T14:02:15-07:00",
            "observed_at": "2026-11-27T14:02:18-07:00"
        });
        if let Some(sent) = &sent {
            line["already_there"] = sent.clone();
        }
        let payload = format!("{line}\n").into_bytes();
        let parsed =
            validate_folder_file(&hash_name(&payload), &payload, "20261127", "140000_300").unwrap();
        assert_eq!(parsed[0].already_there, kept, "{sent:?}");
    }
}

#[test]
fn golden_activity_lines_validate_and_render_deterministically() {
    let content_hash = format!("{:x}", Sha256::digest(b"hello pdf"));
    let lines = [
        json!({
            "v": 1,
            "event": "added",
            "path": "invoices/2026-11-statement.pdf",
            "previous_path": null,
            "at": "2026-11-27T14:02:15-07:00",
            "observed_at": "2026-11-27T14:02:18-07:00",
            "file_type": "pdf",
            "size": 184_320,
            "created_at": "2026-11-27T14:02:14-07:00",
            "modified_at": "2026-11-27T14:02:15-07:00",
            "content_hash": content_hash,
            "part": "c_01.pdf",
            "kind_hint": "documents",
            "platform": {
                "origin_url": "https://billing.example/statement.pdf?token=secret123456",
                "downloaded_by": "Firefox",
                "xattrs": {"user.xdg.origin.url": "https://billing.example/statement.pdf"}
            }
        }),
        json!({
            "v": 1,
            "event": "renamed",
            "path": "archive/installer.dmg",
            "previous_path": "installer.dmg",
            "at": "2026-11-27T14:04:01-07:00",
            "observed_at": "2026-11-27T14:04:02-07:00",
            "file_type": "dmg",
            "size": 52_428_800,
            "content_hash": null,
            "part": null,
            "kind_hint": null,
            "platform": null
        }),
        json!({
            "v": 1,
            "event": "removed",
            "path": "temp.tmp",
            "previous_path": null,
            "at": "2026-11-27T14:04:55-07:00",
            "observed_at": "2026-11-27T14:04:56-07:00"
        }),
    ];
    let mut payload = String::new();
    for line in &lines {
        payload.push_str(&serde_json::to_string(line).unwrap());
        payload.push('\n');
    }
    let name = hash_name(payload.as_bytes());
    let parsed = validate_folder_file(&name, payload.as_bytes(), "20261127", "140000_300").unwrap();
    assert_eq!(parsed.len(), 3);
    assert_eq!(parsed[0].event, FolderEventKind::Added);
    assert_eq!(
        parsed[0].origin_url(),
        Some("https://billing.example/statement.pdf?token=secret123456")
    );
    assert_eq!(parsed[1].event, FolderEventKind::Renamed);
    assert_eq!(parsed[2].event, FolderEventKind::Removed);

    let stored = StoredFolderActivity {
        v: 1,
        folder_id: "downloads-a1b2c3d4".into(),
        folder_name: "Downloads".into(),
        owner_facet: Some("work".into()),
        events: parsed
            .iter()
            .enumerate()
            .map(|(i, line)| StoredFolderEvent {
                key: format!("k{i}"),
                event: line.event,
                path: line.path.clone(),
                previous_path: line.previous_path.clone(),
                at: line.at.to_string(),
                at_ms: line.at_ms(),
                offset_ms: event_offset_ms("20261127", "140000_300", &line.at),
                observed_at_ms: Some(line.observed_at_ms()),
                already_there: line.already_there,
                file_type: line.file_type.clone(),
                size: line.size,
                modified_at_ms: line
                    .modified_at
                    .as_ref()
                    .map(|t| t.timestamp().as_millisecond()),
                created_at_ms: line
                    .created_at
                    .as_ref()
                    .map(|t| t.timestamp().as_millisecond()),
                platform: line.platform.clone(),
                content_hash: line.content_hash.clone(),
                origin_url: line.origin_url().map(str::to_owned),
                downloaded_by: line.downloaded_by().map(str::to_owned),
                source_app: line.source_app().map(str::to_owned),
                kind: line.kind_hint.clone(),
                landed_file: None,
            })
            .collect(),
    };
    let md = render_folder_activity_markdown(&stored);
    assert!(md.contains("## 02:15 · Folder: Downloads\n"), "{md}");
    assert!(md.contains("## 04:01 · Folder: Downloads\n"), "{md}");
    assert!(
        md.contains("added invoices\\/2026\\-11\\-statement\\.pdf"),
        "{md}"
    );
    assert!(
        md.contains("token\\=\\[REDACTED\\]"),
        "secrets redacted: {md}"
    );
    assert!(!md.contains("secret123456"), "secret leaked: {md}");
    assert!(
        md.contains("moved installer\\.dmg \\-&gt; archive\\/installer\\.dmg"),
        "{md}"
    );
    assert!(md.contains("removed temp\\.tmp"), "{md}");

    let clocked = screen_text_with_clock(&md, "140000_300");
    assert!(
        clocked.contains("## 14:02:15 · Folder: Downloads"),
        "{clocked}"
    );
    let chunks = produce_screen_text_chunks(&md);
    assert!(chunks.error.is_none());
    assert!(!chunks.chunks.is_empty());

    let combined =
        merge_folder_activity_with_screen_text(&stored, "## 00:00 · Screenshot\n- Hello OCR\n");
    assert!(combined.contains("## 02:15 · Folder: Downloads"));
    assert!(combined.contains("## 00:00 · Screenshot\n- Hello OCR"));
    assert_eq!(
        extract_non_folder_screen_text(&combined),
        "## 00:00 · Screenshot\n- Hello OCR"
    );
}

fn heading_of(folder_name: &str) -> String {
    let activity: StoredFolderActivity = serde_json::from_value(json!({
        "v": 1,
        "folder_id": "downloads-a1b2c3d4",
        "folder_name": folder_name,
        "events": [{
            "key": "k0",
            "event": "added",
            "path": "a.txt",
            "at": "2026-11-27T14:02:15Z",
            "at_ms": 1_795_788_135_000_i64,
            "offset_ms": 135_000,
            "already_there": false
        }]
    }))
    .unwrap();
    let text = render_folder_activity_markdown(&activity);
    assert_eq!(extract_folder_screen_text(&text), text);
    let heading = text.lines().next().unwrap();
    heading.split_once(" · Folder: ").unwrap().1.to_owned()
}

#[test]
fn a_folders_name_is_plain_words_in_its_heading() {
    let mut wrong = Vec::new();
    for (name, stored) in [
        (
            "[notes](https://x.example/)",
            "\\[notes\\]\\(https\\:\\/\\/x\\.example\\/\\)",
        ),
        ("<b>plans</b>", "&lt;b&gt;plans&lt;\\/b&gt;"),
        ("`plans` # *now*", "\\`plans\\` \\# \\*now\\*"),
    ] {
        let got = heading_of(name);
        if got != stored {
            wrong.push(format!("{name:?} is stored as {got:?}, not {stored:?}"));
        }
    }
    for name in [
        "plans\u{2028}- a second line",
        "plans\u{2029}- a second line",
    ] {
        let got = heading_of(name);
        if got.contains(['\u{2028}', '\u{2029}']) {
            wrong.push(format!("{name:?} is stored as {got:?}, on two lines"));
        }
    }
    let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let got = heading_of(secret);
    if got.contains("abcdefghijklmnop") {
        wrong.push(format!("a key is stored as {got:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_ordinary_folder_name_reads_as_the_owner_wrote_it() {
    for name in [
        "Downloads",
        "Tax papers (2026)",
        "Fish & Chips [old]",
        "Café à Montréal",
        "仕事のメモ",
        "a_b-c.d",
    ] {
        assert_eq!(
            crate::markdown::plain_text_from_literal(&heading_of(name)),
            name
        );
    }
}

#[test]
fn a_folders_part_and_recognized_text_come_apart_as_they_were_joined() {
    let folder =
        "## 02:15 · Folder: Downloads\n- Added a\n\n## 03:00 · Folder: Downloads\n- Removed a\n";
    // Recognized text opens with a notice that isn't a heading.
    let text = "text recognized from your screens.\n\n## 00:00 · code\n- Hello\n";
    let joined = join_folder_and_screen_text(folder, text);
    assert_eq!(extract_folder_screen_text(&joined), folder);
    assert_eq!(extract_non_folder_screen_text(&joined), text.trim());
    assert_eq!(
        join_folder_and_screen_text(
            &extract_folder_screen_text(&joined),
            &extract_non_folder_screen_text(&joined)
        ),
        joined
    );
    assert_eq!(join_folder_and_screen_text(folder, ""), folder);
    assert_eq!(join_folder_and_screen_text("", text), text);
    assert_eq!(extract_folder_screen_text(text), "");
    assert_eq!(extract_non_folder_screen_text(folder), "");
}

#[test]
fn rejects_out_of_window_and_invalid_paths() {
    let outside = json!({
        "v": 1,
        "event": "added",
        "path": "a.txt",
        "at": "2026-11-27T14:05:00-07:00",
        "observed_at": "2026-11-27T14:05:01-07:00"
    });
    let payload = format!("{outside}\n");
    let err = validate_folder_file(
        &hash_name(payload.as_bytes()),
        payload.as_bytes(),
        "20261127",
        "140000_300",
    )
    .unwrap_err();
    assert!(err.reason.contains("outside"), "{err}");

    let traversal = json!({
        "v": 1,
        "event": "added",
        "path": "../secret.txt",
        "at": "2026-11-27T14:01:00-07:00",
        "observed_at": "2026-11-27T14:01:01-07:00"
    });
    let payload = format!("{traversal}\n");
    assert!(
        validate_folder_file(
            &hash_name(payload.as_bytes()),
            payload.as_bytes(),
            "20261127",
            "140000_300",
        )
        .is_err()
    );
}
