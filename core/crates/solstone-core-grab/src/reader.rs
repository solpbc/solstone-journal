// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;
use solstone_core_format::screenshots::{SCREENSHOT_EXTENSIONS, is_screen_still_file_name};
use solstone_core_journal_io::paths::{
    DEFAULT_STREAM, SegmentLayout, is_not_there, is_segment_key, segment_key_os,
};
use solstone_core_journal_io::{DirEntryKind, day_dirs, day_path, list_dir_entries};

use solstone_core_retention::layout::segment_rel_with_layout;
use solstone_core_retention::{RawReleaseClass, recorded_original_deletions};

use crate::error::GrabFailure;
use crate::request::GrabDiagnostics;
use crate::time::{SegmentWindow, segment_window, segment_window_in};

/// Deliberately deterministic; Python's source tuple was built from a frozenset.
pub(crate) const VIDEO_EXTENSIONS: [&str; 3] = [".webm", ".mp4", ".mov"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MissingVideoCause {
    InTrash,
    Policy,
    Offload,
    Owner,
    Unknown,
}

impl MissingVideoCause {
    pub(crate) fn json_reason(self) -> &'static str {
        match self {
            Self::InTrash => {
                "the original video is in the trash, where you can recover it in settings"
            }
            Self::Policy => {
                "you deleted the original video after your retention settings marked it"
            }
            Self::Offload => "you deleted the original video after your backup copied it",
            Self::Owner => "you deleted the original video",
            Self::Unknown => "the original video is no longer in your journal",
        }
    }

    pub(crate) fn render_reason_in(self, locale: &str) -> String {
        let id = match self {
            Self::InTrash => "journal.cli.grab.missing.reason.trash",
            Self::Policy => "journal.cli.grab.missing.reason.policy",
            Self::Offload => "journal.cli.grab.missing.reason.offload",
            Self::Owner => "journal.cli.grab.missing.reason.owner",
            Self::Unknown => "journal.cli.grab.missing.reason.unknown",
        };
        solstone_core_cli_copy::render_for(locale, id, &[])
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ScreenStatus {
    CapturedNotAnalyzed,
    Analyzed,
    AnalyzedMissingVideo(MissingVideoCause),
}

impl ScreenStatus {
    pub(crate) fn json_label(self) -> &'static str {
        match self {
            Self::CapturedNotAnalyzed => "captured but not analyzed",
            Self::Analyzed => "analyzed",
            Self::AnalyzedMissingVideo(MissingVideoCause::InTrash) => {
                "analyzed; the original video is in the trash"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Policy) => {
                "analyzed; you deleted the original video after your retention settings marked it"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Offload) => {
                "analyzed; you deleted the original video after your backup copied it"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Owner) => {
                "analyzed; you deleted the original video"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Unknown) => {
                "analyzed; the original video is no longer in your journal"
            }
        }
    }

    pub(crate) fn render_in(self, locale: &str) -> String {
        let id = match self {
            Self::CapturedNotAnalyzed => "journal.cli.grab.status.captured",
            Self::Analyzed => "journal.cli.grab.status.analyzed",
            Self::AnalyzedMissingVideo(MissingVideoCause::InTrash) => {
                "journal.cli.grab.status.missing.trash"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Policy) => {
                "journal.cli.grab.status.missing.policy"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Offload) => {
                "journal.cli.grab.status.missing.offload"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Owner) => {
                "journal.cli.grab.status.missing.owner"
            }
            Self::AnalyzedMissingVideo(MissingVideoCause::Unknown) => {
                "journal.cli.grab.status.missing.unknown"
            }
        };
        solstone_core_cli_copy::render_for(locale, id, &[])
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ScreenBundle {
    pub video_path: Option<PathBuf>,
    pub jsonl_rel: Option<String>,
    pub video_rel: Option<String>,
    pub frame_records: Vec<Value>,
    pub frame_index: HashMap<i64, Value>,
    pub legacy_schema: bool,
    pub header_only: bool,
    pub status: ScreenStatus,
    /// Why the original video is gone, when the analysis refers to one that is
    /// no longer on disk. Named only from a recorded deletion; `None` when the
    /// video is present.
    pub missing_video_cause: Option<MissingVideoCause>,
    pub window: SegmentWindow,
}

impl ScreenBundle {
    pub(crate) fn status_json(&self) -> &'static str {
        self.status.json_label()
    }

    pub(crate) fn missing_video_reason_json(&self) -> Option<&'static str> {
        self.missing_video_cause.map(MissingVideoCause::json_reason)
    }
}

pub(crate) fn is_screen_token(stem: &str) -> bool {
    stem == "screen" || stem.ends_with("_screen")
}

pub(crate) fn normalize_screen_token(stem: &str) -> String {
    if stem == "screen" {
        stem.to_owned()
    } else {
        stem.strip_suffix("_screen").unwrap_or(stem).to_owned()
    }
}

pub(crate) fn screen_stem(token: &str) -> String {
    if is_screen_token(token) {
        token.to_owned()
    } else {
        format!("{token}_screen")
    }
}

pub(crate) fn available_days(journal: &Path) -> Result<Vec<String>, GrabFailure> {
    let mut days: Vec<_> = day_dirs(journal).map_err(path_error)?.into_keys().collect();
    days.sort();
    Ok(days)
}

pub(crate) fn closest_days(day: &str, days: &[String]) -> Vec<String> {
    if !day.bytes().all(|byte| byte.is_ascii_digit()) {
        return days.iter().take(5).cloned().collect();
    }
    let Ok(target) = day.parse::<i128>() else {
        return days.iter().take(5).cloned().collect();
    };
    let mut values = days.to_vec();
    values.sort_by_key(|value| {
        let number = value.parse::<i128>().unwrap_or_default();
        ((number - target).abs(), number)
    });
    values.truncate(5);
    values.sort();
    values
}

/// Whether `path` is a folder, following a link. One that can't be looked at is
/// an error: `Path::is_dir` would call it missing.
fn is_dir(path: &Path) -> Result<bool, GrabFailure> {
    match fs::metadata(path) {
        Ok(found) => Ok(found.is_dir()),
        // A name no file can have is one that isn't there.
        Err(error) if is_not_there(&error) || error.kind() == ErrorKind::InvalidFilename => {
            Ok(false)
        }
        Err(source) => Err(GrabFailure::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

pub(crate) fn require_day(locale: &str, journal: &Path, day: &str) -> Result<PathBuf, GrabFailure> {
    let path = journal.join("chronicle").join(day);
    if is_dir(&path)? {
        return Ok(path);
    }
    let message = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.grab.error.day.not.found",
        &[("day", solstone_core_cli_copy::Value::String(day))],
    );
    let header =
        solstone_core_cli_copy::render_for(locale, "journal.cli.grab.alternatives.days", &[]);
    Err(GrabFailure::runtime(format!(
        "{message}{}",
        format_alternatives(&header, &closest_days(day, &available_days(journal)?)),
    )))
}

/// The day folder, once `stream` is known to name something in it.
pub(crate) fn require_stream(
    locale: &str,
    journal: &Path,
    day: &str,
    stream: &str,
) -> Result<PathBuf, GrabFailure> {
    let day_path = require_day(locale, journal, day)?;
    if (!is_segment_name(stream) && is_dir(&day_path.join(stream))?)
        || (stream == DEFAULT_STREAM && !available_segments(&day_path)?.is_empty())
    {
        return Ok(day_path);
    }
    let streams = available_streams(&day_path)?;
    let message = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.grab.error.stream.not.found",
        &[
            ("stream", solstone_core_cli_copy::Value::String(stream)),
            ("day", solstone_core_cli_copy::Value::String(day)),
        ],
    );
    let header = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.grab.alternatives.streams",
        &[("day", solstone_core_cli_copy::Value::String(day))],
    );
    Err(GrabFailure::runtime(format!(
        "{message}{}",
        format_alternatives(&header, &streams),
    )))
}

/// Where one segment is: its folder, and whether that sits directly in the day
/// or in a stream folder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SegmentPlace {
    pub path: PathBuf,
    pub layout: SegmentLayout,
}

