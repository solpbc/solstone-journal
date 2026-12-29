// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Uniform read-only visual still adapter and coalesced dirty-day work markers
//! for automatic cross-stream activity media matching.
//!
//! Covers the three supported still sources without any new vision calls:
//! - `photos` (synced photo library copies, honoring `library_photo_is_private`)
//! - `import.image` (imported photos and `original.screenshot.*` screenshots)
//! - device `screenshots` streams (`screenshot_screen.*` + Describe sidecars)

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

use jiff::civil::Date;
use jiff::{Span, Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_format::content::{IMAGE_META_FILENAME, PHOTO_OBSERVATION_FILENAME};
use solstone_core_format::screenshots::{
    SCREENSHOT_EXTENSIONS, SCREENSHOT_META_KEY, SCREENSHOT_STEM, SCREENSHOTS_SOURCE,
    is_screenshots_stream_name,
};
use solstone_core_format::segment::{is_date_key, segment_key};
use solstone_core_journal_io::durability::{ArtifactId, DurableObservation, observe_json_durable};
use solstone_core_journal_io::{
    AtomicWriteOptions, PathError, atomic_replace, contained_path, is_not_there, read_bytes,
};

use crate::calendar::is_screenshots_stream;
use crate::error::SegmentError;
use crate::photo_observation::{
    PhotoObservation, PhotoObservationRef, PhotoObservationResolution, PhotoObservationState,
    library_photo_is_private, read_or_project_photo_observation, read_photo_observation,
    resolve_photo_observation,
};
use crate::segment_dir::{OwnerDeletionState, is_safe_stream_component, owner_deletion_state};

const PRIVATE_FILE_MODE: u32 = 0o600;
const IMPORT_SCREENSHOT_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];
const PENDING_DIR_REL: &str = "health/activity-media-pending";
/// Default live debounce for today's coalesced activity-media marker (2 minutes).
pub const DEFAULT_MEDIA_LIVE_DEBOUNCE_MS: i64 = 120_000;
/// Maximum consecutive failed attempts on one dirty-day marker before stopping backoff.
pub const DEFAULT_MAX_MEDIA_DAY_ATTEMPTS: u32 = 8;
/// Version of the activity-media failure cap. Legacy markers without `"failure_revision"`
/// deserialize as `0`, and pre-fix markers carry an earlier revision, allowing previously
/// capped days to retry once after a fix ships.
pub const CURRENT_MEDIA_FAILURE_REVISION: u32 = 2;
const RETRY_BACKOFF_MS: [i64; 5] = [120_000, 300_000, 900_000, 3_600_000, 21_600_000];

/// Kind of visual still referenced by an activity link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisualStillKind {
    Photo,
    Screenshot,
}

impl VisualStillKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Photo => "photo",
            Self::Screenshot => "screenshot",
        }
    }
}

/// Source-bound identity for one live visual still (no copied bytes or prose).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct VisualStillRef {
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub kind: VisualStillKind,
    pub artifact_selector: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    #[serde(default)]
    pub observation_revision: u64,
}

/// Compact coordinate key for deduplicating and indexing owner corrections.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct VisualStillKey {
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub artifact_selector: String,
}

impl VisualStillRef {
    #[must_use]
    pub fn key(&self) -> VisualStillKey {
        VisualStillKey {
            day: self.day.clone(),
            stream: self.stream.clone(),
            segment: self.segment.clone(),
            artifact_selector: self.artifact_selector.clone(),
        }
    }
}

/// Processing readiness of a visual still observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisualStillState {
    Ready,
    Pending,
    TransientFailure,
    ThinkingOff,
    AnalysisUnavailable,
}

impl VisualStillState {
    /// Whether this still should be deferred rather than skipped or judged now.
    #[must_use]
    pub const fn is_deferred(self) -> bool {
        matches!(
            self,
            Self::Pending | Self::TransientFailure | Self::ThinkingOff
        )
    }
}

/// Capture clock normalized to UTC seconds when offset/instant provenance is trusted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualStillClock {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at_utc: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at_iso: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_seconds: Option<i32>,
    /// True only when `captured_at_utc` comes from an unambiguous capture instant
    /// with offset (never `upload_fallback` or missing offset).
    pub trusted: bool,
    pub source: String,
}

/// Attributed, read-only projection of a live visual still.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualStillObservation {
    pub r#ref: VisualStillRef,
    pub state: VisualStillState,
    pub clock: VisualStillClock,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_metadata: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub literal_ocr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_description: Option<String>,
    #[serde(default)]
    pub sense_topics: Vec<String>,
    #[serde(default)]
    pub sense_facets: Vec<String>,
    #[serde(default)]
    pub sense_entities: Vec<String>,
    /// Matched profile-pic entity IDs (depicted in frame, never attendance proof).
    #[serde(default)]
    pub depicted_face_entity_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub belonging_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_hint: Option<String>,
    /// The position the hint's own row records, before the hint rounds it. What
    /// the owner hides is decided on this, by a caller that can read their places.
    #[serde(skip)]
    pub location_position: Option<(f64, f64)>,
    /// Whether the sibling description markdown (`image_transcript.md` or
    /// `screenshot_transcript.md`) exists on disk for MCP entry serving.
    pub has_description_md: bool,
    /// Whether this stream is bound to the `screenshots` source in stream config.
    pub bound_screenshots_source: bool,
}

impl VisualStillObservation {
    /// Whether the still carries enough owner-authored or analyzed evidence to judge.
    #[must_use]
    pub fn is_eligible_for_matching(&self) -> bool {
        if self.state == VisualStillState::Ready {
            return true;
        }
        self.owner_caption
            .as_deref()
            .is_some_and(|caption| !caption.trim().is_empty())
    }

    /// True when the still is incomplete and lacks an owner caption, so it must wait.
    #[must_use]
    pub fn should_defer(&self) -> bool {
        self.state.is_deferred()
            && !self
                .owner_caption
                .as_deref()
                .is_some_and(|caption| !caption.trim().is_empty())
    }
}

