// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{Path as RoutePath, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use solstone_core_convey_http::media::{
    MediaBody, ParsedRange, media_response, mime_type, parse_range,
};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{response_locale, text},
};
use solstone_core_journal_io::paths::contained_path;

use crate::day::valid_day;
use crate::{AppState, legacy_error_response};

pub(crate) async fn serve_file(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath((day, rel_path)): RoutePath<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_day(&day) {
        return error(
            "invalid_day",
            text(
                locale,
                "journal.window.transcripts.response.error.that.day.couldn.t.be.used",
            ),
            text(
                locale,
                "journal.window.transcripts.response.detail.day.not.found",
            ),
            StatusCode::NOT_FOUND,
        );
    }
    let journal = state.journal_root.clone();
    let day_root = journal.join("chronicle").join(&day);
    let path = match contained_path(&day_root, &rel_path) {
        Ok(path) => path,
        Err(_) => {
            return error(
                "invalid_path",
                text(
                    locale,
                    "journal.window.transcripts.response.error.that.path.couldn.t.be.used",
                ),
                "",
                StatusCode::FORBIDDEN,
            );
        }
    };
    // Nested item media and raw email attachment inputs follow the typed reader,
    // including tombstone, nosniff, and attachment disposition (case-insensitive for
    // Windows and macOS filesystems).
    let item_media = |rel: &Path| {
        if rel
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("transaction_rows.jsonl"))
        {
            return true;
        }
        let mut components = rel.iter();
        let Some(stream) = components.next() else {
            return false;
        };
        if !stream
            .to_str()
            .is_some_and(solstone_core_format::content::segment_items::holds_private_items)
        {
            return false;
        }
        let Some(_segment) = components.next() else {
            return false;
        };
        let Some(entry) = components.next() else {
            return false;
        };
        entry.eq_ignore_ascii_case(std::ffi::OsStr::new("items"))
            || (components.next().is_none()
                && entry.to_str().is_some_and(
                    solstone_core_format::content::segment_items::is_raw_attachment_name_ci,
                ))
    };
    if item_media(Path::new(&rel_path))
        || fs::canonicalize(&day_root)
            .ok()
            .is_some_and(|root| path.strip_prefix(root).is_ok_and(item_media))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsServeFile,
        move || {
            let private_photo_path = |relative: &Path| {
                let mut parts = relative.iter();
                if !parts.next().is_some_and(|part| part.eq_ignore_ascii_case(std::ffi::OsStr::new("photos"))) {
                    return false;
                }
                let Some(segment) = parts.next() else { return false; };
                let internal = parts.any(|part| {
                    [
                        solstone_core_format::content::LIBRARY_PHOTO_RAW,
                        solstone_core_format::content::LIBRARY_PHOTO_INPUT,
                        solstone_core_format::content::LIBRARY_PHOTO_READ,
                        solstone_core_format::content::LIBRARY_PHOTO_RESULT,
                    ]
                    .iter()
                    .any(|private| part.eq_ignore_ascii_case(std::ffi::OsStr::new(private)))
                        || part.to_str().is_some_and(
                            solstone_core_segment::photo_observation::is_library_photo_original_filename,
                        )
                });
                internal || segment.to_string_lossy().starts_with(".library-photo-")
                    || (!crate::segment_media::independent_recording(relative) && solstone_core_segment::photo_observation::library_photo_is_private(
                        &day_root.join("photos").join(segment),
                    ))
            };
            let deleted_segment_path = |relative: &Path| {
                let mut parts = relative.iter().filter_map(|p| p.to_str());
                let Some(first) = parts.next() else {
                    return false;
                };
                let seg_dir = if let Some(second) = parts.next()
                    && solstone_core_format::segment::segment_key(second).is_some()
                {
                    Some(day_root.join(first).join(second))
                } else if solstone_core_format::segment::segment_key(first).is_some() {
                    Some(day_root.join(first))
                } else {
                    None
                };
                seg_dir.is_some_and(|dir| {
                    !matches!(
                        solstone_core_segment::owner_deletion_state(&dir),
                        Ok(solstone_core_segment::OwnerDeletionState::Live)
                    )
                })
            };
            if private_photo_path(Path::new(&rel_path))
                || deleted_segment_path(Path::new(&rel_path))
                || fs::canonicalize(&day_root).ok().is_some_and(|root| {
                    path.strip_prefix(root)
                        .is_ok_and(|rel| private_photo_path(rel) || deleted_segment_path(rel))
                })
            {
                return StatusCode::NOT_FOUND.into_response();
            }
            let path = if path.is_file() {
                path
            } else if let Some((original, _)) = path
                .parent()
                .zip(path.file_name().and_then(|name| name.to_str()))
                .and_then(|(segment, raw)| {
                    solstone_core_import::audio_originals::retained_playback(&journal, segment, raw)
                })
            {
                original
            } else {
                return error(
                    "file_not_found",
                    text(locale, "journal.window.transcripts.response.error.that.file.isn.t.available"),
                    text(locale, "journal.window.transcripts.response.detail.file.not.found"),
                    StatusCode::NOT_FOUND,
                );
            };
            let mut verified = None;
            let original=if solstone_core_segment::glow::is_input(&path) {
                let Some((item,file,size))=solstone_core_segment::glow::original(&path) else{
                    return StatusCode::NOT_FOUND.into_response()
                };
                let bytes=if solstone_core_segment::glow::runs::run_output(&path).is_some(){
                    let Some(run)=solstone_core_segment::glow::runs::playback(&path) else{
                        return StatusCode::NOT_FOUND.into_response()
                    };
                    Some(run)
                }else{
                    verified=Some((file,size));
                    None
                };
                Some((if item.kind=="voice"{"audio/wav"}else{"image/jpeg"},bytes))
            }else{None};
            let Some(mime) = original.as_ref().map(|(mime,_)|*mime).or_else(||mime_type(&path)) else {
                return error(
                    "invalid_request_value",
                    text(locale, "journal.window.transcripts.response.error.one.of.those.values.couldn.t"),
                    text(locale, "journal.window.transcripts.response.detail.unregistered.media.extension"),
                    StatusCode::BAD_REQUEST,
                );
            };
            // Every track of a multi-track recording, mixed, so every browser hears the voice.
            let mixed = if original.is_none(){solstone_core_observe_audio::playback_mix_wav(&path).ok().flatten()}else{None};
            let mime = if mixed.is_some() { "audio/wav" } else { mime };
            // Range the exact verified bytes, without reopening a changed original.
            let mixed=mixed.or_else(||original.and_then(|(_,bytes)|bytes));
            let total = match mixed.as_ref().map_or_else(
                || verified.as_ref().map_or_else(|| path.metadata().map(|metadata| metadata.len()), |(_,size)|Ok(*size)),
                |bytes| Ok(bytes.len() as u64),
            ) {
                Ok(total) => total,
                Err(_) => {
                    return error(
                        "file_not_found",
                        text(locale, "journal.window.transcripts.response.error.that.file.isn.t.available"),
                        text(locale, "journal.window.transcripts.response.detail.file.not.found"),
                        StatusCode::NOT_FOUND,
                    );
                }
            };
            if total == 0 {
                return media_response(StatusCode::OK, mime, &path, MediaBody::empty(), None);
            }
            let Ok(total) = usize::try_from(total) else {
                return error(
                    "file_not_found",
                    text(locale, "journal.window.transcripts.response.error.that.file.isn.t.available"),
                    text(locale, "journal.window.transcripts.response.detail.file.not.found"),
                    StatusCode::NOT_FOUND,
                );
            };
            match headers
                .get(header::RANGE)
                .and_then(|v| v.to_str().ok())
                .map(|v| parse_range(v, total))
            {
                Some(ParsedRange::Valid { start, end }) => {
                    match open_interval(&path, verified, mixed, start, end - start + 1) {
                        Ok(body) => media_response(
                            StatusCode::PARTIAL_CONTENT,
                            mime,
                            &path,
                            body,
                            Some(format!("bytes {start}-{end}/{total}")),
                        ),
                        Err(_) => error(
                            "file_not_found",
                            text(locale, "journal.window.transcripts.response.error.that.file.isn.t.available"),
                            text(locale, "journal.window.transcripts.response.detail.file.not.found"),
                            StatusCode::NOT_FOUND,
                        ),
                    }
                }
                Some(ParsedRange::Unsatisfiable) => error(
                    "http_error",
                    text(locale, "journal.window.transcripts.response.error.that.request.didn.t.finish"),
                    "",
                    StatusCode::RANGE_NOT_SATISFIABLE,
                ),
                _ => match open_interval(&path, verified, mixed, 0, total) {
                    Ok(body) => media_response(StatusCode::OK, mime, &path, body, None),
                    Err(_) => error(
                        "file_not_found",
                        text(locale, "journal.window.transcripts.response.error.that.file.isn.t.available"),
                        text(locale, "journal.window.transcripts.response.detail.file.not.found"),
                        StatusCode::NOT_FOUND,
                    ),
                },
            }
        },
    )
    .await
}

