// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;
use std::sync::Arc;

use crate::AppState;
use axum::Json;
use axum::extract::{Path as RoutePath, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::json;
use solstone_core_format::content::segment_items;

/// Owner-session reader. Every request resolves the same typed publication used by search.
pub(crate) async fn get(
    State(state): State<Arc<AppState>>,
    RoutePath((day, stream, key, id, part)): RoutePath<(String, String, String, String, String)>,
) -> Response {
    let root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsSegment,
        move || {
            read(&root, &day, &stream, &key, &id, &part)
                .unwrap_or_else(|| StatusCode::NOT_FOUND.into_response())
        },
    )
    .await
}

fn read(root: &Path, day: &str, stream: &str, key: &str, id: &str, part: &str) -> Option<Response> {
    if !segment_items::thinking_waits_for_attachments(stream)
        || !crate::day::valid_day(day)
        || solstone_core_format::segment::segment_key(key).as_deref() != Some(key)
        || !segment_items::valid_id(id)
    {
        return None;
    }
    let origin = format!("chronicle/{day}/{stream}/{key}");
    let segment = root.join(&origin);
    let file = segment_items::published_item(&segment, id)?;
    let name = file.file_name()?.to_str()?;
    let item = format!("{origin}/items/{id}");
    let rel = format!("{item}/{name}");
    if !segment_items::is_published_path(&file, &rel) {
        return None;
    }
    let has_regular = |name: &str| {
        file.parent()
            .and_then(|dir| std::fs::symlink_metadata(dir.join(name)).ok())
            .is_some_and(|meta| meta.is_file())
    };
    let visual = matches!(name, "image_transcript.md" | "screenshot_transcript.md");
    match part {
        "text" => {
            let bytes = segment_items::read_file(root, &rel, 32 * 1024 * 1024)?;
            let text = String::from_utf8(bytes).ok()?;
            Some(Json(json!({
                "text":text, "kind":solstone_core_format::content::kinds::agent_indexed_permission(None, &rel)?.as_str(),
                "preview":visual && has_regular("preview.jpg"),
                "original":segment_items::original_path(&segment, id).is_some()
            })).into_response())
        }
        "preview" if visual => {
            let bytes =
                segment_items::read_file(root, &format!("{item}/preview.jpg"), 16 * 1024 * 1024)?;
            Some(
                (
                    [
                        (header::CONTENT_TYPE, "image/jpeg"),
                        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                    ],
                    bytes,
                )
                    .into_response(),
            )
        }
        "original" => {
            let orig = segment_items::original_path(&segment, id)?;
            let orig_rel = orig
                .strip_prefix(&segment)
                .ok()?
                .to_str()?
                .replace('\\', "/");
            let bytes =
                segment_items::read_file(root, &format!("{origin}/{orig_rel}"), 64 * 1024 * 1024)?;
            Some(
                (
                    [
                        (header::CONTENT_TYPE, "application/octet-stream"),
                        (header::CONTENT_DISPOSITION, "attachment"),
                        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                    ],
                    bytes,
                )
                    .into_response(),
            )
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn owner_reads_typed_item_and_requested_original_until_parent_is_deleted() {
        let root = tempfile::tempdir().unwrap();
        let id = "a".repeat(64);
        let seg = root.path().join("chronicle/20261118/import.email/101600_0");
        let item = seg.join("items").join(&id);
        fs::create_dir_all(&item).unwrap();
        fs::write(seg.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        fs::write(item.join("document_transcript.md"), "a plan").unwrap();
        fs::write(item.join("original.bin"), b"%PDF-").unwrap();
        let response = |part| {
            read(
                root.path(),
                "20261118",
                "import.email",
                "101600_0",
                &id,
                part,
            )
        };
        assert!(response("text").is_some());
        assert_eq!(
            response("original").unwrap().headers()[header::CONTENT_DISPOSITION],
            "attachment"
        );
        assert!(response("preview").is_none());
        assert!(response("../original.bin").is_none());
        let staging = seg.with_file_name(".removing_101600_0");
        fs::create_dir(&staging).unwrap();
        assert!(response("original").is_none());
        fs::remove_dir(staging).unwrap();
        fs::write(seg.join("tombstone.json"), b"{}").unwrap();
        assert!(response("text").is_none());
        assert!(response("original").is_none());
    }

    #[test]
    fn a_post_picture_opens_and_no_other_stream_does() {
        let root = tempfile::tempdir().unwrap();
        let id = "c".repeat(64);
        let chat = "import.facebook_messenger.0123456789ab";
        for stream in [
            "import.facebook",
            chat,
            "import.linkedin",
            "import.linkedin_messages.0123456789ab",
        ] {
            let seg = root
                .path()
                .join("chronicle/20261118")
                .join(stream)
                .join("101600_300");
            let item = seg.join("items").join(&id);
            fs::create_dir_all(&item).unwrap();
            fs::write(seg.join("social_transcript.md"), "A post.").unwrap();
            fs::write(seg.join("conversation_transcript.jsonl"), "{}\n").unwrap();
            fs::write(item.join("image_transcript.md"), "a red kite").unwrap();
            fs::write(item.join("preview.jpg"), b"pixels").unwrap();
            for part in ["text", "preview"] {
                let opened = read(root.path(), "20261118", stream, "101600_300", &id, part);
                let opens = stream == "import.facebook" || stream == chat;
                assert_eq!(opened.is_some(), opens, "{stream} {part}");
            }
        }
        let escaped = "../20261118/import.facebook";
        assert!(read(root.path(), "20261118", escaped, "101600_300", &id, "text").is_none());
    }

    #[tokio::test]
    async fn owner_reads_raw_att_original_and_rejects_symlink() {
        use axum::body::to_bytes;

        let root = tempfile::tempdir().unwrap();
        let id = "b".repeat(64);
        let seg = root.path().join("chronicle/20261206/import.email/101600_0");
        let item = seg.join("items").join(&id);
        fs::create_dir_all(&item).unwrap();
        fs::write(seg.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        fs::write(item.join("document_transcript.md"), "# doc\n\nhello\n").unwrap();
        let raw_bytes = b"%PDF-1.7 raw original bytes";
        fs::write(seg.join(format!("att_{id}.pdf")), raw_bytes).unwrap();

        let text_resp = read(
            root.path(),
            "20261206",
            "import.email",
            "101600_0",
            &id,
            "text",
        )
        .unwrap();
        let text_body: serde_json::Value =
            serde_json::from_slice(&to_bytes(text_resp.into_body(), 64 * 1024).await.unwrap())
                .unwrap();
        assert_eq!(text_body["original"], true);
        assert_eq!(text_body["kind"], "documents");

        let orig_resp = read(
            root.path(),
            "20261206",
            "import.email",
            "101600_0",
            &id,
            "original",
        )
        .unwrap();
        assert_eq!(
            orig_resp.headers()[header::CONTENT_DISPOSITION],
            "attachment"
        );
        let orig_body = to_bytes(orig_resp.into_body(), 64 * 1024).await.unwrap();
        assert_eq!(orig_body.as_ref(), raw_bytes);

        #[cfg(unix)]
        {
            fs::remove_file(seg.join(format!("att_{id}.pdf"))).unwrap();
            let outside = root.path().join("outside.pdf");
            fs::write(&outside, b"secret").unwrap();
            std::os::unix::fs::symlink(&outside, seg.join(format!("att_{id}.pdf"))).unwrap();
            let sym_text = read(
                root.path(),
                "20261206",
                "import.email",
                "101600_0",
                &id,
                "text",
            )
            .unwrap();
            let sym_json: serde_json::Value =
                serde_json::from_slice(&to_bytes(sym_text.into_body(), 64 * 1024).await.unwrap())
                    .unwrap();
            assert_eq!(sym_json["original"], false);
            assert!(
                read(
                    root.path(),
                    "20261206",
                    "import.email",
                    "101600_0",
                    &id,
                    "original"
                )
                .is_none()
            );
        }
    }
}