/// Live resolution result for a stored [`VisualStillRef`].
#[derive(Debug, Clone, PartialEq)]
pub enum VisualStillResolution {
    Live(Box<VisualStillObservation>),
    NotLive(&'static str),
}

/// Return `[day - 1, day, day + 1]` in `YYYYMMDD` order for valid day keys.
#[must_use]
pub fn adjacent_days(day: &str) -> Vec<String> {
    let Some(date) = parse_day_key(day) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(3);
    if let Ok(prev) = date.checked_sub(Span::new().days(1)) {
        out.push(format_day_key(prev));
    }
    out.push(day.to_owned());
    if let Ok(next) = date.checked_add(Span::new().days(1)) {
        out.push(format_day_key(next));
    }
    out
}

/// Return `[day - 1, day, day + 1]` when a segment clock sits within 35 minutes of midnight,
/// otherwise just `[day]`.
#[must_use]
pub fn affected_days_for_segment(day: &str, segment: &str) -> Vec<String> {
    if !is_date_key(day) {
        return Vec::new();
    }
    let near_midnight = segment
        .get(..4)
        .filter(|prefix| prefix.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|hhmm| {
            let hh: u32 = hhmm[..2].parse().ok()?;
            let mm: u32 = hhmm[2..4].parse().ok()?;
            let mins = hh.checked_mul(60)?.checked_add(mm)?;
            Some(mins <= 35 || mins >= 23 * 60 + 25)
        })
        .unwrap_or(false);
    if near_midnight {
        adjacent_days(day)
    } else {
        vec![day.to_owned()]
    }
}

fn parse_day_key(day: &str) -> Option<Date> {
    if !is_date_key(day) {
        return None;
    }
    let y: i16 = day[0..4].parse().ok()?;
    let m: i8 = day[4..6].parse().ok()?;
    let d: i8 = day[6..8].parse().ok()?;
    Date::new(y, m, d).ok()
}

fn format_day_key(date: Date) -> String {
    format!("{:04}{:02}{:02}", date.year(), date.month(), date.day())
}

fn valid_selector(selector: &str) -> bool {
    !selector.is_empty()
        && !selector.contains('/')
        && !selector.contains('\\')
        && !selector.contains('\0')
        && selector != "."
        && selector != ".."
}

fn valid_coords(day: &str, stream: &str, segment: &str) -> bool {
    is_date_key(day) && is_safe_stream_component(stream) && segment_key(segment).is_some()
}

fn is_supported_device_screenshot_stream(journal_root: &Path, stream: &str) -> bool {
    is_screenshots_stream(journal_root, stream)
        || stream == SCREENSHOTS_SOURCE
        || is_screenshots_stream_name(stream)
}

fn clean_opt(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn parse_rfc3339_utc(raw: &str) -> Option<(i64, String, Option<i32>)> {
    let trimmed = raw.trim();
    if let Ok(zdt) = trimmed.parse::<ZonedDateTime>() {
        let ts = zdt.timestamp();
        return Some((
            ts.as_second(),
            trimmed.to_owned(),
            Some(zdt.offset().seconds()),
        ));
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        let offset = parse_iso_offset_seconds(trimmed);
        return Some((ts.as_second(), trimmed.to_owned(), offset));
    }
    None
}

fn parse_iso_offset_seconds(raw: &str) -> Option<i32> {
    if raw.ends_with('Z') || raw.ends_with('z') {
        return Some(0);
    }
    let bytes = raw.as_bytes();
    if bytes.len() >= 6 {
        let sign_idx = bytes.len() - 6;
        let sign = match bytes[sign_idx] {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        if bytes[sign_idx + 3] == b':' {
            let hh: i32 = raw[sign_idx + 1..sign_idx + 3].parse().ok()?;
            let mm: i32 = raw[sign_idx + 4..sign_idx + 6].parse().ok()?;
            return Some(sign * (hh * 3600 + mm * 60));
        }
    }
    None
}

fn read_sense_hints(dir: &Path) -> (Vec<String>, Vec<String>, Vec<String>, Option<String>) {
    let sense_path = dir.join("talents").join("sense.json");
    let Ok(bytes) = read_bytes(&sense_path, vec![]) else {
        return (Vec::new(), Vec::new(), Vec::new(), None);
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return (Vec::new(), Vec::new(), Vec::new(), None);
    };
    let mut topics = BTreeSet::new();
    let mut facets = BTreeSet::new();
    let mut entities = BTreeSet::new();

    if let Some(arr) = value.get("topics").and_then(Value::as_array) {
        for item in arr {
            if let Some(s) = item.as_str().and_then(|v| clean_opt(Some(v))) {
                topics.insert(s);
            }
        }
    }
    if let Some(arr) = value.get("facets").and_then(Value::as_array) {
        for item in arr {
            if let Some(s) = item.as_str().and_then(|v| clean_opt(Some(v))) {
                facets.insert(s);
            } else if let Some(s) = item
                .get("facet")
                .and_then(Value::as_str)
                .and_then(|v| clean_opt(Some(v)))
            {
                facets.insert(s);
            }
        }
    }
    let facets_path = dir.join("talents").join("facets.json");
    if let Ok(fbytes) = read_bytes(&facets_path, vec![])
        && let Ok(Value::Array(arr)) = serde_json::from_slice::<Value>(&fbytes)
    {
        for item in arr {
            if let Some(s) = item
                .get("facet")
                .and_then(Value::as_str)
                .and_then(|v| clean_opt(Some(v)))
            {
                facets.insert(s);
            }
        }
    }
    if let Some(arr) = value.get("entities").and_then(Value::as_array) {
        for item in arr {
            if let Some(s) = item.as_str().and_then(|v| clean_opt(Some(v))) {
                entities.insert(s);
            } else if let Some(s) = item
                .get("name")
                .and_then(Value::as_str)
                .and_then(|v| clean_opt(Some(v)))
            {
                entities.insert(s);
            }
        }
    }
    let summary = clean_opt(
        value
            .get("activity_summary")
            .or_else(|| value.get("summary"))
            .and_then(Value::as_str),
    );
    (
        topics.into_iter().collect(),
        facets.into_iter().collect(),
        entities.into_iter().collect(),
        summary,
    )
}

/// What a photo's location file says of where it was taken, and the unrounded
/// position in the same row.
fn read_location_hint(dir: &Path) -> Option<(String, Option<(f64, f64)>)> {
    let loc_path = dir.join("location.jsonl");
    let bytes = read_bytes(&loc_path, vec![]).ok()?;
    let text = std::str::from_utf8(&bytes).ok()?;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(row) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let position = row
            .get("lat")
            .or_else(|| row.get("latitude"))
            .and_then(Value::as_f64)
            .zip(
                row.get("lon")
                    .or_else(|| row.get("longitude"))
                    .and_then(Value::as_f64),
            );
        if let Some(label) = clean_opt(
            row.get("place")
                .or_else(|| row.get("label"))
                .or_else(|| row.get("name"))
                .and_then(Value::as_str),
        ) {
            return Some((label, position));
        }
        if let Some((lat, lon)) = position {
            return Some((format!("{lat:.4},{lon:.4}"), position));
        }
    }
    None
}

fn deduplicate_sense_entities(entities: Vec<String>, literal_ocr: Option<&str>) -> Vec<String> {
    let Some(ocr_lower) = literal_ocr.map(str::to_ascii_lowercase) else {
        return entities;
    };
    entities
        .into_iter()
        .filter(|name| {
            let trimmed = name.trim();
            trimmed.len() < 3 || !ocr_lower.contains(&trimmed.to_ascii_lowercase())
        })
        .collect()
}

fn project_photo(dir: &Path, obs: PhotoObservation) -> Option<VisualStillObservation> {
    if obs.source.artifact_selector == "image_source.json"
        || obs
            .source
            .artifact_selector
            .starts_with("original.screenshot.")
    {
        return None;
    }
    let state = match obs.state {
        PhotoObservationState::Ready => VisualStillState::Ready,
        PhotoObservationState::Pending => VisualStillState::Pending,
        PhotoObservationState::TransientFailure => VisualStillState::TransientFailure,
        PhotoObservationState::ThinkingOff => VisualStillState::ThinkingOff,
        PhotoObservationState::AnalysisUnavailable => VisualStillState::AnalysisUnavailable,
    };
    let trusted_source = obs.time.time_source != "upload_fallback"
        && obs.time.provenance != crate::photo_observation::PhotoTimeProvenance::UploadFallback;
    let clock = if trusted_source
        && let Some(raw_cap) = obs.time.captured_at.as_deref()
        && let Some((utc_sec, iso, parsed_offset)) = parse_rfc3339_utc(raw_cap)
    {
        let offset = obs.time.utc_offset_seconds.or(parsed_offset);
        let has_offset = offset.is_some();
        VisualStillClock {
            captured_at_utc: has_offset.then_some(utc_sec),
            captured_at_iso: has_offset.then_some(iso),
            offset_seconds: offset,
            trusted: has_offset,
            source: obs.time.time_source.clone(),
        }
    } else {
        VisualStillClock {
            captured_at_utc: None,
            captured_at_iso: None,
            offset_seconds: obs.time.utc_offset_seconds,
            trusted: false,
            source: obs.time.time_source.clone(),
        }
    };

    let owner_caption = obs
        .owner_caption
        .as_ref()
        .and_then(|t| clean_opt(Some(&t.text)));
    let literal_ocr = obs
        .visible_text
        .as_ref()
        .and_then(|t| clean_opt(Some(&t.text)));
    let model_description = obs
        .description
        .as_ref()
        .and_then(|t| clean_opt(Some(&t.text)));
    let (sense_topics, sense_facets, raw_entities, sense_summary) = read_sense_hints(dir);
    let sense_entities = deduplicate_sense_entities(raw_entities, literal_ocr.as_deref());
    let mut face_ids: Vec<String> = obs
        .faces
        .iter()
        .filter_map(|f| clean_opt(Some(&f.entity_id)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    face_ids.sort();
    let (location_hint, location_position) = read_location_hint(dir).unzip();
    let device_metadata = obs
        .source
        .original_filename
        .as_deref()
        .and_then(|f| clean_opt(Some(f)))
        .map(|name| format!("filename:{name}"));
    let has_description_md = dir.join("image_transcript.md").is_file();

    Some(VisualStillObservation {
        r#ref: VisualStillRef {
            day: obs.source.day,
            stream: obs.source.stream,
            segment: obs.source.segment,
            kind: VisualStillKind::Photo,
            artifact_selector: obs.source.artifact_selector,
            source_sha256: obs.source.source_sha256,
            observation_revision: obs.observation_revision,
        },
        state,
        clock,
        device_metadata,
        owner_caption,
        literal_ocr,
        model_description: model_description.or(sense_summary),
        sense_topics,
        sense_facets,
        sense_entities,
        depicted_face_entity_ids: face_ids,
        content_category: None,
        belonging_class: obs.belonging_class.map(|b| b.as_str().to_owned()),
        location_hint,
        location_position: location_position.flatten(),
        has_description_md,
        bound_screenshots_source: false,
    })
}

fn find_import_screenshot_name(dir: &Path) -> Option<String> {
    for ext in IMPORT_SCREENSHOT_EXTENSIONS {
        let name = format!("original.screenshot.{ext}");
        if dir.join(&name).is_file() {
            return Some(name);
        }
    }
    None
}

fn find_device_screenshot_name(dir: &Path) -> Option<String> {
    for ext in SCREENSHOT_EXTENSIONS {
        let name = format!("{SCREENSHOT_STEM}.{ext}");
        if dir.join(&name).is_file() {
            return Some(name);
        }
    }
    None
}

fn sha256_file(path: &Path) -> Option<String> {
    let bytes = read_bytes(path, vec![]).ok()?;
    Some(format!("{:x}", Sha256::digest(&bytes)))
}

fn parse_import_screenshot_clock(meta: Option<&Value>) -> VisualStillClock {
    let Some(obj) = meta.and_then(Value::as_object) else {
        return VisualStillClock {
            captured_at_utc: None,
            captured_at_iso: None,
            offset_seconds: None,
            trusted: false,
            source: "unknown".to_owned(),
        };
    };
    let time_source = obj
        .get("time_source")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned();
    if time_source == "upload_fallback" {
        return VisualStillClock {
            captured_at_utc: None,
            captured_at_iso: None,
            offset_seconds: None,
            trusted: false,
            source: time_source,
        };
    }
    let raw_cap = obj
        .get("captured_at")
        .or_else(|| obj.get("taken_at"))
        .and_then(Value::as_str);
    let stored_offset = obj
        .get("utc_offset_seconds")
        .and_then(Value::as_i64)
        .and_then(|v| i32::try_from(v).ok());
    if let Some(raw) = raw_cap
        && let Some((utc_sec, iso, parsed_offset)) = parse_rfc3339_utc(raw)
    {
        let offset = stored_offset.or(parsed_offset);
        let has_offset = offset.is_some();
        return VisualStillClock {
            captured_at_utc: has_offset.then_some(utc_sec),
            captured_at_iso: has_offset.then_some(iso),
            offset_seconds: offset,
            trusted: has_offset,
            source: time_source,
        };
    }
    VisualStillClock {
        captured_at_utc: None,
        captured_at_iso: None,
        offset_seconds: stored_offset,
        trusted: false,
        source: time_source,
    }
}

fn read_import_screenshot(
    dir: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    expected_selector: Option<&str>,
    expected_sha: Option<&str>,
) -> VisualStillResolution {
    let Some(selector) = find_import_screenshot_name(dir) else {
        return VisualStillResolution::NotLive("missing_screenshot_file");
    };
    if let Some(exp) = expected_selector
        && exp != selector
    {
        return VisualStillResolution::NotLive("replaced");
    }
    let Some(live_sha) = sha256_file(&dir.join(&selector)) else {
        return VisualStillResolution::NotLive("unreadable_screenshot_file");
    };
    if let Some(exp_sha) = expected_sha
        && exp_sha != live_sha
    {
        return VisualStillResolution::NotLive("replaced");
    }
    let meta: Option<Value> = read_bytes(dir.join(IMAGE_META_FILENAME), vec![])
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    let clock = parse_import_screenshot_clock(meta.as_ref());
    let owner_caption = meta
        .as_ref()
        .and_then(|m| clean_opt(m.get("caption").and_then(Value::as_str)));
    let device_metadata = meta
        .as_ref()
        .and_then(|m| clean_opt(m.get("original_filename").and_then(Value::as_str)))
        .map(|f| format!("filename:{f}"));

    let transcript_path = dir.join("screenshot_transcript.md");
    let has_description_md = transcript_path.is_file();
    let transcript_text = read_bytes(&transcript_path, vec![])
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|s| clean_opt(Some(&s)));
    let (model_description, literal_ocr) = split_transcript_sections(transcript_text.as_deref());
    let (sense_topics, sense_facets, raw_entities, sense_summary) = read_sense_hints(dir);
    let sense_entities = deduplicate_sense_entities(raw_entities, literal_ocr.as_deref());
    let state = if model_description.is_some() || literal_ocr.is_some() || sense_summary.is_some() {
        VisualStillState::Ready
    } else if has_description_md {
        VisualStillState::AnalysisUnavailable
    } else {
        VisualStillState::Pending
    };

    VisualStillResolution::Live(Box::new(VisualStillObservation {
        r#ref: VisualStillRef {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: segment.to_owned(),
            kind: VisualStillKind::Screenshot,
            artifact_selector: selector,
            source_sha256: Some(live_sha),
            observation_revision: 1,
        },
        state,
        clock,
        device_metadata,
        owner_caption,
        literal_ocr,
        model_description: model_description.or(sense_summary),
        sense_topics,
        sense_facets,
        sense_entities,
        depicted_face_entity_ids: Vec::new(),
        content_category: None,
        belonging_class: None,
        location_hint: None,
        location_position: None,
        has_description_md,
        bound_screenshots_source: false,
    }))
}

fn split_transcript_sections(raw: Option<&str>) -> (Option<String>, Option<String>) {
    let Some(text) = raw else {
        return (None, None);
    };
    let desc_marker = "[image description — model-derived]";
    let ocr_marker = "[visible text — model-derived]";
    let mut desc_lines = Vec::new();
    let mut ocr_lines = Vec::new();
    let mut section = 0u8;
    for line in text.lines() {
        let stripped = line.strip_prefix("> ").unwrap_or(line).trim();
        if stripped.contains(desc_marker) || stripped.contains("[screenshot description") {
            section = 1;
            continue;
        }
        if stripped.contains(ocr_marker) || stripped.contains("[screen text") {
            section = 2;
            continue;
        }
        if stripped.is_empty() || stripped == ">" {
            continue;
        }
        match section {
            1 => desc_lines.push(stripped.to_owned()),
            2 => ocr_lines.push(stripped.to_owned()),
            _ => {}
        }
    }
    let desc = if !desc_lines.is_empty() {
        Some(desc_lines.join("\n"))
    } else if ocr_lines.is_empty() {
        clean_opt(Some(text))
    } else {
        None
    };
    let ocr = (!ocr_lines.is_empty()).then(|| ocr_lines.join("\n"));
    (desc, ocr)
}

fn parse_device_screenshot_clock(
    dir: &Path,
    header_screenshot: Option<&serde_json::Map<String, Value>>,
    header_platform: Option<&str>,
) -> (VisualStillClock, Option<String>) {
    let ingest_path = dir.join("ingest.json");
    let ingest: Option<Value> = read_bytes(&ingest_path, vec![])
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    let ingest_screenshot = ingest
        .as_ref()
        .and_then(|v| v.get("meta"))
        .and_then(|m| m.get(SCREENSHOT_META_KEY))
        .and_then(Value::as_object);
    let screenshot_meta = header_screenshot.or(ingest_screenshot);
    let device_cid = ingest
        .as_ref()
        .and_then(|v| clean_opt(v.get("cid").and_then(Value::as_str)));
    let taken_from = screenshot_meta
        .and_then(|m| m.get("taken_from").and_then(Value::as_str))
        .unwrap_or("unknown");
    let mut meta_parts = Vec::new();
    if let Some(cid) = device_cid {
        meta_parts.push(format!("cid:{cid}"));
    }
    if let Some(platform) = header_platform.and_then(|p| clean_opt(Some(p))) {
        meta_parts.push(format!("platform:{platform}"));
    }
    if taken_from != "unknown" {
        meta_parts.push(format!("taken_from:{taken_from}"));
    }
    let device_metadata = (!meta_parts.is_empty()).then(|| meta_parts.join(";"));
    if let Some(raw_cap) = screenshot_meta
        .and_then(|m| m.get("captured_at"))
        .and_then(Value::as_str)
        && let Some((utc_sec, iso, offset)) = parse_rfc3339_utc(raw_cap)
    {
        let has_offset = offset.is_some();
        return (
            VisualStillClock {
                captured_at_utc: has_offset.then_some(utc_sec),
                captured_at_iso: has_offset.then_some(iso),
                offset_seconds: offset,
                trusted: has_offset,
                source: format!("screenshot:{taken_from}"),
            },
            device_metadata,
        );
    }
    (
        VisualStillClock {
            captured_at_utc: None,
            captured_at_iso: None,
            offset_seconds: None,
            trusted: false,
            source: format!("screenshot:{taken_from}"),
        },
        device_metadata,
    )
}

#[derive(Default)]
struct DescribeJsonlInfo {
    saw_frame: bool,
    category_ignored: bool,
    description: Option<String>,
    ocr: Option<String>,
    category: Option<String>,
    header_screenshot: Option<serde_json::Map<String, Value>>,
    header_platform: Option<String>,
}

fn read_describe_jsonl(dir: &Path) -> DescribeJsonlInfo {
    let path = dir.join(format!("{SCREENSHOT_STEM}.jsonl"));
    let Ok(bytes) = read_bytes(&path, vec![]) else {
        return DescribeJsonlInfo::default();
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return DescribeJsonlInfo::default();
    };
    let mut descriptions = Vec::new();
    let mut ocr_parts = Vec::new();
    let mut category: Option<String> = None;
    let mut header_screenshot: Option<serde_json::Map<String, Value>> = None;
    let mut header_platform: Option<String> = None;
    let mut saw_frame = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(row) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if header_screenshot.is_none()
            && let Some(meta) = row.get(SCREENSHOT_META_KEY).and_then(Value::as_object)
        {
            header_screenshot = Some(meta.clone());
        }
        if header_platform.is_none() {
            header_platform = clean_opt(row.get("platform").and_then(Value::as_str));
        }
        let ignored = row.get("error_code").and_then(Value::as_str) == Some("category_ignored")
            || row
                .get("analysis")
                .and_then(|a| a.get("error_code"))
                .and_then(Value::as_str)
                == Some("category_ignored")
            || row
                .get("category_ignored")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            || row
                .get("analysis")
                .and_then(|a| a.get("category_ignored"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
        if ignored {
            return DescribeJsonlInfo {
                saw_frame: true,
                category_ignored: true,
                ..DescribeJsonlInfo::default()
            };
        }
        if let Some(analysis) = row.get("analysis").and_then(Value::as_object) {
            saw_frame = true;
            if let Some(desc) =
                clean_opt(analysis.get("visual_description").and_then(Value::as_str))
            {
                descriptions.push(desc);
            }
            if let Some(ocr) = clean_opt(
                analysis
                    .get("ocr_text")
                    .or_else(|| analysis.get("visible_text"))
                    .and_then(Value::as_str),
            ) {
                ocr_parts.push(ocr);
            }
            if category.is_none() {
                category = clean_opt(
                    analysis
                        .get("primary")
                        .or_else(|| analysis.get("content_category"))
                        .or_else(|| analysis.get("category"))
                        .and_then(Value::as_str),
                );
            }
        }
    }
    DescribeJsonlInfo {
        saw_frame,
        category_ignored: false,
        description: (!descriptions.is_empty()).then(|| descriptions.join("\n")),
        ocr: (!ocr_parts.is_empty()).then(|| ocr_parts.join("\n")),
        category,
        header_screenshot,
        header_platform,
    }
}

fn read_device_screenshot(
    journal_root: &Path,
    dir: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    expected_selector: Option<&str>,
    expected_sha: Option<&str>,
) -> VisualStillResolution {
    let Some(selector) = find_device_screenshot_name(dir) else {
        return VisualStillResolution::NotLive("missing_screenshot_file");
    };
    if let Some(exp) = expected_selector
        && exp != selector
    {
        return VisualStillResolution::NotLive("replaced");
    }
    let describe = read_describe_jsonl(dir);
    if describe.category_ignored {
        return VisualStillResolution::NotLive("category_ignored");
    }
    let saw_describe = describe.saw_frame;
    let describe_desc = describe.description;
    let describe_ocr = describe.ocr;
    let describe_cat = describe.category;
    let Some(live_sha) = sha256_file(&dir.join(&selector)) else {
        return VisualStillResolution::NotLive("unreadable_screenshot_file");
    };
    if let Some(exp_sha) = expected_sha
        && exp_sha != live_sha
    {
        return VisualStillResolution::NotLive("replaced");
    }
    let (clock, device_metadata) = parse_device_screenshot_clock(
        dir,
        describe.header_screenshot.as_ref(),
        describe.header_platform.as_deref(),
    );
    let screen_text_md = read_bytes(dir.join("talents").join("screen_text.md"), vec![])
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|s| clean_opt(Some(&s)));
    let screen_json: Option<Value> = read_bytes(dir.join("talents").join("screen.json"), vec![])
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    let screen_summary = screen_json
        .as_ref()
        .and_then(|v| clean_opt(v.get("summary").and_then(Value::as_str)));
    let screen_cat = screen_json.as_ref().and_then(|v| {
        clean_opt(
            v.get("category")
                .or_else(|| v.get("content_category"))
                .and_then(Value::as_str),
        )
    });
    let literal_ocr = screen_text_md.or(describe_ocr);
    let (sense_topics, sense_facets, raw_entities, sense_summary) = read_sense_hints(dir);
    let sense_entities = deduplicate_sense_entities(raw_entities, literal_ocr.as_deref());
    let model_description = describe_desc.or(screen_summary).or(sense_summary);
    let state = if model_description.is_some() || literal_ocr.is_some() {
        VisualStillState::Ready
    } else if saw_describe {
        VisualStillState::AnalysisUnavailable
    } else {
        VisualStillState::Pending
    };

    VisualStillResolution::Live(Box::new(VisualStillObservation {
        r#ref: VisualStillRef {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: segment.to_owned(),
            kind: VisualStillKind::Screenshot,
            artifact_selector: selector,
            source_sha256: Some(live_sha),
            observation_revision: 1,
        },
        state,
        clock,
        device_metadata,
        owner_caption: None,
        literal_ocr,
        model_description,
        sense_topics,
        sense_facets,
        sense_entities,
        depicted_face_entity_ids: Vec::new(),
        content_category: describe_cat.or(screen_cat),
        belonging_class: None,
        location_hint: None,
        location_position: None,
        has_description_md: false,
        bound_screenshots_source: is_screenshots_stream(journal_root, stream),
    }))
}

