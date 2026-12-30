// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sense handler for raw email attachments landed at `chronicle/<day>/import.email/<seg>/att_<id>.<ext>`.
//!
//! Writes typed outputs under `items/<id>/` with crash-safe commit ordering, enqueues
//! published transcripts to the search indexer, and deletes the raw file only after its
//! settled outcome is durable when `keep_original` is false.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use serde_json::Value;
use solstone_core_format::content::segment_items::{
    self, AttachmentStateRecord, CALM_RETRY_DELAY_SECS, INPUT_FILE, ITEMS_DIR,
    MAX_VISION_REFUSAL_RETRIES, STATE_FILE,
};
use solstone_core_import::publish::{NativePublicationOperations, PublicationOperations};
use solstone_core_journal_io::{AtomicWriteOptions, LockOptions, atomic_replace, hold_lock};

use crate::attachment::{
    MAX_FILE_BYTES, PreparedAttachment, SenseAttachmentFailure, prepare_sense_installed,
};

/// Short segment-lock wait so contention defers cleanly (exit 69) rather than failing.
const SEGMENT_LOCK_TIMEOUT: Duration = Duration::from_millis(250);

/// Read and settle one raw email attachment using the host's installed readers.
/// Returns `Ok(true)` when settled (exit 0), `Ok(false)` when busy/deferred (exit 69),
/// and `Err(_)` on unexpected local I/O or invalid-path errors.
pub fn process_raw_email_attachment(journal: &Path, file: &Path) -> Result<bool, String> {
    process_raw_email_attachment_with(
        journal,
        file,
        Timestamp::now().as_second(),
        &|name, mime, bytes| prepare_sense_installed(journal, name, mime, bytes),
        &|root, transcript| {
            NativePublicationOperations
                .enqueue_path(root, transcript)
                .map(|_| ())
        },
    )
}

/// Reader callback invoked with `(filename, mime, raw_bytes)` for a raw email attachment.
pub type AttachmentReaderFn<'a> =
    dyn Fn(&str, &str, &[u8]) -> Result<PreparedAttachment, SenseAttachmentFailure> + 'a;

