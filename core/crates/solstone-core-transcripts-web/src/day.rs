// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;
use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::{Path as RoutePath, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde_json::json;
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{response_locale, text},
};
use solstone_core_system_health::{
    DaySegment, FilesystemHealthLogSource, FilesystemSegmentSource, HealthError, HealthLogSource,
    TimeRange, scan_day,
};

use crate::attach::{
    TranscriptSegment, attach_folder_summaries, attach_processing_reason_codes,
    attach_think_to_segments, attach_visible_streams_to_ranges, normalize_markdown_only_segments,
};
use crate::{AppState, TranscriptError, legacy_error_response};

pub(crate) async fn ranges(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_day(&day) {
        return invalid_day(locale);
    }
    let now = state.clock.now();
    let journal_root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsRanges,
        move || {
            let prepared = match checked_prepare(locale, &journal_root, &day, now) {
                Ok(value) => value,
                Err(response) => return response,
            };
            Json(json!({"audio": attach_visible_streams_to_ranges(&prepared.display_audio, &prepared.segments, "audio"), "screen": attach_visible_streams_to_ranges(&prepared.screen, &prepared.segments, "screen")})).into_response()
        },
    )
    .await
}

pub(crate) async fn segments(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_day(&day) {
        return invalid_day(locale);
    }
    let now = state.clock.now();
    let journal_root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsSegments,
        move || {
            let prepared = match checked_prepare(locale, &journal_root, &day, now) {
                Ok(value) => value,
                Err(response) => return response,
            };
            Json(json!({"segments": prepared.segments})).into_response()
        },
    )
    .await
}

pub(crate) async fn day(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_day(&day) {
        return invalid_day(locale);
    }
    let now = state.clock.now();
    let journal_root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsDay,
        move || {
            let prepared = match checked_prepare(locale, &journal_root, &day, now) {
                Ok(value) => value,
                Err(response) => return response,
            };
            let zones = crate::capture_zone::day_zones(
                &journal_root,
                &day,
                &prepared.segments,
                &solstone_core_journal_config::owner_zone(&journal_root),
            );
            let mut payload = json!({"audio": attach_visible_streams_to_ranges(&prepared.display_audio, &prepared.segments, "audio"), "screen": attach_visible_streams_to_ranges(&prepared.screen, &prepared.segments, "screen"), "segments": prepared.segments});
            // Only a day with recordings on another clock carries `zones`, so
            // every other day's payload is unchanged.
            if !zones.is_null() {
                payload["zones"] = zones;
            }
            Json(payload).into_response()
        },
    )
    .await
}

pub(crate) struct PreparedDay {
    pub(crate) audio: Vec<TimeRange>,
    display_audio: Vec<TimeRange>,
    pub(crate) screen: Vec<TimeRange>,
    pub(crate) segments: Vec<TranscriptSegment>,
}

type VisibleDay = (Vec<TimeRange>, Vec<TimeRange>, Vec<TranscriptSegment>);

fn scan_visible_day(
    journal_root: &Path,
    day: &str,
    now: Timestamp,
) -> Result<VisibleDay, HealthError> {
    let (audio, screen, segments) = scan_day(&FilesystemSegmentSource, journal_root, day, now)?;
    Ok((audio, screen, visible_segments(journal_root, day, segments)))
}

pub(crate) fn prepare_day(
    journal_root: &Path,
    day: &str,
    now: Timestamp,
) -> Result<PreparedDay, TranscriptError> {
    let (audio, screen, mut segments) =
        scan_visible_day(journal_root, day, now).map_err(TranscriptError::health)?;
    let originally_audio: Vec<bool> = segments
        .iter()
        .map(|s| s.types.iter().any(|k| k == "audio"))
        .collect();
    normalize_markdown_only_segments(journal_root, day, &mut segments, true);
    let display_audio = solstone_core_system_health::ranges_for_segment_keys(
        segments
            .iter()
            .zip(originally_audio)
            .filter(|(s, originally)| {
                *originally
                    && (s.conversation_items.is_empty() || s.data_state.contains_key("audio"))
            })
            .map(|(s, _)| s.key.as_str()),
    );
    attach_think_to_segments(journal_root, day, &mut segments)?;
    attach_processing_reason_codes(journal_root, day, now, &mut segments);
    attach_folder_summaries(journal_root, day, &mut segments);
    attach_social_summaries(journal_root, day, &mut segments);
    Ok(PreparedDay {
        audio,
        display_audio,
        screen,
        segments,
    })
}

pub struct DaySegmentRef {
    pub key: String,
    pub stream: String,
    pub direct: bool,
}

