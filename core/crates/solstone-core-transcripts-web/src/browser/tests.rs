// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_journal_io::JournalRoot;
use solstone_core_processing_record::vocab;
use tempfile::TempDir;
use tower::ServiceExt;

use crate::Clock;
use crate::browser::cache::{day_cache_len, get_cached_day, retire_journal, thumb_cache_stats};

fn write_file(path: &Path, content: impl AsRef<[u8]>) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

fn write_journal_config(root: &Path, timezone: &str) {
    write_file(
        &root.join("config/journal.json"),
        json!({
            "setup": { "completed_at": 1 },
            "identity": { "name": "Test Owner", "timezone": timezone },
            "providers": { "active": { "provider": "test" } }
        })
        .to_string(),
    );
}

fn make_image_bytes(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let mut img = RgbImage::new(width, height);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = Rgb([(x * 13 % 255) as u8, (y * 29 % 255) as u8, 120]);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(img)
        .write_to(&mut out, format)
        .unwrap();
    out.into_inner()
}

/// Build a valid baseline JPEG carrying an EXIF APP1 Orientation tag (e.g., 6 = Rotate90).
fn make_exif_oriented_jpeg(width: u32, height: u32, orientation: u16) -> Vec<u8> {
    let base = make_image_bytes(width, height, ImageFormat::Jpeg);
    assert!(base.len() > 2 && base[0] == 0xFF && base[1] == 0xD8);
    // Minimal little-endian TIFF IFD0 with 1 entry: Tag 0x0112 (Orientation), SHORT, count 1.
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"II"); // little-endian
    tiff.extend_from_slice(&42u16.to_le_bytes()); // TIFF magic
    tiff.extend_from_slice(&8u32.to_le_bytes()); // IFD0 offset
    tiff.extend_from_slice(&1u16.to_le_bytes()); // 1 entry
    tiff.extend_from_slice(&0x0112u16.to_le_bytes()); // Orientation tag
    tiff.extend_from_slice(&3u16.to_le_bytes()); // SHORT
    tiff.extend_from_slice(&1u32.to_le_bytes()); // count = 1
    tiff.extend_from_slice(&orientation.to_le_bytes()); // value
    tiff.extend_from_slice(&0u16.to_le_bytes()); // padding
    tiff.extend_from_slice(&0u32.to_le_bytes()); // next IFD offset = 0

    let mut payload = b"Exif\0\0".to_vec();
    payload.extend_from_slice(&tiff);
    let seg_len = (payload.len() + 2) as u16;

    let mut out = Vec::with_capacity(base.len() + payload.len() + 4);
    out.extend_from_slice(&base[..2]); // SOI
    out.extend_from_slice(&[0xFF, 0xE1]); // APP1
    out.extend_from_slice(&seg_len.to_be_bytes());
    out.extend_from_slice(&payload);
    out.extend_from_slice(&base[2..]);
    out
}

/// Build a minimal valid PNG header claiming `width x height` pixels (for >100 MP bound tests).
fn make_oversized_png_header(width: u32, height: u32) -> Vec<u8> {
    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in bytes {
            crc ^= u32::from(b);
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        !crc
    }
    let mut ihdr = Vec::with_capacity(17);
    ihdr.extend_from_slice(b"IHDR");
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit RGB
    let crc = crc32(&ihdr);

    let mut png = Vec::with_capacity(45);
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(&ihdr);
    png.extend_from_slice(&crc.to_be_bytes());
    png.extend_from_slice(&[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82]);
    png
}

fn write_photo_obs(dir: &Path, day: &str, stream: &str, key: &str, description: &str) {
    use solstone_core_segment::photo_observation::{
        AttributedText, PHOTO_OBSERVATION_SCHEMA, PhotoObservation, PhotoObservationSource,
        PhotoObservationState, PhotoObservationTime, PhotoTimePrecision, PhotoTimeProvenance,
    };
    let obs = PhotoObservation {
        schema: PHOTO_OBSERVATION_SCHEMA,
        observation_revision: 1,
        source: PhotoObservationSource {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: key.to_owned(),
            artifact_selector: "original.jpg".to_owned(),
            source_sha256: None,
            asset_id: None,
            import_id: None,
            original_filename: None,
            retained_original_selector: None,
            retained_original_sha256: None,
        },
        width: Some(32),
        height: Some(24),
        format: Some("jpg".to_owned()),
        time: PhotoObservationTime {
            captured_at: Some("2026-03-04T10:02:00Z".to_owned()),
            placed_at: "2026-03-04T10:02:00".to_owned(),
            utc_offset_seconds: Some(0),
            tz: Some("UTC".to_owned()),
            precision: PhotoTimePrecision::Second,
            provenance: PhotoTimeProvenance::LibraryMetadata,
            time_source: "capture".to_owned(),
        },
        state: PhotoObservationState::Ready,
        state_reason: None,
        retry_count: 0,
        owner_caption: None,
        description: Some(AttributedText::model(description)),
        visible_text: None,
        belonging_class: None,
        faces: Vec::new(),
        faces_checked: false,
        updated_at: "2026-03-04T10:02:05Z".to_owned(),
    };
    write_file(
        &dir.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
        serde_json::to_string(&obs).unwrap(),
    );
}

fn test_router(root: &Path, now: Timestamp) -> axum::Router {
    crate::router_read_only(root.to_path_buf(), Clock::fixed(now), || {
        axum::response::Response::new(Body::empty())
    })
}

async fn get_raw(
    app: axum::Router,
    uri: &str,
    extra_headers: &[(&str, &str)],
) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(Method::GET).uri(uri);
    for (k, v) in extra_headers {
        builder = builder.header(*k, *v);
    }
    let req = builder.body(Body::empty()).unwrap();
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();
    (status, headers, bytes)
}

async fn get_json(app: axum::Router, uri: &str) -> (StatusCode, Value, String) {
    let (status, _, bytes) = get_raw(app, uri, &[]).await;
    let raw_text = String::from_utf8_lossy(&bytes).into_owned();
    let parsed = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, parsed, raw_text)
}

#[cfg(feature = "glow-dev")]
fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest: [u8; 32] = Sha256::digest(bytes).into();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(feature = "glow-dev")]
#[allow(clippy::too_many_arguments)]
fn write_glow_segment(
    root: &Path,
    dir: &Path,
    day: &str,
    stream: &str,
    key: &str,
    glow_id: &str,
    text: &str,
    include_voice: bool,
    frame_files: &[&str],
) {
    fs::create_dir_all(dir).unwrap();
    let mut media = Vec::new();
    let mut event_files = Vec::new();
    let cid = "cid-glow-browser-test";

    if include_voice {
        let voice_bytes = b"RIFF0000WAVEfmt ";
        write_file(&dir.join("glow-0.gwav"), voice_bytes);
        write_file(
            &dir.join("glow-0.gtext"),
            format!(
                "{}\n{}\n",
                json!({
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "state": vocab::STATE_ANALYZED,
                        "input_size": voice_bytes.len(),
                    }
                }),
                json!({"timing": {"start": 3.0, "end": 4.2}, "text": "voice note line"})
            ),
        );
        media.push(json!({"kind": "voice", "file": "glow-0.gwav", "at_ms": 2000}));
        event_files.push(json!({
            "written": "glow-0.gwav",
            "size": voice_bytes.len(),
            "sha256": sha256_hex(voice_bytes),
        }));
    }

    for (idx, frame_name) in frame_files.iter().enumerate() {
        let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);
        write_file(&dir.join(frame_name), &jpg);
        let stem = frame_name.trim_end_matches(".gframe");
        write_file(
            &dir.join(format!("{stem}.gtext")),
            format!(
                "{}\n{}\n",
                json!({
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "handler": vocab::HANDLER_DEPICT,
                        "state": vocab::STATE_ANALYZED,
                        "input_size": jpg.len(),
                    }
                }),
                json!({"text": format!("camera frame description {idx}")})
            ),
        );
        media
            .push(json!({"kind": "rear", "file": frame_name, "at_ms": 5000 + (idx as u64) * 1000}));
        event_files.push(json!({
            "written": frame_name,
            "size": jpg.len(),
            "sha256": sha256_hex(&jpg),
        }));
    }

    let glow_doc = json!({
        "source": "glow",
        "owner": true,
        "id": glow_id,
        "opened_at": "2026-03-04T10:15:00.000Z",
        "duration_ms": 30000,
        "text": text,
        "typing_ms": [],
        "text_at_ms": (!text.is_empty()).then_some(1000),
        "media": media,
    });
    let glow_bytes = serde_json::to_vec(&glow_doc).unwrap();
    write_file(&dir.join("glow.json"), &glow_bytes);
    event_files.push(json!({
        "written": "glow.json",
        "size": glow_bytes.len(),
        "sha256": sha256_hex(&glow_bytes),
    }));
    write_file(
        &root.join("config/glow/received").join(glow_id),
        json!({
            "done": true,
            "day": day,
            "stream": stream,
            "key": key,
            "cid": cid,
        })
        .to_string(),
    );
    write_file(
        &dir.join("events.jsonl"),
        format!(
            "{}\n",
            json!({
                "record_type": "device_ingest",
                "record_version": 1,
                "outcome": "accepted",
                "protocol_version": 3,
                "cid": cid,
                "source": "glow",
                "stream": stream,
                "day": day,
                "segment": key,
                "files": event_files,
                "meta": {},
            })
        ),
    );
}