/// Every place in a day where `stream` keeps its segments.
///
/// `_default` names the segments directly in the day. A stream folder can have
/// that name too, so there it means both, and each segment keeps its own place.
fn stream_places(day_path: &Path, stream: &str) -> Vec<SegmentPlace> {
    let direct = (stream == DEFAULT_STREAM).then(|| SegmentPlace {
        path: day_path.to_path_buf(),
        layout: SegmentLayout::Direct,
    });
    let named = SegmentPlace {
        path: day_path.join(stream),
        layout: SegmentLayout::Named,
    };
    direct.into_iter().chain([named]).collect()
}

/// A stream's segments on one day, in name order, each with where it is.
pub(crate) fn stream_segments(
    day_path: &Path,
    stream: &str,
) -> Result<Vec<(String, SegmentPlace)>, GrabFailure> {
    let mut found = Vec::new();
    for SegmentPlace { path, layout } in stream_places(day_path, stream) {
        for segment in available_segments(&path)? {
            let path = path.join(&segment);
            found.push((segment, SegmentPlace { path, layout }));
        }
    }
    found.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(found)
}

pub(crate) fn require_segment(
    locale: &str,
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> Result<SegmentPlace, GrabFailure> {
    require_stream(locale, journal, day, stream)?;
    // Refuses a name that isn't a day, such as `..`.
    let day_path = day_path(journal, day, false).map_err(path_error)?;
    let mut places = Vec::new();
    for SegmentPlace { path, layout } in stream_places(&day_path, stream) {
        let path = path.join(segment);
        // Only a segment opens directly from the day, never a stream folder.
        if (layout == SegmentLayout::Named || is_segment_name(segment)) && is_dir(&path)? {
            places.push(SegmentPlace { path, layout });
        }
    }
    if places.len() > 1 {
        // A listing shows only segments with screens, so that is what opens.
        let mut held = Vec::new();
        for place in &places {
            if !available_screen_tokens(&place.path)?.is_empty() {
                held.push(place.clone());
            }
        }
        if held.len() > 1 {
            return Err(two_folders(locale, day, segment, &held));
        }
        if !held.is_empty() {
            places = held;
        }
    }
    if let Some(place) = places.pop() {
        return Ok(place);
    }
    let segments: Vec<_> = (stream_segments(&day_path, stream)?.into_iter())
        .map(|(segment, _)| segment)
        .collect();
    let message = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.grab.error.segment.not.found",
        &[
            ("segment", solstone_core_cli_copy::Value::String(segment)),
            ("day", solstone_core_cli_copy::Value::String(day)),
            ("stream", solstone_core_cli_copy::Value::String(stream)),
        ],
    );
    let header = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.grab.alternatives.segments",
        &[
            ("day", solstone_core_cli_copy::Value::String(day)),
            ("stream", solstone_core_cli_copy::Value::String(stream)),
        ],
    );
    Err(GrabFailure::runtime(format!(
        "{message}{}",
        format_alternatives(&header, &truncate_segments(&segments)),
    )))
}