/// Testable entry point with injectable clock, attachment reader, and indexer enqueue hook.
pub fn process_raw_email_attachment_with(
    journal: &Path,
    file: &Path,
    now_secs: i64,
    reader: &AttachmentReaderFn<'_>,
    enqueue: &dyn Fn(&Path, &Path) -> Result<(), String>,
) -> Result<bool, String> {
    let file_name = file
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "invalid attachment filename".to_owned())?;
    let (id, _) = segment_items::parse_raw_attachment_name(file_name)
        .ok_or_else(|| format!("not a reserved raw attachment filename: {file_name}"))?;
    let segment = file
        .parent()
        .ok_or_else(|| "attachment path has no parent segment".to_owned())?;
    if segment
        .parent()
        .and_then(Path::file_name)
        .and_then(|stream| stream.to_str())
        .is_none_or(|stream| !segment_items::attachment_stream(stream))
    {
        return Err("attachment is outside an attachment stream".to_owned());
    }
    if !segment_items::live_parent(segment) {
        return Ok(true);
    }

    match fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Err("raw attachment is not a regular file".to_owned()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            if segment_items::is_settled(segment, id) {
                let Some(_guard) = try_segment_lock(segment) else {
                    return Ok(false);
                };
                if segment_items::live_parent(segment) {
                    cleanup_input_file(segment, id)?;
                }
                return Ok(true);
            }
            if !segment_items::has_input_file(segment, id) {
                // Removed by mailbox deletion before handler started.
                return Ok(true);
            }
            return Err(format!(
                "raw attachment missing before settlement: {}",
                file.display()
            ));
        }
        Err(err) => return Err(format!("stat raw attachment failed: {err}")),
    }

    // Crash-recovery fast path: output is already durable, so perform zero reader calls
    // and leave published transcript/preview/state files byte-identical.
    if segment_items::is_settled(segment, id) {
        let Some(_guard) = try_segment_lock(segment) else {
            return Ok(false);
        };
        if !segment_items::live_parent(segment) {
            return Ok(true);
        }
        return finish_settled_cleanup(journal, segment, file, id, enqueue);
    }

    let (name, mime, keep_original) = resolve_input_metadata(segment, id, file_name);

    let meta = match fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() => meta,
        Ok(_) => return Err("raw attachment is not a regular file".to_owned()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Ok(
                !segment_items::live_parent(segment) || !segment_items::has_input_file(segment, id)
            );
        }
        Err(err) => return Err(format!("stat raw attachment failed: {err}")),
    };

    // Guard RAM before reading raw bytes into memory.
    let outcome = if meta.len() > MAX_FILE_BYTES as u64 {
        Err(SenseAttachmentFailure::OverBudget)
    } else {
        // Read bytes and run reader WITHOUT holding the segment lock so mailbox deletion
        // and sibling attachment landings never stall behind OCR or vision requests.
        let bytes = match read_regular_file_bytes(file) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                return if !segment_items::live_parent(segment)
                    || !segment_items::has_input_file(segment, id)
                {
                    Ok(true)
                } else {
                    Err(format!(
                        "raw attachment missing during read: {}",
                        file.display()
                    ))
                };
            }
            Err(err) => return Err(err),
        };
        reader(&name, &mime, &bytes)
    };

    let Some(_guard) = try_segment_lock(segment) else {
        return Ok(false);
    };
    // Discard result if segment or raw file was deleted/tombstoned while reading.
    if !segment_items::live_parent(segment) {
        return Ok(true);
    }
    match fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Err("raw attachment is not a regular file".to_owned()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            if segment_items::is_settled(segment, id) {
                cleanup_input_file(segment, id)?;
                return Ok(true);
            }
            if !segment_items::has_input_file(segment, id) {
                return Ok(true);
            }
            return Err(format!(
                "raw attachment vanished before commit: {}",
                file.display()
            ));
        }
        Err(err) => return Err(format!("re-stat raw attachment failed: {err}")),
    }

    // Re-check after lock acquisition in case another worker settled concurrently.
    if segment_items::is_settled(segment, id) {
        return finish_settled_cleanup(journal, segment, file, id, enqueue);
    }

    let prior = segment_items::read_state(segment, id);
    let prior_vision_refusals = prior.as_ref().and_then(|s| s.vision_refusals);
    let prior_backoff = prior.as_ref().and_then(|s| s.backoff_step).unwrap_or(0);

    match outcome {
        Ok(prepared) => {
            let item_dir = ensure_item_dir(segment, id)?;
            let transcript_name = transcript_file_for_kind(prepared.kind)?;
            // 1. Stage preview first (invisible until transcript exists).
            if let Some(jpeg) = &prepared.preview_jpeg {
                atomic_replace(
                    item_dir.join("preview.jpg"),
                    jpeg,
                    AtomicWriteOptions::default(),
                )
                .map_err(|e| format!("write preview.jpg failed: {e}"))?;
            }
            // 2. Write state.json with exact partial/kind/keep_original (readers ignore
            //    state == "ready" until the transcript commit file exists).
            let state = AttachmentStateRecord {
                state: "ready".to_owned(),
                settled: true,
                kind: Some(prepared.kind.to_owned()),
                partial: Some(prepared.partial),
                keep_original: Some(keep_original),
                ..Default::default()
            };
            write_state_record(&item_dir, &state)?;
            // 3. Commit point: write pure sender-free transcript markdown + sync item dir.
            let title: String = name
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect();
            let transcript_path = item_dir.join(transcript_name);
            atomic_replace(
                &transcript_path,
                format!("# {title}\n\n{}\n", prepared.text).as_bytes(),
                AtomicWriteOptions::default(),
            )
            .map_err(|e| format!("write {transcript_name} failed: {e}"))?;
            sync_directory(&item_dir)?;
            // 4. Enqueue transcript to search indexer todo (idempotent).
            enqueue(journal, &transcript_path)?;
            // 5. Remove raw file if keep_original is off + sync segment dir.
            if !keep_original {
                unlink_ignore_not_found(file)?;
                sync_directory(segment)?;
            }
            // 6. Remove transient input.json last + sync item dir.
            cleanup_input_file(segment, id)?;
            Ok(true)
        }
        Err(
            err @ (SenseAttachmentFailure::Encrypted
            | SenseAttachmentFailure::Unsupported
            | SenseAttachmentFailure::OverBudget
            | SenseAttachmentFailure::Unreadable
            | SenseAttachmentFailure::EmptyVision),
        ) => {
            let (state_name, reason) = match err {
                SenseAttachmentFailure::Encrypted => ("encrypted", None),
                SenseAttachmentFailure::Unsupported => ("unsupported", None),
                SenseAttachmentFailure::OverBudget => ("over_limit", None),
                SenseAttachmentFailure::Unreadable | SenseAttachmentFailure::EmptyVision => {
                    ("failed", Some("unreadable".to_owned()))
                }
                _ => unreachable!(),
            };
            settle_refusal(segment, file, id, state_name, reason, keep_original)?;
            Ok(true)
        }
        Err(SenseAttachmentFailure::Blocked { thinking_off }) => {
            let item_dir = ensure_item_dir(segment, id)?;
            let state = AttachmentStateRecord {
                state: "pending".to_owned(),
                settled: false,
                wait: Some("blocked".to_owned()),
                vision_refusals: prior_vision_refusals,
                retry_after: Some(now_secs.saturating_add(CALM_RETRY_DELAY_SECS)),
                thinking_off: Some(thinking_off),
                ..Default::default()
            };
            write_state_record(&item_dir, &state)?;
            sync_directory(&item_dir)?;
            Ok(false)
        }
        Err(SenseAttachmentFailure::ReaderUnavailable { pdf_worker_missing }) => {
            let item_dir = ensure_item_dir(segment, id)?;
            let state = AttachmentStateRecord {
                state: "pending".to_owned(),
                settled: false,
                wait: Some("reader".to_owned()),
                vision_refusals: prior_vision_refusals,
                retry_after: Some(now_secs.saturating_add(CALM_RETRY_DELAY_SECS)),
                pdf_worker_missing: Some(pdf_worker_missing),
                ..Default::default()
            };
            write_state_record(&item_dir, &state)?;
            sync_directory(&item_dir)?;
            Ok(false)
        }
        Err(SenseAttachmentFailure::Unavailable) => {
            let item_dir = ensure_item_dir(segment, id)?;
            let delay = 60i64.saturating_mul(1i64 << prior_backoff.min(6));
            let next_step = prior_backoff.saturating_add(1);
            let state = AttachmentStateRecord {
                state: "pending".to_owned(),
                settled: false,
                wait: Some("transient".to_owned()),
                backoff_step: Some(next_step),
                vision_refusals: prior_vision_refusals,
                retry_after: Some(now_secs.saturating_add(delay)),
                ..Default::default()
            };
            write_state_record(&item_dir, &state)?;
            sync_directory(&item_dir)?;
            Ok(false)
        }
        Err(SenseAttachmentFailure::VisionRefused) => {
            let attempt = prior_vision_refusals.unwrap_or(0).saturating_add(1);
            if attempt > MAX_VISION_REFUSAL_RETRIES {
                settle_refusal(
                    segment,
                    file,
                    id,
                    "failed",
                    Some("vision_refused".to_owned()),
                    keep_original,
                )?;
                return Ok(true);
            }
            // Attempts 1..=6 back off 1m, 2m, 4m, 8m, 16m, 32m (63m span); attempt 7 settles.
            let delay = 60i64.saturating_mul(1i64 << (attempt - 1).min(5));
            let item_dir = ensure_item_dir(segment, id)?;
            let state = AttachmentStateRecord {
                state: "pending".to_owned(),
                settled: false,
                wait: Some("transient".to_owned()),
                backoff_step: prior.as_ref().and_then(|s| s.backoff_step),
                vision_refusals: Some(attempt),
                retry_after: Some(now_secs.saturating_add(delay)),
                ..Default::default()
            };
            write_state_record(&item_dir, &state)?;
            sync_directory(&item_dir)?;
            Ok(false)
        }
    }
}