/// Resolve one stored [`VisualStillRef`] live against the journal filesystem.
///
/// Enforces `owner_deletion_state == Live`, `library_photo_is_private`,
/// `!category_ignored`, selector match, and exact `source_sha256` match.
#[must_use]
pub fn resolve_visual_still(
    journal_root: &Path,
    reference: &VisualStillRef,
) -> VisualStillResolution {
    if !valid_coords(&reference.day, &reference.stream, &reference.segment)
        || !valid_selector(&reference.artifact_selector)
    {
        return VisualStillResolution::NotLive("invalid_reference");
    }
    let Ok(dir) = contained_path(
        journal_root,
        &format!(
            "chronicle/{}/{}/{}",
            reference.day, reference.stream, reference.segment
        ),
    ) else {
        return VisualStillResolution::NotLive("invalid_path");
    };
    if !dir.is_dir() {
        return VisualStillResolution::NotLive("missing_segment");
    }
    if !matches!(owner_deletion_state(&dir), Ok(OwnerDeletionState::Live)) {
        return VisualStillResolution::NotLive("deleted");
    }
    match reference.kind {
        VisualStillKind::Photo => {
            if !matches!(reference.stream.as_str(), "photos" | "import.image") {
                return VisualStillResolution::NotLive("unsupported_stream");
            }
            if reference.stream == "photos" && library_photo_is_private(&dir) {
                return VisualStillResolution::NotLive("private");
            }
            let photo_ref = PhotoObservationRef {
                day: reference.day.clone(),
                stream: reference.stream.clone(),
                segment: reference.segment.clone(),
                artifact_selector: reference.artifact_selector.clone(),
                source_sha256: reference.source_sha256.clone(),
                observation_revision: reference.observation_revision,
            };
            match resolve_photo_observation(journal_root, &photo_ref) {
                PhotoObservationResolution::Resolved(obs) => project_photo(&dir, *obs)
                    .map(|item| VisualStillResolution::Live(Box::new(item)))
                    .unwrap_or(VisualStillResolution::NotLive("extract_only")),
                PhotoObservationResolution::Replaced => VisualStillResolution::NotLive("replaced"),
                PhotoObservationResolution::NotFound => VisualStillResolution::NotLive("not_found"),
            }
        }
        VisualStillKind::Screenshot => {
            if reference.stream == "import.image" {
                read_import_screenshot(
                    &dir,
                    &reference.day,
                    &reference.stream,
                    &reference.segment,
                    Some(&reference.artifact_selector),
                    reference.source_sha256.as_deref(),
                )
            } else if is_supported_device_screenshot_stream(journal_root, &reference.stream) {
                read_device_screenshot(
                    journal_root,
                    &dir,
                    &reference.day,
                    &reference.stream,
                    &reference.segment,
                    Some(&reference.artifact_selector),
                    reference.source_sha256.as_deref(),
                )
            } else {
                VisualStillResolution::NotLive("unsupported_stream")
            }
        }
    }
}