/// One name, two folders with screens. Nothing the owner can type tells them
/// apart, so say where both are.
fn two_folders(locale: &str, day: &str, segment: &str, places: &[SegmentPlace]) -> GrabFailure {
    let message = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.grab.error.segment.two.folders",
        &[
            ("segment", solstone_core_cli_copy::Value::String(segment)),
            ("day", solstone_core_cli_copy::Value::String(day)),
        ],
    );
    let folders: Vec<_> = (places.iter())
        .map(|place| place.path.display().to_string())
        .collect();
    GrabFailure::runtime(format!("{message}\n  {}", folders.join("\n  ")))
}

/// The stream names a day offers, in name order.
///
/// A segment directly in the day is offered as `_default`, never as a stream.
pub(crate) fn available_streams(day_path: &Path) -> Result<Vec<String>, GrabFailure> {
    let mut streams = BTreeSet::new();
    for entry in list_dir_entries(day_path).map_err(path_error)? {
        if entry.kind != DirEntryKind::Directory || entry.name == "health" {
            continue;
        }
        let name = entry.name.to_string_lossy();
        if segment_key_os(&entry.name).is_none() {
            streams.insert(name.into_owned());
        } else if is_segment_name(&name) {
            streams.insert(DEFAULT_STREAM.to_owned());
        }
    }
    Ok(streams.into_iter().collect())
}