fn settle_refusal(
    segment: &Path,
    file: &Path,
    id: &str,
    state_name: &str,
    reason: Option<String>,
    keep_original: bool,
) -> Result<(), String> {
    let item_dir = ensure_item_dir(segment, id)?;
    let state = AttachmentStateRecord {
        state: state_name.to_owned(),
        settled: true,
        reason,
        keep_original: Some(keep_original),
        ..Default::default()
    };
    write_state_record(&item_dir, &state)?;
    sync_directory(&item_dir)?;
    if !keep_original {
        unlink_ignore_not_found(file)?;
        sync_directory(segment)?;
    }
    cleanup_input_file(segment, id)?;
    Ok(())
}

fn finish_settled_cleanup(
    journal: &Path,
    segment: &Path,
    file: &Path,
    id: &str,
    enqueue: &dyn Fn(&Path, &Path) -> Result<(), String>,
) -> Result<bool, String> {
    if let Some(transcript) = segment_items::published_item(segment, id) {
        enqueue(journal, &transcript)?;
    }
    if !segment_items::keep_original(segment, id) {
        unlink_ignore_not_found(file)?;
        sync_directory(segment)?;
    }
    cleanup_input_file(segment, id)?;
    Ok(true)
}

fn resolve_input_metadata(segment: &Path, id: &str, fallback_name: &str) -> (String, String, bool) {
    if let Some(input) = segment_items::read_input(segment, id) {
        return (input.name, input.mime, input.keep_original);
    }
    // A post's picture is only ever kept as a reduced copy.
    if let Some(picture) = segment_items::read_pictures(segment)
        .into_iter()
        .find(|picture| picture.attachment_id == id)
    {
        return (picture.name, picture.mime, false);
    }
    if let Some((name, mime)) = find_metadata_in_transcript(segment, id) {
        // Fail safe to keeping an email's original when input.json is absent. A
        // chat's picture is only ever kept as a reduced copy.
        let chat = segment
            .parent()
            .and_then(Path::file_name)
            .and_then(|stream| stream.to_str())
            .is_some_and(segment_items::picture_chat_stream);
        return (name, mime, !chat);
    }
    (
        fallback_name.to_owned(),
        "application/octet-stream".to_owned(),
        true,
    )
}

