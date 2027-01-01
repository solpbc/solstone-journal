// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded EXIF-oriented JPEG thumbnail endpoint
//! (`GET /app/transcripts/api/browser/thumb/{day}/{stream}/{segment_key}`).
//!
//! Enforces live visibility, deletion/staging, private-photo, and file-metadata
//! revalidation on every request before checking `If-None-Match` (`304`) or
//! consulting the process-local in-memory LRU cache.

use solstone_core_convey_http::serve::matching_validator;
use std::ffi::OsStr;
use std::fs;
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Extension;
use axum::body::Body;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path as RoutePath, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    owner_read::{OwnerReadRole, join_failed, spawn_blocking_work},
    request::ClientGone,
    window_catalog::{response_locale, text},
};
use solstone_core_journal_io::paths::contained_path;
use solstone_core_processing_record::{MediaKind, media_kind};
use tokio::sync::{Semaphore, SemaphorePermit};

use crate::browser::cache::{ThumbCacheKey, get_cached_thumb, journal_identity, put_cached_thumb};
use crate::browser::{
    file_not_found_response, has_ambiguous_named_default, invalid_request_value,
    invalid_segment_response, is_library_photos_stream, is_unsupported_still_codec,
    valid_browser_stream, valid_calendar_day, valid_clock_key,
};
use crate::day::invalid_day;
use crate::inventory::{FileStat, extract_file_stat};
use crate::{AppState, legacy_error_response};

const MAX_INPUT_BYTES: u64 = 32 * 1024 * 1024;
const MAX_IMAGE_PIXELS: u64 = 100_000_000;
const JPEG_QUALITY: u8 = 78;
// A single burst card can request four full-resolution images at once.
static THUMBNAILS: Semaphore = Semaphore::const_new(2);

#[derive(Debug, Deserialize)]
pub(crate) struct ThumbQuery {
    file: Option<String>,
    w: Option<String>,
}

pub(crate) async fn thumb(
    selected_locale: Option<Extension<ResponseLocale>>,
    client: Option<Extension<ClientGone>>,
    State(state): State<Arc<AppState>>,
    RoutePath((day, stream, key)): RoutePath<(String, String, String)>,
    query: Result<Query<ThumbQuery>, QueryRejection>,
    headers: HeaderMap,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_calendar_day(&day) {
        return invalid_day(locale);
    }
    if !valid_browser_stream(&stream) {
        return invalid_segment_response(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.stream.format",
            ),
        );
    }
    if !valid_clock_key(&key) {
        return invalid_segment_response(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.segment.key.format",
            ),
        );
    }
    let Query(raw_query) = match query {
        Ok(q) => q,
        Err(err) => return invalid_request_value(locale, err.body_text()),
    };
    let Some(file) = raw_query.file.filter(|f| is_safe_plain_basename(f)) else {
        return invalid_request_value(locale, "file must be a plain filename");
    };
    let width = match raw_query.w.as_deref() {
        None => 320u32,
        Some("160") => 160u32,
        Some("320") => 320u32,
        Some(_) => return invalid_request_value(locale, "w must be 160 or 320"),
    };
    let if_none_match = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let journal_root = state.journal_root.clone();
    let client = client.map(|Extension(gone)| gone).unwrap_or_default();
    run_thumbnail(&THUMBNAILS, client, move |slot| {
        serve_thumbnail(
            locale,
            &journal_root,
            &day,
            &stream,
            &key,
            &file,
            width,
            if_none_match.as_deref(),
            slot,
        )
    })
    .await
}