/// Whether a folder of this name is a segment grab can place in time.
fn is_segment_name(name: &str) -> bool {
    is_segment_key(name) && segment_window("20000101", name).is_ok()
}

/// The segments sitting directly in `parent`, a stream folder or a day.
fn available_segments(parent: &Path) -> Result<Vec<String>, GrabFailure> {
    Ok(list_dir_entries(parent)
        .map_err(path_error)?
        .into_iter()
        .filter_map(|entry| {
            let name = entry.name.to_string_lossy().into_owned();
            (entry.kind == DirEntryKind::Directory && is_segment_name(&name)).then_some(name)
        })
        .collect())
}

pub(crate) fn truncate_segments(segments: &[String]) -> Vec<String> {
    if segments.len() <= 20 {
        return segments.to_vec();
    }
    let mut result = segments[..10].to_vec();
    result.push("...".to_owned());
    result.extend_from_slice(&segments[segments.len() - 10..]);
    result
}

pub(crate) fn screen_still(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_screen_still_file_name)
}

pub(crate) fn available_screen_tokens(segment_path: &Path) -> Result<Vec<String>, GrabFailure> {
    let mut tokens = BTreeSet::new();
    for entry in list_dir_entries(segment_path).map_err(path_error)? {
        if entry.kind != DirEntryKind::File {
            continue;
        }
        let path = entry.path;
        let suffix = path
            .extension()
            .and_then(|value| value.to_str())
            .map(str::to_ascii_lowercase);
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        if (screen_still(&path)
            || suffix.as_deref() == Some("jsonl")
            || suffix
                .as_deref()
                .is_some_and(|value| VIDEO_EXTENSIONS.contains(&format!(".{value}").as_str())))
            && is_screen_token(stem)
        {
            tokens.insert(normalize_screen_token(stem));
        }
    }
    Ok(tokens.into_iter().collect())
}

/// Why a screen video the analysis refers to is no longer on disk.
///
/// ⛔ The cause is named only from a deletion record written by the retention
/// door, keyed by the file's bare name. Absence alone names nothing: a file can
/// also go missing outside the journal, and a deletion from before those records
/// existed has none. `None` means no record, not "no deletion".
fn missing_video_cause(segment_path: &Path, header_raw: Option<&str>) -> Option<RawReleaseClass> {
    let name = header_raw.filter(|raw| !raw.contains('/') && !raw.contains('\\'))?;
    recorded_original_deletions(segment_path).get(name).copied()
}