fn find_metadata_in_transcript(segment: &Path, id: &str) -> Option<(String, String)> {
    let raw = fs::read_to_string(segment.join("conversation_transcript.jsonl")).ok()?;
    let index = segment_items::read_phase1_index(segment);
    for line in raw.lines().skip(1) {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let sent_key = row
            .pointer("/email/key")
            .and_then(Value::as_str)
            .unwrap_or_default();
        for (is_reply, arr) in [
            (false, row.get("attachments")),
            (true, row.pointer("/reply_to/attachments")),
        ] {
            let Some(items) = arr.and_then(Value::as_array) else {
                continue;
            };
            for (raw_idx, item) in items.iter().enumerate() {
                let fallback = (!sent_key.is_empty())
                    .then(|| {
                        index.get(&segment_items::phase1_index_key(
                            sent_key, is_reply, raw_idx,
                        ))
                    })
                    .flatten()
                    .map(String::as_str);
                if segment_items::attachment_id_from_row(item, fallback) == Some(id) {
                    let name = item
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    let mime = item
                        .get("mime")
                        .and_then(Value::as_str)
                        .unwrap_or("application/octet-stream")
                        .to_owned();
                    return Some((name, mime));
                }
            }
        }
    }
    None
}

fn transcript_file_for_kind(kind: &str) -> Result<&'static str, String> {
    match kind {
        "documents" => Ok("document_transcript.md"),
        "notes" => Ok("note_transcript.md"),
        "photos" => Ok("image_transcript.md"),
        "screenshots" => Ok("screenshot_transcript.md"),
        other => Err(format!("unknown attachment kind: {other}")),
    }
}

fn try_segment_lock(segment: &Path) -> Option<solstone_core_journal_io::FileLock> {
    hold_lock(
        segment,
        LockOptions {
            timeout: SEGMENT_LOCK_TIMEOUT,
            ..Default::default()
        },
    )
    .ok()
}

fn ensure_item_dir(segment: &Path, id: &str) -> Result<PathBuf, String> {
    let items = segment.join(ITEMS_DIR);
    match fs::symlink_metadata(&items) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err("items path is not a regular directory".to_owned()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&items).map_err(|e| format!("create items dir failed: {e}"))?;
        }
        Err(err) => return Err(format!("stat items dir failed: {err}")),
    }
    let dir = items.join(id);
    match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err("item path is not a regular directory".to_owned()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&dir).map_err(|e| format!("create item dir failed: {e}"))?;
        }
        Err(err) => return Err(format!("stat item dir failed: {err}")),
    }
    Ok(dir)
}

fn write_state_record(item_dir: &Path, state: &AttachmentStateRecord) -> Result<(), String> {
    let bytes = serde_json::to_vec(state).map_err(|e| format!("serialize state.json: {e}"))?;
    atomic_replace(
        item_dir.join(STATE_FILE),
        &bytes,
        AtomicWriteOptions::default(),
    )
    .map_err(|e| format!("write state.json failed: {e}"))
}

fn cleanup_input_file(segment: &Path, id: &str) -> Result<(), String> {
    let item_dir = segment.join(ITEMS_DIR).join(id);
    let input = item_dir.join(INPUT_FILE);
    if unlink_ignore_not_found(&input)? && fs::symlink_metadata(&item_dir).is_ok_and(|m| m.is_dir())
    {
        sync_directory(&item_dir)?;
    }
    Ok(())
}

fn unlink_ignore_not_found(path: &Path) -> Result<bool, String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(format!("remove {} failed: {err}", path.display())),
    }
}

fn read_regular_file_bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    use std::io::Read;
    let file = match crate::nofollow_open::open_attachment_file(path) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("open raw attachment failed: {err}")),
    };
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("read raw attachment failed: {e}"))?;
    Ok(Some(bytes))
}

