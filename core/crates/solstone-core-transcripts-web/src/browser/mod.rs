// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! On-demand, read-only day-browser API endpoints under `/app/transcripts/api/browser/`.

pub(crate) mod cache;
mod compare;
mod day;
mod original;
mod preview;
mod thumb;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::Path;

use axum::http::StatusCode;
use axum::response::Response;
use serde::Serialize;
use serde_json::Value;
use solstone_core_convey_http::window_catalog::text;
use solstone_core_format::content::conversation::ConversationItem;
use solstone_core_format::content::kinds::DashboardImportItem;
use solstone_core_format::segment::segment_start_and_end_seconds;

use crate::attach::FolderSegmentSummary;
use crate::legacy_error_response;

pub(crate) use compare::compare;
pub(crate) use day::{build_or_get_day_overview, day, key_timing};
pub use original::{OriginalPreview, OriginalSays, original_preview};
pub(crate) use preview::{location_words, window};
pub(crate) use thumb::thumb;

pub(crate) const MAX_PREVIEW_READ_BYTES: usize = 32 * 1024;
pub(crate) const MAX_PREVIEW_LINE_CHARS: usize = 160;
pub(crate) const PHOTO_GROUP_GAP_SECS: u32 = 120;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct VisualRef {
    pub(crate) kind: &'static str,
    pub(crate) file: String,
    pub(crate) count: usize,
    pub(crate) thumb_url: Option<String>,
    pub(crate) raw_url: String,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct HourVisual {
    pub(crate) stream: String,
    pub(crate) key: String,
    pub(crate) kind: &'static str,
    pub(crate) file: String,
    pub(crate) thumb_url: Option<String>,
    pub(crate) raw_url: String,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct PhotoGroupMember {
    pub(crate) stream: String,
    pub(crate) key: String,
    pub(crate) start_sec: u32,
    pub(crate) file: String,
    pub(crate) thumb_url: Option<String>,
    pub(crate) raw_url: String,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct PhotoGroup {
    pub(crate) id: String,
    pub(crate) stream: String,
    pub(crate) kind: &'static str,
    pub(crate) start_sec: u32,
    pub(crate) end_sec: u32,
    pub(crate) count: usize,
    pub(crate) representative: PhotoGroupMember,
    pub(crate) members: Vec<PhotoGroupMember>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct SourceSummary {
    pub(crate) stream: String,
    pub(crate) kinds: Vec<String>,
    pub(crate) total: usize,
    pub(crate) timed: usize,
    pub(crate) date_only: usize,
    pub(crate) location_only: usize,
    pub(crate) has_visual: bool,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct HourBucket {
    pub(crate) hour: u8,
    pub(crate) count: usize,
    pub(crate) streams: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) first_visual: Option<HourVisual>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct SegmentCaptureZone {
    pub(crate) label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tz: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) utc_offset_seconds: Option<i32>,
}

#[derive(Clone, Serialize)]
pub(crate) struct BrowserSegment {
    pub(crate) key: String,
    pub(crate) stream: String,
    pub(crate) stream_layout: &'static str,
    pub(crate) timing: &'static str,
    pub(crate) start: String,
    pub(crate) end: String,
    pub(crate) start_sec: Option<u32>,
    pub(crate) end_sec: Option<u32>,
    pub(crate) types: Vec<String>,
    pub(crate) data_state: BTreeMap<String, String>,
    pub(crate) think: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) processing_reason_code: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) capture_zone: Option<SegmentCaptureZone>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) item: Option<DashboardImportItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) conversation_items: Vec<ConversationItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) folder: Option<FolderSegmentSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) transaction_timing: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) social_item: Option<Value>,
    #[serde(skip_serializing_if = "is_false")]
    pub(crate) location_only: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub(crate) holds_location: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) location_readings: Option<u64>,
    /// Where a location entry was recorded. Put in for each reader, never cached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) place: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) visual: Option<VisualRef>,
    #[serde(skip)]
    pub(crate) private_photo_suppressed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct UnreadableRecording {
    pub(crate) stream: String,
    pub(crate) key: String,
    pub(crate) path: String,
    pub(crate) error: String,
}

#[derive(Clone, Serialize)]
pub(crate) struct DayOverview {
    pub(crate) day: String,
    pub(crate) revision: String,
    pub(crate) owner_timezone: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) zones: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) waiting_speech: Option<Value>,
    pub(crate) date_only_count: usize,
    pub(crate) has_location: bool,
    pub(crate) sources: Vec<SourceSummary>,
    pub(crate) hours: Vec<HourBucket>,
    pub(crate) photo_groups: Vec<PhotoGroup>,
    pub(crate) segments: Vec<BrowserSegment>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) unreadable: Vec<UnreadableRecording>,
    #[serde(skip)]
    pub(crate) has_analyzing: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