/// Resolve a single segment directory (used when hydrating FTS5 candidate hits).
///
/// `Ok(None)` is an answer: no picture here to use. A folder that can't be
/// opened, or a link that can't be followed, is an error.
pub fn read_segment_visual_still(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> Result<Option<VisualStillObservation>, SegmentError> {
    if !valid_coords(day, stream, segment) {
        return Ok(None);
    }
    let rel = format!("chronicle/{day}/{stream}/{segment}");
    let Some(dir) = contained_if_there(journal_root, &rel)? else {
        return Ok(None);
    };
    if !dir.is_dir() || owner_deletion_state(&dir)? != OwnerDeletionState::Live {
        return Ok(None);
    }
    if stream == "photos" {
        if library_photo_is_private(&dir) {
            return Ok(None);
        }
        let Some(obs) = read_or_project_photo_observation(journal_root, day, stream, segment)
        else {
            return Ok(None);
        };
        let expected_sha = obs.source.source_sha256.clone();
        let selector = obs.source.artifact_selector.clone();
        if selector == "image_source.json" || !dir.join(&selector).is_file() {
            return Ok(None);
        }
        if let Some(exp) = expected_sha.as_deref()
            && sha256_file(&dir.join(&selector)).as_deref() != Some(exp)
        {
            return Ok(None);
        }
        return Ok(project_photo(&dir, obs));
    }
    if stream == "import.image" {
        if find_import_screenshot_name(&dir).is_some() {
            return Ok(live(read_import_screenshot(
                &dir, day, stream, segment, None, None,
            )));
        }
        let Some(obs) = read_or_project_photo_observation(journal_root, day, stream, segment)
        else {
            return Ok(None);
        };
        let selector = obs.source.artifact_selector.clone();
        if selector == "image_source.json" || !dir.join(&selector).is_file() {
            return Ok(None);
        }
        return Ok(project_photo(&dir, obs));
    }
    if is_supported_device_screenshot_stream(journal_root, stream) {
        return Ok(live(read_device_screenshot(
            journal_root,
            &dir,
            day,
            stream,
            segment,
            None,
            None,
        )));
    }
    Ok(None)
}

fn live(resolution: VisualStillResolution) -> Option<VisualStillObservation> {
    match resolution {
        VisualStillResolution::Live(obs) => Some(*obs),
        VisualStillResolution::NotLive(_) => None,
    }
}

/// Scan all live visual stills on one `YYYYMMDD` day across supported streams,
/// returning them in deterministic `(day, stream, segment, artifact_selector)` order.
///
/// All of them or an error: the caller takes links off for pictures that aren't
/// in this list, so a folder that can't be read must never shorten it.
///
/// This doesn't use the shared segment walk, which follows a linked stream and
/// lists what it points at. A linked stream or picture folder is left out here
/// without being opened.
pub fn scan_day_visual_stills(
    journal_root: &Path,
    day: &str,
) -> Result<Vec<VisualStillObservation>, SegmentError> {
    if !is_date_key(day) {
        return Ok(Vec::new());
    }
    let Some(day_dir) = contained_if_there(journal_root, &format!("chronicle/{day}"))? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for stream in folders_in(&day_dir, |name| {
        matches!(name, "photos" | "import.image")
            || is_supported_device_screenshot_stream(journal_root, name)
    })? {
        for segment in folders_in(&day_dir.join(&stream), |name| segment_key(name).is_some())? {
            out.extend(read_segment_visual_still(
                journal_root,
                day,
                &stream,
                &segment,
            )?);
        }
    }
    out.sort_by_key(|a| a.r#ref.key());
    Ok(out)
}

/// `rel` resolved, or nothing when it isn't there or leads out of the journal.
fn contained_if_there(journal_root: &Path, rel: &str) -> Result<Option<PathBuf>, SegmentError> {
    match contained_path(journal_root, rel) {
        Ok(path) => Ok(Some(path)),
        Err(PathError::Io { path, source }) if !is_not_there(&source) => Err(unread(&path, source)),
        Err(_) => Ok(None),
    }
}

/// The folders in `dir` whose name is `wanted`, links left out. A `dir` that
/// isn't there, or isn't a folder, has none.
fn folders_in(dir: &Path, wanted: impl Fn(&str) -> bool) -> Result<Vec<String>, SegmentError> {
    match fs::read_dir(dir) {
        Ok(entries) => wanted_folders(dir, entries, wanted),
        Err(source) if is_not_there(&source) => Ok(Vec::new()),
        Err(source) => Err(unread(dir, source)),
    }
}

fn wanted_folders(
    dir: &Path,
    entries: impl IntoIterator<Item = io::Result<fs::DirEntry>>,
    wanted: impl Fn(&str) -> bool,
) -> Result<Vec<String>, SegmentError> {
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| unread(dir, source))?;
        let name = entry.file_name();
        let Some(name) = name.to_str().filter(|name| wanted(name)) else {
            continue;
        };
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => names.push(name.to_owned()),
            Ok(_) => {}
            Err(source) if is_not_there(&source) => {}
            Err(source) => return Err(unread(&entry.path(), source)),
        }
    }
    names.sort();
    Ok(names)
}