fn sync_directory(dir: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        solstone_core_journal_io::entry::sync_root(dir).map_err(|e| e.to_string())
    }
    #[cfg(not(unix))]
    {
        if fs::symlink_metadata(dir)
            .map_err(|e| e.to_string())?
            .is_dir()
        {
            Ok(())
        } else {
            Err("expected attachment directory".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use solstone_core_format::content::segment_items::{AttachmentInput, pending_raw_attachments};

    fn mk_email_segment(root: &Path) -> PathBuf {
        let seg = root.join("chronicle/20261206/import.email/101600_0");
        fs::create_dir_all(&seg).unwrap();
        fs::write(seg.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        seg
    }

    fn stage_raw(
        seg: &Path,
        id: &str,
        ext: &str,
        name: &str,
        mime: &str,
        keep_original: bool,
        bytes: &[u8],
    ) -> PathBuf {
        let dir = seg.join(ITEMS_DIR).join(id);
        fs::create_dir_all(&dir).unwrap();
        let input = AttachmentInput {
            name: name.into(),
            mime: mime.into(),
            keep_original,
        };
        fs::write(dir.join(INPUT_FILE), serde_json::to_vec(&input).unwrap()).unwrap();
        let raw = seg.join(format!("att_{id}.{ext}"));
        fs::write(&raw, bytes).unwrap();
        raw
    }

    #[test]
    fn a_post_picture_keeps_no_original_even_when_its_input_is_lost() {
        let tmp = tempfile::tempdir().unwrap();
        let seg = tmp
            .path()
            .join("chronicle/20261206/import.facebook/101600_300");
        fs::create_dir_all(&seg).unwrap();
        fs::write(seg.join("social_transcript.md"), "A post.").unwrap();
        let ids = ["1c".repeat(32), "2c".repeat(32)];
        let listed: Vec<_> = ids
            .iter()
            .map(|id| {
                serde_json::json!({"attachment_id": id, "name": "Ada Example · post",
                    "mime": "image/jpeg", "sender": "Ada Example", "post": 0})
            })
            .collect();
        fs::write(
            seg.join("pictures.json"),
            serde_json::json!({"pictures": listed}).to_string(),
        )
        .unwrap();
        for (n, id) in ids.iter().enumerate() {
            let raw = stage_raw(
                &seg,
                id,
                "jpg",
                "Ada Example · post",
                "image/jpeg",
                false,
                b"raw",
            );
            if n == 1 {
                fs::remove_file(seg.join(ITEMS_DIR).join(id).join(INPUT_FILE)).unwrap();
            }
            let settled = process_raw_email_attachment_with(
                tmp.path(),
                &raw,
                1_700_000_000,
                &|name, mime, _| {
                    assert_eq!((name, mime), ("Ada Example · post", "image/jpeg"));
                    Ok(PreparedAttachment {
                        kind: "photos",
                        text: "A red kite.".into(),
                        preview_jpeg: Some(vec![0xff, 0xd8]),
                        partial: false,
                        thoughts: 1,
                    })
                },
                &|_, _| Ok(()),
            )
            .unwrap();
            assert!(settled);
            assert!(!raw.exists(), "the picture is kept only as a reduced copy");
            let item = seg.join(ITEMS_DIR).join(id);
            assert!(item.join("preview.jpg").is_file());
            assert!(item.join("image_transcript.md").is_file());
            assert!(segment_items::original_path(&seg, id).is_none());
        }
    }

    #[test]
    fn a_chat_picture_keeps_no_original_even_when_its_input_is_lost() {
        let tmp = tempfile::tempdir().unwrap();
        let seg = tmp
            .path()
            .join("chronicle/20261206/import.facebook_messenger.0123456789ab/101600_300");
        fs::create_dir_all(&seg).unwrap();
        let id = "3c".repeat(32);
        let row = serde_json::json!({"speaker": "Sam", "is_owner": false, "text": "look",
            "attachments": [{"attachment_id": id, "name": "Sam · 10:16",
                "mime": "image/jpeg", "sender": "Sam"}]});
        fs::write(
            seg.join("conversation_transcript.jsonl"),
            format!("{{}}\n{row}\n"),
        )
        .unwrap();
        let raw = stage_raw(&seg, &id, "jpg", "Sam · 10:16", "image/jpeg", false, b"raw");
        fs::remove_file(seg.join(ITEMS_DIR).join(&id).join(INPUT_FILE)).unwrap();
        let settled = process_raw_email_attachment_with(
            tmp.path(),
            &raw,
            1_700_000_000,
            &|name, mime, _| {
                assert_eq!((name, mime), ("Sam · 10:16", "image/jpeg"));
                Ok(PreparedAttachment {
                    kind: "photos",
                    text: "A red kite.".into(),
                    preview_jpeg: Some(vec![0xff, 0xd8]),
                    partial: false,
                    thoughts: 1,
                })
            },
            &|_, _| Ok(()),
        )
        .unwrap();
        assert!(settled);
        assert!(!raw.exists(), "the picture is kept only as a reduced copy");
        assert!(segment_items::original_path(&seg, &id).is_none());
        assert!(seg.join(ITEMS_DIR).join(&id).join("preview.jpg").is_file());
    }

    #[test]
    fn email_attachment_success_all_four_kinds_enqueues_and_handles_originals() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let seg = mk_email_segment(root);

        for (idx, (kind, ext, mime, file, preview, keep)) in [
            (
                "documents",
                "pdf",
                "application/pdf",
                "document_transcript.md",
                None,
                false,
            ),
            (
                "notes",
                "txt",
                "text/plain",
                "note_transcript.md",
                None,
                false,
            ),
            (
                "photos",
                "jpg",
                "image/jpeg",
                "image_transcript.md",
                Some(vec![0xff, 0xd8, 0xff]),
                false,
            ),
            (
                "screenshots",
                "png",
                "image/png",
                "screenshot_transcript.md",
                Some(vec![0xff, 0xd8, 0x01]),
                true,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("{:02x}", idx + 1).repeat(32);
            let payload = format!("raw-{kind}").into_bytes();
            let raw = stage_raw(
                &seg,
                &id,
                ext,
                &format!("sample.{ext}"),
                mime,
                keep,
                &payload,
            );
            let enqueued = RefCell::new(Vec::<PathBuf>::new());
            let settled = process_raw_email_attachment_with(
                root,
                &raw,
                1_700_000_000,
                &|name, got_mime, got_bytes| {
                    assert_eq!(got_mime, mime);
                    assert_eq!(got_bytes, payload.as_slice());
                    Ok(PreparedAttachment {
                        kind,
                        text: format!("extracted {name}"),
                        preview_jpeg: preview.clone(),
                        partial: kind == "documents",
                        thoughts: usize::from(kind == "photos"),
                    })
                },
                &|_, path| {
                    enqueued.borrow_mut().push(path.to_path_buf());
                    Ok(())
                },
            )
            .unwrap();
            assert!(settled);

            let item_dir = seg.join(ITEMS_DIR).join(&id);
            let transcript = item_dir.join(file);
            assert!(transcript.is_file());
            let body = fs::read_to_string(&transcript).unwrap();
            assert_eq!(body, format!("# sample.{ext}\n\nextracted sample.{ext}\n"));
            assert!(
                !body.contains('@'),
                "disk transcript must remain pure and sender-free"
            );
            assert_eq!(*enqueued.borrow(), vec![transcript]);

            if let Some(prev) = preview {
                assert_eq!(fs::read(item_dir.join("preview.jpg")).unwrap(), prev);
            } else {
                assert!(!item_dir.join("preview.jpg").exists());
            }

            let st = segment_items::read_state(&seg, &id).unwrap();
            assert_eq!(st.state, "ready");
            assert!(st.settled);
            assert_eq!(st.kind.as_deref(), Some(kind));
            assert_eq!(st.partial, Some(kind == "documents"));
            assert_eq!(st.keep_original, Some(keep));

            assert!(!item_dir.join(INPUT_FILE).exists());
            if keep {
                assert_eq!(fs::read(&raw).unwrap(), payload);
                assert_eq!(segment_items::original_path(&seg, &id), Some(raw.clone()));
            } else {
                assert!(!raw.exists());
            }
        }
    }

    #[test]
    fn email_attachment_settled_refusals_unlink_when_not_kept_and_skip_reentry() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let seg = mk_email_segment(root);

        for (idx, (failure, expected_state)) in [
            (SenseAttachmentFailure::Encrypted, "encrypted"),
            (SenseAttachmentFailure::Unsupported, "unsupported"),
            (SenseAttachmentFailure::OverBudget, "over_limit"),
            (SenseAttachmentFailure::Unreadable, "failed"),
            (SenseAttachmentFailure::EmptyVision, "failed"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("1{:x}", idx).repeat(32);
            let raw = stage_raw(&seg, &id, "pdf", "doc.pdf", "application/pdf", false, b"x");
            let calls = AtomicUsize::new(0);
            let settled = process_raw_email_attachment_with(
                root,
                &raw,
                1_000,
                &|_, _, _| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Err(failure)
                },
                &|_, _| Ok(()),
            )
            .unwrap();
            assert!(settled);
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert!(!raw.exists());
            assert!(!seg.join(ITEMS_DIR).join(&id).join(INPUT_FILE).exists());
            let st = segment_items::read_state(&seg, &id).unwrap();
            assert_eq!(st.state, expected_state);
            assert!(st.settled);

            // Re-entry makes 0 reader calls even if raw reappeared before unlink completed.
            fs::write(&raw, b"x").unwrap();
            let again = process_raw_email_attachment_with(
                root,
                &raw,
                2_000,
                &|_, _, _| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    panic!("reader must not run on already-settled attachment");
                },
                &|_, _| Ok(()),
            )
            .unwrap();
            assert!(again);
            assert!(!raw.exists());
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn email_attachment_unavailable_and_vision_refused_backoff_preserve_counts_and_settle_on_seventh()
     {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let seg = mk_email_segment(root);

        // Unlimited transient backoff: 1m, 2m, 4m, 8m, 16m, 32m, 64m, 64m.
        let id_u = "a0".repeat(32);
        let raw_u = stage_raw(&seg, &id_u, "pdf", "t.pdf", "application/pdf", false, b"x");
        let expected_delays = [60, 120, 240, 480, 960, 1920, 3840, 3840];
        for (i, delay) in expected_delays.into_iter().enumerate() {
            let now = 10_000 + (i as i64) * 10;
            let ok = process_raw_email_attachment_with(
                root,
                &raw_u,
                now,
                &|_, _, _| Err(SenseAttachmentFailure::Unavailable),
                &|_, _| Ok(()),
            )
            .unwrap();
            assert!(!ok, "transient error must defer (exit 69)");
            assert!(raw_u.is_file(), "raw must stay on transient error");
            let st = segment_items::read_state(&seg, &id_u).unwrap();
            assert_eq!(st.state, "pending");
            assert!(!st.settled);
            assert_eq!(st.wait.as_deref(), Some("transient"));
            assert_eq!(st.backoff_step, Some((i + 1) as u32));
            assert_eq!(st.retry_after, Some(now + delay));
            let pend = pending_raw_attachments(&seg);
            if i + 1 < 3 {
                assert_eq!(pend.unread.len(), 1);
                assert!(pend.waiting.is_empty());
            } else {
                assert!(pend.unread.is_empty());
                assert_eq!(pend.waiting.len(), 1);
            }
        }
        // Recovers once available.
        let recovered = process_raw_email_attachment_with(
            root,
            &raw_u,
            20_000,
            &|_, _, _| {
                Ok(PreparedAttachment {
                    kind: "documents",
                    text: "back online".into(),
                    preview_jpeg: None,
                    partial: false,
                    thoughts: 0,
                })
            },
            &|_, _| Ok(()),
        )
        .unwrap();
        assert!(recovered);
        assert!(!raw_u.exists());

        // VisionRefused: exact 6 sleeps (1m, 2m, 4m, 8m, 16m, 32m), preserved across
        // interleaved Unavailable / Blocked / ReaderUnavailable, settles "failed" on attempt 7.
        let id_v = "b0".repeat(32);
        let raw_v = stage_raw(&seg, &id_v, "jpg", "p.jpg", "image/jpeg", false, b"jpg");
        let vision_delays = [60, 120, 240, 480, 960, 1920];
        for (idx, delay) in vision_delays.into_iter().enumerate() {
            let attempt = (idx + 1) as u32;
            let now = 50_000 + (idx as i64) * 100;
            let ok = process_raw_email_attachment_with(
                root,
                &raw_v,
                now,
                &|_, _, _| Err(SenseAttachmentFailure::VisionRefused),
                &|_, _| Ok(()),
            )
            .unwrap();
            assert!(!ok, "vision refusal attempt {attempt} must defer");
            assert!(raw_v.is_file());
            let st = segment_items::read_state(&seg, &id_v).unwrap();
            assert_eq!(st.vision_refusals, Some(attempt));
            assert_eq!(st.retry_after, Some(now + delay));
            assert!(!st.settled);

            if attempt == 2 {
                // Interleave Unavailable, Blocked, and ReaderUnavailable: vision_refusals stays 2.
                for (err, expected_wait, expected_delay) in [
                    (SenseAttachmentFailure::Unavailable, "transient", 60),
                    (
                        SenseAttachmentFailure::Blocked { thinking_off: true },
                        "blocked",
                        CALM_RETRY_DELAY_SECS,
                    ),
                    (
                        SenseAttachmentFailure::ReaderUnavailable {
                            pdf_worker_missing: true,
                        },
                        "reader",
                        CALM_RETRY_DELAY_SECS,
                    ),
                ] {
                    let ok_i = process_raw_email_attachment_with(
                        root,
                        &raw_v,
                        now + 10,
                        &|_, _, _| Err(err),
                        &|_, _| Ok(()),
                    )
                    .unwrap();
                    assert!(!ok_i);
                    let st_i = segment_items::read_state(&seg, &id_v).unwrap();
                    assert_eq!(st_i.wait.as_deref(), Some(expected_wait));
                    assert_eq!(st_i.retry_after, Some(now + 10 + expected_delay));
                    assert_eq!(st_i.vision_refusals, Some(2));
                }
            }
        }
        assert_eq!(MAX_VISION_REFUSAL_RETRIES, 6);
        // Attempt 7 settles permanently as "failed" (reason: "vision_refused") and unlinks raw.
        let final_ok = process_raw_email_attachment_with(
            root,
            &raw_v,
            90_000,
            &|_, _, _| Err(SenseAttachmentFailure::VisionRefused),
            &|_, _| Ok(()),
        )
        .unwrap();
        assert!(final_ok);
        assert!(!raw_v.exists());
        let st_final = segment_items::read_state(&seg, &id_v).unwrap();
        assert_eq!(st_final.state, "failed");
        assert_eq!(st_final.reason.as_deref(), Some("vision_refused"));
        assert!(st_final.settled);
    }

    #[test]
    fn email_attachment_crash_recovery_concurrent_deletion_lock_contention_and_symlink() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let seg = mk_email_segment(root);

        // 1. Crash twin WITH state.json (transcript written, raw not yet unlinked).
        let id_c1 = "c1".repeat(32);
        let raw_c1 = stage_raw(&seg, &id_c1, "pdf", "a.pdf", "application/pdf", false, b"a");
        let t_c1 = seg
            .join(ITEMS_DIR)
            .join(&id_c1)
            .join("document_transcript.md");
        fs::write(&t_c1, "# a.pdf\n\nexact bytes\n").unwrap();
        write_state_record(
            &seg.join(ITEMS_DIR).join(&id_c1),
            &AttachmentStateRecord {
                state: "ready".into(),
                settled: true,
                kind: Some("documents".into()),
                partial: Some(false),
                keep_original: Some(false),
                ..Default::default()
            },
        )
        .unwrap();
        let enq = RefCell::new(0usize);
        let ok = process_raw_email_attachment_with(
            root,
            &raw_c1,
            1_000,
            &|_, _, _| panic!("0 reader calls on crash recovery"),
            &|_, _| {
                *enq.borrow_mut() += 1;
                Ok(())
            },
        )
        .unwrap();
        assert!(ok);
        assert!(!raw_c1.exists());
        assert!(!seg.join(ITEMS_DIR).join(&id_c1).join(INPUT_FILE).exists());
        assert_eq!(
            fs::read_to_string(&t_c1).unwrap(),
            "# a.pdf\n\nexact bytes\n"
        );
        assert_eq!(*enq.borrow(), 1);

        // 2. Crash twin WITHOUT state.json (falls back to input.json keep_original: false).
        let id_c2 = "c2".repeat(32);
        let raw_c2 = stage_raw(&seg, &id_c2, "pdf", "b.pdf", "application/pdf", false, b"b");
        fs::write(
            seg.join(ITEMS_DIR)
                .join(&id_c2)
                .join("document_transcript.md"),
            "# b.pdf\n\nbody\n",
        )
        .unwrap();
        assert!(
            process_raw_email_attachment_with(
                root,
                &raw_c2,
                1_000,
                &|_, _, _| panic!("0 reader calls without state.json"),
                &|_, _| Ok(()),
            )
            .unwrap()
        );
        assert!(!raw_c2.exists());

        // 3. Fail-safe twin: BOTH state.json and input.json absent -> keep_original defaults true!
        let id_c3 = "c3".repeat(32);
        let raw_c3 = seg.join(format!("att_{id_c3}.pdf"));
        fs::write(&raw_c3, b"keep-me").unwrap();
        let d_c3 = seg.join(ITEMS_DIR).join(&id_c3);
        fs::create_dir_all(&d_c3).unwrap();
        fs::write(d_c3.join("document_transcript.md"), "# c\n").unwrap();
        assert!(
            process_raw_email_attachment_with(
                root,
                &raw_c3,
                1_000,
                &|_, _, _| panic!("0 reader calls"),
                &|_, _| Ok(()),
            )
            .unwrap()
        );
        assert_eq!(fs::read(&raw_c3).unwrap(), b"keep-me");

        // 4. Concurrent deletion during read discards output and returns Ok(true).
        let id_del = "d1".repeat(32);
        let raw_del = stage_raw(
            &seg,
            &id_del,
            "pdf",
            "gone.pdf",
            "application/pdf",
            false,
            b"del",
        );
        let raw_del_clone = raw_del.clone();
        let item_del = seg.join(ITEMS_DIR).join(&id_del);
        let item_del_clone = item_del.clone();
        let ok_del = process_raw_email_attachment_with(
            root,
            &raw_del,
            1_000,
            &move |_, _, _| {
                fs::remove_file(&raw_del_clone).unwrap();
                fs::remove_dir_all(&item_del_clone).unwrap();
                Ok(PreparedAttachment {
                    kind: "documents",
                    text: "discarded".into(),
                    preview_jpeg: None,
                    partial: false,
                    thoughts: 0,
                })
            },
            &|_, _| panic!("must not enqueue deleted attachment"),
        )
        .unwrap();
        assert!(ok_del);
        assert!(!item_del.exists());

        // 5. Missing raw while input.json still exists returns Err (silent-loss guard).
        let id_lost = "d2".repeat(32);
        let raw_lost = stage_raw(
            &seg,
            &id_lost,
            "pdf",
            "lost.pdf",
            "application/pdf",
            false,
            b"x",
        );
        fs::remove_file(&raw_lost).unwrap();
        assert!(
            process_raw_email_attachment_with(
                root,
                &raw_lost,
                1_000,
                &|_, _, _| unreachable!(),
                &|_, _| Ok(()),
            )
            .is_err()
        );

        // 6. Segment lock contention defers cleanly with Ok(false) (exit 69).
        let id_busy = "e1".repeat(32);
        let raw_busy = stage_raw(
            &seg,
            &id_busy,
            "pdf",
            "busy.pdf",
            "application/pdf",
            false,
            b"busy",
        );
        let _held = hold_lock(&seg, LockOptions::default()).unwrap();
        let busy_ok = process_raw_email_attachment_with(
            root,
            &raw_busy,
            1_000,
            &|_, _, _| {
                Ok(PreparedAttachment {
                    kind: "documents",
                    text: "deferred".into(),
                    preview_jpeg: None,
                    partial: false,
                    thoughts: 0,
                })
            },
            &|_, _| Ok(()),
        )
        .unwrap();
        drop(_held);
        assert!(!busy_ok);
        assert!(raw_busy.is_file());
        assert!(segment_items::published_item(&seg, &id_busy).is_none());

        // 7. Symlinked raw file is rejected with Err.
        #[cfg(unix)]
        {
            let outside = tmp.path().join("outside.pdf");
            fs::write(&outside, b"secret").unwrap();
            let id_sym = "f1".repeat(32);
            let sym = seg.join(format!("att_{id_sym}.pdf"));
            std::os::unix::fs::symlink(&outside, &sym).unwrap();
            assert!(
                process_raw_email_attachment_with(
                    root,
                    &sym,
                    1_000,
                    &|_, _, _| panic!("must not read symlink"),
                    &|_, _| Ok(()),
                )
                .is_err()
            );
        }
    }
}