#[tokio::test]
async fn browser_day_covers_all_sources_exclusions_and_private_composite_suppression() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();

    // 1. Direct _default stream audio.
    write_file(
        &base.join("080000_300/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"08:00:10\",\"text\":\"direct stream hello\"}\n",
    );

    // 2. Named audio + location composite.
    write_file(
        &base.join("talk/090000_300/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"09:00:05\",\"text\":\"walk talk\"}\n",
    );
    write_file(
        &base.join("talk/090000_300/location.jsonl"),
        "{\"lat\":39.7,\"lon\":-105.0}\n{\"lat\":39.71,\"lon\":-105.01}\n",
    );

    // 3. Exact hour boundary moment photo (100000_0 -> hours[10], NOT hours[9]).
    let jpg = make_image_bytes(40, 30, ImageFormat::Jpeg);
    write_file(&base.join("photos/100000_0/original.jpg"), &jpg);
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );

    // 4. Private library photo alone -> excluded completely.
    write_file(&base.join("photos/100100_0/original.jpg"), &jpg);
    write_file(&base.join("photos/100100_0/library_photo_input.json"), "{}");

    // 5. Composite private library photo + independent audio recording ->
    //    segment visible for audio, but visual, "image" metadata, AND photo `image_meta.json` zone suppressed everywhere!
    write_file(&base.join("photos/100200_60/original.jpg"), &jpg);
    write_file(
        &base.join("photos/100200_60/library_photo_input.json"),
        "{}",
    );
    write_file(
        &base.join("photos/100200_60/image_meta.json"),
        r#"{"tz":"Europe/Berlin","utc_offset_seconds":3600,"caption":"PRIVATE"}"#,
    );
    write_file(&base.join("photos/100200_60/audio.wav"), b"RIFF0000WAVE");
    write_file(
        &base.join("photos/100200_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:02:04\",\"text\":\"audio beside private photo\"}\n",
    );

    // 5b. Composite private library photo + PENDING audio.wav (no audio.jsonl yet) ->
    //     must preserve types=["audio"], data_state={"audio":"pending"}, NEVER clobbered to "image"!
    write_file(&base.join("photos/100300_60/original.jpg"), &jpg);
    write_file(
        &base.join("photos/100300_60/library_photo_input.json"),
        "{}",
    );
    write_file(&base.join("photos/100300_60/audio.wav"), b"RIFF0000WAVE");

    // 5c. Composite photo flipped private AFTER photo_observation.json was written + audio.jsonl ->
    //     must strip "image" from types/data_state and omit visual completely!
    write_file(&base.join("photos/100400_60/original.jpg"), &jpg);
    write_file(
        &base.join("photos/100400_60/library_photo_result.json"),
        r#"{"status":"private"}"#,
    );
    write_photo_obs(
        &base.join("photos/100400_60"),
        day,
        "photos",
        "100400_60",
        "SECRET OBS",
    );
    write_file(&base.join("photos/100400_60/audio.wav"), b"RIFF0000WAVE");
    write_file(
        &base.join("photos/100400_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:04:02\",\"text\":\"audio beside flipped private photo\"}\n",
    );

    // 6. Browser segment (real producer segment_start + delta schema).
    write_file(
        &base.join("browser/110000_60/browser_example-com.jsonl"),
        concat!(
            "{\"t\":\"segment_start\",\"site\":\"example.com\",\"title\":\"Reference Docs\",\"blocks\":[{\"type\":\"paragraph\",\"text\":\"Snapshot docs paragraph\"}]}\n",
            "{\"t\":\"delta\",\"op\":\"add\",\"block\":{\"type\":\"paragraph\",\"text\":\"Reading docs delta\"}}\n"
        ),
    );

    // 6b. Non-import conversation sharing segment with genuine raw audio.wav -> preserves "audio"!
    write_file(
        &base.join("laptop/111500_60/claude_code_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({
                "first_sent_at": "2026-03-04T11:15:00Z",
                "last_sent_at": "2026-03-04T11:16:00Z",
            }),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T11:15:05Z", "text": "pair programming"})
        ),
    );
    write_file(&base.join("laptop/111500_60/audio.wav"), b"RIFF0000WAVE");

    // 7. Imported Obsidian date-only note -> timing: "date_only", start_sec: null, NOT in hours[0].
    write_file(
        &base.join("import.obsidian/000000_0/note_transcript.md"),
        "# Daily Note\n\nRemember to check the roof.\n",
    );

    // 8. Folder activity with facet badge and inline photo.
    let work_facet_path =
        solstone_core_journal_io::durability::facet_declaration_path(root, "work").unwrap();
    write_file(
        &work_facet_path,
        json!({
            "id": "550e8400-e29b-41d4-a716-446655440000",
            "title": "Work",
            "color": "#2266aa"
        })
        .to_string(),
    );
    write_file(
        &base.join("downloads/120000_300/sketch.png"),
        make_image_bytes(32, 32, ImageFormat::Png),
    );
    write_file(
        &base.join("downloads/120000_300/talents/folder_activity.json"),
        json!({
            "v": 1,
            "folder_id": "f1",
            "folder_name": "Downloads",
            "owner_facet": "work",
            "events": [{
                "key": "e1",
                "event": "added",
                "path": "sketch.png",
                "at": "2026-03-04T12:01:00Z",
                "at_ms": 1772625660000i64,
                "offset_ms": 60000,
                "kind": "photos",
                "landed_file": "sketch.png"
            }]
        })
        .to_string(),
    );

    // 10. Location-only segment.
    write_file(
        &base.join("phone/130000_60/location.jsonl"),
        "{\"lat\":39.7,\"lon\":-105.0}\n",
    );

    // 11. Excluded segments: tombstoned, staged removal, calendar-only, mcp.agent,
    //     active apple_health body.jsonl, active strava workout.json.
    write_file(
        &base.join("talk/140000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"14:00:01\",\"text\":\"deleted\"}\n",
    );
    write_file(
        &base.join("talk/140000_60/tombstone.json"),
        r#"{"deleted":true}"#,
    );

    write_file(
        &base.join("talk/140500_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"14:05:01\",\"text\":\"staged\"}\n",
    );
    fs::create_dir_all(base.join(format!(
        "talk/{}140500_60",
        solstone_core_format::segment::STAGED_REMOVAL_PREFIX
    )))
    .unwrap();

    write_file(&base.join("calendar/150000_60/calendar_work.jsonl"), "{}\n");
    write_file(&base.join("mcp.agent/151000_60/note.md"), "agent scratch\n");
    write_file(
        &base.join("import.apple_health/152000_60/body.jsonl"),
        "{}\n",
    );
    write_file(&base.join("import.strava/153000_60/workout.json"), "{}\n");

    let (status, body, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["day"], day);
    assert_eq!(body["owner_timezone"], "UTC");
    assert_eq!(body["has_location"], true);
    assert_eq!(body["date_only_count"], 1);
    assert!(body["revision"].as_str().unwrap().starts_with("v1:"));

    let segments = body["segments"].as_array().unwrap();
    let keys: Vec<(&str, &str)> = segments
        .iter()
        .map(|s| (s["stream"].as_str().unwrap(), s["key"].as_str().unwrap()))
        .collect();

    assert!(keys.contains(&("_default", "080000_300")));
    assert!(keys.contains(&("talk", "090000_300")));
    assert!(keys.contains(&("photos", "100000_0")));
    assert!(
        !keys.contains(&("photos", "100100_0")),
        "private photo excluded"
    );
    assert!(
        keys.contains(&("photos", "100200_60")),
        "composite private photo with audio stays visible"
    );
    assert!(keys.contains(&("browser", "110000_60")));
    assert!(keys.contains(&("downloads", "120000_300")));
    assert!(keys.contains(&("phone", "130000_60")));
    assert!(keys.contains(&("import.obsidian", "000000_0")));

    // Excluded items must not appear.
    for excluded in [
        ("talk", "140000_60"),
        ("talk", "140500_60"),
        ("calendar", "150000_60"),
        ("mcp.agent", "151000_60"),
        ("import.apple_health", "152000_60"),
        ("import.strava", "153000_60"),
    ] {
        assert!(!keys.contains(&excluded), "must exclude {excluded:?}");
    }

    // Composite private photo + audio must suppress `visual` AND strip `"image"` metadata everywhere.
    let priv_comp = segments
        .iter()
        .find(|s| s["stream"] == "photos" && s["key"] == "100200_60")
        .unwrap();
    assert!(
        priv_comp.get("visual").is_none(),
        "private composite must omit visual: {priv_comp}"
    );
    assert!(
        priv_comp.get("capture_zone").is_none(),
        "private composite must never leak photo image_meta.json capture_zone: {priv_comp}"
    );
    assert!(
        body.get("zones").is_none(),
        "private photo image_meta.json must never leak into day.zones: {body}"
    );
    assert!(priv_comp["data_state"].get("image").is_none());

    let priv_pending = segments
        .iter()
        .find(|s| s["stream"] == "photos" && s["key"] == "100300_60")
        .unwrap();
    assert_eq!(priv_pending["types"], json!(["audio"]), "{priv_pending}");
    assert_eq!(
        priv_pending["data_state"],
        json!({"audio": "pending"}),
        "{priv_pending}"
    );
    assert!(priv_pending.get("visual").is_none());

    let priv_flipped = segments
        .iter()
        .find(|s| s["stream"] == "photos" && s["key"] == "100400_60")
        .unwrap();
    assert_eq!(priv_flipped["types"], json!(["audio"]), "{priv_flipped}");
    assert_eq!(
        priv_flipped["data_state"],
        json!({"audio": "analyzed"}),
        "{priv_flipped}"
    );
    assert!(priv_flipped.get("visual").is_none());

    // Confirm browser/window returns preview_state == "pending" for 100300_60 and no SECRET OBS for 100400_60.
    let priv_picks = crate::browser::percent_encode_query_value(
        r#"[["photos","100300_60"],["photos","100400_60"]]"#,
    );
    let (sp_priv, bp_priv, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={priv_picks}"),
    )
    .await;
    assert_eq!(sp_priv, StatusCode::OK, "{bp_priv}");
    assert_eq!(bp_priv["items"][0]["preview_state"], "pending", "{bp_priv}");
    assert_eq!(bp_priv["items"][0]["lines"].as_array().unwrap().len(), 0);
    assert_eq!(
        bp_priv["items"][1]["lines"][0]["text"],
        "audio beside flipped private photo"
    );

    // Non-import conversation with genuine raw audio.wav preserves BOTH messages and audio.
    let laptop_seg = segments
        .iter()
        .find(|s| s["stream"] == "laptop" && s["key"] == "111500_60")
        .unwrap();
    assert!(
        laptop_seg["data_state"].get("messages").is_some()
            || laptop_seg["data_state"].get("conversation").is_some(),
        "expected conversation/messages state: {laptop_seg}"
    );
    assert!(
        laptop_seg["data_state"].get("audio").is_some(),
        "genuine audio.wav must preserve audio modality alongside conversation: {laptop_seg}"
    );

    for group in body["photo_groups"].as_array().unwrap() {
        for member in group["members"].as_array().unwrap() {
            assert_ne!(
                member["key"], "100200_60",
                "private composite in photo_groups"
            );
            assert_ne!(
                member["key"], "100300_60",
                "private pending composite in photo_groups"
            );
            assert_ne!(
                member["key"], "100400_60",
                "private flipped composite in photo_groups"
            );
        }
    }

    // Sparse fields omitted when empty/false/null.
    let direct_seg = segments
        .iter()
        .find(|s| s["stream"] == "_default" && s["key"] == "080000_300")
        .unwrap();
    assert_eq!(direct_seg["stream_layout"], "direct");
    assert!(direct_seg.get("folder").is_none());
    assert!(direct_seg.get("capture_zone").is_none());
    assert!(direct_seg.get("location_only").is_none());
    assert!(direct_seg.get("holds_location").is_none());
    assert!(direct_seg.get("visual").is_none());

    // Date-only note has null start_sec/end_sec and is excluded from hours[0].
    let note_seg = segments
        .iter()
        .find(|s| s["stream"] == "import.obsidian" && s["key"] == "000000_0")
        .unwrap();
    assert_eq!(note_seg["timing"], "date_only");
    assert!(note_seg["start_sec"].is_null());
    assert!(note_seg["end_sec"].is_null());
    let hours = body["hours"].as_array().unwrap();
    assert_eq!(hours.len(), 24);
    assert_eq!(
        hours[0]["count"], 0,
        "date_only must never plot in hours[0]"
    );
    assert_eq!(hours[9]["count"], 1, "100000_0 must NOT count in hours[9]");
    assert_eq!(
        hours[10]["first_visual"]["key"], "100000_0",
        "100000_0 counts in hours[10]"
    );

    // Folder inline still + facet badge.
    let folder_seg = segments
        .iter()
        .find(|s| s["stream"] == "downloads" && s["key"] == "120000_300")
        .unwrap();
    assert_eq!(folder_seg["folder"]["facet"]["name"], "work");
    assert_eq!(folder_seg["visual"]["kind"], "photo");
    assert_eq!(folder_seg["visual"]["file"], "sketch.png");

    // Location-only segment present with location_only: true & readings count.
    let loc_seg = segments
        .iter()
        .find(|s| s["stream"] == "phone" && s["key"] == "130000_60")
        .unwrap();
    assert_eq!(loc_seg["location_only"], true);
    assert_eq!(loc_seg["location_readings"], 1);

    // Ambiguous named `_default` directory fails closed across all 4 endpoints.
    fs::create_dir_all(base.join("_default/090000_60")).unwrap();
    let (s_day, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_day, StatusCode::INTERNAL_SERVER_ERROR);
    let (s_win, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks=%5B%5B%22talk%22%2C%22090000_300%22%5D%5D"),
    )
    .await;
    assert_eq!(s_win, StatusCode::INTERNAL_SERVER_ERROR);
    let (s_cmp, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=540&to_min=660"),
    )
    .await;
    assert_eq!(s_cmp, StatusCode::INTERNAL_SERVER_ERROR);
    let (s_th, _, _) = get_raw(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/thumb/{day}/photos/100000_0?file=original.jpg&w=160"
        ),
        &[],
    )
    .await;
    assert_eq!(s_th, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn browser_day_timing_timezone_and_capture_zone_invariants() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    // Pacific/Honolulu is UTC-10 with no DST.
    write_journal_config(root, "Pacific/Honolulu");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();

    // 1. Timed ChatGPT conversation: 2026-03-04T21:30:00Z = 11:30:00 Honolulu,
    //    to 2026-03-04T22:00:00Z = 12:00:00 Honolulu.
    write_file(
        &base.join("import.chatgpt/000000_0/imported_audio.jsonl"),
        format!(
            "{}\n{}\n",
            json!({
                "source": "chatgpt",
                "first_sent_at": "2026-03-04T21:30:00Z",
                "last_sent_at": "2026-03-04T22:00:00Z",
            }),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T21:30:00Z", "text": "hello honolulu"})
        ),
    );

    // 2. Cross-midnight timed conversation filed on 2026-03-04:
    //    2026-03-04T09:00:00Z = 2026-03-03 23:00 Honolulu -> clamps start_sec to 0;
    //    2026-03-04T12:15:00Z = 2026-03-04 02:15 Honolulu -> end_sec = 8100.
    write_file(
        &base.join("import.claude/000000_1/imported_audio.jsonl"),
        format!(
            "{}\n{}\n",
            json!({
                "source": "claude",
                "first_sent_at": "2026-03-04T09:00:00Z",
                "last_sent_at": "2026-03-04T12:15:00Z",
            }),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T12:15:00Z", "text": "late night chat"})
        ),
    );

    // 3. Untimed conversation -> date_only.
    write_file(
        &base.join("import.gemini/000000_2/imported_audio.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"source": "gemini", "untimed": true}),
            json!({"start": "00:00:00", "text": "untimed chat"})
        ),
    );

    // 4. Away-clock segment (Asia/Tokyo) vs home-clock segment (Pacific/Honolulu).
    write_file(
        &base.join("talk/140000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"14:00:01\",\"text\":\"tokyo talk\"}\n",
    );
    write_file(
        &base.join("talk/140000_60/events.jsonl"),
        format!(
            "{}\n",
            json!({
                "record_type": "device_ingest",
                "record_version": 1,
                "outcome": "accepted",
                "protocol_version": 3,
                "cid": "cid-zone-1",
                "source": "talk",
                "stream": "talk",
                "day": day,
                "segment": "140000_60",
                "files": [],
                "meta": { "tz": "Asia/Tokyo", "utc_offset_seconds": 32400 }
            })
        ),
    );

    write_file(
        &base.join("talk/150000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"15:00:01\",\"text\":\"home talk\"}\n",
    );
    write_file(
        &base.join("talk/150000_60/events.jsonl"),
        format!(
            "{}\n",
            json!({
                "record_type": "device_ingest",
                "record_version": 1,
                "outcome": "accepted",
                "protocol_version": 3,
                "cid": "cid-zone-2",
                "source": "talk",
                "stream": "talk",
                "day": day,
                "segment": "150000_60",
                "files": [],
                "meta": { "tz": "Pacific/Honolulu", "utc_offset_seconds": -36000 }
            })
        ),
    );

    // 5. Imported photo with differing capture timezone in `image_meta.json` and NO `events.jsonl`.
    write_file(
        &base.join("import.image/160000_0/original.jpg"),
        make_image_bytes(32, 24, ImageFormat::Jpeg),
    );
    write_file(
        &base.join("import.image/160000_0/image_meta.json"),
        r#"{"tz":"Europe/Paris","utc_offset_seconds":3600}"#,
    );
    write_file(
        &base.join("import.image/160000_0/image_transcript.md"),
        "> [image description — model]\n> Paris view\n",
    );

    // 6. Earlier `location_only` segment in Europe/London at 08:00 -> must sort BEFORE Tokyo (14:00)
    //    and Paris (16:00) in `day.zones.zones` (exact sorted chronological first-appearance order!).
    write_file(
        &base.join("phone/080000_60/location.jsonl"),
        "{\"lat\":51.5,\"lon\":-0.12}\n",
    );
    write_file(
        &base.join("phone/080000_60/events.jsonl"),
        format!(
            "{}\n",
            json!({
                "record_type": "device_ingest",
                "record_version": 1,
                "outcome": "accepted",
                "protocol_version": 3,
                "cid": "cid-zone-loc",
                "source": "location",
                "stream": "phone",
                "day": day,
                "segment": "080000_60",
                "files": [],
                "meta": { "tz": "Europe/London", "utc_offset_seconds": 0 }
            })
        ),
    );

    let (status, body, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["owner_timezone"], "Pacific/Honolulu");
    assert_eq!(body["date_only_count"], 1);
    assert_eq!(body["zones"]["all"], false);
    let zone_labels: Vec<&str> = body["zones"]["zones"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|z| z["label"].as_str())
        .collect();
    assert_eq!(
        zone_labels,
        vec!["London", "Tokyo", "Paris"],
        "day.zones.zones must follow sorted chronological segment order: {body}"
    );

    let segs = body["segments"].as_array().unwrap();
    let paris = segs
        .iter()
        .find(|s| s["stream"] == "import.image" && s["key"] == "160000_0")
        .unwrap();
    assert_eq!(paris["capture_zone"]["label"], "Paris", "{paris}");
    assert_eq!(paris["capture_zone"]["tz"], "Europe/Paris");
    assert_eq!(crate::browser::format_hhmmss(86_405), "000005");
    let gpt = segs
        .iter()
        .find(|s| s["stream"] == "import.chatgpt")
        .unwrap();
    assert_eq!(gpt["timing"], "span");
    assert_eq!(gpt["start_sec"], 11 * 3600 + 30 * 60);
    assert_eq!(gpt["end_sec"], 12 * 3600);

    let claude = segs
        .iter()
        .find(|s| s["stream"] == "import.claude")
        .unwrap();
    assert_eq!(claude["timing"], "span");
    assert_eq!(claude["start_sec"], 0);
    assert_eq!(claude["end_sec"], 2 * 3600 + 15 * 60);

    let gemini = segs
        .iter()
        .find(|s| s["stream"] == "import.gemini")
        .unwrap();
    assert_eq!(gemini["timing"], "date_only");
    assert!(gemini["start_sec"].is_null());

    let away = segs.iter().find(|s| s["key"] == "140000_60").unwrap();
    assert_eq!(away["capture_zone"]["label"], "Tokyo");
    assert_eq!(away["capture_zone"]["tz"], "Asia/Tokyo");
    let home = segs.iter().find(|s| s["key"] == "150000_60").unwrap();
    assert!(home.get("capture_zone").is_none());
}

#[tokio::test]
async fn browser_day_photo_groups_still_kinds_and_video_exclusion() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);
    let png = make_image_bytes(32, 24, ImageFormat::Png);

    // Same-stream burst: 10:00:00 + 10:02:00 (120s gap -> merges) + 10:04:01 (121s gap -> splits).
    for key in ["100000_0", "100200_0", "100401_0"] {
        write_file(&base.join(format!("import.image/{key}/original.jpg")), &jpg);
        write_file(
            &base.join(format!("import.image/{key}/image_transcript.md")),
            "> [image description — model]\n> Photo burst frame\n",
        );
    }
    // Cross-stream photo at same second 10:00:00 -> must NOT merge with import.image.
    write_file(&base.join("photos/100000_0/original.jpg"), &jpg);
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    // import.image screenshot (`original.screenshot.png`) -> visual.kind == "screenshot".
    write_file(
        &base.join("import.image/110000_0/original.screenshot.png"),
        &png,
    );
    write_file(
        &base.join("import.image/110000_0/screenshot_transcript.md"),
        "> [image description — model]\n> Screenshot still\n",
    );
    // HEIC still -> thumb_url: null, raw_url populated.
    write_file(
        &base.join("import.image/120000_0/original.heic"),
        b"ftypheic",
    );
    write_file(
        &base.join("import.image/120000_0/image_transcript.md"),
        "> [image description — model]\n> HEIC photo\n",
    );
    // Video-only screencast -> visual: None.
    write_file(&base.join("desk/130000_60/screen.mp4"), b"ftypmp42");
    write_file(
        &base.join("desk/130000_60/screen.jsonl"),
        "{\"raw\":\"screen.mp4\"}\n{\"timestamp\":5.0,\"content\":{\"window_title\":\"Editor\"}}\n",
    );

    let (status, body, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let groups = body["photo_groups"].as_array().unwrap();
    let burst = groups
        .iter()
        .find(|g| g["id"] == "import.image:100000_0")
        .unwrap();
    assert_eq!(
        burst["count"], 2,
        "120s gap merges, 121s splits: {groups:?}"
    );
    assert_eq!(burst["kind"], "photo");
    let split = groups
        .iter()
        .find(|g| g["id"] == "import.image:100401_0")
        .unwrap();
    assert_eq!(split["count"], 1);
    let photos_same_sec = groups
        .iter()
        .find(|g| g["id"] == "photos:100000_0")
        .unwrap();
    assert_eq!(photos_same_sec["count"], 1, "cross-stream never merges");

    let segs = body["segments"].as_array().unwrap();
    let img_shot = segs
        .iter()
        .find(|s| s["stream"] == "import.image" && s["key"] == "110000_0")
        .unwrap();
    assert_eq!(img_shot["visual"]["kind"], "screenshot");
    let heic = segs
        .iter()
        .find(|s| s["stream"] == "import.image" && s["key"] == "120000_0")
        .unwrap();
    assert!(heic["visual"]["thumb_url"].is_null());
    assert!(
        heic["visual"]["raw_url"]
            .as_str()
            .unwrap()
            .ends_with("original.heic")
    );
    let video = segs
        .iter()
        .find(|s| s["stream"] == "desk" && s["key"] == "130000_60")
        .unwrap();
    assert!(video.get("visual").is_none());
}

#[tokio::test]
async fn browser_day_cache_invalidation_on_in_place_edits_and_retirement() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);

    write_file(&base.join("photos/100000_0/original.jpg"), &jpg);
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    write_file(
        &base.join("talk/110000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"11:00:01\",\"text\":\"hello\"}\n",
    );

    let (s1, b1, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s1, StatusCode::OK);
    let rev1 = b1["revision"].as_str().unwrap().to_owned();
    assert_eq!(b1["segments"].as_array().unwrap().len(), 2);

    // Warm read returns identical revision.
    let (_, b1_warm, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(b1_warm["revision"], rev1);

    // In-place privacy flip on library_photo_result.json -> immediately invalidates!
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"private"}"#,
    );
    let (_, b2, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    let rev2 = b2["revision"].as_str().unwrap().to_owned();
    assert_ne!(rev2, rev1);
    assert_eq!(b2["segments"].as_array().unwrap().len(), 1);

    // In-place config/journal.json owner_timezone change -> immediately invalidates!
    write_journal_config(root, "Europe/London");
    let (_, b3, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    let rev3 = b3["revision"].as_str().unwrap().to_owned();
    assert_ne!(rev3, rev2);
    assert_eq!(b3["owner_timezone"], "Europe/London");

    // In-place real HealthEvent::SenseComplete in health/events.jsonl ->
    // immediately invalidates cache AND transitions `think` from "awaiting" to "thought"!
    let talk_before = b3["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "talk" && s["key"] == "110000_60")
        .unwrap();
    assert_eq!(talk_before["think"], "awaiting", "{talk_before}");

    write_file(
        &base.join("health/events.jsonl"),
        format!(
            "{}\n",
            json!({
                "ts": 1_772_650_000_000i64,
                "event": "sense.complete",
                "mode": "segment",
                "stream": "talk",
                "segment": "110000_60",
                "density": "idle"
            })
        ),
    );
    let (_, b4, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_ne!(b4["revision"].as_str().unwrap(), rev3);
    let talk_after = b4["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "talk" && s["key"] == "110000_60")
        .unwrap();
    assert_eq!(talk_after["think"], "thought", "{talk_after}");

    // Unresolved `owner_facet` slug on a folder segment: creating the facet declaration
    // later WITHOUT touching `chronicle/{day}` must immediately invalidate DAY_CACHE!
    write_file(
        &base.join("downloads/120000_60/talents/folder_activity.json"),
        json!({
            "v": 1,
            "folder_id": "f_later",
            "folder_name": "LaterBox",
            "owner_facet": "later",
            "events": [{
                "key": "e1",
                "event": "added",
                "path": "doc.txt",
                "at": "2026-03-04T12:00:05Z",
                "at_ms": 1_772_625_605_000i64,
                "offset_ms": 5000
            }]
        })
        .to_string(),
    );
    let (_, b_fac0, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    let rev_fac0 = b_fac0["revision"].as_str().unwrap().to_owned();
    let dl0 = b_fac0["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "downloads")
        .unwrap();
    assert!(dl0["folder"].get("facet").is_none(), "{dl0}");

    let later_facet_path =
        solstone_core_journal_io::durability::facet_declaration_path(root, "later").unwrap();
    write_file(
        &later_facet_path,
        json!({
            "id": "550e8400-e29b-41d4-a716-446655440099",
            "title": "Later",
            "color": "#33aa66"
        })
        .to_string(),
    );
    let (_, b_fac1, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_ne!(b_fac1["revision"].as_str().unwrap(), rev_fac0);
    let dl1 = b_fac1["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "downloads")
        .unwrap();
    assert_eq!(dl1["folder"]["facet"]["name"], "later", "{dl1}");

    // Email `items/<id>/state.json` settlement beside retained `att_<id>.pdf`:
    // updating `items/<id>/state.json` WITHOUT touching the segment dir or `items/`
    // must immediately invalidate DAY_CACHE and clear `data_state["attachments"]`!
    let att_id = "cd".repeat(32);
    write_file(
        &base.join("import.email/121500_60/conversation_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({
                "source": "email",
                "first_sent_at": "2026-03-04T12:15:00Z",
                "last_sent_at": "2026-03-04T12:15:30Z"
            }),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T12:15:00Z", "subject": "Invoice", "text": "See attached"})
        ),
    );
    write_file(
        &base.join(format!("import.email/121500_60/att_{att_id}.pdf")),
        b"%PDF-1.4\n",
    );
    write_file(
        &base.join(format!("import.email/121500_60/items/{att_id}/input.json")),
        json!({ "keep_original": true }).to_string(),
    );
    let (_, b_att0, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    let rev_att0 = b_att0["revision"].as_str().unwrap().to_owned();
    let email0 = b_att0["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "import.email" && s["key"] == "121500_60")
        .unwrap();
    assert_eq!(email0["data_state"]["attachments"], "pending", "{email0}");

    write_file(
        &base.join(format!("import.email/121500_60/items/{att_id}/state.json")),
        json!({
            "state": "skipped",
            "settled": true,
            "keep_original": true
        })
        .to_string(),
    );
    let (_, b_att1, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_ne!(b_att1["revision"].as_str().unwrap(), rev_att0);
    let email1 = b_att1["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "import.email" && s["key"] == "121500_60")
        .unwrap();
    assert!(
        email1["data_state"].get("attachments").is_none(),
        "settled items/<id>/state.json must immediately clear pending attachments: {email1}"
    );

    // Warm a thumbnail too, then verify BOTH retire_calendar_root AND reset_calendar_while_held
    // clear both DAY_CACHE and THUMB_CACHE for this journal.
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    let (sth, _, _) = get_raw(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/thumb/{day}/photos/100000_0?file=original.jpg&w=160"
        ),
        &[],
    )
    .await;
    assert_eq!(sth, StatusCode::OK);
    let jroot = JournalRoot::open(root).unwrap();
    assert!(day_cache_len(jroot.identity()) >= 1);
    assert!(thumb_cache_stats(jroot.identity()).0 >= 1);
    crate::reset_calendar_while_held(root);
    assert_eq!(day_cache_len(jroot.identity()), 0);
    assert_eq!(thumb_cache_stats(jroot.identity()), (0, 0));

    // Re-warm and verify retire_calendar_root clears both caches too.
    let _ = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    let _ = get_raw(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/thumb/{day}/photos/100000_0?file=original.jpg&w=160"
        ),
        &[],
    )
    .await;
    assert!(day_cache_len(jroot.identity()) >= 1);
    assert!(thumb_cache_stats(jroot.identity()).0 >= 1);
    crate::retire_calendar_root(&jroot);
    assert_eq!(day_cache_len(jroot.identity()), 0);
    assert_eq!(thumb_cache_stats(jroot.identity()), (0, 0));
}

#[tokio::test]
async fn browser_window_modes_pagination_wire_order_and_boundary_overlap() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);

    // Span straddling 10:00 (09:55..10:05).
    write_file(
        &base.join("talk/095500_600/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"09:55:10\",\"text\":\"straddling ten\"}\n",
    );
    // Moment right at 10:00:00 (from_min=600 -> included; to_min=600 -> excluded).
    write_file(&base.join("photos/100000_0/original.jpg"), &jpg);
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    // Moment right at 11:00:00 (to_min=660 -> excluded).
    write_file(&base.join("photos/110000_0/original.jpg"), &jpg);
    write_file(
        &base.join("photos/110000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    // Second segment inside 10:00..11:00 for pagination.
    write_file(
        &base.join("talk/101000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:10:01\",\"text\":\"ten ten line\"}\n",
    );
    // Date-only note.
    write_file(
        &base.join("import.obsidian/000000_0/note_transcript.md"),
        "# Shelf Note\nBody line\n",
    );
    // Tombstoned segment for picks exclusion.
    write_file(
        &base.join("talk/102000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:20:01\",\"text\":\"deleted\"}\n",
    );
    write_file(&base.join("talk/102000_60/tombstone.json"), "{}");

    // 1. Window [600, 660) with limit=2 -> verifies overlap + raw JSON key order + pagination.
    let (st, p1, raw1) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=600&to_min=660&limit=2&max_lines=3"),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{p1}");
    let items_pos = raw1.find("\"items\"").unwrap();
    for key in [
        "\"returned\"",
        "\"total\"",
        "\"has_more\"",
        "\"next_cursor\"",
    ] {
        assert!(
            raw1.find(key).unwrap() < items_pos,
            "{key} must precede items on wire: {raw1}"
        );
    }
    assert_eq!(
        p1["total"], 3,
        "straddle + 100000_0 + 101000_60; 110000_0 excluded"
    );
    assert_eq!(p1["returned"], 2);
    assert_eq!(p1["has_more"], true);
    let cursor = p1["next_cursor"].as_str().unwrap();

    let (st2, p2, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=600&to_min=660&limit=2&cursor={cursor}"),
    )
    .await;
    assert_eq!(st2, StatusCode::OK);
    assert_eq!(p2["returned"], 1);
    assert_eq!(p2["has_more"], false);
    assert_eq!(p2["items"][0]["key"], "101000_60");

    // Moment at to_min=600 excluded from [540, 600).
    let (_, prev_hr, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=540&to_min=600"),
    )
    .await;
    assert!(
        prev_hr["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["key"] != "100000_0"),
        "moment at to_min*60 must be excluded"
    );

    // Same-minute evidence (10:00..10:01).
    let (_, same_min, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=600&to_min=601"),
    )
    .await;
    assert_eq!(same_min["total"], 2);

    // 2. mode=picks: timed + date-only + duplicate + tombstoned + missing -> deduped, order preserved.
    let picks = json!([
        ["import.obsidian", "000000_0"],
        ["talk", "101000_60"],
        ["import.obsidian", "000000_0"],
        ["talk", "102000_60"],
        ["talk", "195959_0"]
    ])
    .to_string();
    let picks_q = crate::browser::percent_encode_query_value(&picks);
    let (sp, bp, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={picks_q}"),
    )
    .await;
    assert_eq!(sp, StatusCode::OK, "{bp}");
    assert_eq!(bp["mode"], "picks");
    assert_eq!(bp["returned"], 2);
    assert_eq!(bp["items"][0]["stream"], "import.obsidian");
    assert_eq!(bp["items"][0]["timing"], "date_only");
    assert_eq!(bp["items"][1]["stream"], "talk");
    assert_eq!(bp["items"][1]["key"], "101000_60");

    // 25 picks rejected with 400; bad clock key rejected with 400.
    let too_many: Vec<[&str; 2]> = (0..25)
        .map(|i| ["talk", if i < 10 { "100000_0" } else { "100001_0" }])
        .collect();
    let too_many_q =
        crate::browser::percent_encode_query_value(&serde_json::to_string(&too_many).unwrap());
    let (s_25, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={too_many_q}"),
    )
    .await;
    assert_eq!(s_25, StatusCode::BAD_REQUEST);

    let bad_key_q = crate::browser::percent_encode_query_value(r#"[["talk","999999_0"]]"#);
    let (s_bk, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={bad_key_q}"),
    )
    .await;
    assert_eq!(s_bk, StatusCode::BAD_REQUEST);

    // "." and ".." streams rejected cleanly on picks and stream filters.
    for bad_picks in [r#"[["..","100000_0"]]"#, r#"[["." ,"100000_0"]]"#] {
        let q = crate::browser::percent_encode_query_value(bad_picks);
        let (s_bad, _, _) = get_json(
            test_router(root, now),
            &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={q}"),
        )
        .await;
        assert_eq!(s_bad, StatusCode::BAD_REQUEST, "{bad_picks}");
    }
    for bad_stream in [".", "..", ".hidden"] {
        let (s_bad, _, _) = get_json(
            test_router(root, now),
            &format!("/app/transcripts/api/browser/window/{day}?mode=window&stream={bad_stream}"),
        )
        .await;
        assert_eq!(s_bad, StatusCode::BAD_REQUEST, "{bad_stream}");
    }

    // 3. mode=hours & skip_visual_hours=1 (both unfiltered and with stream= filter).
    let (sh, bh, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=hours&skip_visual_hours=1"),
    )
    .await;
    assert_eq!(sh, StatusCode::OK);
    // Hour 10 and 11 have visuals, hour 9 does not.
    let hours_returned: Vec<u64> = bh["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["hour"].as_u64())
        .collect();
    assert_eq!(hours_returned, vec![9]);

    // With stream=photos, hours 10 and 11 have photos visuals -> skip_visual_hours=1 skips them!
    let (sh_f, bh_f, _) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/window/{day}?mode=hours&stream=photos&skip_visual_hours=1"
        ),
    )
    .await;
    assert_eq!(sh_f, StatusCode::OK);
    assert_eq!(
        bh_f["items"].as_array().unwrap().len(),
        0,
        "skip_visual_hours=1 must apply to filtered stream candidates: {bh_f}"
    );
    // With stream=talk, talk has NO visuals in hours 9 or 10 -> both hours stay!
    let (sh_t, bh_t, _) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/window/{day}?mode=hours&stream=talk&skip_visual_hours=1"
        ),
    )
    .await;
    assert_eq!(sh_t, StatusCode::OK);
    let talk_hours: Vec<u64> = bh_t["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["hour"].as_u64())
        .collect();
    assert_eq!(talk_hours, vec![9, 10]);

    // 4. mode=date_only.
    let (sd, bd, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=date_only"),
    )
    .await;
    assert_eq!(sd, StatusCode::OK);
    assert_eq!(bd["total"], 1);
    assert_eq!(bd["items"][0]["stream"], "import.obsidian");
}

#[tokio::test]
async fn browser_window_real_producer_formats_provenance_tabs_32kib_and_location() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);

    // 1. Real audio.jsonl: wall-clock "start" + "corrected" superseding "text"
    //    (JSONL verbatim punctuation/backslashes must NOT be unescaped).
    write_file(
        &base.join("talk/173300_300/audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.wav\"}\n",
            "{\"start\":\"17:33:12\",\"text\":\"raw wrong\",\"corrected\":\"corrected right \\\\. keep\"}\n"
        ),
    );

    // 2. Real Granola producer envelope (`{"granola": {...}, "granola_start_ms": ...}`):
    //    spoken + notes case, AND notes-only markdown fallback case (calendar_event title + *_markdown).
    write_file(
        &base.join("import.granola.not_abcdefghijk123/090000_300/audio.jsonl"),
        format!(
            "{}\n{}\n",
            json!({
                "granola": {
                    "title": "Design Sync",
                    "private_notes_text": "My own written note",
                    "summary_text": "AI recap paragraph",
                    "calendar_event": { "event_title": "Weekly" }
                },
                "granola_start_ms": 1_772_614_800_000i64
            }),
            json!({
                "start": "09:00:10",
                "source_ms": 1_772_614_810_000i64,
                "speaker": "Granola: Alex",
                "text": "Let us ship it"
            })
        ),
    );
    write_file(
        &base.join("import.granola.not_zzzzzzzzzzzz99/093000_300/audio.jsonl"),
        format!(
            "{}\n",
            json!({
                "granola": {
                    "calendar_event": { "event_title": "Sync Title" },
                    "private_notes_markdown": "## Notes\n- Follow up\\. Soon\\,",
                    "summary_markdown": "Summary\\, agreed\\."
                },
                "granola_start_ms": 1_772_616_600_000i64
            })
        ),
    );

    // 2b. Real Browser `browser_*.jsonl` schema:
    //     segment_start (title/site + blocks[]) + delta (op=add, block.text), AND URL-only fallback.
    write_file(
        &base.join("browser/094500_60/browser_docs-example.jsonl"),
        concat!(
            "{\"t\":\"segment_start\",\"site\":\"docs.example\",\"title\":\"API Guide\",\"url\":\"https://docs.example/api\",\"blocks\":[{\"type\":\"paragraph\",\"text\":\"First snapshot block\"}]}\n",
            "{\"t\":\"delta\",\"op\":\"add\",\"block\":{\"type\":\"paragraph\",\"text\":\"Added delta line\"}}\n"
        ),
    );
    write_file(
        &base.join("browser/095000_60/browser_url-only.jsonl"),
        "{\"t\":\"segment_start\",\"url\":\"https://docs.example/only-url\"}\n",
    );

    // 3. Real screen.jsonl float "timestamp" + talents/screen_text.md "## 00:15".
    write_file(
        &base.join("desk/100000_60/screen.jsonl"),
        concat!(
            "{\"raw\":\"screen.mp4\"}\n",
            "{\"timestamp\":15.2,\"content\":{\"window_title\":\"Cargo Build\"}}\n"
        ),
    );
    write_file(
        &base.join("desk/100000_60/talents/screen_text.md"),
        "> Redaction disclaimer\n\n## 00:25 · Editor\n- fn main() {}\n",
    );

    // 4. Standalone photo -> omits `tab`; unavailable image_transcript.md -> unavailable & lines=[].
    write_file(&base.join("import.image/110000_0/original.jpg"), &jpg);
    write_file(
        &base.join("import.image/110000_0/image_transcript.md"),
        "> [image description — model]\n> unavailable — no model configured\n",
    );

    // 4b. Legacy `image_transcript.md` (no `photo_observation.json`) with Markdown escapes AND
    //     a second `> [visible text — model-derived]` blockquote header -> must split cleanly into
    //     `extracted` + `described` and NEVER leak `[visible text — model-derived]`!
    write_file(&base.join("import.image/110500_0/original.jpg"), &jpg);
    write_file(
        &base.join("import.image/110500_0/image_transcript.md"),
        concat!(
            "> [image description — model-derived]\n",
            "> By the door\\. Two lines\\, black &amp; pale\\.\n",
            "\n",
            "> [visible text — model-derived]\n",
            "> EXIT 42\\, OPEN\n"
        ),
    );

    // 4c. Real photo pairing BOTH `photo_observation.json` AND `image_transcript.md` (with
    //     `> [visible text — model-derived]`): `photo_observation.json` is authoritative, so
    //     `image_transcript.md` must NOT produce duplicate or garbled lines!
    write_file(&base.join("import.image/110700_0/original.jpg"), &jpg);
    write_photo_obs(
        &base.join("import.image/110700_0"),
        day,
        "import.image",
        "110700_0",
        "Authoritative sunrise",
    );
    write_file(
        &base.join("import.image/110700_0/image_transcript.md"),
        concat!(
            "> [image description — model-derived]\n",
            "> Stale transcript description\n",
            "\n",
            "> [visible text — model-derived]\n",
            "> STALE VISIBLE TEXT\n"
        ),
    );

    // 4d. Tmux `screen.jsonl` negative-control security test: raw ANSI CSI/OSC, `\x1b[8m`
    //     concealed text, and CLI credentials (`--password`, Bearer JWT, `sk-proj-...`) must NEVER
    //     appear in `browser/window` OR `browser/compare`!
    write_file(
        &base.join("tmux_dev/110800_60/tmux_screen.jsonl"),
        format!(
            "{}\n{}\n",
            json!({ "raw": "tmux" }),
            json!({
                "timestamp": 4.0,
                "content": {
                    "tmux": {
                        "window": { "name": "\u{1b}[32mops\u{1b}[0m" },
                        "panes": [{
                            "active": true,
                            "content": "\u{1b}[31mdeploy\u{1b}[0m \u{1b}[8mCONCEALED_PIN_9999\u{1b}[28m curl -H \"Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.sigsecret1234567890\" --password supersecretpw sk-proj-abcdefghijklmnopqrstuvwxyz123456\n"
                        }]
                    }
                }
            })
        ),
    );

    // 5. Composite photo + audio -> emits `tab: "image"` on photo line.
    write_file(&base.join("photos/111000_60/original.jpg"), &jpg);
    write_file(
        &base.join("photos/111000_60/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    write_file(
        &base.join("photos/111000_60/image_meta.json"),
        r#"{"caption":"Harbor view"}"#,
    );
    write_file(
        &base.join("photos/111000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"11:10:02\",\"text\":\"looking at harbor\"}\n",
    );

    // 7. Activity-only folder -> omits `tab`.
    write_file(
        &base.join("downloads/113000_60/talents/folder_activity.json"),
        json!({
            "v": 1,
            "folder_id": "f2",
            "folder_name": "Inbox",
            "events": [{
                "key": "e1",
                "event": "added",
                "path": "report.pdf",
                "at": "2026-03-04T11:30:05Z",
                "at_ms": 1772623805000i64,
                "offset_ms": 5000
            }]
        })
        .to_string(),
    );

    // 8. Healthy >32 KiB JSONL with a 2-byte UTF-8 char (`é` = 0xC3 0xA9) deterministically
    //    straddling byte 32,768 (bytes 32,767..32,769) -> damaged: false!
    let mut big_jsonl = String::from("{\"raw\":\"audio.wav\"}\n");
    big_jsonl.push_str("{\"start\":\"12:00:01\",\"text\":\"first clean line\"}\n");
    let pad_line = "{\"start\":\"12:00:02\",\"text\":\"padding line for boundary test\"}\n";
    while big_jsonl.len() + pad_line.len() < 32_710 {
        big_jsonl.push_str(pad_line);
    }
    let split_prefix = "{\"start\":\"12:00:03\",\"text\":\"";
    let exact_ascii_pad = 32_767usize - (big_jsonl.len() + split_prefix.len());
    big_jsonl.push_str(split_prefix);
    big_jsonl.push_str(&"a".repeat(exact_ascii_pad));
    big_jsonl.push_str("é_after_cut\"}\n");
    assert!(
        std::str::from_utf8(&big_jsonl.as_bytes()[..32_768])
            .is_err_and(|e| e.error_len().is_none()),
        "fixture must split a multi-byte UTF-8 char right at byte 32,768"
    );
    write_file(&base.join("talk/120000_300/audio.jsonl"), &big_jsonl);

    // 9. Malformed complete JSONL line inside first 32 KiB -> damaged: true, sibling lines returned.
    write_file(&base.join("talk/121000_60/audio.wav"), b"RIFF0000WAVE");
    write_file(
        &base.join("talk/121000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"12:10:05\",\"text\":\"still readable\"}\n{broken json\n",
    );

    // 10. Composite analyzed audio + pending screen -> partial: true.
    write_file(
        &base.join("desk/122000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"12:20:01\",\"text\":\"audio ready\"}\n",
    );
    write_file(&base.join("desk/122000_60/screen.mp4"), b"ftypmp42");

    // 11. Private composite photo + audio -> suppresses photo caption completely!
    write_file(&base.join("photos/123000_60/original.jpg"), &jpg);
    write_file(
        &base.join("photos/123000_60/library_photo_input.json"),
        "{}",
    );
    write_file(
        &base.join("photos/123000_60/image_meta.json"),
        r#"{"caption":"SECRET PRIVATE CAPTION"}"#,
    );
    write_file(&base.join("photos/123000_60/audio.wav"), b"RIFF0000WAVE");
    write_file(
        &base.join("photos/123000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"12:30:02\",\"text\":\"public voice\"}\n",
    );

    // 12. Location-only segment without BuildRecord -> metadata_only, lines: [].
    write_file(
        &base.join("phone/130000_60/location.jsonl"),
        "{\"lat\":39.7,\"lon\":-105.0}\n",
    );

    // 13. Real CalendarNote JSONL inside a composite segment -> human-readable rendering, NEVER `{note:?}`!
    let cal_hex = "a".repeat(64);
    write_file(&base.join("talk/131000_300/audio.wav"), b"RIFF0000WAVE");
    write_file(
        &base.join(format!("talk/131000_300/calendar_{cal_hex}.jsonl")),
        format!(
            "{}\n",
            json!({
                "v": 1,
                "change": "added",
                "event": "evt-1",
                "occurrence": null,
                "changed_at": "2026-03-04T13:10:30Z",
                "calendar": "Work",
                "title": "Sprint Planning",
                "location": "Room 4",
                "notes": null,
                "url": null,
                "start": "2026-03-04T15:00:00Z",
                "end": "2026-03-04T16:00:00Z",
                "all_day": false,
                "time_zone": "UTC",
                "organizer": null,
                "attendees": [],
                "repeats": null
            })
        ),
    );

    // 14. Real `*_protected_video.jsonl` in a segment WITHOUT `*_desktop_activity.jsonl` ->
    //     reachable and labeled `modality: "protected_video"`.
    write_file(&base.join("desk/132000_60/screen.mp4"), b"ftypmp42");
    write_file(
        &base.join("desk/132000_60/132000_60_protected_video.jsonl"),
        format!(
            "{}\n",
            json!({
                "t": "protected_video",
                "ts": 1_772_630_400_000i64,
                "end_ts": 1_772_633_100_000i64,
                "service": "Netflix",
                "app": "Comet",
                "title": "Documentary"
            })
        ),
    );

    // 14b. `*_desktop_activity.jsonl`: what was open; whether the computer was in use when that's
    //      all there is; and nothing for a record that only says what couldn't be told.
    let activity = |kind: &str, extra: Value| {
        let mut record = json!({
            "v": 1, "t": "desktop_activity", "kind": kind, "method": "test",
            "ts": 1_772_630_400_000i64, "end_ts": 1_772_630_460_000i64
        });
        record
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        format!("{record}\n")
    };
    let unavailable = activity(
        "availability",
        json!({"capability": "foreground", "status": "unavailable"}),
    );
    let in_use = activity("activity", json!({"state": "active"}));
    for (key, records) in [
        (
            "132200_60",
            format!(
                "{in_use}{}{}",
                activity(
                    "foreground",
                    json!({"app": "Writer", "title": "garden `plan`"})
                ),
                activity("terminal", json!({"exe": "zsh", "cwd": "/home/pat/seeds"})),
            ),
        ),
        ("132400_60", format!("{unavailable}{in_use}")),
        ("132600_60", unavailable.clone()),
    ] {
        write_file(&base.join(format!("desk/{key}/screen.mp4")), b"ftypmp42");
        write_file(
            &base.join(format!("desk/{key}/{key}_desktop_activity.jsonl")),
            records,
        );
    }

    // 15. Folder activity >32 KiB -> falls back cleanly to `seg.folder` summary instead of empty lines!
    let huge_events: Vec<Value> = (0..220)
        .map(|idx| {
            json!({
                "key": format!("e{idx}"),
                "event": "added",
                "path": format!("nested/subdir/file_with_long_name_{idx:04}.txt"),
                "at": "2026-03-04T13:30:05Z",
                "at_ms": 1_772_631_005_000i64 + idx * 1000,
                "offset_ms": 5000 + idx * 1000
            })
        })
        .collect();
    let huge_folder_json = json!({
        "v": 1,
        "folder_id": "f_big",
        "folder_name": "BigDrop",
        "events": huge_events
    })
    .to_string();
    assert!(huge_folder_json.len() > 32_768);
    write_file(
        &base.join("downloads/133000_60/talents/folder_activity.json"),
        &huge_folder_json,
    );

    // 16. Wordless >160-char line -> truncated strictly to `<= 160` chars ending with '…'.
    let wordless = "x".repeat(250);
    write_file(
        &base.join("talk/134000_60/audio.jsonl"),
        format!("{{\"raw\":\"audio.wav\"}}\n{{\"start\":\"13:40:01\",\"text\":\"{wordless}\"}}\n"),
    );

    // 17. Unclaimed image segment alongside an unrelated `.jsonl` (`p0000_abc.jsonl`):
    //     extract_photo_preview must NOT misattribute non-image sidecar rows as VLM descriptions!
    write_file(&base.join("misc/135000_60/photo.jpg"), &jpg);
    write_file(
        &base.join("misc/135000_60/p0000_abc.jsonl"),
        "{\"text\":\"should never be attributed to image\"}\n",
    );

    // 18. Custom image-only non-folder segment (`misc/135500_0/photo.jpg` + `photo.jsonl`):
    //     matches `transcripts.js:isPhotoSegment`/`buildTabBar` by omitting `tab`.
    write_file(&base.join("misc/135500_0/photo.jpg"), &jpg);
    write_file(
        &base.join("misc/135500_0/photo.jsonl"),
        "{\"_solstone_processing\":{\"state\":\"analyzed\",\"handler\":\"depict\"}}\n{\"text\":\"Custom stream still description\"}\n",
    );

    // 19. Non-import markdown transcripts (`_default/*/meeting_transcript.md`, `desk/*/meeting_transcript.md`),
    //     deterministic `home_transcript.md`, and watched-folder `document_transcript.md`.
    write_file(
        &base.join("140000_60/meeting_transcript.md"),
        "# Direct Meeting\nDiscussed roadmap milestones.\n",
    );
    write_file(
        &base.join("desk/140500_60/meeting_transcript.md"),
        "# Desk Meeting\nReviewed latency budgets.\n",
    );
    write_file(
        &base.join("home/141000_60/home_transcript.md"),
        "# Home Entry\nFront door unlocked.\n",
    );
    write_file(
        &base.join("downloads/141500_60/document_transcript.md"),
        "# Contract Draft\nClause one summary.\n",
    );
    write_file(
        &base.join("downloads/141500_60/talents/folder_activity.json"),
        json!({
            "v": 1,
            "folder_id": "f_doc",
            "folder_name": "Contracts",
            "events": [{
                "key": "e1",
                "event": "added",
                "path": "draft.pdf",
                "at": "2026-03-04T14:15:05Z",
                "at_ms": 1_772_633_705_000i64,
                "offset_ms": 5000,
                "kind": "documents",
                "landed_file": "document_transcript.md"
            }]
        })
        .to_string(),
    );

    // 20. Real `import.email` producer shape: `"subject"` on turn rows (deduped across turns).
    write_file(
        &base.join("import.email/142000_60/conversation_transcript.jsonl"),
        format!(
            "{}\n{}\n{}\n",
            json!({
                "source": "email",
                "first_sent_at": "2026-03-04T14:20:00Z",
                "last_sent_at": "2026-03-04T14:21:00Z"
            }),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T14:20:00Z", "subject": "Q1 Budget", "speaker": "Pat", "text": "Attached numbers"}),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T14:21:00Z", "subject": "Q1 Budget", "speaker": "Lee", "text": "Looks good"})
        ),
    );

    let (st, body, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=0&to_min=1440&limit=60&max_lines=3"),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    let items = body["items"].as_array().unwrap();
    let find = |stream: &str, key: &str| {
        items
            .iter()
            .find(|i| i["stream"] == stream && i["key"] == key)
            .unwrap_or_else(|| panic!("missing {stream}/{key} in {items:?}"))
    };

    // Check 1: audio wall-clock + corrected (JSONL backslashes preserved verbatim).
    let a = find("talk", "173300_300");
    assert_eq!(a["lines"][0]["text"], "corrected right \\. keep");
    assert_eq!(a["lines"][0]["clock"], "173312");
    assert_eq!(a["lines"][0]["offset_sec"], 12);
    assert_eq!(a["lines"][0]["tab"], "audio");
    assert_eq!(a["lines"][0]["provenance"], "recorded");

    // Check 2: Real Granola envelope (spoken + notes, AND notes-only markdown fallback).
    let g = find("import.granola.not_abcdefghijk123", "090000_300");
    assert_eq!(g["lines"][0]["text"], "Design Sync");
    assert_eq!(g["lines"][0]["provenance"], "metadata");
    assert_eq!(g["lines"][0]["tab"], "transcript");
    assert_eq!(g["lines"][1]["text"], "Granola: Alex: Let us ship it");
    assert_eq!(g["lines"][1]["provenance"], "recorded");
    assert_eq!(g["lines"][1]["tab"], "transcript");
    assert_eq!(g["lines"][2]["text"], "My own written note");
    assert_eq!(g["lines"][2]["provenance"], "recorded");
    assert!(
        g["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["tab"] != "audio"),
        "Granola must never emit tab=audio"
    );

    let g_notes = find("import.granola.not_zzzzzzzzzzzz99", "093000_300");
    assert_eq!(g_notes["preview_state"], "ready", "{g_notes}");
    assert_eq!(g_notes["lines"][0]["text"], "Sync Title");
    assert_eq!(g_notes["lines"][0]["provenance"], "metadata");
    assert_eq!(g_notes["lines"][1]["text"], "Notes Follow up. Soon,");
    assert_eq!(g_notes["lines"][1]["provenance"], "recorded");
    assert_eq!(g_notes["lines"][2]["text"], "Summary, agreed.");
    assert_eq!(g_notes["lines"][2]["provenance"], "described");
    assert!(
        g_notes["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["tab"] == "transcript")
    );

    // Check 2b: Real Browser `segment_start` blocks + `delta` + URL-only fallback.
    let br = find("browser", "094500_60");
    assert_eq!(br["lines"][0]["text"], "API Guide (docs.example)");
    assert_eq!(br["lines"][0]["tab"], "browser");
    assert_eq!(br["lines"][1]["text"], "First snapshot block");
    assert_eq!(br["lines"][2]["text"], "Added delta line");
    let br_url = find("browser", "095000_60");
    assert_eq!(br_url["lines"][0]["text"], "https://docs.example/only-url");
    assert_eq!(br_url["lines"][0]["tab"], "browser");

    // Check 3: screen.jsonl float timestamp + screen_text.md ## MM:SS.
    let sc = find("desk", "100000_60");
    assert_eq!(sc["lines"][0]["text"], "Cargo Build");
    assert_eq!(sc["lines"][0]["offset_sec"], 15);
    assert_eq!(sc["lines"][0]["clock"], "100015");
    assert_eq!(sc["lines"][0]["tab"], "screen");
    assert_eq!(sc["lines"][0]["provenance"], "extracted");
    assert_eq!(sc["lines"][1]["text"], "fn main() {}");
    assert_eq!(sc["lines"][1]["offset_sec"], 25);
    assert_eq!(sc["lines"][1]["clock"], "100025");
    assert_eq!(sc["lines"][1]["tab"], "md-screen_text");

    // Check 4: standalone photo unavailable placeholder, legacy split description+visible_text,
    // authoritative photo_observation.json + image_transcript.md pairing, and tmux ANSI/secret redaction.
    let ph = find("import.image", "110000_0");
    assert_eq!(ph["preview_state"], "unavailable");
    assert_eq!(ph["lines"].as_array().unwrap().len(), 0);
    let ph_esc = find("import.image", "110500_0");
    assert_eq!(ph_esc["lines"][0]["text"], "EXIT 42, OPEN", "{ph_esc}");
    assert_eq!(ph_esc["lines"][0]["provenance"], "extracted");
    assert_eq!(
        ph_esc["lines"][1]["text"],
        "By the door. Two lines, black & pale."
    );
    assert_eq!(ph_esc["lines"][1]["provenance"], "described");
    assert!(
        ph_esc["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| !l["text"].as_str().unwrap().contains("visible text"))
    );
    assert!(ph_esc["lines"][0].get("tab").is_none());

    let ph_obs = find("import.image", "110700_0");
    assert_eq!(
        ph_obs["lines"].as_array().unwrap().len(),
        1,
        "photo_observation.json must be authoritative (no stale image_transcript.md duplication): {ph_obs}"
    );
    assert_eq!(ph_obs["lines"][0]["text"], "Authoritative sunrise");
    assert_eq!(ph_obs["lines"][0]["provenance"], "described");

    let tmux_item = find("tmux_dev", "110800_60");
    let tmux_text = tmux_item["lines"][0]["text"].as_str().unwrap();
    assert!(tmux_text.contains("ops: deploy"), "{tmux_text}");
    for forbidden in [
        "\u{1b}",
        "[31m",
        "[32m",
        "CONCEALED_PIN_9999",
        "supersecretpw",
        "sigsecret1234567890",
        "sk-proj-abc",
    ] {
        assert!(
            !tmux_text.contains(forbidden),
            "tmux window preview leaked {forbidden:?}: {tmux_text}"
        );
    }
    // Also verify tmux redaction on `browser/compare`!
    let (sc_tmux, bc_tmux, _) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/compare/{day}?from_min=660&to_min=720&stream=tmux_dev"
        ),
    )
    .await;
    assert_eq!(sc_tmux, StatusCode::OK, "{bc_tmux}");
    let cmp_tmux_text = bc_tmux["days"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["day"] == day)
        .unwrap()["cues"][0]["text"]
        .as_str()
        .unwrap();
    for forbidden in [
        "\u{1b}",
        "CONCEALED_PIN_9999",
        "supersecretpw",
        "sigsecret1234567890",
        "sk-proj-abc",
    ] {
        assert!(
            !cmp_tmux_text.contains(forbidden),
            "tmux compare cue leaked {forbidden:?}: {cmp_tmux_text}"
        );
    }

    // Check 5: composite photo + audio.
    let cph = find("photos", "111000_60");
    let img_line = cph["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["modality"] == "image")
        .unwrap();
    assert_eq!(img_line["text"], "Harbor view");
    assert_eq!(img_line["tab"], "image");

    // Check 7: activity-only folder omits tab.
    let fd = find("downloads", "113000_60");
    assert_eq!(fd["lines"][0]["text"], "Inbox: report.pdf");
    assert!(fd["lines"][0].get("tab").is_none());

    // Check 8: healthy >32 KiB JSONL -> damaged: false!
    let big = find("talk", "120000_300");
    assert_eq!(big["damaged"], false);
    assert_eq!(big["lines"][0]["text"], "first clean line");

    // Check 9: malformed complete line -> damaged: true, sibling returned.
    let dmg = find("talk", "121000_60");
    assert_eq!(dmg["damaged"], true);
    assert_eq!(dmg["lines"][0]["text"], "still readable");

    // Check 10: partial composite.
    let part = find("desk", "122000_60");
    assert_eq!(part["partial"], true);

    // Check 11: private composite photo suppresses caption.
    let priv_c = find("photos", "123000_60");
    assert!(
        priv_c["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| !l["text"].as_str().unwrap().contains("SECRET")),
        "private caption leaked: {priv_c}"
    );

    // Check 12: location without BuildRecord -> metadata_only.
    let loc = find("phone", "130000_60");
    assert_eq!(loc["preview_state"], "metadata_only");
    assert_eq!(loc["lines"].as_array().unwrap().len(), 0);

    // Check 13: real CalendarNote rendered cleanly (never Rust debug output).
    let cal = find("talk", "131000_300");
    assert_eq!(cal["preview_state"], "ready", "{cal}");
    assert_eq!(cal["lines"][0]["modality"], "calendar");
    let cal_text = cal["lines"][0]["text"].as_str().unwrap();
    assert!(
        cal_text.contains("Sprint Planning"),
        "expected calendar title: {cal_text}"
    );
    assert!(
        !cal_text.contains("CalendarNote {"),
        "must never emit Rust debug formatting: {cal_text}"
    );

    // Check 14: real ProtectedVideo reachable without desktop_activity and labeled `protected_video`.
    let pv = find("desk", "132000_60");
    assert_eq!(pv["preview_state"], "ready", "{pv}");
    assert_eq!(pv["lines"][0]["modality"], "protected_video");
    assert!(
        pv["lines"][0]["text"].as_str().unwrap().contains("Netflix"),
        "expected protected video line: {pv}"
    );

    // Check 14b: desktop activity reads as the opened entry does, never as its stored record.
    let said = |key: &str| -> Vec<String> {
        let item = find("desk", key);
        let lines = item["lines"].as_array().unwrap();
        lines
            .iter()
            .map(|line| line["text"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        said("132200_60"),
        ["Writer \u{b7} garden `plan`", "zsh \u{b7} seeds"]
    );
    assert_eq!(said("132400_60"), ["computer in use"]);
    assert!(said("132600_60").is_empty());

    // Check 15: >32 KiB folder_activity.json falls back cleanly to seg.folder summary.
    let big_fd = find("downloads", "133000_60");
    assert_eq!(big_fd["preview_state"], "ready", "{big_fd}");
    assert_eq!(big_fd["lines"][0]["modality"], "folder_activity");
    assert_eq!(big_fd["lines"][0]["provenance"], "metadata");
    assert!(
        big_fd["lines"][0]["text"]
            .as_str()
            .unwrap()
            .contains("BigDrop"),
        "expected folder fallback summary: {big_fd}"
    );

    // Check 16: wordless 250-char line truncated strictly to <= 160 chars.
    let wl = find("talk", "134000_60");
    let wl_text = wl["lines"][0]["text"].as_str().unwrap();
    assert!(
        wl_text.chars().count() <= 160,
        "truncated line exceeded 160 chars: len={}",
        wl_text.chars().count()
    );
    assert!(wl_text.ends_with('…'));

    // Check 17: unrelated `.jsonl` beside an unclaimed image is NOT misattributed as VLM description!
    let mis = find("misc", "135000_60");
    assert_eq!(
        mis["lines"].as_array().unwrap().len(),
        0,
        "non-image sidecar must never be read as image description: {mis}"
    );
    assert_eq!(mis["preview_state"], "pending");

    // Check 18: custom stream image-only non-folder segment omits `tab`.
    let custom_img = find("misc", "135500_0");
    assert_eq!(
        custom_img["lines"][0]["text"],
        "Custom stream still description"
    );
    assert!(
        custom_img["lines"][0].get("tab").is_none(),
        "image-only standalone segment must omit tab: {custom_img}"
    );

    // Check 19: non-import meeting_transcript.md, home_transcript.md, and folder document_transcript.md.
    let direct_md = find("_default", "140000_60");
    assert_eq!(direct_md["preview_state"], "ready", "{direct_md}");
    assert_eq!(direct_md["lines"][0]["text"], "Direct Meeting");
    let desk_md = find("desk", "140500_60");
    assert_eq!(desk_md["preview_state"], "ready", "{desk_md}");
    assert_eq!(desk_md["lines"][0]["text"], "Desk Meeting");
    let home_md = find("home", "141000_60");
    assert_eq!(home_md["preview_state"], "ready", "{home_md}");
    assert_eq!(home_md["lines"][0]["text"], "Home Entry");
    let folder_doc = find("downloads", "141500_60");
    let folder_doc_texts: Vec<&str> = folder_doc["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["text"].as_str())
        .collect();
    assert!(
        folder_doc_texts.contains(&"Contract Draft"),
        "watched-folder document_transcript.md must be extracted: {folder_doc}"
    );

    // Check 20: real `import.email` turn-row `"subject"` surfaced once (not duplicated across turns).
    let email_item = find("import.email", "142000_60");
    assert_eq!(email_item["lines"][0]["text"], "Q1 Budget", "{email_item}");
    assert!(email_item["lines"][0].get("clock").is_none());
    assert_eq!(email_item["lines"][1]["text"], "Pat: Attached numbers");
    assert_eq!(email_item["lines"][2]["text"], "Lee: Looks good");
}

#[tokio::test]
async fn browser_folder_lines_say_whether_the_contents_came_in() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day).join("downloads");
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let seed = |key: &str, name: &str, events: &[(&str, &str, bool)]| {
        let events: Vec<Value> = events
            .iter()
            .enumerate()
            .map(|(idx, (event, path, landed))| {
                let mut row = json!({
                    "key": format!("e{idx}"),
                    "event": event,
                    "path": path,
                    "at": "2026-03-04T09:00:05Z",
                    "at_ms": 1_772_614_805_000i64,
                    "offset_ms": 5000,
                });
                if *landed {
                    row["kind"] = json!("documents");
                    row["landed_file"] = json!("document_transcript.md");
                }
                row
            })
            .collect();
        let body = json!({"v": 1, "folder_id": name, "folder_name": name, "events": events});
        write_file(
            &base.join(key).join("talents/folder_activity.json"),
            body.to_string(),
        );
        body.to_string().len()
    };
    seed(
        "090000_300",
        "Mixed",
        &[("added", "walk.mov", false), ("added", "lease.pdf", true)],
    );
    // Both events read "Notes: plan.md", so they share one line.
    seed(
        "100000_300",
        "Notes",
        &[("renamed", "plan.md", false), ("changed", "plan.md", true)],
    );
    seed(
        "110000_300",
        "Moves",
        &[("added", "a.dmg", false), ("removed", "a.dmg", false)],
    );
    // Too large to read for a preview: one line speaks for the whole folder.
    let names: Vec<String> = (0..220)
        .map(|idx| format!("nested/subdir/file_with_long_name_{idx:04}.txt"))
        .collect();
    let many = |landed: bool| -> Vec<(&str, &str, bool)> {
        names
            .iter()
            .enumerate()
            .map(|(idx, path)| ("added", path.as_str(), landed && idx == 219))
            .collect()
    };
    assert!(seed("120000_300", "BigSome", &many(true)) > 32_768);
    assert!(seed("130000_300", "BigNone", &many(false)) > 32_768);

    for max_lines in [3, 1] {
        let (status, body, _) = get_json(
            test_router(root, now),
            &format!(
                "/app/transcripts/api/browser/window/{day}?mode=window&from_min=540&to_min=840&max_lines={max_lines}"
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let lines = |key: &str| -> Vec<(String, String)> {
            let item = body["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|item| item["key"] == key)
                .unwrap_or_else(|| panic!("missing {key} in {body}"));
            item["lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|line| {
                    let field = |name: &str| line[name].as_str().unwrap().to_owned();
                    (field("text"), field("provenance"))
                })
                .collect()
        };
        let line = |text: &str, provenance: &str| (text.to_owned(), provenance.to_owned());
        let mixed = [
            line("Mixed: walk.mov", "metadata"),
            line("Mixed: lease.pdf", "recorded"),
        ];
        assert_eq!(lines("090000_300"), mixed[..max_lines.min(2)]);
        assert_eq!(lines("100000_300"), [line("Notes: plan.md", "recorded")]);
        assert_eq!(lines("110000_300"), [line("Moves: a.dmg", "metadata")]);
        assert_eq!(
            lines("120000_300"),
            [line("BigSome (220 files)", "recorded")]
        );
        assert_eq!(
            lines("130000_300"),
            [line("BigNone (220 files)", "metadata")]
        );
    }
}

#[tokio::test]
async fn browser_window_location_day_beside_positive_and_hidden_twins() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();

    // Seed a real iPhone location visit segment at Golden, CO (39.7555, -105.2211).
    let loc_jsonl = concat!(
        "{\"accuracy\":\"full\",\"fix_count\":0,\"gap\":false,\"kind\":\"location\",\"platform\":\"ios\",\"schema\":\"solstone.location.segment/1\",\"source\":\"location\",\"tier\":\"full\"}\n",
        "{\"arrival\":\"2026-03-04T09:00:00Z\",\"departure\":\"2026-03-04T10:00:00Z\",\"h_acc\":12.0,\"lat\":39.7555,\"lon\":-105.2211,\"schema\":\"solstone.location.visit/1\"}\n"
    );
    write_file(&base.join("phone/090000_3600/location.jsonl"), loc_jsonl);

    // Seed a visible named place in PlaceStore + a BuildRecord so DayBeside resolves it.
    let mut store = solstone_core_location::places::PlaceStore::default();
    store.places.push(solstone_core_location::places::Place {
        id: "place_cafe_1".to_owned(),
        latitude: 39.7555,
        longitude: -105.2211,
        name: Some("Cedar Cafe".to_owned()),
        alias: None,
        hidden: false,
        days: vec![day.to_owned()],
        dormant: false,
    });
    store.write(root).unwrap();
    let tier = solstone_core_location::area_tier().expect("bundled area tier");
    let directory = solstone_core_location::JournalDirectory::read(root);
    let utc = solstone_core_time::zone("UTC").unwrap();
    solstone_core_location::rebuild_day(root, day, tier, None, &store, &directory, &utc).unwrap();

    // Positive twin: clear visible place -> ready + provenance: "metadata".
    let (s_pos, b_pos, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=540&to_min=600"),
    )
    .await;
    assert_eq!(s_pos, StatusCode::OK, "{b_pos}");
    let item_pos = &b_pos["items"][0];
    assert_eq!(item_pos["preview_state"], "ready", "{item_pos}");
    assert_eq!(item_pos["lines"][0]["provenance"], "metadata");
    assert!(
        item_pos["lines"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Cedar Cafe"),
        "expected visible place words: {item_pos}"
    );
    assert!(item_pos["lines"][0].get("tab").is_none());

    // Negative twin: hide the place in PlaceStore -> fails closed to metadata_only, lines: [].
    let mut hidden_store = solstone_core_location::places::PlaceStore::read_strict(root).unwrap();
    hidden_store.places[0].hidden = true;
    hidden_store.write(root).unwrap();
    let (s_hid, b_hid, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=540&to_min=600"),
    )
    .await;
    assert_eq!(s_hid, StatusCode::OK);
    assert_eq!(b_hid["items"][0]["preview_state"], "metadata_only");
    assert_eq!(b_hid["items"][0]["lines"].as_array().unwrap().len(), 0);
}

/// A day with a visit to a named place and an entry that has no name.
fn write_named_visit(root: &Path, day: &str) {
    let base = root.join("chronicle").join(day);
    write_file(
        &base.join("phone/090000_3600/location.jsonl"),
        concat!(
            "{\"accuracy\":\"full\",\"fix_count\":0,\"gap\":false,\"kind\":\"location\",\"platform\":\"ios\",\"schema\":\"solstone.location.segment/1\",\"source\":\"location\",\"tier\":\"full\"}\n",
            "{\"arrival\":\"2026-03-04T09:00:00Z\",\"departure\":\"2026-03-04T10:00:00Z\",\"h_acc\":12.0,\"lat\":39.7555,\"lon\":-105.2211,\"schema\":\"solstone.location.visit/1\"}\n"
        ),
    );
    write_file(
        &base.join("phone/140000_60/location.jsonl"),
        "{\"lat\":1}\n",
    );
    let mut store = solstone_core_location::places::PlaceStore::default();
    store.places.push(solstone_core_location::places::Place {
        id: "place_cafe_1".to_owned(),
        latitude: 39.7555,
        longitude: -105.2211,
        name: Some("Cedar Cafe".to_owned()),
        alias: None,
        hidden: false,
        days: vec![day.to_owned()],
        dormant: false,
    });
    store.write(root).unwrap();
    solstone_core_location::rebuild_day(
        root,
        day,
        solstone_core_location::area_tier().expect("bundled area tier"),
        None,
        &store,
        &solstone_core_location::JournalDirectory::read(root),
        &solstone_core_time::zone("UTC").unwrap(),
    )
    .unwrap();
}

#[tokio::test]
async fn a_location_entry_is_named_with_its_day_for_each_reader_and_not_while_hidden() {
    use solstone_core_convey_http::coalesce::ResponseLocale;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    write_named_visit(root, day);

    // The named entry's place, the unnamed one's, and the day's revision, from
    // the day and from the list of location entries.
    let read = async |locale: &'static str| {
        let app = || test_router(root, now).layer(axum::Extension(ResponseLocale(locale)));
        let place = |segments: &Value, key: &str| {
            let segment = segments
                .as_array()
                .unwrap()
                .iter()
                .find(|segment| segment["key"] == key)
                .unwrap_or_else(|| panic!("no {key}: {segments}"));
            segment.get("place").cloned()
        };
        let (status, body, raw) =
            get_json(app(), &format!("/app/transcripts/api/browser/day/{day}")).await;
        assert_eq!(status, StatusCode::OK, "{raw}");
        let (status, listed, raw) =
            get_json(app(), &format!("/app/transcripts/api/location/{day}")).await;
        assert_eq!(status, StatusCode::OK, "{raw}");
        let named = place(&body["segments"], "090000_3600");
        assert_eq!(place(&listed["segments"], "090000_3600"), named);
        assert_eq!(place(&body["segments"], "140000_60"), None);
        assert_eq!(place(&listed["segments"], "140000_60"), None);
        (named, body["revision"].clone())
    };
    let hide = |hidden: bool| {
        let mut store = solstone_core_location::places::PlaceStore::read_strict(root).unwrap();
        store.places[0].hidden = hidden;
        store.write(root).unwrap();
    };

    let (english, revision) = read("en-US").await;
    let (german, _) = read("de").await;
    assert!(
        english
            .as_ref()
            .unwrap()
            .as_str()
            .unwrap()
            .contains("Cedar Cafe"),
        "{english:?}"
    );
    assert!(
        german
            .as_ref()
            .unwrap()
            .as_str()
            .unwrap()
            .contains("Cedar Cafe")
    );
    assert_ne!(german, english, "each reader has their own words");

    // The opened entry says the same.
    let (_, window, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=540&to_min=600"),
    )
    .await;
    assert_eq!(
        Some(&window["items"][0]["lines"][0]["text"]),
        english.as_ref()
    );

    hide(true);
    let (hidden, same_day) = read("en-US").await;
    assert_eq!(hidden, None);
    assert_eq!(same_day, revision, "the day itself was not read again");
    hide(false);
    assert_eq!(read("en-US").await, (english, revision));
}

#[tokio::test]
async fn an_entry_counts_in_the_hour_it_starts_and_the_hours_add_up() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    for path in [
        "talk/095000_8100",
        "talk/101000_300",
        "desk/110500_300",
        "desk/235000_1200",
        // Ends at 15:04:30, too little of the hour to show there.
        "porch/145930_300",
    ] {
        write_file(
            &base.join(path).join("audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"00:00:05\",\"text\":\"words\"}\n",
        );
    }
    // Began the evening before, and ended here at 01:30.
    write_file(
        &base.join("laptop/000000_0/claude_code_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"first_sent_at": "2026-03-03T23:40:00Z", "last_sent_at": "2026-03-04T01:30:00Z"}),
            json!({"start": "00:00:00", "sent_at": "2026-03-03T23:40:00Z", "text": "words"})
        ),
    );
    let now = Timestamp::from_second(1_772_750_000).unwrap();
    let (status, body, raw) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let hours = body["hours"].as_array().unwrap();
    let count = |hour: usize| hours[hour]["count"].as_u64().unwrap();
    assert_eq!(
        (0..24).map(count).sum::<u64>(),
        body["segments"].as_array().unwrap().len() as u64,
        "{hours:?}"
    );
    assert_eq!(
        [0, 1, 9, 10, 11, 12, 23].map(count),
        [1, 0, 1, 1, 1, 0, 1],
        "{hours:?}"
    );
    assert_eq!([14, 15].map(count), [1, 0], "{hours:?}");
    assert_eq!(hours[14]["streams"], json!(["porch"]));
    assert_eq!(hours[15]["streams"], json!([]));
    // An hour an entry runs well into still lists its stream.
    assert_eq!(hours[1]["streams"], json!(["laptop"]));
    assert_eq!(hours[12]["streams"], json!(["talk"]));
    // The same hour across the week counts as the hour itself does.
    for hour in [0, 1, 9, 10, 11, 12, 14] {
        let (status, body, raw) = get_json(
            test_router(root, now),
            &format!(
                "/app/transcripts/api/browser/compare/{day}?from_min={}&to_min={}&days={day}",
                hour * 60,
                hour * 60 + 60
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{raw}");
        let row = &body["days"][0];
        assert_eq!(row["count"], hours[hour]["count"], "{hour}: {row}");
    }
    let (_, body, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=720&to_min=780&days={day}"),
    )
    .await;
    assert_eq!(body["days"][0]["streams"], json!(["talk"]));
}

#[tokio::test]
async fn browser_compare_week_changes_at_the_journal_boundary() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let now = "2027-01-03T18:00:00Z".parse::<Timestamp>().unwrap();
    for (region, expected) in [
        ("ES", vec!["20270104"]),
        ("US", vec!["20270103", "20270104"]),
        ("EG", vec!["20270102", "20270103", "20270104"]),
        ("MV", vec!["20270101", "20270102", "20270103", "20270104"]),
    ] {
        write_file(
            &root.join("config/journal.json"),
            json!({"identity":{"timezone":"Asia/Tokyo","region":region}}).to_string(),
        );
        let (status, body, _) = get_json(
            test_router(root, now),
            "/app/transcripts/api/browser/compare/20270104?from_min=600&to_min=660",
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body["days"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row["day"].as_str().unwrap())
                .collect::<Vec<_>>(),
            expected,
            "{region}"
        );
    }
}

#[tokio::test]
async fn browser_compare_week_clamping_fallback_and_bounds() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    // Pacific/Honolulu (UTC-10): at 2026-03-05T03:00:00Z, UTC is Mar 5,
    // but owner_today in Honolulu is still 2026-03-04 (Wednesday)!
    write_file(
        &root.join("config/journal.json"),
        r#"{"identity":{"timezone":"Pacific/Honolulu","region":"US"}}"#,
    );
    let now: Timestamp = "2026-03-05T03:00:00Z".parse().unwrap();
    let anchor = "20260304"; // Wed of Sun 20260301..Sat 20260307
    let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);

    // Monday 20260302: timed claude_code_transcript.jsonl in non-import stream filed at 000000_0,
    // with first_sent_at = 2026-03-02T20:15:00Z = 10:15 Honolulu -> inside [600, 660)!
    write_file(
        &root.join("chronicle/20260302/laptop/000000_0/claude_code_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({
                "first_sent_at": "2026-03-02T20:15:00Z",
                "last_sent_at": "2026-03-02T20:25:00Z",
            }),
            json!({"start": "00:00:00", "sent_at": "2026-03-02T20:15:00Z", "text": "coding session cue"})
        ),
    );
    // Date-only note on Monday -> excluded from compare.
    write_file(
        &root.join("chronicle/20260302/import.obsidian/000000_0/note_transcript.md"),
        "# Note\nExcluded from compare\n",
    );

    // Tuesday 20260303: folder segment with inline still -> verifies cold-vs-warm compare parity!
    write_file(
        &root.join("chronicle/20260303/downloads/101500_60/drop.jpg"),
        &jpg,
    );
    write_file(
        &root.join("chronicle/20260303/downloads/101500_60/talents/folder_activity.json"),
        json!({
            "v": 1,
            "folder_id": "f_cmp",
            "folder_name": "Drops",
            "events": [{
                "key": "e1",
                "event": "added",
                "path": "drop.jpg",
                "at": "2026-03-03T20:15:05Z",
                "at_ms": 1_772_568_905_000i64,
                "offset_ms": 5000,
                "kind": "photos",
                "landed_file": "drop.jpg"
            }]
        })
        .to_string(),
    );

    // Wednesday 20260304: 3 streams + kept photo + private composite photo (visual suppressed).
    write_file(
        &root.join("chronicle/20260304/talk/101000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:10:01\",\"text\":\"talk cue\"}\n",
    );
    write_file(
        &root.join("chronicle/20260304/desk/101500_60/screen.jsonl"),
        "{\"raw\":\"screen.mp4\"}\n{\"timestamp\":2.0,\"content\":{\"window_title\":\"Desk cue\"}}\n",
    );
    write_file(
        &root.join("chronicle/20260304/browser/102000_60/browser_site.jsonl"),
        "{\"t\":\"segment_start\",\"title\":\"Third stream\"}\n",
    );
    // Private composite at 10:00:00 must NOT become compare visual!
    write_file(
        &root.join("chronicle/20260304/photos/100000_0/original.jpg"),
        &jpg,
    );
    write_file(
        &root.join("chronicle/20260304/photos/100000_0/library_photo_input.json"),
        "{}",
    );
    write_file(
        &root.join("chronicle/20260304/photos/100000_0/audio.wav"),
        b"RIFF0000WAVE",
    );
    // Kept photo at 10:30:00 becomes visual (w=160).
    write_file(
        &root.join("chronicle/20260304/photos/103000_0/original.jpg"),
        &jpg,
    );
    write_file(
        &root.join("chronicle/20260304/photos/103000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );

    let (st, body, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{anchor}?from_min=600&to_min=660"),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    let days = body["days"].as_array().unwrap();
    let day_ids: Vec<&str> = days.iter().map(|d| d["day"].as_str().unwrap()).collect();
    assert_eq!(
        day_ids,
        vec!["20260301", "20260302", "20260303", "20260304"],
        "must clamp at Honolulu owner_today 20260304 even though UTC is 20260305"
    );

    let (monday, tuesday, wednesday) = (&days[1], &days[2], &days[3]);
    // Monday caught the non-import claude_code_transcript.jsonl at 000000_0 and excluded note.
    assert_eq!(monday["count"], 1);
    assert_eq!(monday["cues"][0]["stream"], "laptop");
    assert!(
        monday["cues"][0]["text"]
            .as_str()
            .unwrap()
            .contains("coding session cue")
    );

    // Wednesday caps cues to <= 2 distinct streams and picks kept photo 103000_0 (never private 100000_0).
    assert_eq!(wednesday["cues"].as_array().unwrap().len(), 2);
    assert_eq!(wednesday["visual"]["key"], "103000_0");
    assert!(
        wednesday["visual"]["thumb_url"]
            .as_str()
            .unwrap()
            .ends_with("w=160")
    );

    // Tuesday folder segment cold-vs-warm parity: cold compare already sees folder inline still + cue,
    // and warming browser/day produces identical Tuesday compare output!
    assert_eq!(
        tuesday["count"], 1,
        "cold compare must include folder: {tuesday}"
    );
    assert_eq!(tuesday["visual"]["file"], "drop.jpg", "{tuesday}");
    assert_eq!(tuesday["cues"][0]["stream"], "downloads");
    let cold_tuesday = tuesday.clone();
    let (s_warm_day, _, _) = get_json(
        test_router(root, now),
        "/app/transcripts/api/browser/day/20260303",
    )
    .await;
    assert_eq!(s_warm_day, StatusCode::OK);
    let (s_warm_cmp, body_warm_cmp, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{anchor}?from_min=600&to_min=660"),
    )
    .await;
    assert_eq!(s_warm_cmp, StatusCode::OK);
    assert_eq!(
        body_warm_cmp["days"][2], cold_tuesday,
        "cold and warm compare must be identical on folder segments"
    );

    // A Sunday starts its own week, and a Saturday ends the one before it.
    for (day, week) in [
        (
            "20260301",
            vec!["20260301", "20260302", "20260303", "20260304"],
        ),
        (
            "20260228",
            vec![
                "20260222", "20260223", "20260224", "20260225", "20260226", "20260227", "20260228",
            ],
        ),
    ] {
        let (_, body, _) = get_json(
            test_router(root, now),
            &format!("/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660"),
        )
        .await;
        let shown: Vec<&str> = body["days"]
            .as_array()
            .unwrap()
            .iter()
            .map(|day| day["day"].as_str().unwrap())
            .collect();
        assert_eq!(shown, week);
    }

    // "." and ".." stream filters rejected cleanly on compare.
    for bad_stream in [".", ".."] {
        let (s_bad, _, _) = get_json(
            test_router(root, now),
            &format!(
                "/app/transcripts/api/browser/compare/{anchor}?from_min=600&to_min=660&stream={bad_stream}"
            ),
        )
        .await;
        assert_eq!(s_bad, StatusCode::BAD_REQUEST, "{bad_stream}");
    }

    // Explicit days > 14 rejected with 400.
    let fifteen = (1..=15)
        .map(|d| format!("202603{d:02}"))
        .collect::<Vec<_>>()
        .join(",");
    let (s15, _, _) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/compare/{anchor}?from_min=600&to_min=660&days={fifteen}"
        ),
    )
    .await;
    assert_eq!(s15, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_posts_unread_picture_has_no_thumbnail() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let raw = format!("att_{}.jpg", "ab".repeat(32));
    let bluesky = format!("import.bluesky.{}", "a".repeat(64));
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let mut wrong = Vec::new();
    for (stream, file, expected) in [
        ("import.facebook", raw.as_str(), StatusCode::NOT_FOUND),
        (bluesky.as_str(), raw.as_str(), StatusCode::NOT_FOUND),
        ("import.image", "original.jpg", StatusCode::OK),
    ] {
        let segment = root.join("chronicle").join(day).join(stream);
        write_file(
            &segment.join("100900_0").join(file),
            make_image_bytes(20, 10, ImageFormat::Jpeg),
        );
        let uri =
            format!("/app/transcripts/api/browser/thumb/{day}/{stream}/100900_0?file={file}&w=160");
        let (status, _, _) = get_raw(test_router(root, now), &uri, &[]).await;
        if status != expected {
            wrong.push(format!("{stream} answered {status}, not {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn browser_thumb_exif_revalidation_security_and_formats() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();

    // 1. EXIF Orientation=6 (Rotate90) on 16x8 landscape -> decoded thumb must be portrait (h > w).
    let exif_jpg = make_exif_oriented_jpeg(16, 8, 6);
    write_file(&base.join("photos/100000_0/original.jpg"), &exif_jpg);
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );

    // 2. PNG, WebP, GIF, direct _default, and plain filename containing embedded `..` (`draft..v2.jpg`).
    write_file(
        &base.join("import.image/100100_0/original.png"),
        make_image_bytes(600, 300, ImageFormat::Png),
    );
    write_file(
        &base.join("import.image/100200_0/original.webp"),
        make_image_bytes(400, 200, ImageFormat::WebP),
    );
    write_file(
        &base.join("import.image/100300_0/original.gif"),
        make_image_bytes(200, 100, ImageFormat::Gif),
    );
    write_file(
        &base.join("100400_0/screenshot_screen.jpg"),
        make_image_bytes(400, 200, ImageFormat::Jpeg),
    );
    write_file(
        &base.join("import.image/100500_0/draft..v2.jpg"),
        make_image_bytes(160, 120, ImageFormat::Jpeg),
    );

    // 3. Unsupported .heic, corrupt bytes, 0-byte file.
    write_file(
        &base.join("import.image/100600_0/original.heic"),
        b"ftypheic",
    );
    write_file(
        &base.join("import.image/100700_0/original.jpg"),
        b"not a jpeg",
    );
    write_file(&base.join("import.image/100800_0/original.jpg"), b"");

    // 4. Case-varied blocked staging & email attachment/items targets, non-still files, >32 MiB, >100 MP.
    let hex_id = "ab".repeat(32);
    write_file(
        &base.join("photos/100000_0/library_photo_original.jpg"),
        &exif_jpg,
    );
    write_file(
        &base.join(format!("import.email/100900_0/att_{hex_id}.jpg")),
        &exif_jpg,
    );
    write_file(&base.join("import.email/100900_0/items"), &exif_jpg);
    write_file(&base.join("desk/101100_0/screen.mp4"), b"ftypmp42");
    write_file(&base.join("talk/101100_0/audio.jsonl"), b"{}\n");
    write_file(
        &base.join("import.image/101200_0/huge.png"),
        make_oversized_png_header(10_001, 10_001),
    );
    let sparse_path = base.join("import.image/101300_0/oversized.jpg");
    fs::create_dir_all(sparse_path.parent().unwrap()).unwrap();
    let sparse_file = fs::File::create(&sparse_path).unwrap();
    sparse_file.set_len(32 * 1024 * 1024 + 1).unwrap();
    drop(sparse_file);

    // Test EXIF orientation + headers + ETag + 304.
    let uri =
        format!("/app/transcripts/api/browser/thumb/{day}/photos/100000_0?file=original.jpg&w=320");
    let (st, hdrs, bytes) = get_raw(test_router(root, now), &uri, &[]).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(hdrs.get(header::CONTENT_TYPE).unwrap(), "image/jpeg");
    assert_eq!(
        hdrs.get(header::CACHE_CONTROL).unwrap(),
        "private, no-cache"
    );
    assert_eq!(hdrs.get(header::X_CONTENT_TYPE_OPTIONS).unwrap(), "nosniff");
    let etag = hdrs.get(header::ETAG).unwrap().to_str().unwrap().to_owned();
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert!(
        decoded.height() > decoded.width(),
        "EXIF Orientation=6 must rotate 16x8 into portrait, got {}x{}",
        decoded.width(),
        decoded.height()
    );

    let (st304, hdrs304, body304) =
        get_raw(test_router(root, now), &uri, &[("if-none-match", &etag)]).await;
    assert_eq!(st304, StatusCode::NOT_MODIFIED);
    assert!(body304.is_empty());
    assert_eq!(
        hdrs304.get(header::CACHE_CONTROL).unwrap(),
        "private, no-cache"
    );

    // Resize PNG to w=160.
    let (st_png, _, png_bytes) = get_raw(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/100100_0?file=original.png&w=160"
        ),
        &[],
    )
    .await;
    assert_eq!(st_png, StatusCode::OK);
    let png_dec = image::load_from_memory(&png_bytes).unwrap();
    assert_eq!(png_dec.width(), 160);
    assert_eq!(png_dec.height(), 80);

    // WebP, GIF, direct _default, and plain `draft..v2.jpg` all return 200 image/jpeg.
    for ok_uri in [
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/100200_0?file=original.webp&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/100300_0?file=original.gif&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/_default/100400_0?file=screenshot_screen.jpg&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/100500_0?file=draft..v2.jpg&w=160"
        ),
    ] {
        let (s, h, b) = get_raw(test_router(root, now), &ok_uri, &[]).await;
        assert_eq!(s, StatusCode::OK, "{ok_uri}");
        assert_eq!(h.get(header::CONTENT_TYPE).unwrap(), "image/jpeg");
        assert!(image::load_from_memory(&b).is_ok());
    }

    // LIVE REVALIDATION BEFORE CACHE AND BEFORE 304:
    // Flip photos/100000_0 to private (even with an independent audio.wav!) -> MUST return 404 even with valid ETag!
    write_file(&base.join("photos/100000_0/audio.wav"), b"RIFF0000WAVE");
    super::thumb::check_busy_photo(root, day, &etag, &bytes).await;
    let (st_priv, _, _) = get_raw(test_router(root, now), &uri, &[("if-none-match", &etag)]).await;
    assert_eq!(
        st_priv,
        StatusCode::NOT_FOUND,
        "cached thumb + If-None-Match must 404 immediately after privacy flip"
    );

    // Flip back to kept, then test post-cache tombstone, post-cache `.removing_*`, and
    // post-cache file removal -> ALL MUST return 404 even with valid `If-None-Match`!
    write_file(
        &base.join("photos/100000_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    let (st_kept, hdrs_kept, _) = get_raw(test_router(root, now), &uri, &[]).await;
    assert_eq!(st_kept, StatusCode::OK);
    let etag2 = hdrs_kept
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    write_file(&base.join("photos/100000_0/tombstone.json"), "{}");
    let (st_tomb, _, _) = get_raw(test_router(root, now), &uri, &[("if-none-match", &etag2)]).await;
    assert_eq!(st_tomb, StatusCode::NOT_FOUND);
    fs::remove_file(base.join("photos/100000_0/tombstone.json")).unwrap();

    // Post-cache `.removing_*` staging directory beside segment -> 404 even with valid ETag!
    let (st_pre_rm, hdrs_pre_rm, _) = get_raw(test_router(root, now), &uri, &[]).await;
    assert_eq!(st_pre_rm, StatusCode::OK);
    let etag_rm = hdrs_pre_rm
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let staged_dir = base.join(format!(
        "photos/{}100000_0",
        solstone_core_format::segment::STAGED_REMOVAL_PREFIX
    ));
    fs::create_dir_all(&staged_dir).unwrap();
    let (st_staged, _, _) =
        get_raw(test_router(root, now), &uri, &[("if-none-match", &etag_rm)]).await;
    assert_eq!(
        st_staged,
        StatusCode::NOT_FOUND,
        "post-cache .removing_* must 404 even with If-None-Match"
    );
    fs::remove_dir(&staged_dir).unwrap();

    // Post-cache file removal -> 404 even with valid ETag!
    let uri_rm_file = format!(
        "/app/transcripts/api/browser/thumb/{day}/import.image/100300_0?file=original.gif&w=160"
    );
    let (st_gif, hdrs_gif, _) = get_raw(test_router(root, now), &uri_rm_file, &[]).await;
    assert_eq!(st_gif, StatusCode::OK);
    let etag_gif = hdrs_gif
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    fs::remove_file(base.join("import.image/100300_0/original.gif")).unwrap();
    let (st_gone, _, _) = get_raw(
        test_router(root, now),
        &uri_rm_file,
        &[("if-none-match", &etag_gif)],
    )
    .await;
    assert_eq!(
        st_gone,
        StatusCode::NOT_FOUND,
        "post-cache file deletion must 404 even with If-None-Match"
    );

    // Unsupported .heic and non-still extensions (.mp4, .jsonl) -> early 415 unsupported_thumbnail_format.
    for unsupt_uri in [
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/100600_0?file=original.heic&w=160"
        ),
        format!("/app/transcripts/api/browser/thumb/{day}/desk/101100_0?file=screen.mp4&w=160"),
        format!("/app/transcripts/api/browser/thumb/{day}/talk/101100_0?file=audio.jsonl&w=160"),
    ] {
        let (s_u, b_u, _) = get_json(test_router(root, now), &unsupt_uri).await;
        assert_eq!(
            s_u,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "{unsupt_uri}: {b_u}"
        );
        assert_eq!(b_u["reason_code"], "unsupported_thumbnail_format");
    }

    // Corrupt, 0-byte, >100 MP, and >32 MiB -> 422 invalid_image JSON envelope.
    for bad_uri in [
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/100700_0?file=original.jpg&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/100800_0?file=original.jpg&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/101200_0?file=huge.png&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/101300_0?file=oversized.jpg&w=160"
        ),
    ] {
        let (s_bad, b_bad, _) = get_json(test_router(root, now), &bad_uri).await;
        assert_eq!(
            s_bad,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{bad_uri}: {b_bad}"
        );
        assert_eq!(b_bad["reason_code"], "invalid_image");
    }

    // Blocked staging/email targets (including case variations, `items`), `.`/`..` streams, and traversal.
    let upper_hex = "AB".repeat(32);
    for (blocked_uri, expected_status) in [
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/PHOTOS/100000_0?file=LIBRARY_PHOTO_ORIGINAL.JPG&w=160"
            ),
            StatusCode::NOT_FOUND,
        ),
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/IMPORT.EMAIL/100900_0?file=ATT_{upper_hex}.JPG&w=160"
            ),
            StatusCode::NOT_FOUND,
        ),
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/import.email/100900_0?file=items&w=160"
            ),
            StatusCode::NOT_FOUND,
        ),
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/IMPORT.EMAIL/100900_0?file=ITEMS&w=160"
            ),
            StatusCode::NOT_FOUND,
        ),
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/photos/.library-photo-1?file=original.jpg&w=160"
            ),
            StatusCode::NOT_FOUND,
        ),
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/%2E/100400_0?file=screenshot_screen.jpg&w=160"
            ),
            StatusCode::NOT_FOUND,
        ),
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/%2E%2E/100400_0?file=screenshot_screen.jpg&w=160"
            ),
            StatusCode::NOT_FOUND,
        ),
        (
            format!(
                "/app/transcripts/api/browser/thumb/{day}/import.image/100100_0?file=../original.png&w=160"
            ),
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let (s, b, _) = get_json(test_router(root, now), &blocked_uri).await;
        assert_eq!(s, expected_status, "{blocked_uri}: {b}");
        assert!(
            b["reason_code"].is_string(),
            "JSON error envelope expected: {b}"
        );
    }

    // Symlink rejection (Unix): cross-segment, IN-SEGMENT (normal + blocked targets), and INTRA-DAY segment symlink!
    #[cfg(unix)]
    {
        // Cross-segment symlink.
        let target = base.join("import.image/100100_0/original.png");
        let link_dir = base.join("import.image/101000_0");
        fs::create_dir_all(&link_dir).unwrap();
        std::os::unix::fs::symlink(&target, link_dir.join("original.png")).unwrap();

        // In-segment relative symlink to a normal still.
        std::os::unix::fs::symlink(
            "original.png",
            base.join("import.image/100100_0/alias_ok.png"),
        )
        .unwrap();
        // In-segment relative symlink to blocked `library_photo_original.jpg`.
        std::os::unix::fs::symlink(
            "library_photo_original.jpg",
            base.join("photos/100000_0/alias_priv.jpg"),
        )
        .unwrap();
        // In-segment relative symlink to blocked `att_<hex>.jpg`.
        std::os::unix::fs::symlink(
            format!("att_{hex_id}.jpg"),
            base.join("import.email/100900_0/alias_att.jpg"),
        )
        .unwrap();
        // Intra-day segment directory symlink (`other/100900_0 -> ../import.email/100900_0`).
        fs::create_dir_all(base.join("other")).unwrap();
        std::os::unix::fs::symlink("../import.email/100900_0", base.join("other/100900_0"))
            .unwrap();

        for sym_uri in [
            format!(
                "/app/transcripts/api/browser/thumb/{day}/import.image/101000_0?file=original.png&w=160"
            ),
            format!(
                "/app/transcripts/api/browser/thumb/{day}/import.image/100100_0?file=alias_ok.png&w=160"
            ),
            format!(
                "/app/transcripts/api/browser/thumb/{day}/photos/100000_0?file=alias_priv.jpg&w=160"
            ),
            format!(
                "/app/transcripts/api/browser/thumb/{day}/import.email/100900_0?file=alias_att.jpg&w=160"
            ),
            format!(
                "/app/transcripts/api/browser/thumb/{day}/other/100900_0?file=att_{hex_id}.jpg&w=160"
            ),
        ] {
            let (s_sym, _, _) = get_raw(test_router(root, now), &sym_uri, &[]).await;
            assert_eq!(
                s_sym,
                StatusCode::NOT_FOUND,
                "symlink must be rejected: {sym_uri}"
            );
        }
    }

    // Thumb LRU cache cap: inserting >256 distinct entries keeps count <= 256 and bytes <= 4 MiB.
    let tiny_jpg = make_image_bytes(8, 8, ImageFormat::Jpeg);
    let lru_dir = base.join("import.image/105000_0");
    fs::create_dir_all(&lru_dir).unwrap();
    let router_lru = test_router(root, now);
    for idx in 0..260u32 {
        let fname = format!("frame_{idx:03}.jpg");
        write_file(&lru_dir.join(&fname), &tiny_jpg);
        let (s_lru, _, _) = get_raw(
            router_lru.clone(),
            &format!(
                "/app/transcripts/api/browser/thumb/{day}/import.image/105000_0?file={fname}&w=160"
            ),
            &[],
        )
        .await;
        assert_eq!(s_lru, StatusCode::OK);
    }
    let jroot = JournalRoot::open(root).unwrap();
    let (count_after_lru, bytes_after_lru) = thumb_cache_stats(jroot.identity());
    assert!(
        (200..=256).contains(&count_after_lru),
        "LRU cap must bound entries to <=256, got {count_after_lru}"
    );
    assert!(
        bytes_after_lru <= 4 * 1024 * 1024,
        "LRU cap must bound bytes to <=4MiB, got {bytes_after_lru}"
    );

    // retire_calendar_root clears thumb cache entries for this journal.
    crate::retire_calendar_root(&jroot);
    assert_eq!(thumb_cache_stats(jroot.identity()), (0, 0));
}

fn snapshot_tree(root: &Path) -> BTreeMap<PathBuf, (u64, bool)> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, (u64, bool)>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let rel = p.strip_prefix(base).unwrap().to_path_buf();
            let meta = fs::symlink_metadata(&p).unwrap();
            out.insert(rel, (meta.len(), meta.is_dir()));
            if meta.is_dir() {
                walk(base, &p, out);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

#[tokio::test]
async fn browser_routes_read_only_invariance_and_convey_shell_gates() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();

    write_file(
        &base.join("talk/090000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"09:00:01\",\"text\":\"zero write proof\"}\n",
    );
    write_file(
        &base.join("import.image/091000_0/original.jpg"),
        make_image_bytes(64, 48, ImageFormat::Jpeg),
    );

    let before = snapshot_tree(root);
    for uri in [
        format!("/app/transcripts/api/browser/day/{day}"),
        format!("/app/transcripts/api/browser/window/{day}?from_min=540&to_min=600"),
        format!("/app/transcripts/api/browser/compare/{day}?from_min=540&to_min=600"),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/091000_0?file=original.jpg&w=160"
        ),
    ] {
        let (st, _, _) = get_raw(test_router(root, now), &uri, &[]).await;
        assert_eq!(st, StatusCode::OK, "{uri}");
    }
    let after = snapshot_tree(root);
    assert_eq!(
        before, after,
        "browser routes must perform zero disk writes"
    );

    // Mounted through convey-shell: healthy config serves 200; corrupt journal.json is blocked!
    let shell_app = solstone_core_convey_shell::router(root.to_path_buf());
    for uri in [
        format!("/app/transcripts/api/browser/day/{day}"),
        format!("/app/transcripts/api/browser/window/{day}?from_min=540&to_min=600"),
        format!("/app/transcripts/api/browser/compare/{day}?from_min=540&to_min=600"),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/091000_0?file=original.jpg&w=160"
        ),
    ] {
        let (st, _, _) = get_raw(shell_app.clone(), &uri, &[]).await;
        assert_eq!(st, StatusCode::OK, "convey-shell {uri}");
    }

    write_file(&root.join("config/journal.json"), "{corrupt");
    let corrupt_app = solstone_core_convey_shell::router(root.to_path_buf());
    for uri in [
        format!("/app/transcripts/api/browser/day/{day}"),
        format!("/app/transcripts/api/browser/window/{day}?from_min=540&to_min=600"),
        format!("/app/transcripts/api/browser/compare/{day}?from_min=540&to_min=600"),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/import.image/091000_0?file=original.jpg&w=160"
        ),
    ] {
        let (st, _, _) = get_raw(corrupt_app.clone(), &uri, &[]).await;
        assert_ne!(
            st,
            StatusCode::OK,
            "corrupt journal config must block {uri}"
        );
    }
}

#[cfg(feature = "glow-dev")]
#[tokio::test]
async fn browser_glow_overview_previews_tabs_and_gframe_thumb() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();

    // Glow with voice + 2 camera frames + typed text -> tabs glow/audio/frames, visual.count == 2.
    write_glow_segment(
        root,
        &base.join("phone/101500_30"),
        day,
        "phone",
        "101500_30",
        "00000000-0000-4000-8000-000000000001",
        "typed glow note",
        true,
        &["glow-1.gframe", "glow-2.gframe"],
    );
    // Typed-only Glow -> no tab bar -> omits `tab`.
    write_glow_segment(
        root,
        &base.join("phone/112000_30"),
        day,
        "phone",
        "112000_30",
        "00000000-0000-4000-8000-000000000002",
        "quiet typed glow",
        false,
        &[],
    );

    let (sd, bd, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(sd, StatusCode::OK, "{bd}");
    let segs = bd["segments"].as_array().unwrap();
    let multi = segs.iter().find(|s| s["key"] == "101500_30").unwrap();
    assert_eq!(multi["visual"]["kind"], "glow_frame");
    assert_eq!(multi["visual"]["count"], 2);

    let (sw, bw, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=600&to_min=720&max_lines=3"),
    )
    .await;
    assert_eq!(sw, StatusCode::OK, "{bw}");
    let items = bw["items"].as_array().unwrap();
    let w_multi = items.iter().find(|i| i["key"] == "101500_30").unwrap();
    assert_eq!(w_multi["lines"][0]["tab"], "glow");
    assert_eq!(w_multi["lines"][0]["provenance"], "recorded");
    assert_eq!(w_multi["lines"][1]["tab"], "audio");
    assert_eq!(w_multi["lines"][1]["provenance"], "recorded");
    assert_eq!(w_multi["lines"][2]["tab"], "frames");
    assert_eq!(w_multi["lines"][2]["provenance"], "described");

    let w_typed = items.iter().find(|i| i["key"] == "112000_30").unwrap();
    assert_eq!(w_typed["lines"][0]["text"], "quiet typed glow");
    assert!(w_typed["lines"][0].get("tab").is_none());

    // Standalone tap-only watch glow -> preview lines emitted with tab omitted.
    // Mixed watch glow with >= max_lines tapped notes AFTER voice -> chronological order keeps voice unstarved and sets tab: "glow" on tapped notes.
    let write_watch_glow = |seg_dir: &Path,
                            key: &str,
                            id: &str,
                            voice_at_ms: Option<u64>,
                            notes: Value| {
        fs::create_dir_all(seg_dir).unwrap();
        fs::create_dir_all(root.join("config/glow/received")).unwrap();
        let mut files = Vec::new();
        let mut media = Vec::new();
        if let Some(at_ms) = voice_at_ms {
            let wav = b"watch-voice-bytes";
            fs::write(seg_dir.join("glow-0.gwav"), wav).unwrap();
            files.push(json!({"written":"glow-0.gwav","size":wav.len(),"sha256":sha256_hex(wav)}));
            media.push(json!({"kind":"voice","file":"glow-0.gwav","at_ms":at_ms}));
            let header = json!({
                "raw": "glow-0.gwav",
                "_solstone_processing": {
                    "schema": solstone_core_processing_record::vocab::SCHEMA,
                    "handler": "transcribe",
                    "state": "analyzed",
                    "input_size": wav.len()
                }
            });
            fs::write(
                seg_dir.join("glow-0.gtext"),
                format!(
                    "{header}\n{}\n{}\n{}\n{}\n",
                    json!({"text":"heading out now","timing":{"start":0.0}}),
                    json!({"text":"heading out now","timing":{"start":0.5}}),
                    json!({"text":"heading out now","timing":{"start":1.0}}),
                    json!({"text":"distinct follow up","timing":{"start":5.0}}),
                ),
            )
            .unwrap();
        }
        let manifest = json!({
            "id": id,
            "source": "glow",
            "device": "watch",
            "owner": true,
            "opened_at": format!("2026-03-04T{}:{}:00Z", &key[0..2], &key[2..4]),
            "duration_ms": 15000,
            "text": "",
            "text_at_ms": null,
            "typing_ms": [],
            "notes": notes,
            "media": media
        })
        .to_string();
        files.push(json!({"written":"glow.json","size":manifest.len(),"sha256":sha256_hex(manifest.as_bytes())}));
        fs::write(seg_dir.join("glow.json"), &manifest).unwrap();
        fs::write(
            seg_dir.join("events.jsonl"),
            format!(
                "{}\n",
                json!({
                    "record_type": "device_ingest",
                    "source": "watch-glow",
                    "cid": "phone",
                    "day": day,
                    "stream": "watch_glow",
                    "segment": key,
                    "files": files
                })
            ),
        )
        .unwrap();
        fs::write(
            root.join("config/glow/received").join(id),
            json!({"done": true, "day": day, "stream": "watch_glow", "key": key, "cid": "phone"})
                .to_string(),
        )
        .unwrap();
    };
    write_watch_glow(
        &base.join("watch_glow/114000_1"),
        "114000_1",
        "00000000-0000-4000-8000-000000000091",
        None,
        json!([
            {"id":"10000000-0000-4000-8000-000000000001","at_ms":0,"text":"i feel grateful","category":"feel","parts":["feel","grateful"]}
        ]),
    );
    write_watch_glow(
        &base.join("watch_glow/114500_15"),
        "114500_15",
        "00000000-0000-4000-8000-000000000092",
        Some(0),
        json!([
            {"id":"10000000-0000-4000-8000-000000000002","at_ms":3000,"text":"i feel calm","category":"feel","parts":["feel","calm"]},
            {"id":"10000000-0000-4000-8000-000000000003","at_ms":6000,"text":"i'm with Maya","category":"moment","parts":["moment","i_m_with"]},
            {"id":"10000000-0000-4000-8000-000000000004","at_ms":9000,"text":"good idea","category":"mind","parts":["mind","good_idea"]}
        ]),
    );
    write_watch_glow(
        &base.join("watch_glow/115000_15"),
        "115000_15",
        "00000000-0000-4000-8000-000000000093",
        Some(4000),
        json!([
            {"id":"10000000-0000-4000-8000-000000000005","at_ms":1000,"text":"early tap","category":"mind","parts":["mind","good_idea"]}
        ]),
    );
    let (sww, bww, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=660&to_min=720&max_lines=3"),
    )
    .await;
    assert_eq!(sww, StatusCode::OK, "{bww}");
    let w_items = bww["items"].as_array().unwrap();
    let w_tap = w_items.iter().find(|i| i["key"] == "114000_1").unwrap();
    assert_eq!(w_tap["lines"][0]["text"], "i feel grateful");
    assert!(w_tap["lines"][0].get("tab").is_none());
    let w_mix = w_items.iter().find(|i| i["key"] == "114500_15").unwrap();
    assert_eq!(w_mix["lines"].as_array().unwrap().len(), 3);
    assert_eq!(w_mix["lines"][0]["text"], "heading out now");
    assert_eq!(w_mix["lines"][0]["tab"], "audio");
    assert_eq!(w_mix["lines"][1]["text"], "i feel calm");
    assert_eq!(w_mix["lines"][1]["tab"], "glow");
    assert_eq!(w_mix["lines"][2]["text"], "distinct follow up");
    assert_eq!(w_mix["lines"][2]["tab"], "audio");
    let w_tap_first = w_items.iter().find(|i| i["key"] == "115000_15").unwrap();
    assert_eq!(w_tap_first["lines"].as_array().unwrap().len(), 3);
    assert_eq!(w_tap_first["lines"][0]["text"], "early tap");
    assert_eq!(w_tap_first["lines"][0]["tab"], "glow");
    assert_eq!(w_tap_first["lines"][1]["text"], "heading out now");
    assert_eq!(w_tap_first["lines"][1]["tab"], "audio");
    assert_eq!(w_tap_first["lines"][2]["text"], "distinct follow up");
    assert_eq!(w_tap_first["lines"][2]["tab"], "audio");

    let (st, hdrs, bytes) = get_raw(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/thumb/{day}/phone/101500_30?file=glow-1.gframe&w=160"
        ),
        &[],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(hdrs.get(header::CONTENT_TYPE).unwrap(), "image/jpeg");
    assert!(image::load_from_memory(&bytes).is_ok());

    // Glow publish receipt flip (`config/glow/received/<id>` ready: false -> true)
    // WITHOUT touching `chronicle/{day}` must immediately invalidate DAY_CACHE!
    let pending_id = "00000000-0000-4000-8000-000000000003";
    write_glow_segment(
        root,
        &base.join("phone/123000_30"),
        day,
        "phone",
        "123000_30",
        pending_id,
        "delayed glow publication",
        false,
        &[],
    );
    let receipt_path = root.join("config/glow/received").join(pending_id);
    write_file(
        &receipt_path,
        json!({
            "done": false,
            "day": day,
            "stream": "phone",
            "key": "123000_30",
            "cid": "cid-glow-browser-test"
        })
        .to_string(),
    );
    let (_, b_before_pub, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    let rev_before_pub = b_before_pub["revision"].as_str().unwrap().to_owned();
    assert!(
        b_before_pub["segments"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["key"] != "123000_30"),
        "unpublished glow must be hidden before receipt flips ready"
    );
    // Flip receipt to done: true without touching chronicle/{day}!
    write_file(
        &receipt_path,
        json!({
            "done": true,
            "day": day,
            "stream": "phone",
            "key": "123000_30",
            "cid": "cid-glow-browser-test"
        })
        .to_string(),
    );
    let (_, b_after_pub, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_ne!(b_after_pub["revision"].as_str().unwrap(), rev_before_pub);
    assert!(
        b_after_pub["segments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["key"] == "123000_30"),
        "receipt flip in config/glow/received must immediately expose glow segment"
    );

    // Negative-twin Glow items: failed `.gtext`, stale `input_size` `.gtext`, and symlinked raw
    // `.gframe` must NEVER leak `.gtext` lines through `browser/window` (parity with `src/glow.rs`).
    let failed_id = "00000000-0000-4000-8000-000000000004";
    let failed_dir = base.join("phone/130000_30");
    write_glow_segment(
        root,
        &failed_dir,
        day,
        "phone",
        "130000_30",
        failed_id,
        "",
        false,
        &["glow-1.gframe"],
    );
    let frame_len = fs::metadata(failed_dir.join("glow-1.gframe"))
        .unwrap()
        .len();
    write_file(
        &failed_dir.join("glow-1.gtext"),
        format!(
            "{}\n{}\n",
            json!({
                "_solstone_processing": {
                    "schema": vocab::SCHEMA,
                    "handler": vocab::HANDLER_DEPICT,
                    "state": vocab::STATE_FAILED,
                    "input_size": frame_len,
                }
            }),
            json!({"text": "LEAKED FAILED GLOW TEXT"})
        ),
    );

    let stale_id = "00000000-0000-4000-8000-000000000005";
    let stale_dir = base.join("phone/130500_30");
    write_glow_segment(
        root,
        &stale_dir,
        day,
        "phone",
        "130500_30",
        stale_id,
        "",
        false,
        &["glow-1.gframe"],
    );
    write_file(
        &stale_dir.join("glow-1.gtext"),
        format!(
            "{}\n{}\n",
            json!({
                "_solstone_processing": {
                    "schema": vocab::SCHEMA,
                    "handler": vocab::HANDLER_DEPICT,
                    "state": vocab::STATE_ANALYZED,
                    "input_size": frame_len + 999,
                }
            }),
            json!({"text": "LEAKED STALE GLOW TEXT"})
        ),
    );

    #[cfg(unix)]
    let mut neg_picks = vec![["phone", "130000_30"], ["phone", "130500_30"]];
    #[cfg(not(unix))]
    let neg_picks = vec![["phone", "130000_30"], ["phone", "130500_30"]];

    #[cfg(unix)]
    {
        let sym_id = "00000000-0000-4000-8000-000000000006";
        let sym_dir = base.join("phone/131000_30");
        write_glow_segment(
            root,
            &sym_dir,
            day,
            "phone",
            "131000_30",
            sym_id,
            "",
            false,
            &["glow-1.gframe"],
        );
        let target_copy = sym_dir.join("real_frame.jpg");
        fs::rename(sym_dir.join("glow-1.gframe"), &target_copy).unwrap();
        std::os::unix::fs::symlink(&target_copy, sym_dir.join("glow-1.gframe")).unwrap();
        write_file(
            &sym_dir.join("glow-1.gtext"),
            format!(
                "{}\n{}\n",
                json!({
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "handler": vocab::HANDLER_DEPICT,
                        "state": vocab::STATE_ANALYZED,
                        "input_size": fs::metadata(&target_copy).unwrap().len(),
                    }
                }),
                json!({"text": "LEAKED SYMLINK GLOW TEXT"})
            ),
        );
        neg_picks.push(["phone", "131000_30"]);
    }

    let neg_q =
        crate::browser::percent_encode_query_value(&serde_json::to_string(&neg_picks).unwrap());
    let (sn, bn, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={neg_q}"),
    )
    .await;
    assert_eq!(sn, StatusCode::OK, "{bn}");
    let neg_items = bn["items"].as_array().unwrap();
    assert_eq!(neg_items[0]["preview_state"], "failed", "{}", neg_items[0]);
    assert_eq!(neg_items[0]["lines"].as_array().unwrap().len(), 0);
    assert_eq!(neg_items[1]["preview_state"], "pending", "{}", neg_items[1]);
    assert_eq!(neg_items[1]["lines"].as_array().unwrap().len(), 0);
    #[cfg(unix)]
    {
        assert_eq!(
            neg_items[2]["lines"].as_array().unwrap().len(),
            0,
            "symlinked glow input must leak zero lines: {}",
            neg_items[2]
        );
    }
}

#[tokio::test]
async fn browser_bound_photos_stream_conversation_dedup_unresolved_and_utf8_cache() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);

    // 1. Device-named photo stream bound to PHOTOS_SOURCE via `bind_named_stream`:
    //    private-only excluded, private composite stripped/suppressed, kept photo serves original
    //    while blocking `library_photo_original.jpg` across all four browser endpoints.
    let bound_cid = format!("sha256:{}", "1".repeat(64));
    solstone_core_segment::bind_named_stream(
        root,
        day,
        "100000_0",
        "phone_photos",
        &bound_cid,
        solstone_core_segment::PHOTOS_SOURCE,
        &solstone_core_segment::StreamHints::default(),
    )
    .unwrap();

    // Private-only photo on bound stream.
    write_file(&base.join("phone_photos/100000_0/original.jpg"), &jpg);
    write_file(
        &base.join("phone_photos/100000_0/library_photo_input.json"),
        "{}",
    );
    write_file(
        &base.join("phone_photos/100000_0/library_photo_original.jpg"),
        &jpg,
    );

    // Private composite on bound stream (flipped private + independent audio).
    write_file(&base.join("phone_photos/100100_60/original.jpg"), &jpg);
    write_file(
        &base.join("phone_photos/100100_60/library_photo_result.json"),
        r#"{"status":"private"}"#,
    );
    write_file(
        &base.join("phone_photos/100100_60/image_meta.json"),
        r#"{"caption":"BOUND SECRET CAPTION"}"#,
    );
    write_file(
        &base.join("phone_photos/100100_60/audio.wav"),
        b"RIFF0000WAVE",
    );
    write_file(
        &base.join("phone_photos/100100_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:01:05\",\"text\":\"bound audio line\"}\n",
    );

    // Kept photo on bound stream WITH settled `photo_observation.json` and internal staging file beside it.
    write_file(&base.join("phone_photos/100200_0/original.jpg"), &jpg);
    write_file(
        &base.join("phone_photos/100200_0/library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    write_photo_obs(
        &base.join("phone_photos/100200_0"),
        day,
        "phone_photos",
        "100200_0",
        "Bound kept sunset",
    );
    write_file(
        &base.join("phone_photos/100200_0/library_photo_original.jpg"),
        &jpg,
    );

    // 2. Composite `claude_code_transcript.jsonl` (speaker + untimed: true) + pending `audio.wav`:
    //    must NEVER re-parse chat turns as `modality: "audio"` / `tab: "audio"` or fabricate clock "000000"!
    write_file(
        &base.join("laptop/110000_60/claude_code_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({ "untimed": true }),
            json!({ "start": "00:00:00", "speaker": "Alex", "text": "pair session line" })
        ),
    );
    write_file(&base.join("laptop/110000_60/audio.wav"), b"RIFF0000WAVE");

    // 3. Unresolved `import.text` conversations (`.md` and `.jsonl`, with header `"text"` guard):
    //    must extract readable lines with `preview_state: "ready"`, `clock` omitted, `tab: "transcript"`.
    write_file(
        &base.join("import.text/000000_0/imported.md"),
        "# Imported Chat\n\nUnresolved markdown message\n",
    );
    write_file(
        &base.join("import.text/000000_1/conversation_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({ "text": "HEADER MUST NOT EMIT AS TURN", "title": "Imported Thread" }),
            json!({ "start": "00:00:00", "speaker": "Sam", "text": "Unresolved jsonl turn" })
        ),
    );

    // 4. >16 KiB `talents/folder_activity.json` whose 2-byte UTF-8 sequence (`é` = 0xC3 0xA9)
    //    deterministically straddles byte 16,384 (bytes 16,383..16,385):
    //    `owner_facet` must still be extracted so creating `facets/utf8split` invalidates DAY_CACHE!
    let mut events_pad = Vec::new();
    let mut idx = 0usize;
    loop {
        let candidate = json!({
            "v": 1,
            "folder_id": "f_utf8",
            "folder_name": "Utf8Drop",
            "owner_facet": "utf8split",
            "events": events_pad
        })
        .to_string();
        if candidate.len() > 16_100 {
            break;
        }
        events_pad.push(json!({
            "key": format!("e{idx}"),
            "event": "added",
            "path": format!("item_{idx:04}.txt"),
            "at": "2026-03-04T12:00:05Z",
            "at_ms": 1_772_625_605_000i64 + (idx as i64) * 1000,
            "offset_ms": 5000 + (idx as i64) * 1000
        }));
        idx += 1;
    }
    // Add one final event whose `path` places `'é'` right across byte 16,383..16,385.
    let marker = "SPLIT_MARKER_HERE";
    let mut probe_events = events_pad.clone();
    probe_events.push(json!({
        "key": format!("e{idx}"),
        "event": "added",
        "path": marker,
        "at": "2026-03-04T12:00:05Z",
        "at_ms": 1_772_625_605_000i64 + (idx as i64) * 1000,
        "offset_ms": 5000 + (idx as i64) * 1000
    }));
    let probe_json = json!({
        "v": 1,
        "folder_id": "f_utf8",
        "folder_name": "Utf8Drop",
        "owner_facet": "utf8split",
        "events": probe_events
    })
    .to_string();
    let marker_pos = probe_json.find(marker).unwrap();
    assert!(marker_pos < 16_383, "marker_pos={marker_pos}");
    let exact_pad = "p".repeat(16_383 - marker_pos);
    let split_json = probe_json.replacen(marker, &format!("{exact_pad}é_tail.txt"), 1);
    assert!(
        std::str::from_utf8(&split_json.as_bytes()[..16_384])
            .is_err_and(|e| e.error_len().is_none()),
        "folder_activity.json fixture must split a multi-byte UTF-8 char right at byte 16,384"
    );
    write_file(
        &base.join("downloads/120000_60/talents/folder_activity.json"),
        &split_json,
    );

    // Verify `browser/compare` COLD (before `browser/day` warms cache) on bound photo stream!
    let (sc, bc, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660"),
    )
    .await;
    assert_eq!(sc, StatusCode::OK, "{bc}");
    let cmp_day = bc["days"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["day"] == day)
        .unwrap();
    assert_eq!(
        cmp_day["count"], 2,
        "cold compare must exclude private-only 100000_0: {cmp_day}"
    );
    assert_eq!(cmp_day["visual"]["stream"], "phone_photos");
    assert_eq!(cmp_day["visual"]["key"], "100200_0");

    // Verify `browser/day` on bound photo stream.
    let (sd, bd, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(sd, StatusCode::OK, "{bd}");
    let rev0 = bd["revision"].as_str().unwrap().to_owned();
    let segs = bd["segments"].as_array().unwrap();
    assert!(
        segs.iter()
            .all(|s| !(s["stream"] == "phone_photos" && s["key"] == "100000_0")),
        "private-only bound photo must be excluded from day: {bd}"
    );
    let bound_priv = segs
        .iter()
        .find(|s| s["stream"] == "phone_photos" && s["key"] == "100100_60")
        .unwrap();
    assert!(bound_priv.get("visual").is_none(), "{bound_priv}");
    assert_eq!(bound_priv["types"], json!(["audio"]), "{bound_priv}");
    assert!(bound_priv["data_state"].get("image").is_none());
    let bound_kept = segs
        .iter()
        .find(|s| s["stream"] == "phone_photos" && s["key"] == "100200_0")
        .unwrap();
    assert_eq!(bound_kept["visual"]["file"], "original.jpg");

    // Verify `browser/thumb` blocks private & staging targets on bound photo stream, allows kept original.
    for blocked in [
        format!(
            "/app/transcripts/api/browser/thumb/{day}/phone_photos/100000_0?file=original.jpg&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/phone_photos/100000_0?file=library_photo_original.jpg&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/phone_photos/100100_60?file=original.jpg&w=160"
        ),
        format!(
            "/app/transcripts/api/browser/thumb/{day}/phone_photos/100200_0?file=library_photo_original.jpg&w=160"
        ),
    ] {
        let (st, _, _) = get_raw(test_router(root, now), &blocked, &[]).await;
        assert_eq!(
            st,
            StatusCode::NOT_FOUND,
            "bound photo stream must block {blocked}"
        );
    }
    let (st_ok, _, _) = get_raw(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/thumb/{day}/phone_photos/100200_0?file=original.jpg&w=160"
        ),
        &[],
    )
    .await;
    assert_eq!(st_ok, StatusCode::OK);

    // Verify `browser/window` picks: bound kept observation visible, bound private caption suppressed,
    // composite chat never re-parsed as audio/clock=000000, and unresolved import.text returns readable lines.
    let picks_json = json!([
        ["phone_photos", "100100_60"],
        ["phone_photos", "100200_0"],
        ["laptop", "110000_60"],
        ["import.text", "000000_0"],
        ["import.text", "000000_1"]
    ])
    .to_string();
    let picks_q = crate::browser::percent_encode_query_value(&picks_json);
    let (sw, bw, _) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/window/{day}?mode=picks&picks={picks_q}&max_lines=3"
        ),
    )
    .await;
    assert_eq!(sw, StatusCode::OK, "{bw}");
    let items = bw["items"].as_array().unwrap();

    // Bound private composite: only audio line, zero secret caption.
    assert_eq!(items[0]["lines"].as_array().unwrap().len(), 1);
    assert_eq!(items[0]["lines"][0]["text"], "bound audio line");

    // Bound kept settled photo with `photo_observation.json`: visible and previews observation text.
    assert_eq!(items[1]["preview_state"], "ready", "{}", items[1]);
    assert_eq!(items[1]["lines"][0]["text"], "Bound kept sunset");
    assert_eq!(items[1]["lines"][0]["provenance"], "described");
    assert!(items[1]["lines"][0].get("tab").is_none());

    // Composite claude_code_transcript.jsonl (untimed + speaker) + pending audio.wav:
    // ZERO modality="audio" lines, ZERO tab="audio", ZERO fabricated clock!
    let laptop_lines = items[2]["lines"].as_array().unwrap();
    assert_eq!(
        laptop_lines.len(),
        1,
        "must not double-parse chat as audio: {}",
        items[2]
    );
    assert_eq!(laptop_lines[0]["text"], "Alex: pair session line");
    assert_eq!(laptop_lines[0]["modality"], "conversation");
    assert_eq!(laptop_lines[0]["tab"], "transcript");
    assert!(
        laptop_lines[0].get("clock").is_none(),
        "untimed conversation must never fabricate clock 000000: {}",
        items[2]
    );

    // Unresolved import.text (.md): ready + readable + tab="transcript" + no clock.
    assert_eq!(items[3]["preview_state"], "ready", "{}", items[3]);
    assert_eq!(items[3]["lines"][0]["text"], "Imported Chat");
    assert_eq!(items[3]["lines"][1]["text"], "Unresolved markdown message");
    assert_eq!(items[3]["lines"][0]["tab"], "transcript");
    assert!(items[3]["lines"][0].get("clock").is_none());

    // Unresolved import.text (.jsonl): ready + title + turn, header "text" NOT emitted as turn, no clock.
    assert_eq!(items[4]["preview_state"], "ready", "{}", items[4]);
    let text_lines: Vec<&str> = items[4]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["text"].as_str())
        .collect();
    assert!(text_lines.contains(&"Imported Thread"), "{text_lines:?}");
    assert!(
        text_lines.contains(&"Sam: Unresolved jsonl turn"),
        "{text_lines:?}"
    );
    assert!(
        !text_lines.iter().any(|t| t.contains("HEADER MUST NOT")),
        "header text must not emit as turn: {text_lines:?}"
    );
    assert!(
        items[4]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l.get("clock").is_none() && l["tab"] == "transcript")
    );

    // Create `facets/utf8split` without touching `chronicle/{day}` -> DAY_CACHE must invalidate!
    let utf8_facet_path =
        solstone_core_journal_io::durability::facet_declaration_path(root, "utf8split").unwrap();
    write_file(
        &utf8_facet_path,
        json!({
            "id": "550e8400-e29b-41d4-a716-446655440077",
            "title": "UTF8 Split",
            "color": "#aa5522"
        })
        .to_string(),
    );
    let (_, bd_after, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_ne!(
        bd_after["revision"].as_str().unwrap(),
        rev0,
        "UTF-8 split at 16 KiB must still invalidate DAY_CACHE when facet is created"
    );
    let dl_after = bd_after["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "downloads")
        .unwrap();
    assert_eq!(
        dl_after["folder"]["facet"]["name"], "utf8split",
        "{dl_after}"
    );
}

/// Dense release benchmark harness (synthetic 400-segment day + optional real journal
/// via `BENCH_JOURNAL_DIR` and `BENCH_DAYS`). Run with `--release -- --ignored --nocapture`.
#[tokio::test]
#[ignore]
async fn bench_dense_real_and_synthetic() {
    use std::time::Instant;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "America/Denver");
    let day = "20260304";
    let base = root.join("chronicle").join(day);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let jpg = make_image_bytes(640, 480, ImageFormat::Jpeg);

    // Build a 400-segment dense multi-source day across 8 streams.
    for i in 0..400u32 {
        let sec = (i * 210) % 86_000;
        let h = sec / 3600;
        let m = (sec % 3600) / 60;
        let s = sec % 60;
        let key = format!("{h:02}{m:02}{s:02}_180");
        match i % 8 {
            0 => {
                write_file(
                    &base.join(format!("talk/{key}/audio.jsonl")),
                    format!(
                        "{{\"raw\":\"audio.wav\"}}\n{{\"start\":\"{h:02}:{m:02}:{s:02}\",\"text\":\"Spoken segment {i} line one\"}}\n{{\"start\":\"{h:02}:{m:02}:{s:02}\",\"text\":\"Spoken segment {i} line two\"}}\n"
                    ),
                );
            }
            1 => {
                // 300-line screen segment for the first few screen items, standard otherwise.
                let mut content = String::from("{\"raw\":\"screen.mp4\"}\n");
                let count = if i < 24 { 300 } else { 5 };
                for line in 0..count {
                    content.push_str(&format!(
                        "{{\"timestamp\":{}.0,\"content\":{{\"window_title\":\"App {i} frame {line}\"}}}}\n",
                        line * 2
                    ));
                }
                write_file(&base.join(format!("desk/{key}/screen.jsonl")), content);
            }
            2 => {
                let pkey = format!("{h:02}{m:02}{s:02}_0");
                write_file(
                    &base.join(format!("import.image/{pkey}/original.jpg")),
                    &jpg,
                );
                write_file(
                    &base.join(format!("import.image/{pkey}/image_meta.json")),
                    format!("{{\"caption\":\"Photo {i} caption\"}}"),
                );
                write_file(
                    &base.join(format!("import.image/{pkey}/image_transcript.md")),
                    format!("> [image description — model]\n> Synthetic photo {i}\n"),
                );
            }
            3 => {
                write_file(
                    &base.join(format!("phone/{key}/location.jsonl")),
                    "{\"lat\":39.75,\"lon\":-105.22}\n{\"lat\":39.76,\"lon\":-105.21}\n",
                );
            }
            4 => {
                write_file(
                    &base.join(format!("browser/{key}/browser_docs.jsonl")),
                    format!(
                        "{{\"t\":\"segment_start\",\"site\":\"docs.example\",\"title\":\"Doc page {i}\"}}\n"
                    ),
                );
            }
            5 => {
                write_file(
                    &base.join(format!("talk_desk/{key}/audio.jsonl")),
                    format!(
                        "{{\"raw\":\"audio.wav\"}}\n{{\"start\":\"{h:02}:{m:02}:{s:02}\",\"text\":\"Composite audio {i}\"}}\n"
                    ),
                );
                write_file(
                    &base.join(format!("talk_desk/{key}/screenshot_screen.jpg")),
                    &jpg,
                );
            }
            6 => {
                write_file(
                    &base.join(format!("import.obsidian/000000_{i}/note_transcript.md")),
                    format!("# Note {i}\nBody line for synthetic note {i}\n"),
                );
            }
            _ => {
                write_file(
                    &base.join(format!("import.email/{key}/conversation_transcript.jsonl")),
                    format!(
                        "{{\"source\":\"email\",\"first_sent_at\":\"2026-03-04T18:00:00Z\",\"last_sent_at\":\"2026-03-04T18:05:00Z\"}}\n{{\"start\":\"00:00:00\",\"subject\":\"Thread {i}\",\"text\":\"Message body {i}\"}}\n"
                    ),
                );
            }
        }
    }
    // Add 12-photo burst at 14:00:00..14:01:50 + away-zone event.
    for b in 0..12u32 {
        let pkey = format!("1400{:02}_0", b * 5);
        write_file(&base.join(format!("photos/{pkey}/original.jpg")), &jpg);
        write_file(
            &base.join(format!("photos/{pkey}/library_photo_result.json")),
            r#"{"status":"kept"}"#,
        );
    }

    let app = test_router(root, now);
    let t0 = Instant::now();
    let (s, _, b_day_cold) = get_raw(
        app.clone(),
        &format!("/app/transcripts/api/browser/day/{day}"),
        &[],
    )
    .await;
    let d_cold = t0.elapsed();
    assert_eq!(s, StatusCode::OK);

    let t1 = Instant::now();
    let (s, _, b_day_warm) = get_raw(
        app.clone(),
        &format!("/app/transcripts/api/browser/day/{day}"),
        &[],
    )
    .await;
    let d_warm = t1.elapsed();
    assert_eq!(s, StatusCode::OK);

    let overview: Value = serde_json::from_slice(&b_day_warm).unwrap();
    let picks: Vec<[String; 2]> = overview["segments"]
        .as_array()
        .unwrap()
        .iter()
        .take(24)
        .map(|s| {
            [
                s["stream"].as_str().unwrap().to_owned(),
                s["key"].as_str().unwrap().to_owned(),
            ]
        })
        .collect();
    let picks_q =
        crate::browser::percent_encode_query_value(&serde_json::to_string(&picks).unwrap());

    let t2 = Instant::now();
    let (sw, _, b_picks) = get_raw(
        app.clone(),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={picks_q}"),
        &[],
    )
    .await;
    let d_picks = t2.elapsed();
    assert_eq!(sw, StatusCode::OK);

    let t3 = Instant::now();
    let (sc, _, b_cmp) = get_raw(
        app.clone(),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660"),
        &[],
    )
    .await;
    let d_cmp = t3.elapsed();
    assert_eq!(sc, StatusCode::OK);

    let thumb_uri =
        format!("/app/transcripts/api/browser/thumb/{day}/photos/140000_0?file=original.jpg&w=320");
    let t4 = Instant::now();
    let (st1, h1, b_th_cold) = get_raw(app.clone(), &thumb_uri, &[]).await;
    let d_th_cold = t4.elapsed();
    assert_eq!(st1, StatusCode::OK);
    let etag = h1.get(header::ETAG).unwrap().to_str().unwrap().to_owned();

    let t5 = Instant::now();
    let (st2, _, _) = get_raw(app.clone(), &thumb_uri, &[]).await;
    let d_th_warm = t5.elapsed();
    assert_eq!(st2, StatusCode::OK);

    let t6 = Instant::now();
    let (st3, _, _) = get_raw(app.clone(), &thumb_uri, &[("if-none-match", &etag)]).await;
    let d_th_304 = t6.elapsed();
    assert_eq!(st3, StatusCode::NOT_MODIFIED);

    println!(
        "SYNTHETIC_400 segs={} day_cold={:.2}ms ({}B) day_warm={:.2}ms picks24={:.2}ms ({}B) compare7d={:.2}ms ({}B) thumb_cold={:.2}ms ({}B) thumb_warm={:.2}ms thumb_304={:.2}ms",
        overview["segments"].as_array().unwrap().len(),
        d_cold.as_secs_f64() * 1000.0,
        b_day_cold.len(),
        d_warm.as_secs_f64() * 1000.0,
        d_picks.as_secs_f64() * 1000.0,
        b_picks.len(),
        d_cmp.as_secs_f64() * 1000.0,
        b_cmp.len(),
        d_th_cold.as_secs_f64() * 1000.0,
        b_th_cold.len(),
        d_th_warm.as_secs_f64() * 1000.0,
        d_th_304.as_secs_f64() * 1000.0,
    );

    if let Ok(journal_dir) = std::env::var("BENCH_JOURNAL_DIR") {
        let jpath = PathBuf::from(journal_dir);
        let bench_days = std::env::var("BENCH_DAYS").unwrap_or_else(|_| "20251022,20251230".into());
        let before_tree = snapshot_tree(&jpath);
        let japp = test_router(&jpath, now);
        for d in bench_days
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let t0 = Instant::now();
            let (s0, _, bc) = get_raw(
                japp.clone(),
                &format!("/app/transcripts/api/browser/day/{d}"),
                &[],
            )
            .await;
            let dc = t0.elapsed();
            assert_eq!(s0, StatusCode::OK, "day {d}");

            let t1 = Instant::now();
            let (s1, _, bw) = get_raw(
                japp.clone(),
                &format!("/app/transcripts/api/browser/day/{d}"),
                &[],
            )
            .await;
            let dw = t1.elapsed();
            assert_eq!(s1, StatusCode::OK);

            let ov: Value = serde_json::from_slice(&bw).unwrap();
            let segs = ov["segments"].as_array().unwrap();
            let picks: Vec<[String; 2]> = segs
                .iter()
                .take(24)
                .map(|s| {
                    [
                        s["stream"].as_str().unwrap().to_owned(),
                        s["key"].as_str().unwrap().to_owned(),
                    ]
                })
                .collect();
            let pq =
                crate::browser::percent_encode_query_value(&serde_json::to_string(&picks).unwrap());

            let t2 = Instant::now();
            let (sw, _, bp) = get_raw(
                japp.clone(),
                &format!("/app/transcripts/api/browser/window/{d}?mode=picks&picks={pq}"),
                &[],
            )
            .await;
            let dp = t2.elapsed();
            assert_eq!(sw, StatusCode::OK);

            let t2b = Instant::now();
            let (sh, _, bh) = get_raw(
                japp.clone(),
                &format!("/app/transcripts/api/browser/window/{d}?mode=hours"),
                &[],
            )
            .await;
            let dh = t2b.elapsed();
            assert_eq!(sh, StatusCode::OK);

            let t3 = Instant::now();
            let (sc, _, bcmp) = get_raw(
                japp.clone(),
                &format!("/app/transcripts/api/browser/compare/{d}?from_min=600&to_min=660"),
                &[],
            )
            .await;
            let dcmp = t3.elapsed();
            assert_eq!(sc, StatusCode::OK);

            // Check location-only preview state on this real journal day.
            let loc_picks: Vec<[String; 2]> = segs
                .iter()
                .filter(|s| s.get("location_only").and_then(Value::as_bool) == Some(true))
                .take(3)
                .map(|s| {
                    [
                        s["stream"].as_str().unwrap().to_owned(),
                        s["key"].as_str().unwrap().to_owned(),
                    ]
                })
                .collect();
            let loc_states = if !loc_picks.is_empty() {
                let lq = crate::browser::percent_encode_query_value(
                    &serde_json::to_string(&loc_picks).unwrap(),
                );
                let (_, lj, _) = get_json(
                    japp.clone(),
                    &format!("/app/transcripts/api/browser/window/{d}?mode=picks&picks={lq}"),
                )
                .await;
                lj["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|i| {
                        format!(
                            "{}:{}",
                            i["preview_state"].as_str().unwrap_or("?"),
                            i["lines"].as_array().map_or(0, Vec::len)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            } else {
                "none".into()
            };

            // Benchmark first decodable visual thumbnail if present.
            let thumb_report = if let Some(vis_url) =
                segs.iter().find_map(|s| s["visual"]["thumb_url"].as_str())
            {
                let t4 = Instant::now();
                let (st1, h1, bt) = get_raw(japp.clone(), vis_url, &[]).await;
                let dt1 = t4.elapsed();
                assert_eq!(st1, StatusCode::OK, "{vis_url}");
                let etag = h1.get(header::ETAG).unwrap().to_str().unwrap().to_owned();
                let t5 = Instant::now();
                let (st2, _, _) = get_raw(japp.clone(), vis_url, &[]).await;
                let dt2 = t5.elapsed();
                assert_eq!(st2, StatusCode::OK);
                let t6 = Instant::now();
                let (st3, _, _) = get_raw(japp.clone(), vis_url, &[("if-none-match", &etag)]).await;
                let dt3 = t6.elapsed();
                assert_eq!(st3, StatusCode::NOT_MODIFIED);
                format!(
                    "thumb_cold={:.2}ms ({}B) thumb_warm={:.2}ms thumb_304={:.2}ms",
                    dt1.as_secs_f64() * 1000.0,
                    bt.len(),
                    dt2.as_secs_f64() * 1000.0,
                    dt3.as_secs_f64() * 1000.0,
                )
            } else {
                "thumb=none".into()
            };

            println!(
                "REAL_DAY {d} segs={} day_cold={:.2}ms ({}B) day_warm={:.2}ms picks24={:.2}ms ({}B) hours={:.2}ms ({}B) compare7d={:.2}ms ({}B) loc=[{loc_states}] {thumb_report}",
                segs.len(),
                dc.as_secs_f64() * 1000.0,
                bc.len(),
                dw.as_secs_f64() * 1000.0,
                dp.as_secs_f64() * 1000.0,
                bp.len(),
                dh.as_secs_f64() * 1000.0,
                bh.len(),
                dcmp.as_secs_f64() * 1000.0,
                bcmp.len(),
            );
        }
        let after_tree = snapshot_tree(&jpath);
        assert_eq!(
            before_tree, after_tree,
            "real journal must remain 100% read-only"
        );
    }
}

fn purchase_fixture(root: &Path) -> PathBuf {
    write_journal_config(root, "UTC");
    let dir = root
        .join("chronicle")
        .join("20260304")
        .join("lunchmoney.123")
        .join("120000_300");
    write_file(
        &dir.join("transaction_rows.jsonl"),
        concat!(
            r#"{"id":42,"date":"2026-03-04","time":null,"payee":"Cedar Cafe","currency":"usd","amount":"4.7500","is_pending":false,"external_id":"private-id"}"#,
            "\n"
        ),
    );
    dir
}

#[tokio::test]
async fn purchase_rows_require_a_live_whole_segment_and_explicit_fetch() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dir = purchase_fixture(root);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let uri = "/app/transcripts/api/segment/20260304/lunchmoney.123/120000_300/transactions";
    let (status, headers, bytes) = get_raw(test_router(root, now), uri, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        headers[header::CACHE_CONTROL]
            .to_str()
            .unwrap()
            .contains("no-store")
    );
    let rows: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(rows[0]["amount"], "4.7500");
    assert!(rows[0]["time"].is_null());
    assert!(!String::from_utf8(bytes).unwrap().contains("private-id"));
    let hidden = || async {
        let (status, _, body) = get_json(test_router(root, now), uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(!body.contains("4.7500"));
    };
    write_file(&dir.join("tombstone.json"), "{}");
    hidden().await;
    #[cfg(unix)]
    {
        fs::remove_file(dir.join("tombstone.json")).unwrap();
        let path = dir.join("transaction_rows.jsonl");
        let elsewhere = root.join("private");
        fs::rename(&path, &elsewhere).unwrap();
        std::os::unix::fs::symlink(elsewhere, path).unwrap();
        hidden().await;
    }
}

#[tokio::test]
async fn purchases_never_supply_a_noon_cue_from_filing_time() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let dir = purchase_fixture(root);
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let get = |uri: &'static str| async move {
        let (status, body, raw) = get_json(test_router(root, now), uri).await;
        assert_eq!(status, StatusCode::OK, "{raw}");
        assert!(
            !raw.contains("4.7500") && !raw.contains("private-id"),
            "{raw}"
        );
        body
    };
    let detail = "/app/transcripts/api/segment/20260304/lunchmoney.123/120000_300";
    let overview = "/app/transcripts/api/browser/day/20260304";
    let shelf = "/app/transcripts/api/browser/window/20260304?mode=date_only";
    let compare =
        "/app/transcripts/api/browser/compare/20260304?from_min=720&to_min=725&days=20260304";
    assert!(get(detail).await["transaction"]["summary"].is_null());
    assert_eq!(get(shelf).await["items"][0]["preview_state"], "pending");
    let text = "A purchase at Cedar Cafe.";
    let summary = dir.join("transaction_summary.md");
    write_file(&summary, text);
    for timing in ["date_only", "mixed", "timed"] {
        if timing != "date_only" {
            write_file(
                &dir.join("transaction_timing.json"),
                json!({"timing":timing}).to_string(),
            );
        }
        let cold = get(compare).await;
        let day = get(overview).await;
        let seg = &day["segments"][0];
        assert_eq!(seg["transaction_timing"], timing);
        assert_eq!(get(detail).await["transaction"]["summary"], text);
        let warm = get(compare).await;
        assert_eq!(cold, warm);
        if timing == "timed" {
            assert_eq!(seg["start_sec"], 43200);
            assert!(warm.to_string().contains(text));
        } else {
            assert_eq!(seg["timing"], "date_only");
            assert!(!warm.to_string().contains("lunchmoney"));
            let preview = get(shelf).await;
            let line = &preview["items"][0]["lines"][0];
            assert_eq!(line["text"], text);
            assert_eq!(line["provenance"], "described");
            assert!(line.get("clock").is_none());
        }
    }
    fs::remove_file(summary).unwrap();
    assert!(get(detail).await["transaction"]["summary"].is_null());
    assert!(!get(compare).await.to_string().contains(text));
}

fn write_note_stream(root: &Path, stream: &str, source: Option<&str>) {
    write_file(
        &root.join(format!("streams/{stream}.json")),
        json!({
            "name": stream, "kind": "observer", "created_at": 1, "seq": 1, "source": source
        })
        .to_string(),
    );
}

#[tokio::test]
async fn obsidian_note_detail_follows_the_source_and_keeps_unbound_archive_notes() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let app = test_router(root, Timestamp::from_second(1_772_650_000).unwrap());
    // Archive merge omits the registry. Tail repair can recreate an unbound record.
    write_note_stream(root, "obsidian", Some("obsidian"));
    write_note_stream(root, "vault", Some("obsidian"));
    write_note_stream(root, "repaired_obsidian", None);
    let streams = ["obsidian", "vault", "phone_obsidian", "repaired_obsidian"];
    for stream in streams {
        write_file(
            &root.join(format!(
                "chronicle/20260304/{stream}/094000_300/note_transcript.md"
            )),
            "Synthetic vault note",
        );
        let url = format!("/app/transcripts/api/segment/20260304/{stream}/094000_300");
        let (status, detail, raw) = get_json(app.clone(), &url).await;
        assert_eq!(status, StatusCode::OK, "{raw}");
        let chunk = &detail["chunks"][0];
        assert_eq!(chunk["markdown"], "Synthetic vault note", "{stream}");
        assert_eq!(chunk["source_ref"]["filename"], "note_transcript.md");
    }
    let (_, day, _) = get_json(app.clone(), "/app/transcripts/api/day/20260304").await;
    let rows = day["segments"].as_array().unwrap();
    assert_eq!(rows.len(), streams.len());
    for row in rows {
        assert_eq!(row["types"], json!(["markdown"]));
    }

    write_note_stream(root, "phone_obsidian", Some("microphone"));
    let url = "/app/transcripts/api/segment/20260304/phone_obsidian/094000_300";
    let (status, detail, raw) = get_json(app.clone(), url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(detail["chunks"], json!([]));

    write_file(&root.join("streams/phone_obsidian.json"), "{");
    let (status, detail, raw) = get_json(app, url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let warning = &detail["warning_details"][0];
    assert_eq!(warning["file"], "streams/phone_obsidian.json");
    assert!(!raw.contains(root.to_str().unwrap()));
}

#[tokio::test]
async fn obsidian_binding_refreshes_the_cached_day() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    write_file(
        &root.join("chronicle/20260304/vault/094000_300/note_transcript.md"),
        "Synthetic vault note",
    );
    let app = test_router(root, Timestamp::from_second(1_772_650_000).unwrap());
    let url = "/app/transcripts/api/browser/day/20260304";
    write_note_stream(root, "vault", Some("microphone"));
    let (status, before, raw) = get_json(app.clone(), url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    write_note_stream(root, "vault", Some("obsidian"));
    let (status, after, raw) = get_json(app, url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_ne!(before["revision"], after["revision"]);
    assert_ne!(before["segments"][0]["types"], json!(["markdown"]));
    let note = &after["segments"][0];
    assert_eq!(note["types"], json!(["markdown"]));
    assert_eq!(note["data_state"], json!({"markdown": "analyzed"}));
}

#[tokio::test]
async fn day_fingerprint_ignores_mutable_stream_and_config_churn() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    write_file(
        &root.join(format!("chronicle/{day}/talk/090000_300/audio.jsonl")),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"09:00:05\",\"text\":\"hello\"}\n",
    );
    write_file(
        &root.join("streams/talk.json"),
        json!({
            "name": "talk",
            "kind": "device",
            "host": null,
            "platform": "macos",
            "created_at": 1700000000,
            "last_day": "20260304",
            "last_segment": "090000_300",
            "seq": 1,
            "source": "microphone"
        })
        .to_string(),
    );
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let url = format!("/app/transcripts/api/browser/day/{day}");

    let (status, first, raw) = get_json(test_router(root, now), &url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let rev1 = first["revision"].as_str().unwrap().to_owned();

    // Updating mutable stream sequence/tail fields or unrelated journal config keys keeps revision stable.
    write_file(
        &root.join("streams/talk.json"),
        json!({
            "name": "talk",
            "kind": "device",
            "host": null,
            "platform": "macos",
            "created_at": 1700000000,
            "last_day": "20260305",
            "last_segment": "101500_300",
            "seq": 42,
            "source": "microphone"
        })
        .to_string(),
    );
    write_file(
        &root.join("config/journal.json"),
        json!({
            "setup": { "completed_at": 1 },
            "identity": { "name": "Test Owner", "timezone": "UTC" },
            "providers": { "active": { "provider": "other", "checked_at": 999 } }
        })
        .to_string(),
    );
    let (status, second, raw) = get_json(test_router(root, now), &url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(second["revision"].as_str().unwrap(), rev1);

    // Changing owner timezone invalidates the day revision.
    write_journal_config(root, "America/Denver");
    let (status, third, raw) = get_json(test_router(root, now), &url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let rev3 = third["revision"].as_str().unwrap().to_owned();
    assert_ne!(rev3, rev1);

    // Changing stream classification (e.g. to photos) also invalidates the revision.
    write_file(
        &root.join("streams/talk.json"),
        json!({
            "name": "talk",
            "kind": "device",
            "host": null,
            "platform": "macos",
            "created_at": 1700000000,
            "last_day": "20260305",
            "last_segment": "101500_300",
            "seq": 43,
            "source": "photos"
        })
        .to_string(),
    );
    let (status, fourth, raw) = get_json(test_router(root, now), &url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_ne!(fourth["revision"].as_str().unwrap(), rev3);
}

/// Neither the owner's pick nor an offer touches the day itself.
#[tokio::test]
async fn a_day_stops_saying_a_recording_waits_once_it_does_not() {
    use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
    use solstone_core_system::speech_routing::{
        bind_intent_at_admission, hash_raw_file, unit_for_segment_raw,
    };
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let raw = root.join(format!("chronicle/{day}/talk/090000_300/mic_audio.flac"));
    write_file(&raw, "speech");
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let url = format!("/app/transcripts/api/browser/day/{day}");
    let digest = hash_raw_file(&raw).unwrap();
    let unit = unit_for_segment_raw(day, "talk", "090000_300", "mic_audio.flac", false).unwrap();
    let intent = solstone_core_system::speech_routing::intent_path(root, &unit.id().unwrap());
    let mut revisions = Vec::new();
    for (language, waits) in [("mr", true), ("te", false)] {
        let _ = fs::remove_file(&intent);
        bind_intent_at_admission(
            root,
            &unit,
            "mic_audio.flac",
            &digest.sha256,
            digest.size,
            language,
            SpeechLanguageOrigin::JournalFollow,
        )
        .unwrap();
        let (status, body, text) = get_json(test_router(root, now), &url).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            body["waiting_speech"].is_object(),
            waits,
            "{language}: {text}"
        );
        revisions.push(body["revision"].clone());
    }
    assert_ne!(revisions[0], revisions[1]);
}

#[tokio::test]
async fn compare_deduplicates_identical_cue_text_across_streams() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    for stream in ["device-a", "device-b"] {
        write_file(
            &root.join(format!("chronicle/{day}/{stream}/090000_300/audio.jsonl")),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"09:00:05\",\"text\":\"Shared Morning Note\"}\n",
        );
    }
    let now = Timestamp::from_second(1_772_650_000).unwrap();
    let url =
        format!("/app/transcripts/api/browser/compare/{day}?from_min=540&to_min=555&days={day}");
    let (status, body, raw) = get_json(test_router(root, now), &url).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let cues = body["days"][0]["cues"].as_array().unwrap();
    assert_eq!(
        cues.len(),
        1,
        "expected identical cues across streams to dedup: {body}"
    );
    assert_eq!(cues[0]["text"], "Shared Morning Note");
}

/// Screen text opens with a notice about the record, and terminal text is full
/// of box borders. A preview shows the first words that were on the screen.
#[test]
fn a_screen_text_preview_starts_at_the_first_words() {
    let temporary = TempDir::new().unwrap();
    let path = temporary.path().join("screen_text.md");
    let preview = |content: &str| {
        write_file(&path, content);
        let mut lines = Vec::new();
        super::preview::extract_screen_text_md(&path, "090000_300", 3, &mut lines);
        lines.into_iter().map(|line| line.text).collect::<Vec<_>>()
    };
    let lines = preview(concat!(
        "# screen text\n\nThis says what was visible, not what was done.\n\n",
        "## 00:05 \u{b7} terminal\n\u{256d}\u{2500}\u{2500}\u{2500}\u{256e}\ncargo test --lib\n"
    ));
    assert!(
        lines.iter().any(|line| line.contains("cargo test")),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.contains("what was visible") || line.contains('\u{2500}')),
        "{lines:?}"
    );
    // A record without times has no notice to step over.
    assert_eq!(preview("plain words\n"), ["plain words"]);
}

/// A terminal opens with the same line on every screen, and one screen can be
/// larger than other previews read. What it printed since comes first.
#[test]
fn a_terminal_preview_leads_with_what_was_printed() {
    // Each screen is a window's id and name, its active pane's id, and its text.
    type Screen<'a> = (&'a str, &'a str, &'a str, &'a str);
    let preview = |sessions: &[&[Screen<'_>]]| {
        let temporary = TempDir::new().unwrap();
        let paths = (0..sessions.len())
            .map(|session| {
                temporary
                    .path()
                    .join(format!("tmux_{session}_screen.jsonl"))
            })
            .collect::<Vec<_>>();
        for (path, screens) in paths.iter().zip(sessions) {
            let rows = screens
                .iter()
                .enumerate()
                .map(|(second, (window, name, pane, text))| {
                    // More than most previews read, and little enough that a
                    // terminal's read takes in every screen here.
                    let padding = "\u{1b}[0m".repeat(5000);
                    json!({"timestamp": second, "content": {"tmux": {
                        "window": {"id": window, "name": name},
                        "panes": [{"id": pane, "active": true,
                            "content": format!("kites 40%{padding}\n{text}")}]}}})
                    .to_string()
                });
            write_file(path, rows.collect::<Vec<_>>().join("\n"));
        }
        let mut lines = Vec::new();
        super::preview::extract_screen_preview(
            temporary.path(),
            None,
            &paths,
            0,
            1,
            &mut lines,
            &mut false,
        );
        let line = lines.into_iter().next().unwrap();
        (line.text, line.offset_sec.unwrap())
    };
    let is = |text: &str, second| (text.to_owned(), second);

    let printed: &[Screen<'_>] = &[
        ("@0", "", "%0", "$ fly"),
        ("@0", "", "%0", "$ fly\nthe line snapped"),
    ];
    assert_eq!(preview(&[printed]), is("the line snapped", 1));
    // Another window's screen in between, or another pane's, is not what this
    // one is compared with, even under the same name.
    let elsewhere: &[Screen<'_>] = &[
        ("@0", "sail", "%0", "$ fly"),
        ("@1", "sail", "%1", "$ mend"),
        ("@0", "sail", "%2", "$ wait"),
        ("@0", "sail", "%0", "$ fly\nlanded"),
    ];
    assert_eq!(preview(&[elsewhere]), is("sail: landed", 3));
    // A window that changes its name is still the same window.
    let renamed: &[Screen<'_>] = &[
        ("@0", "sail", "%0", "$ fly"),
        ("@0", "kite", "%0", "$ fly\nlanded"),
    ];
    assert_eq!(preview(&[renamed]), is("kite: landed", 1));
    // A count that moved is not a new line, and neither is a masked credential.
    let nothing: &[Screen<'_>] = &[
        ("@0", "", "%0", "9 up"),
        ("@0", "", "%0", "10 up"),
        ("@0", "", "%0", "10 up\n[sudo] password for kite:"),
    ];
    assert_eq!(preview(&[nothing]), is("kites 40%", 0));
    // A session where nothing was printed gives way to one where something was.
    assert_eq!(preview(&[nothing, printed]), is("the line snapped", 1));
}

/// Saved text is shown as one line, so a prompt and what was typed under it
/// are masked together.
#[test]
fn a_screen_preview_hides_a_secret_typed_under_its_prompt() {
    let mut wrong = Vec::new();
    for content in [
        json!({"visible_text": "Password:\nhunter2"}),
        json!({"text": "kites\nPassword:\n\nhunter2\nlanded"}),
        json!({"text": "[sudo] password for kite:\r\nhunter2"}),
        // A control character nobody sees is not the prompt's answer.
        json!({"text": "Password:\u{f}\nhunter2"}),
        json!({"text": "Password:\u{f}\n\u{f}\nhunter2"}),
        json!({"text": "Password:\u{f} \nhunter2"}),
        // One inside a secret doesn't split it.
        json!({"text": "DB_PASSWORD=hun\u{f}ter2"}),
        json!({"text": "API_KEY=\u{1b}[1mhunter2"}),
        json!({"anything": {"text": "Password:\nPassword:\nhunter2"}}),
    ] {
        let temporary = TempDir::new().unwrap();
        let path = temporary.path().join("screen.jsonl");
        write_file(
            &path,
            json!({"timestamp": 0, "content": content}).to_string(),
        );
        let mut lines = Vec::new();
        super::preview::extract_screen_preview(
            temporary.path(),
            None,
            &[path],
            0,
            3,
            &mut lines,
            &mut false,
        );
        let shown = lines.iter().map(|line| &line.text).collect::<Vec<_>>();
        if shown.is_empty() || shown.iter().any(|line| line.contains("ter2")) {
            wrong.push(format!("{content} shows {shown:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A screen can be saved while a line is typed. The finished line is what the
/// entry shows, and a line that was whole stays as it is.
#[test]
fn a_terminal_preview_shows_the_line_a_half_typed_one_became() {
    // Each screen is its window's id and name, its active pane's id, and its text.
    let preview = |screens: &[(&str, &str, &str, &str)], max_lines| {
        let temporary = TempDir::new().unwrap();
        let path = temporary.path().join("tmux_0_screen.jsonl");
        let rows = screens
            .iter()
            .enumerate()
            .map(|(second, (window, name, pane, text))| {
                json!({"timestamp": second, "content": {"tmux": {
                    "window": {"id": window, "name": name},
                    "panes": [{"id": pane, "active": true,
                        "content": format!("kites 40%\n{text}")}]}}})
                .to_string()
            });
        write_file(&path, rows.collect::<Vec<_>>().join("\n"));
        let mut lines = Vec::new();
        super::preview::extract_screen_preview(
            temporary.path(),
            None,
            &[path],
            0,
            max_lines,
            &mut lines,
            &mut false,
        );
        lines.into_iter().map(|line| line.text).collect::<Vec<_>>()
    };
    let half = "> fly the kite over the h";
    let more = "> fly the kite over the hill and";
    let whole = "> fly the kite over the hill and back";

    // The longest, under the window's name, and no step of it beside it.
    let typed = [
        ("@0", "sail", "%0", ">"),
        ("@0", "sail", "%0", half),
        ("@0", "sail", "%0", more),
        ("@0", "sail", "%0", whole),
        (
            "@0",
            "sail",
            "%0",
            "> fly the kite over the hill and back\nlanded",
        ),
    ];
    assert_eq!(preview(&typed, 1), [format!("sail: {whole}")]);
    assert_eq!(
        preview(&typed, 3),
        [
            format!("sail: {whole}"),
            "sail: landed".to_owned(),
            "sail: kites 40%".to_owned(),
        ]
    );

    // An entry that opens on the half-typed line, with nothing above it, and
    // one from a source that names its windows but gives nothing an id.
    for (window, pane) in [(json!("@0"), json!("%0")), (Value::Null, Value::Null)] {
        let temporary = TempDir::new().unwrap();
        let path = temporary.path().join("tmux_0_screen.jsonl");
        let rows = [half, whole].map(|text| {
            json!({"timestamp": 0, "content": {"tmux": {
                "window": {"id": window, "name": "sail"},
                "panes": [{"id": pane, "active": true, "content": text}]}}})
            .to_string()
        });
        write_file(&path, rows.join("\n"));
        let mut lines = Vec::new();
        super::preview::extract_screen_preview(
            temporary.path(),
            None,
            &[path],
            0,
            1,
            &mut lines,
            &mut false,
        );
        let lines: Vec<_> = lines.into_iter().map(|line| line.text).collect();
        assert_eq!(lines, [format!("sail: {whole}")], "{window}");
    }

    // Another window's line, or another pane's, isn't how this one ended.
    for elsewhere in [("@1", "sail", "%1", whole), ("@0", "sail", "%2", whole)] {
        let screens = [
            ("@0", "sail", "%0", ">"),
            ("@0", "sail", "%0", half),
            elsewhere,
        ];
        assert_eq!(preview(&screens, 1), [format!("sail: {half}")]);
    }

    // A prompt, a word or two after one, and a whole line that a longer one
    // stands beside all begin a later line without becoming it.
    let below = format!("{half}\n{whole}");
    for (line, later) in [
        (
            "ada@kite ~/long/winding path $",
            "ada@kite ~/long/winding path $ fly now",
        ),
        ("$ fly home", "$ fly home before the rain"),
        (half, below.as_str()),
    ] {
        let screens = [
            ("@0", "", "%0", ""),
            ("@0", "", "%0", line),
            ("@0", "", "%0", later),
        ];
        assert_eq!(preview(&screens, 1), [line]);
    }
}

/// The marks that dress saved screen text are not words. What only looks like
/// one is.
#[test]
fn a_screen_preview_drops_marks_and_keeps_words() {
    let temporary = TempDir::new().unwrap();
    let dir = temporary.path();
    let preview = |segment_text: Option<&str>| {
        let mut lines = Vec::new();
        super::preview::extract_screen_preview(
            dir,
            segment_text,
            &[dir.join("screen.jsonl")],
            0,
            3,
            &mut lines,
            &mut false,
        );
        lines.into_iter().map(|line| line.text).collect::<Vec<_>>()
    };
    let pane = |content: &str| {
        let row = json!({"timestamp": 1.0, "content": {"tmux": {
            "window": {"name": ""}, "panes": [{"active": true, "content": content}]}}});
        write_file(&dir.join("screen.jsonl"), row.to_string());
        preview(None)
    };
    let seen = |content: &str| {
        let row = json!({"timestamp": 1.0, "content": {"text": content},
            "analysis": {"visual_description": "a described window"}});
        write_file(&dir.join("screen.jsonl"), row.to_string());
        preview(None)
    };

    for (saved, words) in [
        ("## **Kite** plans", "Kite plans"),
        ("run `make kites` first", "run make kites first"),
        (
            "\u{2502} \u{e0b0} main \u{e0b0} \u{2588}\u{2591} 40% \u{2502}",
            "main 40%",
        ),
        ("\u{f0219} notes \u{100003}", "notes"),
        (
            "\u{91cd}\u{8981}\u{306a}**\u{51e7}**\u{306e}\u{8a71}",
            "\u{91cd}\u{8981}\u{306a}\u{51e7}\u{306e}\u{8a71}",
        ),
        // Kept as written.
        (
            "C# and #1, snake_case * 2 - ok? #kites",
            "C# and #1, snake_case * 2 - ok? #kites",
        ),
        ("ls src/**/*.rs && 2**8", "ls src/**/*.rs && 2**8"),
        (
            "\u{43f}\u{440}\u{438}\u{432}\u{435}\u{442} \u{1f389} \u{e9}t\u{e9}",
            "\u{43f}\u{440}\u{438}\u{432}\u{435}\u{442} \u{1f389} \u{e9}t\u{e9}",
        ),
    ] {
        assert_eq!(pane(saved), [words]);
        assert_eq!(seen(saved), [words]);
    }
    // A line with nothing left gives way to the next one.
    assert_eq!(
        pane("**\n\u{e0a0} \u{2588}\n```\nfirst words"),
        ["first words"]
    );
    let long_rule = format!("{}\nfirst words", "\u{2500}".repeat(400));
    assert_eq!(seen(&long_rule), ["first words"]);
    assert_eq!(seen("```rust\nfn main()"), ["fn main()"]);
    assert_eq!(seen("\u{2588}\u{2588} **"), ["a described window"]);
    // A mark doesn't keep a secret from the mask.
    assert!(!seen("**password:** `hunter2`").join("").contains("hunter2"));

    // The saved record keeps its marks: only the preview goes without them.
    let record = "## 00:05 \u{b7} notes\n```rust\n\\*\\*Kite\\*\\* \\`plans\\`\n\u{e0b0} \u{2588}\n- ## Boats\n";
    write_file(&dir.join("talents/screen_text.md"), record);
    fs::remove_file(dir.join("screen.jsonl")).unwrap();
    assert_eq!(preview(Some("090000_300")), ["Kite plans", "Boats"]);
    assert_eq!(
        fs::read_to_string(dir.join("talents/screen_text.md")).unwrap(),
        record
    );
}

#[test]
fn a_like_reads_in_words_and_never_as_a_code() {
    let temporary = TempDir::new().unwrap();
    let dir = temporary.path();
    let preview = |social: Value, transcript: &str| {
        write_file(&dir.join("social_transcript.md"), transcript);
        let mut lines = Vec::new();
        super::preview::extract_social_preview(
            solstone_core_convey_http::window_catalog::ENGLISH,
            Some(&social),
            dir,
            3,
            &mut lines,
        );
        lines.into_iter().map(|line| line.text).collect::<Vec<_>>()
    };
    let like = "like · did:plc:me · 2026-12-10T15:00:00Z\nat://did:plc:me/app.bsky.feed.like/1\n@me.example\n";
    let unknown = preview(
        json!({"item_kind": "like", "account_handle": "me.example", "author_label": "did:plc:them"}),
        like,
    );
    let known = preview(
        json!({"item_kind": "like", "account_handle": "me.example", "author_label": "them.example"}),
        like,
    );
    assert_eq!(unknown.len(), 1);
    assert_ne!(unknown, known);
    assert!(known[0].contains("@them.example"));
    let post = preview(
        json!({"item_kind": "post", "account_handle": "me.example", "author_label": "me.example"}),
        "post · did:plc:me · 2026-12-10T15:00:00Z\nat://did:plc:me/app.bsky.feed.post/1\n@me.example\nfirst snow\n",
    );
    assert_eq!(post, ["first snow"]);
    // The owner's own words can hold the same letters as a code.
    let words = preview(
        json!({"item_kind": "post"}),
        concat!(
            "reply \u{b7} did:plc:me \u{b7} 2026-12-10T15:00:00Z\n\nat://did:plc:me/app.bsky.feed.post/1\n\n",
            "what we did: shipped it\n\ntoday: did:web is neat, and at:// links too\n\n",
            "parent: at://did:plc:them/app.bsky.feed.post/2 (bafyabc)"
        ),
    );
    assert_eq!(words[0], "what we did: shipped it");
    assert!(!words.iter().any(|line| line.contains("plc:")), "{words:?}");
    assert!(
        unknown
            .iter()
            .chain(&known)
            .all(|line| !line.contains("did:"))
    );
}

#[cfg(unix)]
struct ModeGuard(Vec<(PathBuf, u32)>);

#[cfg(unix)]
impl ModeGuard {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn set_mode(&mut self, path: &Path, mode: u32, restore: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        self.0.push((path.to_path_buf(), restore));
    }
}

#[cfg(unix)]
impl Drop for ModeGuard {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        for (path, restore) in self.0.iter().rev() {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(*restore));
        }
    }
}

struct RetireGuard(Option<solstone_core_journal_io::ObjectIdentity>);

impl Drop for RetireGuard {
    fn drop(&mut self) {
        if let Some(id) = self.0.take() {
            retire_journal(id);
        }
    }
}

fn seed_bluesky_article_segment(
    root: &Path,
    day: &str,
    key: &str,
    uri: &str,
    sqlite_title: &str,
    markdown_fallback: &str,
) -> String {
    use sha2::{Digest, Sha256};

    let id = format!("{:x}", Sha256::digest(uri.as_bytes()));
    let stream = format!("import.bluesky.{id}");
    let seg_dir = root.join("chronicle").join(day).join(&stream).join(key);
    write_file(
        &seg_dir.join("social_transcript.md"),
        format!(
            "article \u{b7} did:plc:owner \u{b7} 2026-03-04T20:35:00Z\n{uri}\n@owner.example\n{markdown_fallback}\n"
        ),
    );
    write_file(
        &seg_dir.join("social.json"),
        json!({
            "uri": uri,
            "cid": "bafyarticle001",
            "did": "did:plc:owner",
            "handle": "owner.example",
            "kind": "article",
            "time": "2026-03-04T20:35:00Z",
            "value": {
                "title": sqlite_title,
                "site": "https://notes.example",
                "path": "/post-1"
            }
        })
        .to_string(),
    );

    let db_path = root.join("imports/bluesky-source/state.sqlite3");
    fs::create_dir_all(db_path.parent().unwrap()).unwrap();
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS accounts(
            did TEXT PRIMARY KEY, handle TEXT, connected INTEGER NOT NULL DEFAULT 1,
            generation INTEGER NOT NULL DEFAULT 1, selection TEXT NOT NULL,
            phase TEXT NOT NULL DEFAULT 'partial', active_kind TEXT, last_success TEXT, error TEXT,
            pds TEXT, last_checked TEXT, paused INTEGER NOT NULL DEFAULT 0, erased INTEGER NOT NULL DEFAULT 0,
            unsupported TEXT NOT NULL DEFAULT '[]', retry_at INTEGER);
         CREATE TABLE IF NOT EXISTS publications(uri TEXT PRIMARY KEY, url TEXT NOT NULL, name TEXT);
         CREATE TABLE IF NOT EXISTS items(
            id TEXT PRIMARY KEY, did TEXT NOT NULL, kind TEXT NOT NULL, cid TEXT NOT NULL,
            day TEXT NOT NULL, segment TEXT NOT NULL, epoch INTEGER NOT NULL, thread TEXT,
            held INTEGER NOT NULL DEFAULT 0, removed INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS media(
            id TEXT PRIMARY KEY, item TEXT NOT NULL, cid TEXT NOT NULL, mime TEXT NOT NULL,
            bytes INTEGER NOT NULL, state TEXT NOT NULL, last_try INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS unreadable(
            did TEXT NOT NULL, kind TEXT NOT NULL, id TEXT NOT NULL, epoch INTEGER NOT NULL,
            PRIMARY KEY(did, kind, id));",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO accounts(did, handle, selection, pds) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![
            "did:plc:owner",
            "owner.example",
            r#"{"kinds":["article"],"since":null,"future_only":false}"#,
            "https://pds.example"
        ],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO items(id, did, kind, cid, day, segment, epoch, removed) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 0)",
        rusqlite::params![id, "did:plc:owner", "article", "bafyarticle001", day, key],
    )
    .unwrap();
    drop(conn);
    stream
}

fn seed_shared_entry_projection_fixture(root: &Path) -> String {
    let day = "20260304";
    write_journal_config(root, "Pacific/Honolulu");
    let base = root.join("chronicle").join(day);
    let jpg = make_image_bytes(32, 24, ImageFormat::Jpeg);
    let png = make_image_bytes(32, 32, ImageFormat::Png);

    // 1. Ordinary segment with empty audio processing_reason_code, location readings, and away capture zone.
    write_file(
        &base.join("talk/100500_60/audio.jsonl"),
        format!(
            "{}\n",
            json!({
                "_solstone_processing": {
                    "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_EMPTY,
                    "reason_code": vocab::REASON_NO_SPEECH,
                }
            })
        ),
    );
    write_file(
        &base.join("talk/100500_60/location.jsonl"),
        "{\"lat\":39.7,\"lon\":-105.0}\n{\"lat\":39.71,\"lon\":-105.01}\n",
    );
    write_file(
        &base.join("talk/100500_60/events.jsonl"),
        format!(
            "{}\n",
            json!({
                "record_type": "device_ingest",
                "record_version": 1,
                "outcome": "accepted",
                "protocol_version": 3,
                "cid": "cid-shared-proj-zone",
                "source": "talk",
                "stream": "talk",
                "day": day,
                "segment": "100500_60",
                "files": [],
                "meta": { "tz": "Asia/Tokyo", "utc_offset_seconds": 32400 }
            })
        ),
    );

    // 2. Live spoken audio segment.
    write_file(
        &base.join("voice/101000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:10:02\",\"text\":\"morning voice note\"}\n",
    );

    // 3. All four is_conversation_jsonl shapes filed at 000000_0, plus out-of-window and non-native negative twins.
    // Pacific/Honolulu is UTC-10: 20:12Z == 10:12 local (inside [600, 660)).
    write_file(
        &base.join("laptop/000000_0/claude_code_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"first_sent_at": "2026-03-04T20:12:00Z", "last_sent_at": "2026-03-04T20:18:00Z"}),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T20:12:05Z", "text": "claude midnight cue"})
        ),
    );
    write_file(
        &base.join("devbox/000000_0/codex_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"first_sent_at": "2026-03-04T20:14:00Z", "last_sent_at": "2026-03-04T20:16:00Z"}),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T20:14:05Z", "text": "codex midnight cue"})
        ),
    );
    write_file(
        &base.join("import.claude/000000_0/conversation_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"source": "claude", "first_sent_at": "2026-03-04T20:16:00Z", "last_sent_at": "2026-03-04T20:17:00Z"}),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T20:16:05Z", "text": "conversation midnight cue"})
        ),
    );
    write_file(
        &base.join("import.chatgpt/000000_0/imported_audio.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"source": "chatgpt", "first_sent_at": "2026-03-04T20:18:00Z", "last_sent_at": "2026-03-04T20:19:00Z"}),
            json!({"start": "00:00:00", "sent_at": "2026-03-04T20:18:05Z", "text": "chatgpt midnight cue"})
        ),
    );
    // Out-of-window midnight timed chat (2026-03-05T00:00:00Z == 2026-03-04 14:00 Honolulu) with adjacent image.
    write_file(
        &base.join("laterchat/000000_0/claude_code_transcript.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"first_sent_at": "2026-03-05T00:00:00Z", "last_sent_at": "2026-03-05T00:10:00Z"}),
            json!({"start": "00:00:00", "sent_at": "2026-03-05T00:00:05Z", "text": "afternoon chat cue"})
        ),
    );
    write_file(&base.join("laterchat/000000_0/screenshot_screen.png"), &png);
    // Non-native imported_audio.jsonl at 000000_0: must NOT be treated as a timed chat for [600, 660).
    write_file(
        &base.join("import.audio/000000_0/imported_audio.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"first_sent_at": "2026-03-04T20:19:00Z", "last_sent_at": "2026-03-04T20:20:00Z"}),
            json!({"start": "00:00:00", "text": "non-native midnight audio"})
        ),
    );

    // 4. Purchases in noon window [720, 780): timed, mixed, and date_only.
    for (stream, key, timing, summary) in [
        (
            "lunchmoney.101",
            "120000_300",
            Some("timed"),
            "Timed purchase at Pine Bakery.",
        ),
        (
            "lunchmoney.102",
            "120500_300",
            Some("mixed"),
            "Mixed purchase at Oak Market.",
        ),
        (
            "lunchmoney.103",
            "121000_300",
            None,
            "Untimed purchase at River Shop.",
        ),
    ] {
        let dir = base.join(stream).join(key);
        write_file(
            &dir.join("transaction_rows.jsonl"),
            concat!(
                r#"{"id":101,"date":"2026-03-04","time":null,"payee":"Pine Bakery","currency":"usd","amount":"6.5000","is_pending":false}"#,
                "\n"
            ),
        );
        write_file(&dir.join("transaction_summary.md"), summary);
        if let Some(t) = timing {
            write_file(
                &dir.join("transaction_timing.json"),
                json!({"timing": t}).to_string(),
            );
        }
    }

    // 5. Date-only entries (note, document, untimed chat) -> date_only on Day, excluded from Compare
    //    even when Compare's window overlaps their `000000_0` key or `may_hold_timed_conversation` admits them.
    write_file(
        &base.join("import.obsidian/000000_0/note_transcript.md"),
        "# Daily Note\nExcluded date-only note.\n",
    );
    write_file(
        &base.join("import.document/000000_0/document_transcript.md"),
        "# Imported Document\nExcluded date-only document.\n",
    );
    write_file(
        &base.join("import.gemini/000000_0/imported_audio.jsonl"),
        format!(
            "{}\n{}\n",
            json!({"source": "gemini", "untimed": true}),
            json!({"start": "00:00:00", "text": "untimed chat line"})
        ),
    );

    // 6. Non-live ordinary segments: Tombstoned, Staged, and Occupied (uncertain marker).
    for key in ["102000_60", "102100_60", "102200_60"] {
        write_file(
            &base.join(format!("talk/{key}/audio.jsonl")),
            format!(
                "{{\"raw\":\"audio.wav\"}}\n{{\"start\":\"10:20:01\",\"text\":\"hidden {key}\"}}\n"
            ),
        );
    }
    write_file(&base.join("talk/102000_60/tombstone.json"), "{}");
    fs::create_dir_all(base.join(format!(
        "talk/{}102100_60",
        solstone_core_format::segment::STAGED_REMOVAL_PREFIX
    )))
    .unwrap();
    write_file(
        &base.join(format!(
            "talk/{}102200_60",
            solstone_core_format::segment::STAGED_REMOVAL_PREFIX
        )),
        "occupied marker",
    );

    // 7. Location-only segments: live (with named visit for per-read place) + Tombstoned, Staged, Occupied.
    write_file(
        &base.join("phone/102500_60/location.jsonl"),
        concat!(
            "{\"accuracy\":\"full\",\"fix_count\":1,\"gap\":false,\"kind\":\"location\",\"platform\":\"ios\",\"schema\":\"solstone.location.segment/1\",\"source\":\"location\",\"tier\":\"full\"}\n",
            "{\"lat\":39.7555,\"lon\":-105.2211,\"schema\":\"solstone.location.fix/1\",\"t\":\"2026-03-04T20:25:10Z\"}\n",
            "{\"arrival\":\"2026-03-04T20:25:00Z\",\"departure\":\"2026-03-04T20:26:00Z\",\"h_acc\":12.0,\"lat\":39.7555,\"lon\":-105.2211,\"schema\":\"solstone.location.visit/1\"}\n"
        ),
    );
    for key in ["102600_60", "102700_60", "102800_60"] {
        write_file(
            &base.join(format!("phone/{key}/location.jsonl")),
            "{\"lat\":39.75,\"lon\":-105.22}\n",
        );
    }
    write_file(&base.join("phone/102600_60/tombstone.json"), "{}");
    fs::create_dir_all(base.join(format!(
        "phone/{}102700_60",
        solstone_core_format::segment::STAGED_REMOVAL_PREFIX
    )))
    .unwrap();
    write_file(
        &base.join(format!(
            "phone/{}102800_60",
            solstone_core_format::segment::STAGED_REMOVAL_PREFIX
        )),
        "occupied location marker",
    );
    let mut store = solstone_core_location::places::PlaceStore::default();
    store.places.push(solstone_core_location::places::Place {
        id: "place_cedar".to_owned(),
        latitude: 39.7555,
        longitude: -105.2211,
        name: Some("Cedar Cafe".to_owned()),
        alias: None,
        hidden: false,
        days: vec![day.to_owned()],
        dormant: false,
    });
    store.write(root).unwrap();
    solstone_core_location::rebuild_day(
        root,
        day,
        solstone_core_location::area_tier().expect("bundled area tier"),
        None,
        &store,
        &solstone_core_location::JournalDirectory::read(root),
        &solstone_core_time::zone("Pacific/Honolulu").unwrap(),
    )
    .unwrap();

    // 8. Folder activity summary with facet badge + inline still.
    let work_facet =
        solstone_core_journal_io::durability::facet_declaration_path(root, "work").unwrap();
    write_file(
        &work_facet,
        json!({
            "id": "550e8400-e29b-41d4-a716-446655440000",
            "title": "Work",
            "color": "#2266aa"
        })
        .to_string(),
    );
    write_file(&base.join("downloads/103000_60/drop.png"), &png);
    write_file(
        &base.join("downloads/103000_60/talents/folder_activity.json"),
        json!({
            "v": 1,
            "folder_id": "f_shared",
            "folder_name": "Drops",
            "owner_facet": "work",
            "events": [{
                "key": "e1",
                "event": "added",
                "path": "drop.png",
                "at": "2026-03-04T20:30:05Z",
                "at_ms": 1_772_656_205_000i64,
                "offset_ms": 5000,
                "kind": "photos",
                "landed_file": "drop.png"
            }]
        })
        .to_string(),
    );

    // 9. Bluesky social summary backed by SQLite whose title differs from social_transcript.md.
    let bsky_stream = seed_bluesky_article_segment(
        root,
        day,
        "103500_60",
        "at://did:plc:owner/site.standard.document/sharedproj1",
        "Bluesky SQLite Summary Title",
        "Fallback markdown line",
    );

    // 10. Private library photos on both literal "photos" and bound "phone_photos" streams.
    write_file(
        &root.join("streams/phone_photos.json"),
        json!({
            "name": "phone_photos",
            "kind": "observer",
            "created_at": 1,
            "seq": 1,
            "source": "photos"
        })
        .to_string(),
    );
    for photo_stream in ["photos", "phone_photos"] {
        // Private-only photo -> excluded completely.
        write_file(
            &base.join(format!("{photo_stream}/104000_0/original.jpg")),
            &jpg,
        );
        write_file(
            &base.join(format!("{photo_stream}/104000_0/library_photo_input.json")),
            "{}",
        );

        // Private composite + pending audio.wav + photo image_meta.json zone.
        write_file(
            &base.join(format!("{photo_stream}/104100_60/original.jpg")),
            &jpg,
        );
        write_file(
            &base.join(format!("{photo_stream}/104100_60/library_photo_input.json")),
            "{}",
        );
        write_file(
            &base.join(format!("{photo_stream}/104100_60/image_meta.json")),
            r#"{"tz":"Europe/Berlin","utc_offset_seconds":3600,"caption":"PRIVATE"}"#,
        );
        write_file(
            &base.join(format!("{photo_stream}/104100_60/audio.wav")),
            b"RIFF0000WAVE",
        );

        // Flipped-private composite with stale photo_observation.json + analyzed audio.jsonl.
        write_file(
            &base.join(format!("{photo_stream}/104200_60/original.jpg")),
            &jpg,
        );
        write_file(
            &base.join(format!(
                "{photo_stream}/104200_60/library_photo_result.json"
            )),
            r#"{"status":"private"}"#,
        );
        write_photo_obs(
            &base.join(format!("{photo_stream}/104200_60")),
            day,
            photo_stream,
            "104200_60",
            "SECRET OBS",
        );
        write_file(
            &base.join(format!("{photo_stream}/104200_60/audio.wav")),
            b"RIFF0000WAVE",
        );
        write_file(
            &base.join(format!("{photo_stream}/104200_60/audio.jsonl")),
            format!(
                "{{\"raw\":\"audio.wav\"}}\n{{\"start\":\"10:42:02\",\"text\":\"{photo_stream} composite audio cue\"}}\n"
            ),
        );

        // Kept photo in a later sub-window [645, 660) as positive visual twin.
        write_file(
            &base.join(format!("{photo_stream}/105000_0/original.jpg")),
            &jpg,
        );
        write_file(
            &base.join(format!("{photo_stream}/105000_0/library_photo_result.json")),
            r#"{"status":"kept"}"#,
        );
    }

    bsky_stream
}

#[test]
fn is_live_segment_fails_closed_on_deletion_state_errors() {
    let tmp = TempDir::new().unwrap();
    let base = tmp.path().join("chronicle/20260304/talk");
    let live = base.join("100000_60");
    fs::create_dir_all(&live).unwrap();
    assert!(super::day::is_live_segment(&live));

    let tombstoned = base.join("100100_60");
    write_file(&tombstoned.join("tombstone.json"), "{}");
    assert!(!super::day::is_live_segment(&tombstoned));

    let staged = base.join("100200_60");
    fs::create_dir_all(&staged).unwrap();
    fs::create_dir_all(base.join(format!(
        "{}100200_60",
        solstone_core_format::segment::STAGED_REMOVAL_PREFIX
    )))
    .unwrap();
    assert!(!super::day::is_live_segment(&staged));

    let occupied = base.join("100300_60");
    fs::create_dir_all(&occupied).unwrap();
    write_file(
        &base.join(format!(
            "{}100300_60",
            solstone_core_format::segment::STAGED_REMOVAL_PREFIX
        )),
        "occupied",
    );
    assert!(!super::day::is_live_segment(&occupied));

    // Cross-platform deletion-state error (no parent component -> SegmentError::StreamInput).
    assert!(solstone_core_segment::owner_deletion_state(Path::new("/")).is_err());
    assert!(!super::day::is_live_segment(Path::new("/")));

    #[cfg(unix)]
    {
        let locked_parent = tmp.path().join("locked_parent");
        let child = locked_parent.join("100400_60");
        fs::create_dir_all(&child).unwrap();
        let mut guard = ModeGuard::new();
        guard.set_mode(&locked_parent, 0o000, 0o755);
        // Only assert when the OS actually enforces 0o000 (skip if running privileged).
        if solstone_core_segment::owner_deletion_state(&child).is_err() {
            assert!(!super::day::is_live_segment(&child));
        }
    }
}

#[tokio::test]
async fn shared_entry_projection_day_and_compare_cold_warm_parity() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let day = "20260304";
    let now: Timestamp = "2026-03-04T23:00:00Z".parse().unwrap();
    let bsky_stream = seed_shared_entry_projection_fixture(root);
    let identity = JournalRoot::open(root).unwrap().identity();
    let _retire = RetireGuard(Some(identity));

    let queries = vec![
        (
            "morning_all",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}"
            ),
        ),
        (
            "morning_no_loc",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&include_location=0"
            ),
        ),
        (
            "noon_purchases",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=720&to_min=780&days={day}"
            ),
        ),
        (
            "laptop_claude",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=laptop"
            ),
        ),
        (
            "devbox_codex",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=devbox"
            ),
        ),
        (
            "import_claude_conversation",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=import.claude"
            ),
        ),
        (
            "import_chatgpt",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=import.chatgpt"
            ),
        ),
        (
            "laterchat_out_of_window",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=laterchat"
            ),
        ),
        (
            "non_native_audio_midnight",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=import.audio"
            ),
        ),
        (
            "phone_location",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=phone"
            ),
        ),
        (
            "phone_location_off",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=phone&include_location=0"
            ),
        ),
        (
            "downloads_folder",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=downloads"
            ),
        ),
        (
            "bluesky_social",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream={bsky_stream}"
            ),
        ),
        (
            "photos_private_composites",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=635&to_min=645&days={day}&stream=photos"
            ),
        ),
        (
            "bound_photos_private_composites",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=635&to_min=645&days={day}&stream=phone_photos"
            ),
        ),
        (
            "photos_kept_twin",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=645&to_min=660&days={day}&stream=photos"
            ),
        ),
        (
            "date_only_obsidian_midnight",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=0&to_min=60&days={day}&stream=import.obsidian"
            ),
        ),
        (
            "date_only_document_midnight",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=0&to_min=60&days={day}&stream=import.document"
            ),
        ),
        (
            "date_only_untimed_chat_midnight",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=0&to_min=60&days={day}&stream=import.gemini"
            ),
        ),
        (
            "date_only_untimed_chat_morning",
            format!(
                "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=import.gemini"
            ),
        ),
    ];

    // Step 1: Cold Compare never populates DAY_CACHE.
    assert_eq!(day_cache_len(identity), 0);
    assert!(get_cached_day(root, day).is_none());
    let mut cold_responses = BTreeMap::<&str, Value>::new();
    for (name, uri) in &queries {
        let (st, body, raw) = get_json(test_router(root, now), uri).await;
        assert_eq!(st, StatusCode::OK, "{name}: {raw}");
        assert!(
            !raw.contains("SECRET OBS") && !raw.contains("6.5000"),
            "{name} leaked private content: {raw}"
        );
        cold_responses.insert(name, body);
    }
    assert_eq!(
        day_cache_len(identity),
        0,
        "Compare alone must never populate DAY_CACHE"
    );
    assert!(get_cached_day(root, day).is_none());

    // Step 2: Load Day on stable input and verify Day-specific enrichment + confirmed cache population.
    let (s_day, day_body, raw_day) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_day, StatusCode::OK, "{raw_day}");
    assert!(
        !raw_day.contains("SECRET OBS") && !raw_day.contains("Europe/Berlin"),
        "Day leaked private photo metadata: {raw_day}"
    );
    assert_eq!(day_body["has_location"], true);
    assert_eq!(day_body["date_only_count"], 5); // mixed + date_only purchases, obsidian note, document, untimed chat

    let segs = day_body["segments"].as_array().unwrap();
    let find_seg = |stream: &str, key: &str| {
        segs.iter()
            .find(|s| s["stream"] == stream && s["key"] == key)
    };
    for (stream, key) in [
        ("import.obsidian", "000000_0"),
        ("import.document", "000000_0"),
        ("import.gemini", "000000_0"),
    ] {
        assert_eq!(
            find_seg(stream, key).expect("date_only entry present")["timing"],
            "date_only",
            "{stream}/{key}"
        );
    }
    let talk_seg = find_seg("talk", "100500_60").expect("talk 100500_60 present");
    assert_eq!(talk_seg["processing_reason_code"]["audio"], "no_speech");
    assert_eq!(talk_seg["holds_location"], true);
    assert_eq!(talk_seg["location_readings"], 2);
    assert_eq!(talk_seg["capture_zone"]["tz"], "Asia/Tokyo");
    assert!(day_body.get("zones").is_some());

    // Non-live ordinary and location-only segments omitted.
    for (stream, key) in [
        ("talk", "102000_60"),
        ("talk", "102100_60"),
        ("talk", "102200_60"),
        ("phone", "102600_60"),
        ("phone", "102700_60"),
        ("phone", "102800_60"),
        ("photos", "104000_0"),
        ("phone_photos", "104000_0"),
    ] {
        assert!(
            find_seg(stream, key).is_none(),
            "Day must omit {stream}/{key}"
        );
    }

    // Location-only live segment gets per-read place and readings count.
    let loc_seg = find_seg("phone", "102500_60").expect("phone 102500_60 present");
    assert_eq!(loc_seg["location_only"], true);
    assert_eq!(loc_seg["holds_location"], true);
    assert_eq!(loc_seg["location_readings"], 1);
    let english_place = loc_seg["place"].as_str().expect("place present").to_owned();
    assert!(
        english_place.contains("Cedar Cafe"),
        "expected Cedar Cafe in {english_place}"
    );

    // Folder and Bluesky social summaries attached on Day.
    let folder_seg = find_seg("downloads", "103000_60").expect("downloads 103000_60 present");
    assert_eq!(folder_seg["folder"]["facet"]["name"], "work");
    assert_eq!(folder_seg["visual"]["file"], "drop.png");
    let bsky_seg = find_seg(&bsky_stream, "103500_60").expect("bluesky segment present");
    assert_eq!(
        bsky_seg["social_item"]["title"],
        "Bluesky SQLite Summary Title"
    );

    // Private composites on both literal and bound photo streams preserve audio without image metadata.
    for photo_stream in ["photos", "phone_photos"] {
        let pending = find_seg(photo_stream, "104100_60").unwrap();
        assert_eq!(pending["types"], json!(["audio"]), "{pending}");
        assert_eq!(pending["data_state"], json!({"audio": "pending"}));
        assert!(pending.get("visual").is_none());
        assert!(pending.get("capture_zone").is_none());

        let analyzed = find_seg(photo_stream, "104200_60").unwrap();
        assert_eq!(analyzed["types"], json!(["audio"]), "{analyzed}");
        assert_eq!(analyzed["data_state"], json!({"audio": "analyzed"}));
        assert!(analyzed.get("visual").is_none());
    }

    // Confirm Day cached cleanly (get_cached_day hits).
    assert_eq!(day_cache_len(identity), 1);
    assert!(get_cached_day(root, day).is_some());

    // Step 3: Confirmed warm Compare matches cold Compare identically AND satisfies positive invariants.
    for (name, uri) in &queries {
        let mut warm = None;
        for _ in 0..8 {
            if get_cached_day(root, day).is_none() {
                let (st, _, _) = get_json(
                    test_router(root, now),
                    &format!("/app/transcripts/api/browser/day/{day}"),
                )
                .await;
                assert_eq!(st, StatusCode::OK);
            }
            assert!(
                get_cached_day(root, day).is_some(),
                "{name}: cache must be warm before Compare"
            );
            let (st, body, raw) = get_json(test_router(root, now), uri).await;
            assert_eq!(st, StatusCode::OK, "{name} warm: {raw}");
            if get_cached_day(root, day).is_some() {
                warm = Some(body);
                break;
            }
        }
        let warm = warm.unwrap_or_else(|| {
            panic!("{name}: day cache did not remain warm across Compare after 8 attempts")
        });
        assert_eq!(
            warm, cold_responses[name],
            "{name}: cold and confirmed warm Compare diverged"
        );
    }

    // Positive assertions on cold/warm Compare outputs (prevents shared-bug cold==warm vacuity).
    let day_of = |name: &str| &cold_responses[name]["days"][0];
    assert_eq!(
        day_of("morning_all")["count"].as_u64().unwrap(),
        day_of("morning_no_loc")["count"].as_u64().unwrap() + 1,
        "include_location=0 must drop only the 1 live location-only segment"
    );
    assert_eq!(day_of("morning_all")["cues"].as_array().unwrap().len(), 2);

    assert_eq!(day_of("noon_purchases")["count"], 1);
    assert_eq!(
        day_of("noon_purchases")["streams"],
        json!(["lunchmoney.101"])
    );
    assert_eq!(
        day_of("noon_purchases")["cues"][0]["text"],
        "Timed purchase at Pine Bakery."
    );

    assert_eq!(day_of("laptop_claude")["count"], 1);
    assert_eq!(
        day_of("laptop_claude")["cues"][0]["text"],
        "claude midnight cue"
    );
    assert_eq!(day_of("devbox_codex")["count"], 1);
    assert_eq!(
        day_of("devbox_codex")["cues"][0]["text"],
        "codex midnight cue"
    );
    assert_eq!(day_of("import_claude_conversation")["count"], 1);
    assert_eq!(
        day_of("import_claude_conversation")["cues"][0]["text"],
        "conversation midnight cue"
    );
    assert_eq!(day_of("import_chatgpt")["count"], 1);
    assert_eq!(
        day_of("import_chatgpt")["cues"][0]["text"],
        "chatgpt midnight cue"
    );
    assert_eq!(day_of("laterchat_out_of_window")["count"], 0);
    assert!(day_of("laterchat_out_of_window")["visual"].is_null());
    assert_eq!(day_of("non_native_audio_midnight")["count"], 0);

    assert_eq!(day_of("phone_location")["count"], 1);
    assert!(
        day_of("phone_location")["cues"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Cedar Cafe"),
        "{}",
        day_of("phone_location")
    );
    assert_eq!(day_of("phone_location_off")["count"], 0);

    assert_eq!(day_of("downloads_folder")["count"], 1);
    assert_eq!(day_of("downloads_folder")["visual"]["file"], "drop.png");

    // Bluesky cue MUST come from SQLite social_item title, not social_transcript.md fallback!
    assert_eq!(day_of("bluesky_social")["count"], 1);
    assert_eq!(
        day_of("bluesky_social")["cues"][0]["text"],
        "Bluesky SQLite Summary Title"
    );

    for (query_name, stream_name) in [
        ("photos_private_composites", "photos"),
        ("bound_photos_private_composites", "phone_photos"),
    ] {
        let entry = day_of(query_name);
        assert_eq!(entry["count"], 2, "{query_name}: {entry}");
        assert!(
            entry["visual"].is_null(),
            "{query_name} must suppress private composite visual: {entry}"
        );
        assert_eq!(
            entry["cues"][0]["text"],
            format!("{stream_name} composite audio cue")
        );
    }
    assert_eq!(day_of("photos_kept_twin")["count"], 1);
    assert_eq!(day_of("photos_kept_twin")["visual"]["key"], "105000_0");
    for date_only_query in [
        "date_only_obsidian_midnight",
        "date_only_document_midnight",
        "date_only_untimed_chat_midnight",
        "date_only_untimed_chat_morning",
    ] {
        assert_eq!(
            day_of(date_only_query)["count"],
            0,
            "{date_only_query} must exclude date_only entries"
        );
    }

    // Per-read place resolution: locale change and hiding Cedar Cafe take effect without cache rebuild.
    let (s_de, body_de, _) = get_json(
        test_router(root, now).layer(axum::Extension(
            solstone_core_convey_http::coalesce::ResponseLocale("de"),
        )),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_de, StatusCode::OK);
    let de_place = body_de["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "phone" && s["key"] == "102500_60")
        .unwrap()["place"]
        .as_str()
        .expect("German place present");
    assert!(de_place.contains("Cedar Cafe"), "{de_place}");
    assert_ne!(de_place, english_place);

    let mut store = solstone_core_location::places::PlaceStore::read_strict(root).unwrap();
    store.places[0].hidden = true;
    store.write(root).unwrap();
    let (s_hidden, body_hidden, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_hidden, StatusCode::OK);
    let hidden_loc = body_hidden["segments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stream"] == "phone" && s["key"] == "102500_60")
        .unwrap();
    assert!(hidden_loc.get("place").is_none());

    // Standalone journal with ONLY an ordinary-with-location segment (no location-only sibling)
    // still reports has_location == true on Day and stays visible on Compare with include_location=0.
    let tmp_ord = TempDir::new().unwrap();
    let ord_root = tmp_ord.path();
    write_journal_config(ord_root, "UTC");
    write_file(
        &ord_root.join(format!("chronicle/{day}/talk/100000_60/audio.jsonl")),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:00:02\",\"text\":\"walk with location\"}\n",
    );
    write_file(
        &ord_root.join(format!("chronicle/{day}/talk/100000_60/location.jsonl")),
        "{\"lat\":39.7,\"lon\":-105.0}\n{\"lat\":39.71,\"lon\":-105.01}\n",
    );
    let ord_id = JournalRoot::open(ord_root).unwrap().identity();
    let _retire_ord = RetireGuard(Some(ord_id));
    let (s_ord_cmp, ord_cmp, _) = get_json(
        test_router(ord_root, now),
        &format!(
            "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&include_location=0"
        ),
    )
    .await;
    assert_eq!(s_ord_cmp, StatusCode::OK);
    assert_eq!(ord_cmp["days"][0]["count"], 1);
    let (s_ord_day, ord_day, _) = get_json(
        test_router(ord_root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_ord_day, StatusCode::OK);
    assert_eq!(ord_day["has_location"], true);
    assert_eq!(ord_day["segments"][0]["holds_location"], true);
    assert_eq!(ord_day["segments"][0]["location_readings"], 2);
}

#[cfg(unix)]
#[tokio::test]
async fn cold_compare_skips_day_only_health_and_prefilters_unreadable_dirs() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let day = "20260304";
    let now: Timestamp = "2026-03-04T23:00:00Z".parse().unwrap();
    write_journal_config(root, "UTC");
    let base = root.join("chronicle").join(day);

    write_file(
        &base.join("talk/101000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:10:01\",\"text\":\"readable talk cue\"}\n",
    );
    let health_log = base.join("health/events.jsonl");
    write_file(&health_log, "{\"event\":\"ok\"}\n");

    let mut guard = ModeGuard::new();
    guard.set_mode(&health_log, 0o000, 0o644);
    if fs::read(&health_log).is_ok() {
        // Privileged user bypasses mode 0o000; skip Unix permission assertions cleanly.
        return;
    }

    // 1. Unreadable health/events.jsonl fails Day (500), while cold Compare still returns 200.
    let (s_cmp, b_cmp, raw_cmp) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}"),
    )
    .await;
    assert_eq!(s_cmp, StatusCode::OK, "{raw_cmp}");
    assert_eq!(b_cmp["days"][0]["count"], 1);
    assert_eq!(b_cmp["days"][0]["cues"][0]["text"], "readable talk cue");

    let (s_day, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_day, StatusCode::INTERNAL_SERVER_ERROR);

    // Restore health log for segment-dir pre-filter and scan-error propagation checks.
    drop(guard);
    let mut dir_guard = ModeGuard::new();

    // 2. Unreadable segment dir OUTSIDE Compare window -> Day returns 200 partial
    //    with the readable sibling and localized unreadable record (never cached);
    //    cold Compare still succeeds 200.
    let outside_dir = base.join("talk/140000_60");
    write_file(&outside_dir.join("audio.jsonl"), "{}\n");
    dir_guard.set_mode(&outside_dir, 0o000, 0o755);

    let (s_day_out, b_day_out, raw_day_out) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_day_out, StatusCode::OK, "{raw_day_out}");
    let day_segs = b_day_out["segments"].as_array().unwrap();
    assert_eq!(day_segs.len(), 1);
    assert_eq!(day_segs[0]["stream"], "talk");
    assert_eq!(day_segs[0]["key"], "101000_60");
    let unreadable = b_day_out["unreadable"].as_array().unwrap();
    assert_eq!(unreadable.len(), 1);
    assert_eq!(unreadable[0]["stream"], "talk");
    assert_eq!(unreadable[0]["key"], "140000_60");
    assert_eq!(
        unreadable[0]["path"],
        format!("chronicle/{day}/talk/140000_60")
    );
    assert!(!unreadable[0]["error"].as_str().unwrap_or("").is_empty());
    assert!(!raw_day_out.contains(root.to_str().unwrap()));
    assert!(get_cached_day(root, day).is_none());

    let (s_cmp_out, b_cmp_out, raw_cmp_out) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}"),
    )
    .await;
    assert_eq!(s_cmp_out, StatusCode::OK, "{raw_cmp_out}");
    assert_eq!(b_cmp_out["days"][0]["count"], 1);

    // 3. Unreadable segment dir INSIDE Compare window on another stream:
    //    stream-filtered Compare (&stream=talk) skips it (200), unfiltered Compare propagates scan error (500).
    let inside_other = base.join("other/101500_60");
    write_file(&inside_other.join("audio.jsonl"), "{}\n");
    dir_guard.set_mode(&inside_other, 0o000, 0o755);

    let (s_cmp_filtered, b_cmp_filtered, raw_cmp_filtered) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}&stream=talk"
        ),
    )
    .await;
    assert_eq!(s_cmp_filtered, StatusCode::OK, "{raw_cmp_filtered}");
    assert_eq!(b_cmp_filtered["days"][0]["count"], 1);

    let (s_cmp_all, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=600&to_min=660&days={day}"),
    )
    .await;
    assert_eq!(s_cmp_all, StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
fn sanitize_journal_error_strips_posix_windows_and_canonical_roots_and_bounds_text() {
    let root = Path::new("/home/owner/my-journal");
    assert_eq!(
        super::day::sanitize_journal_error(
            root,
            "failed to read /home/owner/my-journal/chronicle/20260917/sample/170000_300:\n\tPermission denied\x07"
        ),
        "failed to read chronicle/20260917/sample/170000_300: Permission denied"
    );

    let win_root = Path::new(r"C:\Users\owner\journal");
    assert_eq!(
        super::day::sanitize_journal_error(
            win_root,
            r"failed to read \\?\C:\Users\owner\journal\chronicle\20260917\sample\170000_300: Access is denied. (os error 5)"
        ),
        r"failed to read chronicle\20260917\sample\170000_300: Access is denied. (os error 5)"
    );
    assert_eq!(
        super::day::sanitize_journal_error(
            win_root,
            r"failed to read C:\Users\owner\journal\chronicle\20260917\sample\170000_300: denied"
        ),
        r"failed to read chronicle\20260917\sample\170000_300: denied"
    );

    let tmp = TempDir::new().unwrap();
    let canon = fs::canonicalize(tmp.path()).unwrap();
    let raw = format!(
        "failed to read {}/chronicle/20260917/sample/170000_300: Permission denied",
        canon.display()
    );
    let cleaned = super::day::sanitize_journal_error(tmp.path(), &raw);
    assert!(!cleaned.contains(&canon.to_string_lossy().to_string()));
    assert!(!cleaned.contains(&tmp.path().to_string_lossy().to_string()));
    assert!(cleaned.contains("chronicle/20260917/sample/170000_300"));

    // UTF-8 multi-byte characters stay valid at the 512-byte bound.
    let long_utf8 = "é".repeat(400);
    let bounded = super::day::sanitize_journal_error(root, &long_utf8);
    assert!(bounded.len() <= 512);
    assert!(bounded.chars().all(|c| c == 'é'));
}

#[cfg(unix)]
#[tokio::test]
async fn partial_day_lifecycle_before_while_and_after_restoring_permissions() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let day = "20260917";
    let now: Timestamp = "2026-09-17T23:00:00Z".parse().unwrap();
    write_journal_config(root, "UTC");
    let identity = JournalRoot::open(root).unwrap().identity();
    let _retire = RetireGuard(Some(identity));

    let base = root.join("chronicle").join(day);
    let seg_bad = base.join("sample/170000_300");
    let seg_ok = base.join("sample/180000_300");
    write_file(
        &seg_bad.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"17:00:01\",\"text\":\"first recording\"}\n",
    );
    write_file(
        &seg_ok.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"second recording\"}\n",
    );

    // 1. Before: complete day returns both entries, omits `unreadable`, fills cache.
    let (s_before, b_before, raw_before) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_before, StatusCode::OK, "{raw_before}");
    assert_eq!(b_before["segments"].as_array().unwrap().len(), 2);
    assert!(b_before.get("unreadable").is_none());
    assert!(get_cached_day(root, day).is_some());

    // 2. While mode 000: stale complete cache invalidates; Day returns 200 partial;
    //    partial day is never cached; open-day and compare remain strict; previews succeed.
    let mut guard = ModeGuard::new();
    guard.set_mode(&seg_bad, 0o000, 0o755);
    if fs::read_dir(&seg_bad).is_ok() {
        return;
    }

    let (s_while, b_while, raw_while) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_while, StatusCode::OK, "{raw_while}");
    assert_ne!(b_while["revision"], b_before["revision"]);
    let segs = b_while["segments"].as_array().unwrap();
    assert_eq!(segs.len(), 1);
    assert_eq!(segs[0]["key"], "180000_300");
    let unreadable = b_while["unreadable"].as_array().unwrap();
    assert_eq!(unreadable.len(), 1);
    assert_eq!(unreadable[0]["stream"], "sample");
    assert_eq!(unreadable[0]["key"], "170000_300");
    assert_eq!(
        unreadable[0]["path"],
        format!("chronicle/{day}/sample/170000_300")
    );
    assert!(!unreadable[0]["error"].as_str().unwrap_or("").is_empty());
    assert!(!raw_while.contains(root.to_str().unwrap()));
    assert!(get_cached_day(root, day).is_none());

    // Previews work across modes on a partial day with matching revision and omit unreadable.
    let rev = b_while["revision"].as_str().unwrap();
    for query in [
        "mode=picks&picks=%5B%5B%22sample%22%2C%22180000_300%22%5D%2C%5B%22sample%22%2C%22170000_300%22%5D%5D",
        "mode=window&from_min=1020&to_min=1140",
        "mode=hours",
        "mode=date_only",
    ] {
        let (s_win, b_win, raw_win) = get_json(
            test_router(root, now),
            &format!("/app/transcripts/api/browser/window/{day}?{query}"),
        )
        .await;
        assert_eq!(s_win, StatusCode::OK, "{query}: {raw_win}");
        assert_eq!(b_win["revision"], rev, "{query}");
        assert!(get_cached_day(root, day).is_none(), "{query}");
    }
    let (_, b_picks, _) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/window/{day}?mode=picks&picks=%5B%5B%22sample%22%2C%22180000_300%22%5D%2C%5B%22sample%22%2C%22170000_300%22%5D%5D"
        ),
    )
    .await;
    assert_eq!(b_picks["items"].as_array().unwrap().len(), 1);
    assert_eq!(b_picks["items"][0]["key"], "180000_300");
    assert_eq!(b_picks["items"][0]["lines"][0]["text"], "second recording");

    // open_day_from_journal stays strict: never skips a partial newest day to an older day.
    write_file(
        &root.join("chronicle/20260916/sample/100000_60/audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"10:00:01\",\"text\":\"older day\"}\n",
    );
    assert!(
        crate::shell::open_day_from_journal(root, now, true).is_err(),
        "open_day_from_journal must stay strict when newest day is partial"
    );
    // Compare overlapping the unreadable folder fails 500 (never hits cached partial).
    let (s_cmp_hit, _, _) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/compare/{day}?from_min=1020&to_min=1080&days={day}"),
    )
    .await;
    assert_eq!(s_cmp_hit, StatusCode::INTERNAL_SERVER_ERROR);

    // 3. After restoring permissions: complete day returns both entries, omits `unreadable`, caches again.
    drop(guard);
    let (s_after, b_after, raw_after) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_after, StatusCode::OK, "{raw_after}");
    assert_eq!(b_after["segments"].as_array().unwrap().len(), 2);
    assert!(b_after.get("unreadable").is_none());
    assert_ne!(b_after["revision"], b_while["revision"]);
    assert!(get_cached_day(root, day).is_some());
    assert_eq!(
        crate::shell::open_day_from_journal(root, now, true).unwrap(),
        day
    );
}