fn open_interval(
    path: &Path,
    verified: Option<(fs::File, u64)>,
    mixed: Option<Vec<u8>>,
    start: usize,
    length: usize,
) -> std::io::Result<MediaBody> {
    match mixed {
        Some(bytes) => MediaBody::from_reader(std::io::Cursor::new(bytes), start, length),
        None => {
            let file = match verified {
                Some((file, _)) => file,
                None => fs::File::open(path)?,
            };
            MediaBody::from_reader(file, start, length)
        }
    }
}

fn error(reason: &str, message: String, detail: impl Into<String>, status: StatusCode) -> Response {
    legacy_error_response(reason, message, detail, status)
}

#[cfg(test)]
mod scope_e_tests {
    use super::*;

    #[tokio::test]
    async fn serve_file_leaves_a_posts_pictures_to_their_own_route() {
        let tmp = tempfile::tempdir().unwrap();
        let id = "ab".repeat(32);
        let stream = format!("import.bluesky.{}", "a".repeat(64));
        let seg = tmp
            .path()
            .join("chronicle")
            .join("20261206")
            .join(&stream)
            .join("101600_0");
        let item = seg.join("items").join(&id);
        fs::create_dir_all(&item).unwrap();
        fs::write(seg.join(format!("att_{id}.jpg")), b"\xff\xd8\xff").unwrap();
        fs::write(seg.join(format!("social_{id}_screen.mp4")), b"video").unwrap();
        fs::write(item.join("preview.jpg"), b"\xff\xd8\xff").unwrap();

        let state = Arc::new(AppState {
            journal_root: Arc::new(tmp.path().to_path_buf()),
            clock: crate::Clock(Arc::new(jiff::Timestamp::now)),
            shared_shell: || StatusCode::OK.into_response(),
            sense_spawner: Arc::new(crate::reprocess::ProcessSenseSpawner),
            speech: Arc::new(crate::audio_speech::SpeechWebDeps::dark_production(
                tmp.path(),
            )),
        });
        let mut wrong = Vec::new();
        for (file, status) in [
            (format!("att_{id}.jpg"), StatusCode::NOT_FOUND),
            (format!("items/{id}/preview.jpg"), StatusCode::NOT_FOUND),
            (format!("social_{id}_screen.mp4"), StatusCode::OK),
        ] {
            let resp = serve_file(
                None,
                State(state.clone()),
                RoutePath(("20261206".into(), format!("{stream}/101600_0/{file}"))),
                HeaderMap::new(),
            )
            .await;
            if resp.status() != status {
                wrong.push(format!("{file} answered {}, not {status}", resp.status()));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[tokio::test]
    async fn serve_file_rejects_raw_email_attachments_and_items_case_insensitively() {
        let tmp = tempfile::tempdir().unwrap();
        let id = "ab".repeat(32);
        let seg = tmp.path().join("chronicle/20261206/import.email/101600_0");
        let item = seg.join("items").join(&id);
        fs::create_dir_all(&item).unwrap();
        fs::write(seg.join(format!("att_{id}.jpg")), b"\xff\xd8\xff").unwrap();
        fs::write(item.join("preview.jpg"), b"\xff\xd8\xff").unwrap();

        let state = Arc::new(AppState {
            journal_root: Arc::new(tmp.path().to_path_buf()),
            clock: crate::Clock(Arc::new(jiff::Timestamp::now)),
            shared_shell: || StatusCode::OK.into_response(),
            sense_spawner: Arc::new(crate::reprocess::ProcessSenseSpawner),
            speech: Arc::new(crate::audio_speech::SpeechWebDeps::dark_production(
                tmp.path(),
            )),
        });
        let upper_id = "AB".repeat(32);
        for rel in [
            format!("import.email/101600_0/att_{id}.jpg"),
            format!("IMPORT.EMAIL/101600_0/ATT_{upper_id}.JPG"),
            format!("import.email/101600_0/items/{id}/preview.jpg"),
            format!("IMPORT.EMAIL/101600_0/ITEMS/{upper_id}/preview.jpg"),
        ] {
            let resp = serve_file(
                None,
                State(state.clone()),
                RoutePath(("20261206".into(), rel.clone())),
                HeaderMap::new(),
            )
            .await;
            assert_eq!(resp.status(), StatusCode::NOT_FOUND, "must block {rel}");
        }
    }

    #[tokio::test]
    async fn serve_file_blocks_deleted_and_staged_segments_while_serving_live() {
        let tmp = tempfile::tempdir().unwrap();
        let make_seg = |seg: &str| {
            let dir = tmp.path().join("chronicle/20261206/photos").join(seg);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("original.jpg"), b"\xff\xd8\xff\xe0live").unwrap();
            fs::write(
                dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
                br#"{"status":"kept"}"#,
            )
            .unwrap();
            dir
        };
        let _live = make_seg("100000_1");
        let deleted = make_seg("100100_1");
        fs::write(deleted.join("tombstone.json"), br#"{"deleted":true}"#).unwrap();
        let staged = make_seg("100200_1");
        let staged_marker = staged.parent().unwrap().join(format!(
            "{}100200_1",
            solstone_core_format::segment::STAGED_REMOVAL_PREFIX
        ));
        fs::create_dir_all(&staged_marker).unwrap();
        assert_eq!(
            solstone_core_segment::owner_deletion_state(&staged).unwrap(),
            solstone_core_segment::OwnerDeletionState::Staged
        );

        let state = Arc::new(AppState {
            journal_root: Arc::new(tmp.path().to_path_buf()),
            clock: crate::Clock(Arc::new(jiff::Timestamp::now)),
            shared_shell: || StatusCode::OK.into_response(),
            sense_spawner: Arc::new(crate::reprocess::ProcessSenseSpawner),
            speech: Arc::new(crate::audio_speech::SpeechWebDeps::dark_production(
                tmp.path(),
            )),
        });

        let ok = serve_file(
            None,
            State(state.clone()),
            RoutePath(("20261206".into(), "photos/100000_1/original.jpg".into())),
            HeaderMap::new(),
        )
        .await;
        assert_eq!(ok.status(), StatusCode::OK);

        let del = serve_file(
            None,
            State(state.clone()),
            RoutePath(("20261206".into(), "photos/100100_1/original.jpg".into())),
            HeaderMap::new(),
        )
        .await;
        assert_eq!(del.status(), StatusCode::NOT_FOUND);

        let stg = serve_file(
            None,
            State(state.clone()),
            RoutePath(("20261206".into(), "photos/100200_1/original.jpg".into())),
            HeaderMap::new(),
        )
        .await;
        assert_eq!(stg.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn serve_file_blocks_library_photo_original_files_even_on_kept_segment() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("chronicle/20261206/photos/100500_1");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("original.jpg"), b"\xff\xd8\xff\xe0kept").unwrap();
        fs::write(dir.join("retained_original.png"), b"\x89PNG\r\n\x1a\nkept").unwrap();
        fs::write(
            dir.join("library_photo_original.jpg"),
            b"\xff\xd8\xff\xe0raw",
        )
        .unwrap();
        fs::write(
            dir.join("library_photo_original.png"),
            b"\x89PNG\r\n\x1a\nraw",
        )
        .unwrap();
        fs::write(dir.join("LIBRARY_PHOTO_ORIGINAL.WEBP"), b"RIFFraw").unwrap();
        fs::write(
            dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"kept"}"#,
        )
        .unwrap();

        let state = Arc::new(AppState {
            journal_root: Arc::new(tmp.path().to_path_buf()),
            clock: crate::Clock(Arc::new(jiff::Timestamp::now)),
            shared_shell: || StatusCode::OK.into_response(),
            sense_spawner: Arc::new(crate::reprocess::ProcessSenseSpawner),
            speech: Arc::new(crate::audio_speech::SpeechWebDeps::dark_production(
                tmp.path(),
            )),
        });

        // Public kept pixel & retained original remain readable.
        for allowed in [
            "photos/100500_1/original.jpg",
            "photos/100500_1/retained_original.png",
        ] {
            let resp = serve_file(
                None,
                State(state.clone()),
                RoutePath(("20261206".into(), allowed.into())),
                HeaderMap::new(),
            )
            .await;
            assert_eq!(resp.status(), StatusCode::OK, "must allow {allowed}");
        }

        // Pending original staging files are never served even if left on disk.
        for blocked in [
            "photos/100500_1/library_photo_original.jpg",
            "photos/100500_1/library_photo_original.png",
            "photos/100500_1/LIBRARY_PHOTO_ORIGINAL.WEBP",
        ] {
            let resp = serve_file(
                None,
                State(state.clone()),
                RoutePath(("20261206".into(), blocked.into())),
                HeaderMap::new(),
            )
            .await;
            assert_eq!(resp.status(), StatusCode::NOT_FOUND, "must block {blocked}");
        }
    }
}