fn unread(path: &Path, source: io::Error) -> SegmentError {
    SegmentError::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn segment_dir_has_ready_visual_still(journal_root: &Path, dir: &Path, stream: &str) -> bool {
    if !matches!(owner_deletion_state(dir), Ok(OwnerDeletionState::Live)) {
        return false;
    }
    let is_photo_stream = stream == "photos";
    let is_import_stream = stream == "import.image";
    let is_screen_stream = is_supported_device_screenshot_stream(journal_root, stream);
    if is_photo_stream {
        if library_photo_is_private(dir) {
            return false;
        }
        if let Some(obs) = read_photo_observation(dir) {
            return obs.source.artifact_selector != "image_source.json"
                && valid_selector(&obs.source.artifact_selector)
                && (obs.state == PhotoObservationState::Ready
                    || obs
                        .owner_caption
                        .as_ref()
                        .is_some_and(|c| !c.text.trim().is_empty()))
                && dir.join(&obs.source.artifact_selector).is_file();
        }
        return dir.join("image_transcript.md").is_file();
    }
    if is_import_stream {
        if find_import_screenshot_name(dir).is_some()
            && dir.join("screenshot_transcript.md").is_file()
        {
            return true;
        }
        if dir.join(PHOTO_OBSERVATION_FILENAME).is_file() {
            return read_photo_observation(dir).is_some_and(|obs| {
                obs.source.artifact_selector != "image_source.json"
                    && valid_selector(&obs.source.artifact_selector)
                    && (obs.state == PhotoObservationState::Ready
                        || obs
                            .owner_caption
                            .as_ref()
                            .is_some_and(|c| !c.text.trim().is_empty()))
                    && dir.join(&obs.source.artifact_selector).is_file()
            });
        }
        return dir.join("image_transcript.md").is_file();
    }
    if is_screen_stream && find_device_screenshot_name(dir).is_some() {
        let describe = read_describe_jsonl(dir);
        return !describe.category_ignored
            && (describe.description.is_some()
                || describe.ocr.is_some()
                || (describe.saw_frame && dir.join("talents").join("screen_text.md").is_file())
                || dir.join("talents").join("screen.json").is_file());
    }
    false
}

/// Fast metadata-only readiness check for one visual still key (does not SHA-256 hash pixel files).
#[must_use]
pub fn segment_still_is_ready_for_matching(journal_root: &Path, key: &VisualStillKey) -> bool {
    if !valid_coords(&key.day, &key.stream, &key.segment) || !valid_selector(&key.artifact_selector)
    {
        return false;
    }
    let Ok(dir) = contained_path(
        journal_root,
        &format!("chronicle/{}/{}/{}", key.day, key.stream, key.segment),
    ) else {
        return false;
    };
    if !dir.is_dir() {
        return false;
    }
    segment_dir_has_ready_visual_still(journal_root, &dir, &key.stream)
}

/// Fast existence check for planner backfill discovery (does not SHA-256 hash pixel files).
#[must_use]
pub fn day_has_ready_visual_still(journal_root: &Path, day: &str) -> bool {
    if !is_date_key(day) {
        return false;
    }
    let Ok(day_dir) = contained_path(journal_root, &format!("chronicle/{day}")) else {
        return false;
    };
    let Ok(entries) = fs::read_dir(&day_dir) else {
        return false;
    };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            continue;
        }
        let Some(stream) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let is_photo_stream = stream == "photos";
        let is_import_stream = stream == "import.image";
        let is_screen_stream = is_supported_device_screenshot_stream(journal_root, &stream);
        if !is_photo_stream && !is_import_stream && !is_screen_stream {
            continue;
        }
        let Ok(seg_entries) = fs::read_dir(entry.path()) else {
            continue;
        };
        for seg_entry in seg_entries.flatten() {
            if !seg_entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                continue;
            }
            let Some(seg_name) = seg_entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if segment_key(&seg_name).is_none() {
                continue;
            }
            if segment_dir_has_ready_visual_still(journal_root, &seg_entry.path(), &stream) {
                return true;
            }
        }
    }
    false
}