#[cfg(unix)]
#[tokio::test]
async fn partial_day_hard_fails_on_enumeration_privacy_deletion_and_zero_visible_siblings() {
    let day = "20260917";
    let now: Timestamp = "2026-09-17T23:00:00Z".parse().unwrap();

    // Helper: assert Day returns 500 without leaking journal_root.
    async fn assert_day_500(root: &Path, day: &str, now: Timestamp, case: &str) {
        let (status, _, raw) = get_json(
            test_router(root, now),
            &format!("/app/transcripts/api/browser/day/{day}"),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::INTERNAL_SERVER_ERROR,
            "{case}: expected 500, got {status}: {raw}"
        );
        assert!(
            !raw.contains(root.to_str().unwrap()),
            "{case}: response leaked journal root: {raw}"
        );
    }

    // Check privileged-user skip once.
    {
        let probe = TempDir::new().unwrap();
        let dir = probe.path().join("probe");
        fs::create_dir_all(&dir).unwrap();
        let mut g = ModeGuard::new();
        g.set_mode(&dir, 0o000, 0o755);
        if fs::read_dir(&dir).is_ok() {
            return;
        }
    }

    // A. Unreadable day directory and unreadable stream directory.
    {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        write_file(
            &root.join("chronicle/20260917/sample/180000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        );
        write_file(
            &root.join("chronicle/20260917/other/190000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"19:00:01\",\"text\":\"ok2\"}\n",
        );
        let mut g = ModeGuard::new();
        g.set_mode(&root.join("chronicle/20260917/sample"), 0o000, 0o755);
        assert_day_500(root, day, now, "unreadable stream dir").await;
        drop(g);
        let mut g2 = ModeGuard::new();
        g2.set_mode(&root.join("chronicle/20260917"), 0o000, 0o755);
        assert_day_500(root, day, now, "unreadable day dir").await;
    }

    // B. Ambiguous `_default` directory alongside readable segments.
    {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        write_file(
            &root.join("chronicle/20260917/sample/180000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        );
        let ambig = root.join("chronicle/20260917/_default/170000_300");
        write_file(&ambig.join("audio.jsonl"), "{}\n");
        let mut g = ModeGuard::new();
        g.set_mode(&ambig, 0o000, 0o755);
        assert_day_500(root, day, now, "ambiguous _default").await;
    }

    // C. Unreadable recording dir inside literal `photos` stream and bound `photos` stream.
    for (stream, write_binding) in [("photos", false), ("phone_photos", true)] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        if write_binding {
            write_file(
                &root.join(format!("streams/{stream}.json")),
                r#"{"name":"phone_photos","kind":"device","source":"photos"}"#,
            );
        }
        write_file(
            &root.join("chronicle/20260917/sample/180000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        );
        let locked_photo = root.join(format!("chronicle/20260917/{stream}/170000_0"));
        write_file(
            &locked_photo.join("original.jpg"),
            make_image_bytes(4, 4, ImageFormat::Jpeg),
        );
        let mut g = ModeGuard::new();
        g.set_mode(&locked_photo, 0o000, 0o755);
        assert_day_500(root, day, now, &format!("unreadable {stream} dir")).await;
    }

    // D. Malformed `streams/<stream>.json` on unreadable stream, readable ordinary stream,
    //    and readable location_only stream during a partial day.
    for case in [
        "unreadable_stream",
        "readable_ordinary",
        "readable_location",
    ] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        let locked = root.join("chronicle/20260917/sample/170000_300");
        write_file(&locked.join("audio.jsonl"), "{}\n");
        write_file(
            &root.join("chronicle/20260917/other/180000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        );
        write_file(
            &root.join("chronicle/20260917/loc/190000_60/location.jsonl"),
            "{\"ts\":\"2026-09-17T19:00:00Z\",\"lat\":40.0,\"lon\":-105.0}\n",
        );
        let bad_stream = match case {
            "unreadable_stream" => "sample",
            "readable_ordinary" => "other",
            _ => "loc",
        };
        write_file(&root.join(format!("streams/{bad_stream}.json")), "{");
        let mut g = ModeGuard::new();
        g.set_mode(&locked, 0o000, 0o755);
        assert_day_500(root, day, now, &format!("malformed stream record: {case}")).await;
    }

    // E. Photo-only readable sibling (NO audio or location) with unreadable `library_photo_result.json`
    //    in both literal `photos` and bound `photos` stream during a partial day.
    for (stream, write_binding) in [("photos", false), ("phone_photos", true)] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        if write_binding {
            write_file(
                &root.join(format!("streams/{stream}.json")),
                r#"{"name":"phone_photos","kind":"device","source":"photos"}"#,
            );
        }
        let locked = root.join("chronicle/20260917/sample/170000_300");
        write_file(&locked.join("audio.jsonl"), "{}\n");
        write_file(
            &root.join("chronicle/20260917/sample/180000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        );
        let photo_dir = root.join(format!("chronicle/20260917/{stream}/120000_0"));
        write_file(
            &photo_dir.join("original.jpg"),
            make_image_bytes(4, 4, ImageFormat::Jpeg),
        );
        let receipt = photo_dir.join("library_photo_result.json");
        write_file(&receipt, r#"{"status":"kept"}"#);
        let mut g = ModeGuard::new();
        g.set_mode(&locked, 0o000, 0o755);
        g.set_mode(&receipt, 0o000, 0o644);
        assert_day_500(root, day, now, &format!("unreadable receipt in {stream}")).await;
    }

    // F. Non-searchable 0o444 sibling directory during a partial day.
    {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        let locked = root.join("chronicle/20260917/sample/170000_300");
        write_file(&locked.join("audio.jsonl"), "{}\n");
        write_file(
            &root.join("chronicle/20260917/sample/180000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        );
        let no_exec = root.join("chronicle/20260917/sample/190000_300");
        write_file(&no_exec.join("audio.jsonl"), "{}\n");
        let mut g = ModeGuard::new();
        g.set_mode(&locked, 0o000, 0o755);
        g.set_mode(&no_exec, 0o444, 0o755);
        assert_day_500(root, day, now, "non-searchable 0o444 sibling").await;
    }

    // G. Zero independently verified visible rows: sole folder, tombstone sibling,
    //    staged-removal sibling, or private-only photo sibling.
    for sibling_kind in ["none", "tombstone", "staged", "private_photo"] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        let locked = root.join("chronicle/20260917/sample/170000_300");
        write_file(&locked.join("audio.jsonl"), "{}\n");
        match sibling_kind {
            "tombstone" => {
                let sib = root.join("chronicle/20260917/sample/180000_300");
                write_file(
                    &sib.join("audio.jsonl"),
                    "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"gone\"}\n",
                );
                write_file(
                    &sib.join("tombstone.json"),
                    r#"{"deleted_at":"2026-09-17T20:00:00Z"}"#,
                );
            }
            "staged" => {
                let sib = root.join("chronicle/20260917/sample/180000_300");
                write_file(
                    &sib.join("audio.jsonl"),
                    "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"staged\"}\n",
                );
                fs::create_dir_all(root.join(format!(
                    "chronicle/20260917/sample/{}180000_300",
                    solstone_core_format::segment::STAGED_REMOVAL_PREFIX
                )))
                .unwrap();
            }
            "private_photo" => {
                let sib = root.join("chronicle/20260917/photos/180000_0");
                write_file(
                    &sib.join("original.jpg"),
                    make_image_bytes(4, 4, ImageFormat::Jpeg),
                );
                write_file(
                    &sib.join("library_photo_result.json"),
                    r#"{"status":"left_out"}"#,
                );
            }
            _ => {}
        }
        let mut g = ModeGuard::new();
        g.set_mode(&locked, 0o000, 0o755);
        assert_day_500(
            root,
            day,
            now,
            &format!("zero visible siblings ({sibling_kind})"),
        )
        .await;
    }

    // H. Unreadable health/events.jsonl alongside a locked segment dir and readable sibling.
    {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        write_journal_config(root, "UTC");
        let locked = root.join("chronicle/20260917/sample/170000_300");
        write_file(&locked.join("audio.jsonl"), "{}\n");
        write_file(
            &root.join("chronicle/20260917/sample/180000_300/audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        );
        let health_log = root.join("chronicle/20260917/health/events.jsonl");
        write_file(&health_log, "{\"event\":\"ok\"}\n");
        let mut g = ModeGuard::new();
        g.set_mode(&locked, 0o000, 0o755);
        g.set_mode(&health_log, 0o000, 0o644);
        assert_day_500(
            root,
            day,
            now,
            "unreadable health/events.jsonl on partial day",
        )
        .await;
    }
}

#[cfg(unix)]
#[tokio::test]
async fn partial_day_preserves_suppression_alignment_mixed_media_tombstones_and_location_only() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let day = "20260917";
    let now: Timestamp = "2026-09-17T23:00:00Z".parse().unwrap();
    write_journal_config(root, "UTC");
    let base = root.join("chronicle").join(day);

    let locked = base.join("sample/170000_300");
    write_file(&locked.join("audio.jsonl"), "{}\n");

    // 1. Readable private photo composite with independent audio (late timestamp to exercise sorting).
    let priv_comp = base.join("photos/190000_60");
    write_file(
        &priv_comp.join("original.jpg"),
        make_image_bytes(6, 6, ImageFormat::Jpeg),
    );
    write_file(
        &priv_comp.join("library_photo_result.json"),
        r#"{"status":"left_out"}"#,
    );
    write_file(
        &priv_comp.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"19:00:01\",\"text\":\"private composite speech\"}\n",
    );

    // 2. Readable kept photo (earlier timestamp -> sorts before private composite).
    let kept_photo = base.join("photos/120000_0");
    write_file(
        &kept_photo.join("original.jpg"),
        make_image_bytes(6, 6, ImageFormat::Jpeg),
    );
    write_file(
        &kept_photo.join("library_photo_result.json"),
        r#"{"status":"kept"}"#,
    );
    write_file(
        &kept_photo.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
        json!({
            "schema": 1,
            "observation_revision": 1,
            "source": {
                "day": day,
                "stream": "photos",
                "segment": "120000_0",
                "artifact_selector": "original.jpg",
                "source_sha256": "abc123"
            },
            "time": {
                "placed_at": "2026-09-17T12:00:00",
                "precision": "second",
                "provenance": "library_metadata",
                "time_source": "capture"
            },
            "state": "analyzed",
            "retry_count": 0,
            "updated_at": "2026-09-17T12:00:05Z"
        })
        .to_string(),
    );

    // 3. Readable tombstoned segment (must be omitted).
    let tomb = base.join("sample/110000_60");
    write_file(
        &tomb.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"11:00:01\",\"text\":\"deleted\"}\n",
    );
    write_file(
        &tomb.join("tombstone.json"),
        r#"{"deleted_at":"2026-09-17T15:00:00Z"}"#,
    );

    // 4. Readable location-only segment (earliest timestamp).
    write_file(
        &base.join("loc/090000_60/location.jsonl"),
        "{\"ts\":\"2026-09-17T09:00:00Z\",\"lat\":40.0,\"lon\":-105.0}\n",
    );

    // 5. Readable mixed audio + screen segment.
    let mixed = base.join("sample/180000_300");
    write_file(
        &mixed.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"mixed speech\"}\n",
    );
    write_file(
        &mixed.join("screen.jsonl"),
        "{\"raw\":\"screen.webm\"}\n{\"start\":\"18:00:02\",\"text\":\"mixed screen\"}\n",
    );

    let mut g = ModeGuard::new();
    g.set_mode(&locked, 0o000, 0o755);
    if fs::read_dir(&locked).is_ok() {
        return;
    }

    let (status, body, raw) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let segs = body["segments"].as_array().unwrap();
    let keys: Vec<(&str, &str)> = segs
        .iter()
        .map(|s| (s["stream"].as_str().unwrap(), s["key"].as_str().unwrap()))
        .collect();
    assert_eq!(
        keys,
        vec![
            ("loc", "090000_60"),
            ("photos", "120000_0"),
            ("sample", "180000_300"),
            ("photos", "190000_60"),
        ]
    );
    assert_eq!(segs[0]["location_only"], true);
    assert!(segs[1]["visual"].is_object());
    assert_eq!(segs[2]["types"], json!(["audio", "screen"]));
    assert_eq!(segs[3]["types"], json!(["audio"]));
    assert!(segs[3]["data_state"].get("image").is_none());
    assert!(segs[3].get("visual").is_none());
    assert_eq!(body["unreadable"].as_array().unwrap().len(), 1);

    // Previews for all visible rows succeed without leaking the private composite's image.
    let (s_win, b_win, raw_win) = get_json(
        test_router(root, now),
        &format!(
            "/app/transcripts/api/browser/window/{day}?mode=picks&picks=%5B%5B%22photos%22%2C%22190000_60%22%5D%2C%5B%22photos%22%2C%22120000_0%22%5D%2C%5B%22sample%22%2C%22180000_300%22%5D%5D"
        ),
    )
    .await;
    assert_eq!(s_win, StatusCode::OK, "{raw_win}");
    let items = b_win["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert!(items[0]["visual"].is_null());
    assert_eq!(items[0]["lines"][0]["text"], "private composite speech");
    assert!(items[1]["visual"].is_object());
    assert_eq!(items[2]["lines"][0]["text"], "mixed speech");

    // Partial day whose sole visible sibling is a live location-only segment still returns 200 partial.
    let loc_tmp = TempDir::new().unwrap();
    let loc_root = loc_tmp.path();
    write_journal_config(loc_root, "UTC");
    let loc_locked = loc_root.join("chronicle/20260917/sample/170000_300");
    write_file(&loc_locked.join("audio.jsonl"), "{}\n");
    write_file(
        &loc_root.join("chronicle/20260917/loc/090000_60/location.jsonl"),
        "{\"ts\":\"2026-09-17T09:00:00Z\",\"lat\":40.0,\"lon\":-105.0}\n",
    );
    let mut g2 = ModeGuard::new();
    g2.set_mode(&loc_locked, 0o000, 0o755);
    let (s_loc, b_loc, raw_loc) = get_json(
        test_router(loc_root, now),
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_loc, StatusCode::OK, "{raw_loc}");
    assert_eq!(b_loc["segments"].as_array().unwrap().len(), 1);
    assert_eq!(b_loc["segments"][0]["location_only"], true);
    assert_eq!(b_loc["unreadable"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn whitewind_untitled_empty_body_preview_uses_localized_fallback_without_header_leak() {
    use sha2::{Digest, Sha256};

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_journal_config(root, "UTC");
    let day = "20260304";
    let key = "203500_0";
    let now: Timestamp = "2026-03-04T23:00:00Z".parse().unwrap();
    let uri = "at://did:plc:owner/com.whtwnd.blog.entry/untitled01";
    let id = format!("{:x}", Sha256::digest(uri.as_bytes()));
    let stream = format!("import.bluesky.{id}");
    let seg_dir = root.join("chronicle").join(day).join(&stream).join(key);

    // Seed social_transcript.md with ONLY header lines (empty body, no title) — the exact shape
    // that previously caused step 9 markdown fallback to leak raw `did:`/`at://`/`publishing account:`.
    write_file(
        &seg_dir.join("social_transcript.md"),
        format!(
            "article \u{b7} did:plc:owner \u{b7} 2026-03-04T20:35:00Z\n\n{uri}\n\n@owner.example\n\npublishing account: did:plc:owner\n"
        ),
    );
    write_file(
        &seg_dir.join("social.json"),
        json!({
            "uri": uri,
            "cid": "bafywwuntitled01",
            "did": "did:plc:owner",
            "handle": "owner.example",
            "kind": "article",
            "time": "2026-03-04T20:35:00Z",
            "value": {
                "$type": "com.whtwnd.blog.entry",
                "content": "   ",
                "createdAt": "2026-03-04T20:35:00Z"
            }
        })
        .to_string(),
    );

    let db_path = root.join("imports/bluesky-source/state.sqlite3");
    fs::create_dir_all(db_path.parent().unwrap()).unwrap();
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS accounts(
            did TEXT PRIMARY KEY, handle TEXT, connected INTEGER NOT NULL DEFAULT 1,
            generation INTEGER NOT NULL DEFAULT 1, selection TEXT NOT NULL,
            phase TEXT NOT NULL DEFAULT 'partial', active_kind TEXT, last_success TEXT, error TEXT,
            pds TEXT, last_checked TEXT, paused INTEGER NOT NULL DEFAULT 0, erased INTEGER NOT NULL DEFAULT 0,
            unsupported TEXT NOT NULL DEFAULT '[]', retry_at INTEGER);
         CREATE TABLE IF NOT EXISTS publications(uri TEXT PRIMARY KEY, url TEXT NOT NULL, name TEXT);
         CREATE TABLE IF NOT EXISTS items(
            id TEXT PRIMARY KEY, did TEXT NOT NULL, kind TEXT NOT NULL, cid TEXT NOT NULL,
            day TEXT NOT NULL, segment TEXT NOT NULL, epoch INTEGER NOT NULL, thread TEXT,
            held INTEGER NOT NULL DEFAULT 0, removed INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS media(
            id TEXT PRIMARY KEY, item TEXT NOT NULL, cid TEXT NOT NULL, mime TEXT NOT NULL,
            bytes INTEGER NOT NULL, state TEXT NOT NULL, last_try INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS unreadable(
            did TEXT NOT NULL, kind TEXT NOT NULL, id TEXT NOT NULL, epoch INTEGER NOT NULL,
            PRIMARY KEY(did, kind, id));",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO accounts(did, handle, selection, pds) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![
            "did:plc:owner",
            "owner.example",
            r#"{"kinds":["article"],"since":null,"future_only":false}"#,
            "https://pds.example"
        ],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO items(id, did, kind, cid, day, segment, epoch, removed) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 0)",
        rusqlite::params![id, "did:plc:owner", "com.whtwnd.blog.entry", "bafywwuntitled01", day, key],
    )
    .unwrap();
    drop(conn);

    let picks = crate::browser::percent_encode_query_value(
        &serde_json::to_string(&vec![vec![&stream, &key.to_owned()]]).unwrap(),
    );
    let (status, body, raw) = get_json(
        test_router(root, now),
        &format!("/app/transcripts/api/browser/window/{day}?mode=picks&picks={picks}&max_lines=3"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{raw}");
    let lines: Vec<&str> = items[0]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|line| line["text"].as_str())
        .collect();
    let expected = solstone_core_convey_http::window_catalog::text(
        solstone_core_convey_http::window_catalog::ENGLISH,
        "journal.window.transcripts.social.kind.whitewind.article",
    );
    assert_eq!(lines, vec![expected.as_str()], "{raw}");
    assert!(
        lines.iter().all(|line| !line.contains("did:")
            && !line.contains("at://")
            && !line.contains("publishing account:")),
        "raw social_transcript.md headers leaked into preview: {lines:?}"
    );
}