pub(crate) fn valid_calendar_day(day: &str) -> bool {
    solstone_core_time::parse_day(day).is_some()
}

pub(crate) fn valid_browser_stream(stream: &str) -> bool {
    crate::segment::valid_stream(stream)
        && stream != "."
        && stream != ".."
        && !stream.starts_with('.')
}

/// Whether `stream` is the literal `"photos"` stream or a device-named stream
/// bound to `PHOTOS_SOURCE` via `streams/<stream>.json`.
pub(crate) fn is_library_photos_stream(journal_root: &Path, stream: &str) -> bool {
    stream.eq_ignore_ascii_case(solstone_core_segment::PHOTOS_SOURCE)
        || solstone_core_segment::is_photos_stream(journal_root, stream)
}

pub(crate) fn valid_clock_key(key: &str) -> bool {
    segment_start_and_end_seconds(key).is_some()
}

/// Shared half-open interval `[from_sec, to_sec)` overlap check.
///
/// A point moment (`start_sec == end_sec`) belongs to `[from_sec, to_sec)` iff
/// `from_sec <= start_sec && start_sec < to_sec`. A span (`start_sec < end_sec`)
/// overlaps iff `start_sec < to_sec && end_sec > from_sec`.
pub(crate) fn overlaps_interval(start_sec: u32, end_sec: u32, from_sec: u32, to_sec: u32) -> bool {
    if start_sec == end_sec {
        from_sec <= start_sec && start_sec < to_sec
    } else {
        start_sec < to_sec && end_sec > from_sec
    }
}

pub(crate) fn format_hhmm(secs: u32) -> String {
    let clamped = secs.min(86_399);
    format!("{:02}:{:02}", clamped / 3_600, (clamped % 3_600) / 60)
}

pub(crate) fn format_hhmmss(secs: u32) -> String {
    let wrapped = secs % 86_400;
    format!(
        "{:02}{:02}{:02}",
        wrapped / 3_600,
        (wrapped % 3_600) / 60,
        wrapped % 60
    )
}

pub(crate) fn is_decodable_still_file(file: &str) -> bool {
    let Some(ext) = Path::new(file).extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "gframe"
    )
}

pub(crate) fn is_unsupported_still_codec(file: &str) -> bool {
    let Some(ext) = Path::new(file).extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "heic" | "heif" | "tif" | "tiff" | "avif" | "bmp"
    )
}

pub(crate) fn percent_encode_query_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub(crate) fn thumb_url_for(
    day: &str,
    stream: &str,
    key: &str,
    file: &str,
    width: u32,
) -> Option<String> {
    if !is_decodable_still_file(file) {
        return None;
    }
    Some(format!(
        "/app/transcripts/api/browser/thumb/{day}/{stream}/{key}?file={}&w={width}",
        percent_encode_query_value(file),
    ))
}

pub(crate) fn raw_url_for(day: &str, stream: &str, key: &str, file: &str) -> String {
    format!(
        "/app/transcripts/api/serve_file/{}/{}",
        crate::segment_media::segment_rel(day, stream, key),
        percent_encode_query_value(file),
    )
}

pub(crate) fn has_ambiguous_named_default(
    journal_root: &Path,
    day: &str,
) -> Result<bool, solstone_core_journal_io::PathError> {
    let day_path = journal_root.join("chronicle").join(day);
    if !day_path.is_dir() {
        return Ok(false);
    }
    solstone_core_journal_io::path_lexists(
        &day_path.join(solstone_core_journal_io::paths::DEFAULT_STREAM),
    )
}

pub(crate) fn invalid_request_value(locale: &str, detail: impl Into<String>) -> Response {
    legacy_error_response(
        "invalid_request_value",
        text(
            locale,
            "journal.window.transcripts.response.error.one.of.those.values.couldn.t",
        ),
        detail,
        StatusCode::BAD_REQUEST,
    )
}

pub(crate) fn invalid_segment_response(locale: &str, detail: impl Into<String>) -> Response {
    legacy_error_response(
        "invalid_segment_or_stream",
        text(
            locale,
            "journal.window.transcripts.response.error.that.segment.or.stream.couldn.t",
        ),
        detail,
        StatusCode::NOT_FOUND,
    )
}

pub(crate) fn file_not_found_response(locale: &str) -> Response {
    legacy_error_response(
        "file_not_found",
        text(
            locale,
            "journal.window.transcripts.response.error.that.file.isn.t.available",
        ),
        text(
            locale,
            "journal.window.transcripts.response.detail.file.not.found",
        ),
        StatusCode::NOT_FOUND,
    )
}

pub(crate) fn parse_bool_flag(raw: Option<&str>, default: bool) -> Result<bool, &'static str> {
    match raw {
        None => Ok(default),
        Some("1") | Some("true") => Ok(true),
        Some("0") | Some("false") => Ok(false),
        Some(_) => Err("expected 0 or 1"),
    }
}