/// Fast existence check spanning `[day - 1, day, day + 1]` so cross-midnight matches
/// on days without same-day stills are still discovered for backfill.
#[must_use]
pub fn window_has_ready_visual_still(journal_root: &Path, day: &str) -> bool {
    adjacent_days(day)
        .iter()
        .any(|candidate| day_has_ready_visual_still(journal_root, candidate))
}

/// On-disk coalesced dirty-day marker (`ArtifactId::ActivityMediaPending`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingMediaDay {
    pub day: String,
    pub updated_ms: i64,
    /// True when triggered by a live arrival of a photo/screenshot, allowing late
    /// historical photos (`age > 7`) to run even while bulk backfill is paused.
    #[serde(default)]
    pub live_arrival: bool,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub failure_revision: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_retry_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

impl PendingMediaDay {
    /// Whether this dirty-day marker is eligible to run right now under the shared
    /// attempt-cap, backoff, and live-debounce rules.
    #[must_use]
    pub fn is_due(
        &self,
        today: &str,
        now_ms: i64,
        live_debounce_ms: i64,
        max_attempts: u32,
    ) -> bool {
        if self.attempts >= max_attempts {
            return self.failure_revision < CURRENT_MEDIA_FAILURE_REVISION;
        }
        if let Some(retry_at) = self.next_retry_ms {
            now_ms >= retry_at
        } else if self.day == today {
            now_ms.saturating_sub(self.updated_ms) >= live_debounce_ms
        } else {
            true
        }
    }
}

fn pending_marker_rel(day: &str) -> String {
    format!("{PENDING_DIR_REL}/{day}.json")
}

/// Read one dirty-day marker through the durability contract.
#[must_use]
pub fn read_pending_media_day(journal_root: &Path, day: &str) -> Option<PendingMediaDay> {
    if !is_date_key(day) {
        return None;
    }
    let path = contained_path(journal_root, &pending_marker_rel(day)).ok()?;
    match observe_json_durable::<PendingMediaDay>(ArtifactId::ActivityMediaPending, &path) {
        DurableObservation::Present(record) if record.day == day => Some(record),
        _ => None,
    }
}

/// Record or update a coalesced dirty-day marker for automatic activity media matching.
///
/// Resets backoff attempts because new input arrived for the day.
pub fn mark_day_media_pending(
    journal_root: &Path,
    day: &str,
    now_ms: i64,
    live_arrival: bool,
    reason: &str,
) -> Result<(), String> {
    if !is_date_key(day) {
        return Err(format!("invalid day key: {day}"));
    }
    let rel = pending_marker_rel(day);
    let path = contained_path(journal_root, &rel).map_err(|err| err.to_string())?;
    let existing = read_pending_media_day(journal_root, day);
    let record = PendingMediaDay {
        day: day.to_owned(),
        updated_ms: now_ms,
        live_arrival: live_arrival || existing.as_ref().is_some_and(|e| e.live_arrival),
        attempts: 0,
        failure_revision: CURRENT_MEDIA_FAILURE_REVISION,
        next_retry_ms: None,
        reason: clean_opt(Some(reason)),
        last_error: None,
    };
    let bytes = serde_json::to_vec_pretty(&record).map_err(|err| err.to_string())?;
    let opts = AtomicWriteOptions {
        mode: Some(PRIVATE_FILE_MODE),
    };
    atomic_replace(&path, &bytes, opts).map_err(|err| err.to_string())
}

/// Record a failed attempt on a dirty-day marker with exponential backoff.
pub fn record_media_day_failure(
    journal_root: &Path,
    day: &str,
    now_ms: i64,
    max_attempts: u32,
    error: &str,
) -> Result<PendingMediaDay, String> {
    if !is_date_key(day) {
        return Err(format!("invalid day key: {day}"));
    }
    let rel = pending_marker_rel(day);
    let path = contained_path(journal_root, &rel).map_err(|err| err.to_string())?;
    let prev = read_pending_media_day(journal_root, day);
    let attempts = match prev.as_ref() {
        Some(p) if p.failure_revision >= CURRENT_MEDIA_FAILURE_REVISION => {
            p.attempts.saturating_add(1)
        }
        _ => 1,
    };
    let next_retry_ms = if attempts >= max_attempts {
        None
    } else {
        let idx = usize::try_from(attempts.saturating_sub(1))
            .unwrap_or(RETRY_BACKOFF_MS.len() - 1)
            .min(RETRY_BACKOFF_MS.len() - 1);
        Some(now_ms.saturating_add(RETRY_BACKOFF_MS[idx]))
    };
    let record = PendingMediaDay {
        day: day.to_owned(),
        updated_ms: prev.as_ref().map_or(now_ms, |p| p.updated_ms),
        live_arrival: prev.as_ref().is_some_and(|p| p.live_arrival),
        attempts,
        failure_revision: CURRENT_MEDIA_FAILURE_REVISION,
        next_retry_ms,
        reason: prev.and_then(|p| p.reason),
        last_error: Some(error.chars().take(240).collect()),
    };
    let bytes = serde_json::to_vec_pretty(&record).map_err(|err| err.to_string())?;
    let opts = AtomicWriteOptions {
        mode: Some(PRIVATE_FILE_MODE),
    };
    atomic_replace(&path, &bytes, opts).map_err(|err| err.to_string())?;
    Ok(record)
}