async fn run_thumbnail(
    slots: &'static Semaphore,
    ClientGone(gone): ClientGone,
    serve: impl FnOnce(Option<SemaphorePermit<'static>>) -> Option<Response> + Clone + Send + 'static,
) -> Response {
    // Under load a cached JPEG or 304 can still be served immediately. A
    // miss drops all handles before waiting and repeats the visibility checks.
    let run = move |slot| {
        let serve = serve.clone();
        let gone = gone.clone();
        spawn_blocking_work(OwnerReadRole::TranscriptsBrowserThumb, move || {
            if gone.load(Ordering::Relaxed) {
                return Some(StatusCode::NO_CONTENT.into_response());
            }
            serve(slot)
        })
    };
    let slot = match slots.try_acquire() {
        Ok(permit) => permit,
        Err(_) => {
            match run(None).await {
                Ok(Some(response)) => return response,
                Err(_) => return join_failed(),
                Ok(None) => {}
            }
            slots.acquire().await.expect("thumbnail slots stay open")
        }
    };
    match run(Some(slot)).await {
        Ok(Some(response)) => response,
        _ => join_failed(),
    }
}

fn is_safe_plain_basename(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
}

fn is_blocked_thumb_target(journal_root: &Path, stream: &str, key: &str, file: &str) -> bool {
    if stream.eq_ignore_ascii_case("health") {
        return true;
    }
    if solstone_core_format::content::segment_items::holds_private_items(stream)
        && (file.eq_ignore_ascii_case("items")
            || solstone_core_format::content::segment_items::is_raw_attachment_name_ci(file))
    {
        return true;
    }
    if is_library_photos_stream(journal_root, stream) {
        if key.starts_with(".library-photo-") {
            return true;
        }
        let is_internal = [
            solstone_core_format::content::LIBRARY_PHOTO_RAW,
            solstone_core_format::content::LIBRARY_PHOTO_INPUT,
            solstone_core_format::content::LIBRARY_PHOTO_READ,
            solstone_core_format::content::LIBRARY_PHOTO_RESULT,
        ]
        .iter()
        .any(|private| OsStr::new(file).eq_ignore_ascii_case(OsStr::new(private)))
            || solstone_core_segment::photo_observation::is_library_photo_original_filename(file);
        if is_internal {
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn serve_thumbnail(
    locale: &str,
    journal_root: &Path,
    day: &str,
    stream: &str,
    key: &str,
    file: &str,
    width: u32,
    if_none_match: Option<&str>,
    slot: Option<SemaphorePermit<'static>>,
) -> Option<Response> {
    // 1. Live visibility, deletion, private-photo, ambiguous-_default, and path
    //    containment checks ALWAYS run BEFORE LRU lookup and BEFORE 304.
    if has_ambiguous_named_default(journal_root, day).unwrap_or(true) {
        return Some(invalid_segment_response(
            locale,
            "ambiguous _default directory",
        ));
    }
    if is_blocked_thumb_target(journal_root, stream, key, file) {
        return Some(file_not_found_response(locale));
    }

    let chronicle_root = journal_root.join("chronicle");
    let day_root = chronicle_root.join(day);
    let is_direct = stream == solstone_core_journal_io::DEFAULT_STREAM;
    let seg_rel_inside_day = if is_direct {
        key.to_owned()
    } else {
        format!("{stream}/{key}")
    };

    // Verify every lexical path component BEFORE canonicalizing via `contained_path`
    // so in-segment or intra-day symlinks cannot bypass regular-file or blocked-target checks.
    let seg_dir_lexical = day_root.join(&seg_rel_inside_day);
    let target_lexical = seg_dir_lexical.join(file);
    let lexical_dirs: Vec<std::path::PathBuf> = if is_direct {
        vec![chronicle_root, day_root.clone(), seg_dir_lexical.clone()]
    } else {
        vec![
            chronicle_root,
            day_root.clone(),
            day_root.join(stream),
            seg_dir_lexical.clone(),
        ]
    };
    for dir_path in &lexical_dirs {
        if !fs::symlink_metadata(dir_path).is_ok_and(|meta| meta.file_type().is_dir()) {
            return Some(file_not_found_response(locale));
        }
    }
    let Ok(meta) = fs::symlink_metadata(&target_lexical) else {
        return Some(file_not_found_response(locale));
    };
    if !meta.file_type().is_file() {
        return Some(file_not_found_response(locale));
    }

    let Ok(seg_dir) = contained_path(&day_root, &seg_rel_inside_day) else {
        return Some(file_not_found_response(locale));
    };
    if !matches!(
        solstone_core_segment::owner_deletion_state(&seg_dir),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ) {
        return Some(file_not_found_response(locale));
    }
    // Private library photos are NEVER exposed as thumbnails even when the
    // segment also holds an independent audio recording.
    if is_library_photos_stream(journal_root, stream)
        && solstone_core_segment::photo_observation::library_photo_is_private(&seg_dir)
    {
        return Some(file_not_found_response(locale));
    }

    let Ok(target_path) = contained_path(&seg_dir, file) else {
        return Some(file_not_found_response(locale));
    };

    // Re-check canonicalized relative path components inside day_root for
    // case-insensitive filesystems or aliases.
    if let Ok(canon_day) = fs::canonicalize(&day_root)
        && let Ok(canon_target) = fs::canonicalize(&target_path)
    {
        let Ok(rel) = canon_target.strip_prefix(&canon_day) else {
            return Some(file_not_found_response(locale));
        };
        let comps: Vec<&str> = rel.iter().filter_map(OsStr::to_str).collect();
        match comps.as_slice() {
            [c_key, c_file]
                if is_direct
                    && is_blocked_thumb_target(
                        journal_root,
                        solstone_core_journal_io::DEFAULT_STREAM,
                        c_key,
                        c_file,
                    ) =>
            {
                return Some(file_not_found_response(locale));
            }
            [c_stream, c_key, c_file] => {
                if is_blocked_thumb_target(journal_root, c_stream, c_key, c_file) {
                    return Some(file_not_found_response(locale));
                }
                if is_library_photos_stream(journal_root, c_stream)
                    && solstone_core_segment::photo_observation::library_photo_is_private(
                        &day_root.join(c_stream).join(c_key),
                    )
                {
                    return Some(file_not_found_response(locale));
                }
            }
            [c_stream, c_key, c_sub, ..]
                if is_blocked_thumb_target(journal_root, c_stream, c_key, c_sub) =>
            {
                return Some(file_not_found_response(locale));
            }
            _ => {}
        }
    }

    let mut verified_glow: Option<(fs::File, u64)> = None;
    let file_len = if solstone_core_segment::glow::is_input(&target_path) {
        let Some((item, opened, size)) = solstone_core_segment::glow::original(&target_path) else {
            return Some(file_not_found_response(locale));
        };
        if item.kind == "voice" {
            return Some(unsupported_format_response(
                locale,
                "voice input is not a still image",
            ));
        }
        verified_glow = Some((opened, size));
        size
    } else {
        if is_unsupported_still_codec(file) {
            return Some(unsupported_format_response(
                locale,
                "unsupported still image codec",
            ));
        }
        // Reject non-still extensions (e.g. .mp4, .wav, .jsonl) before reading up to 32 MiB.
        let is_still_ext = Path::new(file)
            .extension()
            .and_then(OsStr::to_str)
            .and_then(|ext| media_kind(&ext.to_ascii_lowercase()))
            == Some(MediaKind::Image);
        if !is_still_ext {
            return Some(unsupported_format_response(
                locale,
                "file is not a supported still image",
            ));
        }
        meta.len()
    };

    if file_len == 0 || file_len > MAX_INPUT_BYTES {
        return Some(invalid_image_response(
            locale,
            "image size outside thumbnail bounds",
        ));
    }

    let stat = extract_file_stat(&meta);
    let identity = journal_identity(journal_root);
    let etag = compute_etag(identity, day, stream, key, file, stat, width);

    // 2. Honor `If-None-Match` ONLY after live visibility & stat checks passed.
    if if_none_match.is_some_and(|hdr| matching_validator(hdr, &etag, false).is_some()) {
        return Some(
            Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::ETAG, etag)
                .header(header::CACHE_CONTROL, "private, no-cache")
                .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
                .body(Body::empty())
                .expect("304 response builds"),
        );
    }

    // 3. Consult bounded process-local in-memory LRU cache.
    let cache_key = identity.map(|id| ThumbCacheKey {
        identity: id,
        day: day.to_owned(),
        stream: stream.to_owned(),
        key: key.to_owned(),
        file: file.to_owned(),
        stat,
        width,
    });
    if let Some(ref ck) = cache_key
        && let Some(cached) = get_cached_thumb(ck)
    {
        return Some(jpeg_response(cached.as_ref().clone(), etag));
    }

    // 4. Decode, EXIF-orient, resize, and JPEG-encode.
    let _slot = slot?;
    let encoded = match decode_and_resize(&target_path, verified_glow, width) {
        Ok(bytes) => bytes,
        Err(ThumbError::UnsupportedFormat(msg)) => {
            return Some(unsupported_format_response(locale, msg));
        }
        Err(ThumbError::InvalidImage(msg)) => return Some(invalid_image_response(locale, msg)),
    };

    if let Some(ck) = cache_key {
        put_cached_thumb(ck, Arc::new(encoded.clone()));
    }
    Some(jpeg_response(encoded, etag))
}

enum ThumbError {
    UnsupportedFormat(&'static str),
    InvalidImage(&'static str),
}

fn decode_and_resize(
    path: &Path,
    verified_glow: Option<(fs::File, u64)>,
    max_edge: u32,
) -> Result<Vec<u8>, ThumbError> {
    let mut raw = Vec::new();
    match verified_glow {
        Some((mut file, _)) => {
            file.by_ref()
                .take(MAX_INPUT_BYTES + 1)
                .read_to_end(&mut raw)
                .map_err(|_| ThumbError::InvalidImage("unreadable image file"))?;
        }
        None => {
            let file =
                fs::File::open(path).map_err(|_| ThumbError::InvalidImage("unreadable image"))?;
            BufReader::new(file)
                .take(MAX_INPUT_BYTES + 1)
                .read_to_end(&mut raw)
                .map_err(|_| ThumbError::InvalidImage("unreadable image file"))?;
        }
    }
    if raw.is_empty() || (raw.len() as u64) > MAX_INPUT_BYTES {
        return Err(ThumbError::InvalidImage(
            "image size outside thumbnail bounds",
        ));
    }

    let mut reader = ImageReader::new(std::io::Cursor::new(&raw))
        .with_guessed_format()
        .map_err(|_| ThumbError::InvalidImage("unreadable image header"))?;
    let Some(format) = reader.format() else {
        return Err(ThumbError::InvalidImage("unrecognized or corrupt image"));
    };
    if !matches!(
        format,
        image::ImageFormat::Jpeg
            | image::ImageFormat::Png
            | image::ImageFormat::WebP
            | image::ImageFormat::Gif
    ) {
        return Err(ThumbError::UnsupportedFormat(
            "unsupported still image format",
        ));
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(32_768);
    limits.max_image_height = Some(32_768);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);

    let mut decoder = reader
        .into_decoder()
        .map_err(|_| ThumbError::InvalidImage("corrupt image data"))?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 || u64::from(w).saturating_mul(u64::from(h)) > MAX_IMAGE_PIXELS {
        return Err(ThumbError::InvalidImage(
            "image dimensions exceed thumbnail limit",
        ));
    }
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder)
        .map_err(|_| ThumbError::InvalidImage("corrupt image payload"))?;
    img.apply_orientation(orientation);

    let (ow, oh) = (img.width(), img.height());
    let resized = if ow > max_edge || oh > max_edge {
        img.resize(max_edge, max_edge, FilterType::Triangle)
    } else {
        img
    };

    let rgb = resized.into_rgb8();
    let mut out = Vec::with_capacity(8 * 1024);
    let mut encoder = JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
    encoder
        .encode_image(&rgb)
        .map_err(|_| ThumbError::InvalidImage("failed to encode thumbnail"))?;
    Ok(out)
}

fn compute_etag(
    identity: Option<solstone_core_journal_io::ObjectIdentity>,
    day: &str,
    stream: &str,
    key: &str,
    file: &str,
    stat: FileStat,
    width: u32,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"browser-thumb-v1:");
    if let Some(id) = identity {
        hasher.update(format!("{id:?}").as_bytes());
    }
    hasher.update([0]);
    hasher.update(day.as_bytes());
    hasher.update([0]);
    hasher.update(stream.as_bytes());
    hasher.update([0]);
    hasher.update(key.as_bytes());
    hasher.update([0]);
    hasher.update(file.as_bytes());
    hasher.update([0]);
    hasher.update(stat.len.to_le_bytes());
    hasher.update(stat.mtime.0.to_le_bytes());
    hasher.update(stat.mtime.1.to_le_bytes());
    hasher.update(stat.ctime.0.to_le_bytes());
    hasher.update(stat.ctime.1.to_le_bytes());
    hasher.update(stat.file_id.to_le_bytes());
    hasher.update(width.to_le_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    let hex = digest[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    format!("\"v1-{hex}\"")
}

fn jpeg_response(bytes: Vec<u8>, etag: String) -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/jpeg")
        .header(header::CONTENT_LENGTH, bytes.len())
        .header(header::ETAG, etag)
        .header(header::CACHE_CONTROL, "private, no-cache")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(Body::from(bytes))
        .expect("jpeg thumbnail response builds")
}

fn unsupported_format_response(locale: &str, detail: &str) -> Response {
    legacy_error_response(
        "unsupported_thumbnail_format",
        text(
            locale,
            "journal.window.transcripts.response.error.one.of.those.values.couldn.t",
        ),
        detail,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
    )
}

fn invalid_image_response(locale: &str, detail: &str) -> Response {
    legacy_error_response(
        "invalid_image",
        text(
            locale,
            "journal.window.transcripts.response.error.one.of.those.values.couldn.t",
        ),
        detail,
        StatusCode::UNPROCESSABLE_ENTITY,
    )
}

#[cfg(test)]
async fn within_deadline<F: std::future::Future>(work: F) -> F::Output {
    tokio::time::timeout(std::time::Duration::from_secs(10), work)
        .await
        .expect("thumbnail worker did not make progress")
}

#[cfg(test)]
#[tokio::test]
async fn slots_follow_the_worker_and_skip_disconnected_readers() {
    static SLOTS: Semaphore = Semaphore::const_new(2);
    let other = SLOTS.acquire().await.unwrap();
    let entered = Arc::new(tokio::sync::Notify::new());
    let started = entered.clone();
    let (release, resume) = std::sync::mpsc::channel();
    let resume = Arc::new(std::sync::Mutex::new(resume));
    let reader = tokio::spawn(run_thumbnail(&SLOTS, ClientGone::default(), move |slot| {
        let _slot = slot.unwrap();
        entered.notify_one();
        resume
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(15))
            .unwrap();
        Some(StatusCode::NOT_FOUND.into_response())
    }));
    within_deadline(started.notified()).await;
    reader.abort();
    assert!(within_deadline(reader).await.unwrap_err().is_cancelled());
    assert!(SLOTS.try_acquire().is_err());

    let gone = ClientGone::default();
    let miss = Arc::new(tokio::sync::Notify::new());
    let probed = miss.clone();
    let queued = tokio::spawn(run_thumbnail(&SLOTS, gone.clone(), move |slot| {
        assert!(slot.is_none(), "a disconnected reader cannot decode");
        miss.notify_one();
        None
    }));
    within_deadline(probed.notified()).await;
    gone.0.store(true, Ordering::Relaxed);
    release.send(()).unwrap();
    assert_eq!(
        within_deadline(queued).await.unwrap().status(),
        StatusCode::NO_CONTENT
    );
    drop(other);
    assert_eq!(SLOTS.available_permits(), 2);
}

#[cfg(test)]
pub(super) async fn check_busy_photo(root: &Path, day: &str, etag: &str, bytes: &[u8]) {
    static SLOTS: Semaphore = Semaphore::const_new(2);
    let held = SLOTS.acquire_many(2).await.unwrap();
    let folder = root.join("chronicle").join(day).join("photos/100000_0");
    let photo = {
        let root = root.to_owned();
        let day = day.to_owned();
        move |width, validator: Option<String>| {
            let root = root.clone();
            let day = day.clone();
            move |slot| {
                serve_thumbnail(
                    "en-US",
                    &root,
                    &day,
                    "photos",
                    "100000_0",
                    "original.jpg",
                    width,
                    validator.as_deref(),
                    slot,
                )
            }
        }
    };
    let cached = photo(320, None)(None).expect("warm image");
    assert_eq!(cached.status(), StatusCode::OK);
    assert_eq!(
        axum::body::to_bytes(cached.into_body(), bytes.len())
            .await
            .unwrap(),
        bytes
    );
    assert_eq!(
        photo(320, Some(etag.into()))(None).unwrap().status(),
        StatusCode::NOT_MODIFIED
    );

    // The other width is cold. Change visibility after the probe, before
    // the full worker can start. Both the cache and the ETag must lose.
    let miss = Arc::new(tokio::sync::Notify::new());
    let probed = miss.clone();
    let cold = photo(160, None);
    let queued = tokio::spawn(run_thumbnail(&SLOTS, ClientGone::default(), move |slot| {
        let response = cold(slot);
        miss.notify_one();
        response
    }));
    within_deadline(probed.notified()).await;
    assert!(!queued.is_finished());
    fs::write(
        folder.join("library_photo_result.json"),
        br#"{"status":"private"}"#,
    )
    .unwrap();
    for validator in [None, Some(etag.into())] {
        assert_eq!(
            photo(320, validator)(None).unwrap().status(),
            StatusCode::NOT_FOUND
        );
    }
    drop(held);
    assert_eq!(
        within_deadline(queued).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(SLOTS.available_permits(), 2);
}