fn classify_missing_cause(cause: Option<RawReleaseClass>, in_trash: bool) -> MissingVideoCause {
    if in_trash {
        return MissingVideoCause::InTrash;
    }
    match cause {
        Some(RawReleaseClass::Policy) => MissingVideoCause::Policy,
        Some(RawReleaseClass::Offload) => MissingVideoCause::Offload,
        Some(RawReleaseClass::Owner) => MissingVideoCause::Owner,
        // Voice-only filtering never deletes video.
        Some(RawReleaseClass::OwnerVoice | RawReleaseClass::Import) | None => {
            MissingVideoCause::Unknown
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn load_bundle(
    locale: &str,
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    token: &str,
    keep_errors: bool,
    diagnostics: &mut dyn GrabDiagnostics,
) -> Result<ScreenBundle, GrabFailure> {
    let place = require_segment(locale, journal, day, stream, segment)?;
    load_bundle_at(
        locale,
        journal,
        day,
        stream,
        segment,
        &place,
        token,
        keep_errors,
        diagnostics,
    )
}

/// [`load_bundle`], for a segment whose place is already known.
#[allow(clippy::too_many_arguments)]
pub(crate) fn load_bundle_at(
    locale: &str,
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    place: &SegmentPlace,
    token: &str,
    keep_errors: bool,
    diagnostics: &mut dyn GrabDiagnostics,
) -> Result<ScreenBundle, GrabFailure> {
    let segment_path = &place.path;
    let stem = screen_stem(token);
    let candidate_jsonl = segment_path.join(format!("{stem}.jsonl"));
    let (jsonl_path, records) = if candidate_jsonl.is_file() {
        (
            Some(candidate_jsonl.clone()),
            load_analysis_frames(&candidate_jsonl, keep_errors, diagnostics),
        )
    } else {
        (None, Vec::new())
    };
    let header = records
        .first()
        .filter(|record| has_key(record, "raw") && !has_key(record, "frame_id"));
    let mut video_path = header
        .and_then(|record| record.get("raw"))
        .and_then(Value::as_str)
        .filter(|raw| {
            is_screen_still_file_name(raw)
                || VIDEO_EXTENSIONS
                    .iter()
                    .any(|extension| raw.ends_with(extension))
        })
        .map(|raw| segment_path.join(raw))
        .filter(|path| path.is_file());
    if video_path.is_none()
        && !header
            .and_then(|h| h.get("raw"))
            .and_then(Value::as_str)
            .is_some_and(is_screen_still_file_name)
    {
        video_path = VIDEO_EXTENSIONS
            .iter()
            .map(|extension| segment_path.join(format!("{stem}{extension}")))
            .find(|path| path.is_file())
            .or_else(|| {
                SCREENSHOT_EXTENSIONS
                    .iter()
                    .map(|ext| format!("{stem}.{ext}"))
                    .filter(|name| is_screen_still_file_name(name))
                    .map(|name| segment_path.join(name))
                    .find(|path| path.is_file())
            });
    }
    let mut frame_records: Vec<_> = records
        .iter()
        .filter(|record| has_key(record, "frame_id"))
        .cloned()
        .collect();
    frame_records.sort_by_key(frame_id);
    let frame_index = frame_records
        .iter()
        .filter_map(|record| frame_id(record).map(|id| (id, record.clone())))
        .collect();
    let non_header = if header.is_some() {
        &records[1..]
    } else {
        records.as_slice()
    };
    let header_only = jsonl_path.is_some() && frame_records.is_empty() && non_header.is_empty();
    let legacy_schema = jsonl_path.is_some() && frame_records.is_empty() && !non_header.is_empty();
    let header_raw = header
        .and_then(|record| record.get("raw"))
        .and_then(Value::as_str);
    let cause = (jsonl_path.is_some() && video_path.is_none())
        .then(|| missing_video_cause(segment_path, header_raw));
    // Released to the trash: the owner can still recover it.
    let in_trash = cause.is_some()
        && header_raw
            .filter(|raw| !raw.contains('/') && !raw.contains('\\'))
            .is_some_and(|raw| {
                solstone_core_retention::original_trash::in_trash(
                    journal,
                    &segment_rel_with_layout(day, stream, segment, place.layout),
                    raw,
                )
            });
    let missing_video_cause = cause.map(|raw_cause| classify_missing_cause(raw_cause, in_trash));
    let status = match (jsonl_path.is_some(), video_path.is_some()) {
        (false, true) => ScreenStatus::CapturedNotAnalyzed,
        (true, false) => ScreenStatus::AnalyzedMissingVideo(
            missing_video_cause.unwrap_or(MissingVideoCause::Unknown),
        ),
        (true, true) => ScreenStatus::Analyzed,
        (false, false) => {
            // `is_file` also says no to a segment that can't be opened.
            is_dir(&candidate_jsonl)?;
            let message = solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.grab.error.screen.not.found",
                &[
                    ("screen", solstone_core_cli_copy::Value::String(token)),
                    ("day", solstone_core_cli_copy::Value::String(day)),
                    ("stream", solstone_core_cli_copy::Value::String(stream)),
                    ("segment", solstone_core_cli_copy::Value::String(segment)),
                ],
            );
            let header = solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.grab.alternatives.screens",
                &[
                    ("day", solstone_core_cli_copy::Value::String(day)),
                    ("stream", solstone_core_cli_copy::Value::String(stream)),
                    ("segment", solstone_core_cli_copy::Value::String(segment)),
                ],
            );
            return Err(GrabFailure::runtime(format!(
                "{message}{}",
                format_alternatives(&header, &available_screen_tokens(segment_path)?),
            )));
        }
    };
    let window = segment_window_in(locale, day, segment)?;
    Ok(ScreenBundle {
        video_path: video_path.as_ref().map(PathBuf::from),
        jsonl_rel: jsonl_path
            .as_deref()
            .map(|path| journal_relative(journal, path)),
        video_rel: video_path
            .as_deref()
            .map(|path| journal_relative(journal, path)),
        frame_records,
        frame_index,
        legacy_schema,
        header_only,
        status,
        missing_video_cause,
        window,
    })
}

pub(crate) fn frame_id(record: &Value) -> Option<i64> {
    record.get("frame_id").and_then(coerce_frame_id)
}

pub(crate) fn coerce_frame_id(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|number| number as i64)),
        Value::String(value) => value.parse::<i64>().ok(),
        Value::Bool(value) => Some(i64::from(*value)),
        _ => None,
    }
}