/// Remove a settled dirty-day marker.
pub fn clear_day_media_pending(journal_root: &Path, day: &str) -> Result<(), String> {
    if !is_date_key(day) {
        return Ok(());
    }
    let rel = pending_marker_rel(day);
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: remove coalesced activity-media dirty-day cache marker"
    )]
    solstone_core_journal_io::entry::remove_file(journal_root, &rel)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

/// Remove a settled dirty-day marker unless a newer arrival (`updated_ms > run_started_ms`)
/// was recorded while this run was executing.
///
/// Returns `Ok(true)` if an on-disk marker was removed, `Ok(false)` if no marker existed or
/// a newer marker was preserved, and `Err` on unreadable marker or removal I/O errors.
pub fn clear_day_media_pending_if_not_newer(
    journal_root: &Path,
    day: &str,
    run_started_ms: i64,
) -> Result<bool, String> {
    if !is_date_key(day) {
        return Ok(false);
    }
    let rel = pending_marker_rel(day);
    let path = contained_path(journal_root, &rel).map_err(|err| err.to_string())?;
    match observe_json_durable::<PendingMediaDay>(ArtifactId::ActivityMediaPending, &path) {
        DurableObservation::Absent => return Ok(false),
        DurableObservation::Present(record)
            if record.day == day && record.updated_ms > run_started_ms =>
        {
            return Ok(false);
        }
        DurableObservation::Unreadable { source, .. } => {
            return Err(format!(
                "unreadable pending media marker for {day}: {source}"
            ));
        }
        DurableObservation::Present(_) | DurableObservation::Malformed { .. } => {}
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: remove coalesced activity-media dirty-day cache marker"
    )]
    match solstone_core_journal_io::entry::remove_file(journal_root, &rel) {
        Ok(solstone_core_journal_io::entry::Removed::Unlinked) => Ok(true),
        Ok(solstone_core_journal_io::entry::Removed::AlreadyAbsent) => Ok(false),
        Err(err) => Err(err.to_string()),
    }
}

/// List all dirty-day markers whose debounce or retry backoff has elapsed, newest day first.
#[must_use]
pub fn list_due_media_pending_days(
    journal_root: &Path,
    today: &str,
    now_ms: i64,
    live_debounce_ms: i64,
    max_attempts: u32,
) -> Vec<PendingMediaDay> {
    let Ok(dir) = contained_path(journal_root, PENDING_DIR_REL) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut due = Vec::new();
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Some(day) = name.strip_suffix(".json") else {
            continue;
        };
        if !is_date_key(day) {
            continue;
        }
        let Some(record) = read_pending_media_day(journal_root, day) else {
            continue;
        };
        if record.is_due(today, now_ms, live_debounce_ms, max_attempts) {
            due.push(record);
        }
    }
    due.sort_by(|a, b| b.day.cmp(&a.day));
    due
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn legacy_pending_media_day_revision_cap_field_preservation_and_unlock() {
        let root = TempDir::new();
        let day = "20260414";
        let today = "20261209";
        let now_ms = 1_796_865_000_000_i64;
        let pending_dir = root.path().join("health/activity-media-pending");
        fs::create_dir_all(&pending_dir).unwrap();

        // Exact legacy 2.0.105 format without `"failure_revision"`.
        let legacy_json = r#"{
  "day": "20260414",
  "updated_ms": 1796790335106,
  "live_arrival": true,
  "attempts": 8,
  "reason": "photo_observation_updated",
  "last_error": "conflict: owning facet no longer exists"
}"#;
        fs::write(pending_dir.join(format!("{day}.json")), legacy_json).unwrap();

        let loaded = read_pending_media_day(root.path(), day).expect("legacy marker readable");
        assert_eq!(loaded.failure_revision, 0);
        assert_eq!(loaded.attempts, DEFAULT_MAX_MEDIA_DAY_ATTEMPTS);
        assert!(
            loaded.is_due(
                today,
                now_ms,
                DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
            ),
            "legacy revision-0 capped marker must unlock once after upgrade"
        );
        let due = list_due_media_pending_days(
            root.path(),
            today,
            now_ms,
            DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
        );
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].day, day);

        // Recording a failure against the legacy marker resets attempts to 1, stamps
        // CURRENT_MEDIA_FAILURE_REVISION, and preserves updated_ms, live_arrival, reason.
        let first_new = record_media_day_failure(
            root.path(),
            day,
            now_ms,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            "new_error_1",
        )
        .unwrap();
        assert_eq!(first_new.attempts, 1);
        assert_eq!(first_new.failure_revision, CURRENT_MEDIA_FAILURE_REVISION);
        assert_eq!(first_new.updated_ms, 1_796_790_335_106);
        assert!(first_new.live_arrival);
        assert_eq!(
            first_new.reason.as_deref(),
            Some("photo_observation_updated")
        );
        assert_eq!(first_new.next_retry_ms, Some(now_ms + RETRY_BACKOFF_MS[0]));

        // Drive to DEFAULT_MAX_MEDIA_DAY_ATTEMPTS at CURRENT_MEDIA_FAILURE_REVISION.
        let mut last = first_new;
        for step in 2..=DEFAULT_MAX_MEDIA_DAY_ATTEMPTS {
            last = record_media_day_failure(
                root.path(),
                day,
                now_ms + i64::from(step) * 1000,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
                &format!("new_error_{step}"),
            )
            .unwrap();
        }
        assert_eq!(last.attempts, DEFAULT_MAX_MEDIA_DAY_ATTEMPTS);
        assert_eq!(last.failure_revision, CURRENT_MEDIA_FAILURE_REVISION);
        assert_eq!(last.next_retry_ms, None);
        assert!(!last.is_due(
            today,
            now_ms + 86_400_000,
            DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
        ));
        assert!(
            list_due_media_pending_days(
                root.path(),
                today,
                now_ms + 86_400_000,
                DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            )
            .is_empty()
        );

        // New input via mark_day_media_pending resets attempts, stamps current revision, and unlocks.
        mark_day_media_pending(root.path(), day, now_ms + 90_000, false, "new_photo").unwrap();
        let reopened = read_pending_media_day(root.path(), day).unwrap();
        assert_eq!(reopened.attempts, 0);
        assert_eq!(reopened.failure_revision, CURRENT_MEDIA_FAILURE_REVISION);
        assert_eq!(reopened.next_retry_ms, None);
        assert!(reopened.live_arrival, "existing live_arrival stays sticky");
        assert!(reopened.is_due(
            today,
            now_ms + 90_000,
            DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
        ));

        // Revision-1 capped marker (attempts: 8, failure_revision: 1) unlocks at revision 2.
        let rev1_capped_day = "20261207";
        let rev1_capped = format!(
            r#"{{"day":"{rev1_capped_day}","updated_ms":{now_ms},"live_arrival":true,"attempts":{DEFAULT_MAX_MEDIA_DAY_ATTEMPTS},"failure_revision":1,"reason":"photo_observation_updated","last_error":"incomplete_json_length"}}"#
        );
        fs::write(
            pending_dir.join(format!("{rev1_capped_day}.json")),
            rev1_capped,
        )
        .unwrap();
        let rev1 = read_pending_media_day(root.path(), rev1_capped_day).unwrap();
        assert_eq!(rev1.failure_revision, 1);
        assert!(rev1.is_due(
            today,
            now_ms,
            DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
        ));
        let rev1_retried = record_media_day_failure(
            root.path(),
            rev1_capped_day,
            now_ms + 1_000,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            "still_failing",
        )
        .unwrap();
        assert_eq!(rev1_retried.attempts, 1);
        assert_eq!(
            rev1_retried.failure_revision,
            CURRENT_MEDIA_FAILURE_REVISION
        );

        // Uncapped legacy markers (rev 0 and rev 1, attempts: 5) still respect next_retry_ms.
        for (uncapped_day, rev_field) in
            [("20261206", ""), ("20261208", r#""failure_revision":1,"#)]
        {
            let retry_at = now_ms + 300_000;
            let legacy_uncapped = format!(
                r#"{{"day":"{uncapped_day}","updated_ms":{now_ms},"live_arrival":false,"attempts":5,{rev_field}"next_retry_ms":{retry_at},"reason":"recording_changed","last_error":"incomplete_json_length"}}"#
            );
            fs::write(
                pending_dir.join(format!("{uncapped_day}.json")),
                legacy_uncapped,
            )
            .unwrap();
            let uncapped = read_pending_media_day(root.path(), uncapped_day).unwrap();
            assert!(!uncapped.is_due(
                today,
                retry_at - 1,
                DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
            ));
            assert!(uncapped.is_due(
                today,
                retry_at,
                DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
            ));
        }
    }

    #[test]
    fn clear_day_media_pending_if_not_newer_covers_all_branches() {
        let root = TempDir::new();
        let day = "20260414";
        let run_started_ms = 1_796_800_000_000_i64;

        // Invalid day and absent marker -> Ok(false).
        assert!(
            !clear_day_media_pending_if_not_newer(root.path(), "bad-day", run_started_ms).unwrap()
        );
        assert!(!clear_day_media_pending_if_not_newer(root.path(), day, run_started_ms).unwrap());

        // Exact boundary updated_ms == run_started_ms -> removed (Ok(true)).
        mark_day_media_pending(root.path(), day, run_started_ms, false, "test").unwrap();
        assert!(clear_day_media_pending_if_not_newer(root.path(), day, run_started_ms).unwrap());
        assert!(read_pending_media_day(root.path(), day).is_none());

        // Newer arrival updated_ms > run_started_ms -> preserved (Ok(false)).
        mark_day_media_pending(root.path(), day, run_started_ms + 1, true, "new_arrival").unwrap();
        assert!(!clear_day_media_pending_if_not_newer(root.path(), day, run_started_ms).unwrap());
        let preserved = read_pending_media_day(root.path(), day).expect("newer marker kept");
        assert_eq!(preserved.updated_ms, run_started_ms + 1);

        // Malformed JSON marker -> removed (Ok(true)).
        let marker_path = root
            .path()
            .join(format!("health/activity-media-pending/{day}.json"));
        fs::write(&marker_path, "{corrupt").unwrap();
        assert!(clear_day_media_pending_if_not_newer(root.path(), day, run_started_ms).unwrap());
        assert!(!marker_path.exists());

        // Unreadable marker (directory at marker path, cross-platform) -> Err.
        fs::create_dir_all(&marker_path).unwrap();
        assert!(clear_day_media_pending_if_not_newer(root.path(), day, run_started_ms).is_err());
    }
}