pub fn day_segment_list(
    journal: &Path,
    day: &str,
    now: Timestamp,
) -> Result<Vec<DaySegmentRef>, String> {
    let (_, _, segments) = scan_visible_day(journal, day, now).map_err(|err| err.to_string())?;
    // Links need only the visible identities. Preserve prepare_day's failure
    // on unreadable progress logs without decoding and folding every event.
    // The progress reader skips malformed records and treats missing files as empty.
    for path in FilesystemHealthLogSource::new(journal)
        .health_log_paths(day)
        .map_err(|err| err.to_string())?
    {
        solstone_core_journal_io::read_bytes(path, Vec::new())
            .map_err(HealthError::from)
            .map_err(|err| err.to_string())?;
    }
    Ok(segments
        .into_iter()
        .map(|seg| DaySegmentRef {
            key: seg.key,
            stream: seg.stream,
            direct: seg.stream_layout == "direct",
        })
        .collect())
}

pub(crate) fn visible_segments(
    root: &Path,
    day: &str,
    segments: Vec<DaySegment>,
) -> Vec<TranscriptSegment> {
    segments
        .into_iter()
        .filter(|segment| {
            if segment.stream != solstone_core_segment::PHOTOS_SOURCE {
                return true;
            }
            let dir = root
                .join("chronicle")
                .join(day)
                .join(&segment.stream)
                .join(&segment.key);
            !solstone_core_segment::photo_observation::library_photo_is_private(&dir)
                || crate::segment_media::has_independent_recording(&dir)
        })
        .map(from_native)
        .collect()
}

pub(crate) fn from_native(segment: DaySegment) -> TranscriptSegment {
    TranscriptSegment {
        key: segment.key,
        stream: segment.stream,
        stream_layout: segment.stream_layout.as_str(),
        start: segment.start,
        end: segment.end,
        types: segment.types,
        data_state: segment.data_state.0,
        think: None,
        item: None,
        conversation_items: Vec::new(),
        processing_reason_code: std::collections::BTreeMap::new(),
        folder: None,
        social_item: None,
    }
}

fn attach_social_summaries(root: &Path, day: &str, segments: &mut [TranscriptSegment]) {
    for segment in segments {
        if !segment.stream.starts_with("import.bluesky.") {
            continue;
        }
        let rel = format!(
            "chronicle/{day}/{}/{}/social_transcript.md",
            segment.stream, segment.key
        );
        segment.social_item = solstone_core_import::bluesky::reader::search_summary(root, &rel);
    }
}
#[allow(clippy::result_large_err)]
fn checked_prepare(
    locale: &str,
    root: &Path,
    day: &str,
    now: Timestamp,
) -> Result<PreparedDay, Response> {
    if !valid_day(day) {
        return Err(invalid_day(locale));
    }
    prepare_day(root, day, now).map_err(|error| error.response(locale))
}
pub(crate) fn valid_day(day: &str) -> bool {
    day.len() == 8 && day.bytes().all(|byte| byte.is_ascii_digit())
}
pub(crate) fn invalid_day(locale: &str) -> Response {
    legacy_error_response(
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
    )
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn recording_links_follow_the_visible_day_in_stream_order() {
        let root = tempfile::tempdir().unwrap();
        let day = "20260304";
        let dir = root.path().join("chronicle").join(day);
        let now = Timestamp::now();
        for segment in ["090000_300", "desk/090000_300"] {
            let path = dir.join(segment);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("meeting_transcript.md"), "a line").unwrap();
        }
        for segment in ["photos/100000_0", "photos/110000_0"] {
            let path = dir.join(segment);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("library_photo_input.json"), "{}").unwrap();
        }
        fs::write(dir.join("photos/110000_0/audio.wav"), b"audio").unwrap();
        fs::create_dir(dir.join("health")).unwrap();
        fs::write(dir.join("health/events.jsonl"), b"bad\n\xff\n").unwrap();

        let (_, _, raw) = scan_day(&FilesystemSegmentSource, root.path(), day, now).unwrap();
        assert!(raw.iter().any(|s| s.key == "100000_0"));
        let expected = [
            ("090000_300", "_default", true),
            ("090000_300", "desk", false),
            ("110000_0", "photos", false),
        ];
        let full = prepare_day(root.path(), day, now).unwrap();
        let listed = day_segment_list(root.path(), day, now).unwrap();
        assert_eq!(
            full.segments
                .iter()
                .map(|s| (
                    s.key.as_str(),
                    s.stream.as_str(),
                    s.stream_layout == "direct"
                ))
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            listed
                .iter()
                .map(|s| (s.key.as_str(), s.stream.as_str(), s.direct))
                .collect::<Vec<_>>(),
            expected
        );
    }
}