fn load_analysis_frames(
    path: &Path,
    keep_errors: bool,
    diagnostics: &mut dyn GrabDiagnostics,
) -> Vec<Value> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) => {
            diagnostics.read_error(path, &error);
            return Vec::new();
        }
    };
    let mut header = None;
    let mut frames = Vec::new();
    for (index, raw) in contents.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<Value>(line) {
            Ok(record) => {
                if has_key(&record, "error") {
                    if keep_errors && has_key(&record, "frame_id") {
                        frames.push(record);
                    }
                } else if !has_key(&record, "frame_id") && header.is_none() {
                    header = Some(record);
                } else {
                    frames.push(record);
                }
            }
            Err(error) => diagnostics.malformed_jsonl(path, index + 1, &error.to_string()),
        }
    }
    frames.sort_by_key(frame_id);
    header.into_iter().chain(frames).collect()
}

fn has_key(value: &Value, key: &str) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.contains_key(key))
}

fn journal_relative(journal: &Path, path: &Path) -> String {
    path.strip_prefix(journal.join("chronicle"))
        .or_else(|_| path.strip_prefix(journal))
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn format_alternatives(header: &str, values: &[String]) -> String {
    let mut result = format!("\n\n{header}");
    for value in values {
        result.push_str(&format!("\n  {value}"));
    }
    result
}

fn path_error(error: solstone_core_journal_io::PathError) -> GrabFailure {
    GrabFailure::runtime(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::tempdir;

    use super::{
        available_screen_tokens, available_streams, closest_days, load_analysis_frames,
        load_bundle, normalize_screen_token, screen_stem, truncate_segments,
    };
    use crate::RecordingDiagnostics;

    fn segment(root: &std::path::Path) -> std::path::PathBuf {
        let path = root.join("chronicle/20260809/work/120000_300");
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn screen_tokens_and_alternatives_match_reference_rules() {
        assert_eq!(normalize_screen_token("center_DP-3_screen"), "center_DP-3");
        assert_eq!(
            normalize_screen_token("center_DP-3_screen_screen"),
            "center_DP-3_screen"
        );
        assert_eq!(screen_stem("screen"), "screen");
        assert_eq!(screen_stem("center_DP-3"), "center_DP-3_screen");
        assert_eq!(
            closest_days(
                "20260812",
                &[
                    "20260801".into(),
                    "20260810".into(),
                    "20260811".into(),
                    "20260813".into(),
                    "20260814".into(),
                    "20260815".into()
                ]
            ),
            vec!["20260810", "20260811", "20260813", "20260814", "20260815"]
        );
        assert_eq!(
            closest_days("today", &["b".into(), "a".into()]),
            vec!["b", "a"]
        );
        let values: Vec<_> = (0..22).map(|value| format!("{value:02}")).collect();
        assert_eq!(truncate_segments(&values).len(), 21);
    }

    #[test]
    fn header_raw_wins_and_schema_statuses_are_classified() {
        let temp = tempdir().unwrap();
        let path = segment(temp.path());
        fs::write(path.join("screen.webm"), b"probe").unwrap();
        fs::write(path.join("other.mov"), b"header").unwrap();
        fs::write(
            path.join("screen.jsonl"),
            "{\"raw\": \"other.mov\"}\n{\"frame_id\": 7, \"timestamp\": 1}\n",
        )
        .unwrap();
        let mut diagnostics = RecordingDiagnostics::default();
        let bundle = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "screen",
            true,
            &mut diagnostics,
        )
        .unwrap();
        assert!(bundle.video_path.as_ref().unwrap().ends_with("other.mov"));
        assert_eq!(bundle.status_json(), "analyzed");
        fs::write(path.join("legacy_screen.jsonl"), "{\"old\": true}\n").unwrap();
        let legacy = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "legacy",
            true,
            &mut diagnostics,
        )
        .unwrap();
        assert!(legacy.legacy_schema);
        fs::write(
            path.join("empty_screen.jsonl"),
            "{\"raw\": \"missing.webm\"}\n",
        )
        .unwrap();
        let empty = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "empty",
            true,
            &mut diagnostics,
        )
        .unwrap();
        assert!(empty.header_only);
        fs::write(path.join("captured_screen.webm"), b"raw").unwrap();
        let captured = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "captured",
            true,
            &mut diagnostics,
        )
        .unwrap();
        assert_eq!(captured.status_json(), "captured but not analyzed");
        fs::write(
            path.join("purged_screen.jsonl"),
            "{\"raw\": \"purged_screen.webm\"}\n{\"frame_id\": 1}\n",
        )
        .unwrap();
        let purged = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "purged",
            true,
            &mut diagnostics,
        )
        .unwrap();
        assert_eq!(
            purged.status_json(),
            "analyzed; the original video is no longer in your journal",
            "with no deletion record, grab names no cause"
        );
        assert_eq!(
            purged.missing_video_reason_json(),
            Some("the original video is no longer in your journal")
        );
    }

    fn deletion_row(name: &str, class: &str) -> String {
        format!(
            "{}\n",
            json!({"tract":"retention","event":"original_deleted","ts":1_772_614_800_000_i64,"name":name,"class":class})
        )
    }

    fn purged_bundle_status(record: Option<&str>) -> (String, Option<&'static str>) {
        let temp = tempdir().unwrap();
        let path = segment(temp.path());
        fs::write(
            path.join("main_screen.jsonl"),
            "{\"raw\": \"main_screen.webm\"}\n{\"frame_id\": 1}\n",
        )
        .unwrap();
        if let Some(class) = record {
            fs::write(
                path.join("events.jsonl"),
                deletion_row("main_screen.webm", class),
            )
            .unwrap();
        }
        let mut diagnostics = RecordingDiagnostics::default();
        let bundle = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "main",
            true,
            &mut diagnostics,
        )
        .unwrap();
        (
            bundle.status_json().to_owned(),
            bundle.missing_video_reason_json(),
        )
    }

    #[test]
    fn a_missing_video_names_a_cause_only_from_a_deletion_record() {
        assert_eq!(
            purged_bundle_status(Some("policy_raw_release")).0,
            "analyzed; you deleted the original video after your retention settings marked it"
        );
        assert_eq!(
            purged_bundle_status(Some("offload_raw_release")).0,
            "analyzed; you deleted the original video after your backup copied it"
        );
        assert_eq!(
            purged_bundle_status(Some("owner_raw_release")).0,
            "analyzed; you deleted the original video"
        );
        // No record at all, a row for a different file, and a row whose class is
        // not a raw release all name nothing.
        assert_eq!(
            purged_bundle_status(None).0,
            "analyzed; the original video is no longer in your journal"
        );
        assert_eq!(
            purged_bundle_status(Some("owner_segment_removal")).0,
            "analyzed; the original video is no longer in your journal"
        );
    }

    #[test]
    fn a_record_for_another_file_never_names_this_one() {
        let temp = tempdir().unwrap();
        let path = segment(temp.path());
        fs::write(
            path.join("main_screen.jsonl"),
            "{\"raw\": \"main_screen.webm\"}\n{\"frame_id\": 1}\n",
        )
        .unwrap();
        fs::write(
            path.join("events.jsonl"),
            deletion_row("other_screen.webm", "policy_raw_release"),
        )
        .unwrap();
        let mut diagnostics = RecordingDiagnostics::default();
        let bundle = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "main",
            true,
            &mut diagnostics,
        )
        .unwrap();
        assert_eq!(
            bundle.status_json(),
            "analyzed; the original video is no longer in your journal"
        );
    }

    #[test]
    fn a_present_video_has_no_missing_reason() {
        let temp = tempdir().unwrap();
        let path = segment(temp.path());
        fs::write(
            path.join("main_screen.jsonl"),
            "{\"raw\": \"main_screen.webm\"}\n{\"frame_id\": 1}\n",
        )
        .unwrap();
        fs::write(path.join("main_screen.webm"), b"raw").unwrap();
        fs::write(
            path.join("events.jsonl"),
            deletion_row("main_screen.webm", "policy_raw_release"),
        )
        .unwrap();
        let mut diagnostics = RecordingDiagnostics::default();
        let bundle = load_bundle(
            solstone_core_cli_copy::ENGLISH,
            temp.path(),
            "20260809",
            "work",
            "120000_300",
            "main",
            true,
            &mut diagnostics,
        )
        .unwrap();
        assert_eq!(bundle.status_json(), "analyzed");
        assert_eq!(bundle.missing_video_reason_json(), None);
    }

    #[test]
    fn corrupt_lines_are_skipped_and_reported() {
        let temp = tempdir().unwrap();
        let file = temp.path().join("screen.jsonl");
        fs::write(
            &file,
            "{\"raw\": \"screen.webm\"}\nnot json\n{\"frame_id\": 2}\n",
        )
        .unwrap();
        let mut diagnostics = RecordingDiagnostics::default();
        let records = load_analysis_frames(&file, true, &mut diagnostics);
        assert_eq!(
            records,
            vec![json!({"raw":"screen.webm"}), json!({"frame_id":2})]
        );
        assert_eq!(diagnostics.malformed.len(), 1);
        assert_eq!(diagnostics.malformed[0].1, 2);
        let directory = temp.path().join("unreadable");
        fs::create_dir(&directory).unwrap();
        assert!(load_analysis_frames(&directory, true, &mut diagnostics).is_empty());
        assert_eq!(diagnostics.read_errors.len(), 1);
    }

    #[test]
    fn screen_inventory_and_stream_alternatives_are_read_only() {
        let temp = tempdir().unwrap();
        let path = segment(temp.path());
        fs::write(path.join("center_DP-3_screen.jsonl"), "").unwrap();
        fs::write(path.join("screen.MP4"), "").unwrap();
        assert_eq!(
            available_screen_tokens(&path).unwrap(),
            vec!["center_DP-3", "screen"]
        );
        fs::create_dir_all(temp.path().join("chronicle/20260809/empty")).unwrap();
        fs::create_dir_all(temp.path().join("chronicle/20260809/health")).unwrap();
        assert_eq!(
            available_streams(&temp.path().join("chronicle/20260809")).unwrap(),
            vec!["empty", "work"]
        );
    }

    #[test]
    fn frame_id_coercion_matches_python_int_for_common_json_values() {
        assert_eq!(super::coerce_frame_id(&json!(7.0)), Some(7));
        assert_eq!(super::coerce_frame_id(&json!("7")), Some(7));
        assert_eq!(super::coerce_frame_id(&json!("7.0")), None);
        assert_eq!(super::coerce_frame_id(&json!(true)), Some(1));
    }
}