/// Which folders the day scan reads, leaves out, and refuses to guess about.
#[cfg(all(test, unix))]
#[allow(clippy::disallowed_methods)]
mod scan_tests {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;
    use crate::test_support::TempDir;

    const DAY: &str = "20260414";
    const PICTURES: [&str; 3] = [
        "import.image/100000_1",
        "macbook_screenshots/110000_1",
        "photos/120000_1",
    ];

    /// Unreadable until dropped.
    struct Locked(PathBuf);
    impl Locked {
        fn new(path: PathBuf) -> Self {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
            assert!(fs::read_dir(&path).is_err(), "run this without root");
            Self(path)
        }
    }
    impl Drop for Locked {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }

    /// A kept photo, an imported picture and a device screenshot in `day`.
    fn write_pictures(day: &Path) {
        for picture in PICTURES {
            let dir = day.join(picture);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("original.jpg"), picture).unwrap();
        }
        fs::write(
            day.join(PICTURES[1]).join("screenshot_screen.png"),
            b"screenshot",
        )
        .unwrap();
        fs::write(
            day.join(PICTURES[2])
                .join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"kept"}"#,
        )
        .unwrap();
    }

    fn seeded() -> (TempDir, PathBuf) {
        let root = TempDir::new();
        let day = root.path().join("chronicle").join(DAY);
        write_pictures(&day);
        assert_eq!(scan(&root, DAY).unwrap(), PICTURES);
        (root, day)
    }

    fn scan(root: &TempDir, day: &str) -> Result<Vec<String>, SegmentError> {
        let stills = scan_day_visual_stills(root.path(), day)?;
        Ok(stills
            .into_iter()
            .map(|still| format!("{}/{}", still.r#ref.stream, still.r#ref.segment))
            .collect())
    }

    #[test]
    fn a_folder_that_cant_be_read_is_an_error_until_it_can() {
        let (root, day) = seeded();
        for picture in PICTURES {
            let (stream, segment) = picture.split_once('/').unwrap();
            for shut in [day.clone(), day.join(stream), day.join(picture)] {
                let lock = Locked::new(shut.clone());
                assert!(scan(&root, DAY).is_err(), "{shut:?}");
                let one = read_segment_visual_still(root.path(), DAY, stream, segment);
                assert!(one.is_err(), "{shut:?}");
                drop(lock);
                assert_eq!(scan(&root, DAY).unwrap(), PICTURES);
            }
        }
        let broken = [Err(io::Error::from(io::ErrorKind::PermissionDenied))];
        assert!(wanted_folders(&day, broken, |_| true).is_err());
    }

    #[test]
    fn what_isnt_a_picture_here_is_left_out_and_stops_nothing() {
        let (root, day) = seeded();
        assert!(scan(&root, "20260413").unwrap().is_empty());
        fs::write(root.path().join("chronicle/20260412"), b"").unwrap();
        assert!(scan(&root, "20260412").unwrap().is_empty());

        fs::write(day.join("screenshots"), b"").unwrap();
        fs::write(day.join("photos/130000_1"), b"").unwrap();
        for unrelated in ["watch", "090000_300"] {
            fs::create_dir(day.join(unrelated)).unwrap();
        }
        let _locks = ["watch", "090000_300"].map(|name| Locked::new(day.join(name)));
        assert_eq!(scan(&root, DAY).unwrap(), PICTURES);

        // No folder, and a file where its stream would be: a search can still name both.
        for (stream, segment) in [("photos", "140000_1"), ("screenshots", "140000_1")] {
            let gone = read_segment_visual_still(root.path(), DAY, stream, segment);
            assert!(gone.unwrap().is_none());
        }

        fs::write(day.join(PICTURES[0]).join("tombstone.json"), b"{}").unwrap();
        fs::write(
            day.join(PICTURES[2])
                .join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"left_out"}"#,
        )
        .unwrap();
        assert_eq!(scan(&root, DAY).unwrap(), PICTURES[1..2]);
    }

    #[test]
    fn linked_folders_are_never_opened_and_a_linked_day_stays_in_the_journal() {
        let (root, day) = seeded();
        let outside = TempDir::new();
        write_pictures(&outside.path().join(DAY));
        let shut = outside.path().join("shut");
        write_pictures(&shut.join(DAY));

        let targets = [
            day.clone(),
            outside.path().join(DAY),
            shut.join(DAY),
            root.path().join("gone"),
        ];
        for (n, target) in targets.iter().enumerate() {
            symlink(target.join("photos"), day.join(format!("m{n}_screenshots"))).unwrap();
            symlink(
                target.join(PICTURES[2]),
                day.join(format!("photos/13000{n}_1")),
            )
            .unwrap();
            symlink(target, root.path().join(format!("chronicle/2026050{n}"))).unwrap();
        }
        let _lock = Locked::new(shut);
        assert_eq!(scan(&root, DAY).unwrap(), PICTURES);
        assert_eq!(scan(&root, "20260500").unwrap(), PICTURES);
        assert!(scan(&root, "20260501").unwrap().is_empty());
        assert!(scan(&root, "20260502").is_err());
        assert!(scan(&root, "20260503").unwrap().is_empty());
    }
}
