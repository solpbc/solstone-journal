// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::Value;
use solstone_core_format::audio_archive::{
    AUDIO_ARCHIVE_PLACEMENT_FILENAME, AudioArchivePlacement,
};
use solstone_core_format::segment::segment_start_and_end_seconds;
use solstone_core_journal_io::{SegmentIdentityError, SegmentLayout, StreamLocation};
use solstone_core_processing_record::{
    LeadingOutputEvidence, MediaKind, TerminalProofOutcome, analysis_row_key,
    evaluate_terminal_proof, inspect_leading_output, is_transcribe_output,
    is_transcribe_output_with_sound_beside, jsonl_has_row_with_key, media_kind,
    output_under_another_name, outputs_naming_in, read_processing_record_header,
    should_reenter_analysis_output_with, sound_beside, vocab,
};

use crate::data_state::{analysis_is_running_if_present, derive_modality_state_with_markers};
use crate::{
    DataState, DataStateMap, HealthError, SegmentInput, SegmentSource, derive_modality_state,
};

const PDF_EXTENSIONS: &[&str] = &["pdf"];

pub type TimeRange = (String, String);
pub type ScanResult = Result<(Vec<TimeRange>, Vec<TimeRange>, Vec<DaySegment>), HealthError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnclaimedImageState {
    pub state: DataState,
    pub raw_paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationSegmentRow {
    pub key: String,
    pub stream: String,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationOnlySegment {
    pub key: String,
    pub stream: String,
    pub stream_layout: SegmentLayout,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserDayScan {
    pub segments: Vec<DaySegment>,
    pub location_only: Vec<LocationOnlySegment>,
    pub holds_location: BTreeSet<(String, String)>,
}

/// Segment directory that could not be listed during a partial-tolerant day scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableSegmentDir {
    pub key: String,
    pub stream: String,
    pub stream_layout: SegmentLayout,
    pub path: PathBuf,
    pub message: String,
}

/// Segment directory successfully listed during a partial-tolerant day scan,
/// recorded before empty-modality filtering so callers can verify deletion and
/// privacy state across every enumerated directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumeratedSegmentDir {
    pub key: String,
    pub stream: String,
    pub stream_layout: SegmentLayout,
    pub path: PathBuf,
}

/// Result of [`scan_day_with_location_partial`]: the normal day scan plus any
/// localized segment-directory read failures and every listed segment directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartialBrowserDayScan {
    pub scan: BrowserDayScan,
    pub unreadable: Vec<UnreadableSegmentDir>,
    pub readable_enumerated: Vec<EnumeratedSegmentDir>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaySegment {
    pub key: String,
    pub stream: String,
    /// On-disk layout; `stream` alone cannot tell Direct from a Named stream.
    pub stream_layout: SegmentLayout,
    pub start: String,
    pub end: String,
    pub types: Vec<String>,
    pub data_state: DataStateMap,
    pub modality_input_mtime_ms: BTreeMap<String, Option<i64>>,
}

impl From<DaySegment> for SegmentInput {
    fn from(segment: DaySegment) -> Self {
        Self {
            key: segment.key,
            stream: segment.stream,
            data_state: segment.data_state,
        }
    }
}

fn segment_start_and_end(
    times: solstone_core_format::segment::SegmentTimes,
    end_seconds: u64,
) -> (u64, String, String) {
    let start_seconds =
        u64::from(times.hour) * 3_600 + u64::from(times.minute) * 60 + u64::from(times.second);
    let start = format_time(start_seconds);
    // This shares Python's end-of-day clamp with chronological consumers;
    // rendering remains the same `HH:MM` display format. A positive segment
    // that collapses into its start minute needs a visible end for range attachment.
    let natural_end = format_time(end_seconds);
    let end = if end_seconds > start_seconds && natural_end == start {
        let next_minute = start_seconds - (start_seconds % 60) + 60;
        format_time(next_minute.min(86_399))
    } else {
        natural_end
    };
    (start_seconds, start, end)
}

fn timeline_types(data_state: &DataStateMap) -> Vec<String> {
    if data_state.0.contains_key("home") {
        return vec!["markdown".into()];
    }
    [
        "transaction",
        "glow",
        "audio",
        "screen",
        "image",
        "markdown",
        "browser",
        "desktop_activity",
        "folder_activity",
    ]
    .into_iter()
    .filter(|modality| data_state.0.contains_key(*modality))
    .map(str::to_owned)
    .collect()
}

pub fn holds_location_file(dir: &Path) -> bool {
    dir.join("location.jsonl").is_file()
}

pub fn is_location_only(
    dir: &Path,
    stream_parent_name: &str,
    now: Timestamp,
) -> Result<bool, HealthError> {
    if !holds_location_file(dir) {
        return Ok(false);
    }
    let (data_state, _) = detect_data_state(dir, stream_parent_name, now)?;
    Ok(timeline_types(&data_state).is_empty())
}

pub fn list_location_only_segments<S: SegmentSource>(
    source: &S,
    journal: &Path,
    day: &str,
    now: Timestamp,
) -> Result<Vec<LocationSegmentRow>, HealthError> {
    let day_path = solstone_core_journal_io::day_path(journal, day, false)?;
    if !day_path.is_dir() {
        return Ok(Vec::new());
    }
    let _day_date = solstone_core_time::parse_day(day)
        .ok_or_else(|| HealthError::InvalidDay(day.to_owned()))?;
    let mut rows = Vec::new();

    for segment in source.segments(journal, day)? {
        let Some(raw_name) = segment.name().to_str() else {
            return Err(HealthError::UnrepresentableSegment {
                path: segment.path().to_path_buf(),
            });
        };
        // Stricter than a recording's name has to be: these rows are placed on the
        // day by the time and length in the name, so one that isn't a time of day
        // has no place here.
        let Some((times, end_seconds)) = segment_start_and_end_seconds(raw_name) else {
            continue;
        };
        let (_start_seconds, start, end) = segment_start_and_end(times, end_seconds);
        let parent_name = segment
            .path()
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default();

        if !is_location_only(segment.path(), parent_name, now)? {
            continue;
        }

        let Ok(identity) = segment.record_identity() else {
            continue;
        };

        rows.push(LocationSegmentRow {
            key: raw_name.to_owned(),
            stream: identity.stream.to_owned(),
            start,
            end,
        });
    }

    rows.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then(left.stream.cmp(&right.stream))
            .then(left.key.cmp(&right.key))
    });
    Ok(rows)
}

/// Journal-bound memoization cache for [`solstone_core_segment::is_photos_stream`].
///
/// Binding the cache to its journal root makes cross-journal reuse
/// unrepresentable while avoiding repeated reads of `streams/<stream>.json`
/// across segments in a day or backlog scan.
#[derive(Debug, Clone)]
pub struct PhotosStreamCache {
    journal: PathBuf,
    entries: HashMap<String, bool>,
}

impl PhotosStreamCache {
    pub fn new(journal: impl Into<PathBuf>) -> Self {
        Self {
            journal: journal.into(),
            entries: HashMap::new(),
        }
    }

    pub fn journal(&self) -> &Path {
        &self.journal
    }

    pub fn is_photos_stream(&mut self, stream: &str) -> bool {
        if let Some(&cached) = self.entries.get(stream) {
            return cached;
        }
        let is_photos = solstone_core_segment::is_photos_stream(&self.journal, stream);
        self.entries.insert(stream.to_owned(), is_photos);
        is_photos
    }
}

pub fn scan_day<S: SegmentSource>(
    source: &S,
    journal: &Path,
    day: &str,
    now: Timestamp,
) -> ScanResult {
    let day_path = solstone_core_journal_io::day_path(journal, day, false)?;
    if !day_path.is_dir() {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }
    let _day_date = solstone_core_time::parse_day(day)
        .ok_or_else(|| HealthError::InvalidDay(day.to_owned()))?;
    let mut audio_slots = BTreeSet::new();
    let mut screen_slots = BTreeSet::new();
    let mut segments = Vec::new();
    let mut photos_cache = PhotosStreamCache::new(journal);

    for segment in source.segments(journal, day)? {
        let Some(raw_name) = segment.name().to_str() else {
            return Err(HealthError::UnrepresentableSegment {
                path: segment.path().to_path_buf(),
            });
        };
        let Some((times, end_seconds)) = segment_start_and_end_seconds(raw_name) else {
            continue;
        };
        let (start_seconds, start, end) = segment_start_and_end(times, end_seconds);
        // The card check uses the path parent, which differs from Direct layout
        // (`_default` has no directory). Do not substitute a stream spelling here.
        let parent_name = segment
            .path()
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let (data_state, modality_input_mtime_ms) = detect_data_state_inner(
            segment.path(),
            parent_name,
            now,
            true,
            Some(&mut photos_cache),
        )?;
        let types = timeline_types(&data_state);
        if types.is_empty() {
            continue;
        }
        let slot = (start_seconds / 900) * 900;
        if types.iter().any(|kind| kind == "audio") {
            audio_slots.insert(slot);
        }
        if types
            .iter()
            .any(|kind| kind == "screen" || kind == "folder_activity")
        {
            screen_slots.insert(slot);
        }
        segments.push(DaySegment {
            // The raw directory basename controls parse eligibility and is the
            // value the Python day scan reports, rather than Segment.key().
            key: raw_name.to_owned(),
            stream: match segment.record_identity() {
                Ok(identity) => identity.stream.to_owned(),
                Err(SegmentIdentityError::NotUtf8 { path }) => {
                    return Err(HealthError::UnrepresentableSegment { path });
                }
                Err(SegmentIdentityError::AmbiguousNamedDefault { path }) => {
                    return Err(HealthError::AmbiguousNamedDefault { path });
                }
                Err(error) => return Err(HealthError::Identity(error)),
            },
            stream_layout: match segment.stream() {
                StreamLocation::Direct => SegmentLayout::Direct,
                StreamLocation::Named(_) => SegmentLayout::Named,
            },
            start,
            end,
            types,
            data_state,
            modality_input_mtime_ms,
        });
    }

    segments.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then(left.stream.cmp(&right.stream))
            .then(left.key.cmp(&right.key))
    });
    Ok((
        slots_to_ranges(audio_slots.into_iter().collect()),
        slots_to_ranges(screen_slots.into_iter().collect()),
        segments,
    ))
}

/// Backlog-focused day scan returning `SegmentInput` rows in the exact
/// `(start, stream, key)` order of [`scan_day`], while skipping discarded
/// per-modality input mtimes and audio/screen timeline range accumulation.
pub fn scan_day_for_backlog<S: SegmentSource>(
    source: &S,
    day: &str,
    now: Timestamp,
    photos_cache: &mut PhotosStreamCache,
) -> Result<Vec<SegmentInput>, HealthError> {
    let day_path = solstone_core_journal_io::day_path(photos_cache.journal(), day, false)?;
    if !day_path.is_dir() {
        return Ok(Vec::new());
    }
    let _day_date = solstone_core_time::parse_day(day)
        .ok_or_else(|| HealthError::InvalidDay(day.to_owned()))?;
    let raw_segments = source.segments(photos_cache.journal(), day)?;
    let mut keyed = Vec::new();

    for segment in raw_segments {
        let Some(raw_name) = segment.name().to_str() else {
            return Err(HealthError::UnrepresentableSegment {
                path: segment.path().to_path_buf(),
            });
        };
        let Some((times, end_seconds)) = segment_start_and_end_seconds(raw_name) else {
            continue;
        };
        let (_start_seconds, start, _end) = segment_start_and_end(times, end_seconds);
        let parent_name = segment
            .path()
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let (data_state, _) =
            detect_data_state_inner(segment.path(), parent_name, now, false, Some(photos_cache))?;
        if timeline_types(&data_state).is_empty() {
            continue;
        }
        let stream = match segment.record_identity() {
            Ok(identity) => identity.stream.to_owned(),
            Err(SegmentIdentityError::NotUtf8 { path }) => {
                return Err(HealthError::UnrepresentableSegment { path });
            }
            Err(SegmentIdentityError::AmbiguousNamedDefault { path }) => {
                return Err(HealthError::AmbiguousNamedDefault { path });
            }
            Err(error) => return Err(HealthError::Identity(error)),
        };
        keyed.push((
            start,
            SegmentInput {
                key: raw_name.to_owned(),
                stream,
                data_state,
            },
        ));
    }

    keyed.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then(left.1.stream.cmp(&right.1.stream))
            .then(left.1.key.cmp(&right.1.key))
    });
    Ok(keyed.into_iter().map(|(_, input)| input).collect())
}

/// Single-pass day scan returning both visible transcript segments and
/// location-only segments, along with the set of `(stream, key)` identities
/// holding a `location.jsonl` file.
pub fn scan_day_with_location<S: SegmentSource>(
    source: &S,
    journal: &Path,
    day: &str,
    now: Timestamp,
) -> Result<BrowserDayScan, HealthError> {
    scan_day_with_location_inner(source, journal, day, now, false).map(|partial| partial.scan)
}

/// Narrow variant of [`scan_day_with_location`] for the Memories day browser.
///
/// Day and stream enumeration, segment identity validation, and every non-directory
/// failure remain strict. Only a [`HealthError::Directory`] matching a specific
/// enumerated segment directory is recorded in `unreadable` so the caller can
/// decide whether independently verified visible siblings may still be shown.
pub fn scan_day_with_location_partial<S: SegmentSource>(
    source: &S,
    journal: &Path,
    day: &str,
    now: Timestamp,
) -> Result<PartialBrowserDayScan, HealthError> {
    scan_day_with_location_inner(source, journal, day, now, true)
}

fn resolve_segment_stream(
    segment: &solstone_core_journal_io::Segment,
) -> Result<String, HealthError> {
    match segment.record_identity() {
        Ok(identity) => Ok(identity.stream.to_owned()),
        Err(SegmentIdentityError::NotUtf8 { path }) => {
            Err(HealthError::UnrepresentableSegment { path })
        }
        Err(SegmentIdentityError::AmbiguousNamedDefault { path }) => {
            Err(HealthError::AmbiguousNamedDefault { path })
        }
        Err(error) => Err(HealthError::Identity(error)),
    }
}

fn scan_day_with_location_inner<S: SegmentSource>(
    source: &S,
    journal: &Path,
    day: &str,
    now: Timestamp,
    allow_unreadable_segment_dirs: bool,
) -> Result<PartialBrowserDayScan, HealthError> {
    let day_path = solstone_core_journal_io::day_path(journal, day, false)?;
    if !day_path.is_dir() {
        return Ok(PartialBrowserDayScan {
            scan: BrowserDayScan {
                segments: Vec::new(),
                location_only: Vec::new(),
                holds_location: BTreeSet::new(),
            },
            unreadable: Vec::new(),
            readable_enumerated: Vec::new(),
        });
    }
    let _day_date = solstone_core_time::parse_day(day)
        .ok_or_else(|| HealthError::InvalidDay(day.to_owned()))?;
    let mut segments = Vec::new();
    let mut location_only = Vec::new();
    let mut holds_location = BTreeSet::new();
    let mut unreadable = Vec::new();
    let mut readable_enumerated = Vec::new();
    let mut photos_cache = PhotosStreamCache::new(journal);

    for segment in source.segments(journal, day)? {
        let Some(raw_name) = segment.name().to_str() else {
            return Err(HealthError::UnrepresentableSegment {
                path: segment.path().to_path_buf(),
            });
        };
        let Some((times, end_seconds)) = segment_start_and_end_seconds(raw_name) else {
            continue;
        };
        let (_start_seconds, start, end) = segment_start_and_end(times, end_seconds);
        let parent_name = segment
            .path()
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let stream_layout = match segment.stream() {
            StreamLocation::Direct => SegmentLayout::Direct,
            StreamLocation::Named(_) => SegmentLayout::Named,
        };
        let resolved_stream = if allow_unreadable_segment_dirs {
            Some(resolve_segment_stream(&segment)?)
        } else {
            None
        };
        let (data_state, modality_input_mtime_ms) = match detect_data_state_inner(
            segment.path(),
            parent_name,
            now,
            true,
            Some(&mut photos_cache),
        ) {
            Ok(result) => result,
            Err(HealthError::Directory { path, message })
                if allow_unreadable_segment_dirs && path == segment.path() =>
            {
                let stream = resolved_stream.expect("stream resolved in partial mode");
                unreadable.push(UnreadableSegmentDir {
                    key: raw_name.to_owned(),
                    stream,
                    stream_layout,
                    path,
                    message,
                });
                continue;
            }
            Err(error) => return Err(error),
        };
        if let Some(ref stream) = resolved_stream {
            readable_enumerated.push(EnumeratedSegmentDir {
                key: raw_name.to_owned(),
                stream: stream.clone(),
                stream_layout,
                path: segment.path().to_path_buf(),
            });
        }
        let types = timeline_types(&data_state);
        let has_location = holds_location_file(segment.path());
        if types.is_empty() && !has_location {
            continue;
        }
        let stream = match resolved_stream {
            Some(stream) => stream,
            None => resolve_segment_stream(&segment)?,
        };
        if has_location {
            holds_location.insert((stream.clone(), raw_name.to_owned()));
        }
        if types.is_empty() {
            location_only.push(LocationOnlySegment {
                key: raw_name.to_owned(),
                stream,
                stream_layout,
                start,
                end,
            });
        } else {
            segments.push(DaySegment {
                key: raw_name.to_owned(),
                stream,
                stream_layout,
                start,
                end,
                types,
                data_state,
                modality_input_mtime_ms,
            });
        }
    }

    segments.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then(left.stream.cmp(&right.stream))
            .then(left.key.cmp(&right.key))
    });
    location_only.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then(left.stream.cmp(&right.stream))
            .then(left.key.cmp(&right.key))
    });
    unreadable.sort_by(|left, right| {
        left.stream
            .cmp(&right.stream)
            .then(left.key.cmp(&right.key))
    });
    Ok(PartialBrowserDayScan {
        scan: BrowserDayScan {
            segments,
            location_only,
            holds_location,
        },
        unreadable,
        readable_enumerated,
    })
}

fn infer_journal_root(segment_path: &Path) -> Option<&Path> {
    let mut current = segment_path.parent();
    while let Some(dir) = current {
        if dir.file_name().and_then(|name| name.to_str()) == Some("chronicle") {
            return dir.parent();
        }
        current = dir.parent();
    }
    None
}

/// `pending`, unless the recording can only wait for its language.
fn pending_or_waiting_for_language(segment_path: &Path, state: DataState, raw: &Path) -> DataState {
    if state == DataState::Pending
        && infer_journal_root(segment_path).is_some_and(|journal| {
            solstone_core_system::speech_routing::recording_waits_for_a_change(journal, raw)
        })
    {
        DataState::WaitingForLanguage
    } else {
        state
    }
}

fn journal_relative_slash(journal: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(journal).ok()?;
    let mut parts = Vec::new();
    for component in rel.components() {
        let std::path::Component::Normal(part) = component else {
            return None;
        };
        parts.push(part.to_str()?);
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

pub(crate) fn detect_data_state(
    segment_path: &Path,
    stream_parent_name: &str,
    now: Timestamp,
) -> Result<(DataStateMap, BTreeMap<String, Option<i64>>), HealthError> {
    detect_data_state_in(
        infer_journal_root(segment_path),
        segment_path,
        stream_parent_name,
        now,
    )
}

fn gtext_has_nonempty_text(output: &Path) -> bool {
    let Ok(contents) = fs::read_to_string(output) else {
        return false;
    };
    contents
        .lines()
        .skip(1)
        .filter_map(|row| serde_json::from_str::<Value>(row).ok())
        .any(|row| {
            row.get("text")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.trim().is_empty())
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputStat {
    Missing,
    Regular,
    NonRegular,
    Error,
}

fn classify_output_stat(meta: std::io::Result<fs::Metadata>) -> OutputStat {
    match meta {
        Ok(meta) if meta.file_type().is_file() => OutputStat::Regular,
        Ok(_) => OutputStat::NonRegular,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => OutputStat::Missing,
        Err(_) => OutputStat::Error,
    }
}

fn resolve_glow_item_with_regular_raw(
    segment_path: &Path,
    output: &Path,
    output_stat: OutputStat,
    handler: &str,
    raw_len: u64,
    now: Timestamp,
) -> DataState {
    match output_stat {
        OutputStat::NonRegular => return DataState::FailedFinal,
        OutputStat::Error => return DataState::Failed,
        OutputStat::Missing | OutputStat::Regular => {}
    }
    let output_is_regular = output_stat == OutputStat::Regular;
    let record = if output_is_regular {
        read_processing_record_header(output)
    } else {
        None
    };
    if handler == vocab::HANDLER_DEPICT
        && record.as_ref().is_some_and(|r| {
            r["state"] == vocab::STATE_EMPTY
                && !solstone_core_segment::glow::skip_matches(output, r)
        })
    {
        return DataState::FailedFinal;
    }
    if evaluate_terminal_proof(record.as_ref(), handler, raw_len) == TerminalProofOutcome::Held {
        if record
            .as_ref()
            .and_then(|r| r.get("state"))
            .and_then(Value::as_str)
            == Some(vocab::STATE_EMPTY)
        {
            return DataState::Empty;
        }
        return if gtext_has_nonempty_text(output) {
            DataState::Analyzed
        } else {
            DataState::FailedFinal
        };
    }
    let matching_failed = record.as_ref().filter(|row| {
        row.get("schema").and_then(Value::as_str) == Some(vocab::SCHEMA)
            && row.get("handler").and_then(Value::as_str) == Some(handler)
            && row.get("state").and_then(Value::as_str) == Some(vocab::STATE_FAILED)
            && row.get("input_size").and_then(Value::as_u64) == Some(raw_len)
    });
    derive_modality_state(
        segment_path,
        "glow",
        false,
        output_is_regular,
        true,
        matching_failed,
        now,
    )
}

/// Processing state for one Glow media input inside `segment_path`.
///
/// Inspects both raw input and `.gtext` output without following symlinks.
/// When the raw input is absent (`NotFound`, e.g. after retention expiry) or
/// non-regular (e.g. a symlink), any missing, malformed, or failed reading
/// resolves to terminal `DataState::FailedFinal` because Sense has no source
/// file left to run. Transient metadata read errors on a present raw input or
/// its `.gtext` output resolve to retryable `DataState::Failed`.
pub fn glow_item_data_state(
    segment_path: &Path,
    item: &solstone_core_segment::glow::Media,
    now: Timestamp,
) -> DataState {
    let state = glow_item_own_state(segment_path, item, now);
    if item.kind == "voice" {
        pending_or_waiting_for_language(segment_path, state, &segment_path.join(&item.file))
    } else {
        state
    }
}

fn glow_item_own_state(
    segment_path: &Path,
    item: &solstone_core_segment::glow::Media,
    now: Timestamp,
) -> DataState {
    let raw = segment_path.join(&item.file);
    if item.recording && raw.exists() && solstone_core_segment::glow::input(&raw).is_none() {
        return DataState::FailedFinal;
    }
    let output = solstone_core_segment::glow::output(&raw);
    let handler = if item.kind == "voice" {
        vocab::HANDLER_TRANSCRIBE
    } else {
        vocab::HANDLER_DEPICT
    };
    let output_stat = classify_output_stat(fs::symlink_metadata(&output));
    if solstone_core_segment::glow::runs::is_run_output(&output) {
        use solstone_core_segment::glow::{load, runs};
        let Some(manifest) = load(segment_path) else {
            return DataState::FailedFinal;
        };
        let Some(run) = manifest
            .voice_runs()
            .into_iter()
            .find(|r| r[0].file == item.file)
        else {
            return DataState::FailedFinal;
        };
        let proof = matches!(output_stat, OutputStat::Regular)
            .then(|| read_processing_record_header(&output))
            .flatten();
        let sizes = proof
            .as_ref()
            .and_then(|p| p[runs::RUN]["sizes"].as_array());
        let complete = proof
            .as_ref()
            .is_some_and(|p| runs::matches_run(segment_path, &run, p));
        let empty = proof.as_ref().is_some_and(|p| p["state"] == "empty");
        if proof
            .as_ref()
            .is_some_and(|p| p["state"] == "analyzed" || p["state"] == "empty")
            && runs::accepted(segment_path, &run).is_none()
        {
            return DataState::FailedFinal;
        }
        let mut missing = false;
        for (i, m) in run.iter().enumerate() {
            let part = segment_path.join(&m.file);
            match fs::symlink_metadata(&part) {
                Ok(meta) if meta.is_file() => {
                    if complete
                        && sizes.and_then(|s| s.get(i)).and_then(Value::as_u64) != Some(meta.len())
                    {
                        return DataState::FailedFinal;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => missing = true,
                Err(_) => return DataState::Failed,
                _ => return DataState::FailedFinal,
            }
            if empty && runs::has_words(&part.with_extension("gtext")) {
                return DataState::FailedFinal;
            }
        }
        if (!complete && runs::voice_run(&raw).is_none())
            || (missing
                && !proof
                    .as_ref()
                    .is_some_and(|p| p["state"] == "analyzed" || p["state"] == "empty"))
            || (!complete
                && proof
                    .as_ref()
                    .is_some_and(|p| p["state"] == "analyzed" || p["state"] == "empty"))
        {
            return DataState::FailedFinal;
        }
    }
    match fs::symlink_metadata(&raw) {
        Ok(metadata) if metadata.file_type().is_file() => resolve_glow_item_with_regular_raw(
            segment_path,
            &output,
            output_stat,
            handler,
            metadata.len(),
            now,
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if output_stat != OutputStat::Regular {
                return DataState::FailedFinal;
            }
            let header = solstone_core_processing_record::read_jsonl_header(&output);
            let record = header.as_ref().and_then(|h| h.get("_solstone_processing"));
            let valid_state = record.as_ref().and_then(|row| {
                (row.get("schema").and_then(Value::as_str) == Some(vocab::SCHEMA)
                    && row.get("handler").and_then(Value::as_str) == Some(handler))
                .then(|| row.get("state").and_then(Value::as_str))
                .flatten()
            });
            match valid_state {
                Some(vocab::STATE_ANALYZED) if gtext_has_nonempty_text(&output) => {
                    DataState::Analyzed
                }
                Some(vocab::STATE_EMPTY)
                    if handler == vocab::HANDLER_DEPICT
                        && !header
                            .as_ref()
                            .is_some_and(|h| item.expired_skip_matches(h)) =>
                {
                    DataState::FailedFinal
                }
                Some(vocab::STATE_EMPTY) => DataState::Empty,
                _ => DataState::FailedFinal,
            }
        }
        Ok(_) => DataState::FailedFinal,
        Err(_) => DataState::Failed,
    }
}

/// Worst-first order for folding per-item Glow media states.
const GLOW_ITEM_PRECEDENCE: [DataState; 7] = [
    DataState::Failed,
    DataState::Analyzing,
    DataState::Pending,
    DataState::WaitingForLanguage,
    DataState::FailedFinal,
    DataState::Analyzed,
    DataState::Empty,
];

/// Fold already-derived per-item Glow media states into one segment-level
/// `DataState` order-independently using the standard precedence
/// (`Failed > Analyzing > Pending > WaitingForLanguage > FailedFinal > Analyzed > Empty`).
///
/// Typing-only Glows (`glow.media.is_empty()` or empty `item_states`) and
/// Glows with typed text alongside all-empty media settle as
/// `DataState::Analyzed`.
pub fn fold_glow_item_states(
    glow: &solstone_core_segment::glow::Glow,
    item_states: &[DataState],
) -> DataState {
    if glow.media.is_empty() || item_states.is_empty() {
        return DataState::Analyzed;
    }
    for candidate in GLOW_ITEM_PRECEDENCE {
        if item_states.contains(&candidate) {
            if candidate == DataState::Empty && glow.has_written_content() {
                return DataState::Analyzed;
            }
            return candidate;
        }
    }
    DataState::Analyzed
}

/// Segment-level processing state for a Glow, shared by day scanning and
/// segment detail reads.
pub fn glow_data_state(
    segment_path: &Path,
    glow: &solstone_core_segment::glow::Glow,
    now: Timestamp,
) -> DataState {
    if glow.media.is_empty() {
        return DataState::Analyzed;
    }
    let states: Vec<DataState> = glow
        .analysis()
        .media
        .iter()
        .map(|item| glow_item_data_state(segment_path, item, now))
        .collect();
    fold_glow_item_states(glow, &states)
}

/// Processing state of a Glow's voice items alone, folded with the same
/// precedence as [`glow_data_state`]. `None` when the Glow has no voice item.
///
/// Unlike the segment-level fold, typed text and tapped notes never lift a
/// silent recording: a voice item that found no speech stays `Empty`.
pub fn glow_voice_data_state(
    segment_path: &Path,
    glow: &solstone_core_segment::glow::Glow,
    now: Timestamp,
) -> Option<DataState> {
    let states: Vec<DataState> = glow
        .analysis()
        .media
        .iter()
        .filter(|item| item.kind == "voice")
        .map(|item| glow_item_data_state(segment_path, item, now))
        .collect();
    GLOW_ITEM_PRECEDENCE
        .into_iter()
        .find(|candidate| states.contains(candidate))
}

struct DirEntryInfo {
    name: OsString,
    is_regular: bool,
    is_non_symlink_file: bool,
    needs_exists_fallback: bool,
}

struct SegmentDirListing {
    files: Vec<PathBuf>,
    entries: Vec<DirEntryInfo>,
    has_non_ascii_entry: bool,
    has_analyzing_audio: bool,
    has_failed_audio: bool,
    has_analyzing_screen: bool,
    has_failed_screen: bool,
    has_glow_json: bool,
    has_deterministic_or_tombstone: bool,
    has_talents_dir: bool,
    has_audio_archive_placement: bool,
    has_photo_observation: bool,
    has_library_photo_result: bool,
    has_library_photo_input: bool,
    has_any_library_photo_entry: bool,
    library_photo_private: std::cell::Cell<Option<bool>>,
}

impl SegmentDirListing {
    fn read(segment_path: &Path) -> Result<Self, HealthError> {
        let dir_entries = fs::read_dir(segment_path).map_err(|error| HealthError::Directory {
            path: segment_path.to_path_buf(),
            message: error.to_string(),
        })?;
        let mut files = Vec::new();
        let mut entries = Vec::new();
        let mut has_non_ascii_entry = false;
        let mut has_analyzing_audio = false;
        let mut has_failed_audio = false;
        let mut has_analyzing_screen = false;
        let mut has_failed_screen = false;
        let mut has_glow_json = false;
        let mut has_deterministic_or_tombstone = false;
        let mut has_talents_dir = false;
        let mut has_audio_archive_placement = false;
        let mut has_photo_observation = false;
        let mut has_library_photo_result = false;
        let mut has_library_photo_input = false;
        let mut has_any_library_photo_entry = false;

        for entry in dir_entries {
            let entry = entry.map_err(|error| HealthError::Directory {
                path: segment_path.to_path_buf(),
                message: error.to_string(),
            })?;
            let name = entry.file_name();
            let file_type = entry.file_type();
            if name.to_str().is_none_or(|s| !s.is_ascii()) {
                has_non_ascii_entry = true;
            }
            if name == OsStr::new("glow.json") {
                has_glow_json = true;
            }
            if !has_deterministic_or_tombstone
                && solstone_core_segment::could_be_deterministic_entry(&name)
            {
                has_deterministic_or_tombstone = true;
            }
            if name == OsStr::new("talents") && file_type.as_ref().is_ok_and(fs::FileType::is_dir) {
                has_talents_dir = true;
            }
            if !has_any_library_photo_entry
                && solstone_core_segment::photo_observation::could_be_library_photo_entry(&name)
            {
                has_any_library_photo_entry = true;
            }
            let (is_non_symlink_file, is_regular, needs_exists_fallback) = match &file_type {
                Ok(ft) if ft.is_file() => (true, true, false),
                Ok(ft) if ft.is_symlink() => (false, entry.path().is_file(), true),
                Ok(_) => (false, false, false),
                Err(_) => {
                    let path = entry.path();
                    let is_non_sym = fs::symlink_metadata(&path)
                        .is_ok_and(|metadata| metadata.file_type().is_file());
                    let is_reg = is_non_sym || path.is_file();
                    (is_non_sym, is_reg, true)
                }
            };
            if is_regular {
                if let Some(name_str) = name.to_str() {
                    if name_str.eq_ignore_ascii_case(".analyzing_audio") {
                        has_analyzing_audio = true;
                    } else if name_str.eq_ignore_ascii_case(".analyze_failed_audio") {
                        has_failed_audio = true;
                    } else if name_str.eq_ignore_ascii_case(".analyzing_screen") {
                        has_analyzing_screen = true;
                    } else if name_str.eq_ignore_ascii_case(".analyze_failed_screen") {
                        has_failed_screen = true;
                    }
                }
                if name == OsStr::new(AUDIO_ARCHIVE_PLACEMENT_FILENAME) {
                    has_audio_archive_placement = true;
                } else if name
                    == OsStr::new(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME)
                {
                    has_photo_observation = true;
                } else if name == OsStr::new(solstone_core_format::content::LIBRARY_PHOTO_RESULT) {
                    has_library_photo_result = true;
                } else if name == OsStr::new(solstone_core_format::content::LIBRARY_PHOTO_INPUT) {
                    has_library_photo_input = true;
                }
                files.push(entry.path());
            }
            entries.push(DirEntryInfo {
                name,
                is_regular,
                is_non_symlink_file,
                needs_exists_fallback,
            });
        }

        let is_photos_dir = segment_path.parent().and_then(Path::file_name)
            == Some(OsStr::new(solstone_core_segment::PHOTOS_SOURCE));
        let library_photo_private = if is_photos_dir {
            let is_private = has_any_library_photo_entry
                && solstone_core_segment::photo_observation::library_photo_is_private(segment_path);
            if is_private {
                files.retain(|path| {
                    solstone_core_processing_record::media::independent_recording(path)
                });
            }
            Some(is_private)
        } else {
            None
        };
        files.sort();

        Ok(Self {
            files,
            entries,
            has_non_ascii_entry,
            has_analyzing_audio,
            has_failed_audio,
            has_analyzing_screen,
            has_failed_screen,
            has_glow_json,
            has_deterministic_or_tombstone,
            has_talents_dir,
            has_audio_archive_placement,
            has_photo_observation,
            has_library_photo_result,
            has_library_photo_input,
            has_any_library_photo_entry,
            library_photo_private: std::cell::Cell::new(library_photo_private),
        })
    }

    fn marker_hints(&self, modality: &str) -> (Option<bool>, Option<bool>) {
        if self.has_non_ascii_entry {
            return (None, None);
        }
        match modality {
            "audio" => (Some(self.has_analyzing_audio), Some(self.has_failed_audio)),
            "screen" => (
                Some(self.has_analyzing_screen),
                Some(self.has_failed_screen),
            ),
            _ => (None, None),
        }
    }

    fn is_non_symlink_file(&self, path: &Path) -> bool {
        let Some(target) = path.file_name() else {
            return false;
        };
        if let Some(entry) = self.entries.iter().find(|entry| entry.name == target) {
            return entry.is_non_symlink_file;
        }
        let Some(target_str) = target.to_str().filter(|s| s.is_ascii()) else {
            return fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file());
        };
        if self.has_non_ascii_entry
            || self.entries.iter().any(|entry| {
                entry
                    .name
                    .to_str()
                    .is_some_and(|name| name.eq_ignore_ascii_case(target_str))
            })
        {
            return fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file());
        }
        false
    }

    fn has_regular_file(&self, path: &Path) -> bool {
        let Some(target) = path.file_name() else {
            return false;
        };
        if let Some(entry) = self.entries.iter().find(|entry| entry.name == target) {
            return entry.is_regular;
        }
        let Some(target_str) = target.to_str().filter(|s| s.is_ascii()) else {
            return path.is_file();
        };
        if self.has_non_ascii_entry
            || self.entries.iter().any(|entry| {
                entry.is_regular
                    && entry
                        .name
                        .to_str()
                        .is_some_and(|name| name.eq_ignore_ascii_case(target_str))
            })
        {
            return path.is_file();
        }
        false
    }

    fn has_any_entry(&self, path: &Path) -> bool {
        let Some(target) = path.file_name() else {
            return false;
        };
        if let Some(entry) = self.entries.iter().find(|entry| entry.name == target) {
            return if entry.needs_exists_fallback {
                path.exists()
            } else {
                true
            };
        }
        let Some(target_str) = target.to_str().filter(|s| s.is_ascii()) else {
            return path.exists();
        };
        if self.has_non_ascii_entry
            || self.entries.iter().any(|entry| {
                entry
                    .name
                    .to_str()
                    .is_some_and(|name| name.eq_ignore_ascii_case(target_str))
            })
        {
            return path.exists();
        }
        false
    }

    fn has_sound_beside(&self, output: &Path) -> bool {
        let Some(stem) = output
            .file_stem()
            .and_then(OsStr::to_str)
            .filter(|s| s.is_ascii())
        else {
            return sound_beside(output);
        };
        if self.has_non_ascii_entry {
            return sound_beside(output);
        }
        let candidate_present = self.entries.iter().any(|entry| {
            if !entry.is_regular {
                return false;
            }
            let Some(name) = entry.name.to_str() else {
                return true;
            };
            let Some((entry_stem, ext)) = name.rsplit_once('.') else {
                return false;
            };
            entry_stem.eq_ignore_ascii_case(stem) && media_kind(ext) == Some(MediaKind::Audio)
        });
        if candidate_present {
            sound_beside(output)
        } else {
            false
        }
    }

    fn is_library_photo_private(&self, segment_path: &Path) -> bool {
        if let Some(cached) = self.library_photo_private.get() {
            return cached;
        }
        let is_private = self.has_any_library_photo_entry
            && solstone_core_segment::photo_observation::library_photo_is_private(segment_path);
        self.library_photo_private.set(Some(is_private));
        is_private
    }
}

#[derive(Default)]
struct EvidenceCache {
    evidence: HashMap<PathBuf, Option<LeadingOutputEvidence>>,
    transcribe_flags: HashMap<PathBuf, bool>,
    #[cfg(test)]
    inspect_counts: HashMap<PathBuf, usize>,
    #[cfg(test)]
    fast_transcribe_counts: HashMap<PathBuf, usize>,
}

impl EvidenceCache {
    fn inspect(
        &mut self,
        path: &Path,
        listing: Option<&SegmentDirListing>,
    ) -> Option<&LeadingOutputEvidence> {
        if !self.evidence.contains_key(path) {
            let loaded = if listing.is_some_and(|dir| !dir.has_any_entry(path)) {
                None
            } else {
                #[cfg(test)]
                {
                    *self.inspect_counts.entry(path.to_path_buf()).or_insert(0) += 1;
                }
                inspect_leading_output(path)
            };
            self.evidence.insert(path.to_path_buf(), loaded);
        }
        self.evidence.get(path).and_then(Option::as_ref)
    }

    fn is_audio_jsonl(&mut self, path: &Path, listing: Option<&SegmentDirListing>) -> bool {
        if file_name(path).is_some_and(solstone_core_format::content::speech_transcript_name) {
            return true;
        }
        if is_screen_jsonl(path) {
            return false;
        }
        if let Some(cached) = self.evidence.get(path) {
            return cached.as_ref().is_some_and(|ev| {
                ev.is_transcribe_output_with(|| match listing {
                    Some(dir) => dir.has_sound_beside(path),
                    None => sound_beside(path),
                })
            });
        }
        if let Some(&flag) = self.transcribe_flags.get(path) {
            return flag;
        }
        let flag = if listing.is_some_and(|dir| !dir.has_any_entry(path)) {
            false
        } else {
            #[cfg(test)]
            {
                *self
                    .fast_transcribe_counts
                    .entry(path.to_path_buf())
                    .or_insert(0) += 1;
            }
            is_transcribe_output_with_sound_beside(path, || match listing {
                Some(dir) => dir.has_sound_beside(path),
                None => sound_beside(path),
            })
        };
        self.transcribe_flags.insert(path.to_path_buf(), flag);
        flag
    }

    fn holds_words(
        &mut self,
        modality: &str,
        output: &Path,
        listing: Option<&SegmentDirListing>,
    ) -> bool {
        let Some(ev) = self.inspect(output, listing) else {
            return false;
        };
        if modality == "audio" {
            ev.has_audio_transcript_row || ev.has_granola_row
        } else {
            ev.has_screen_analysis_row
        }
    }

    fn holds_speech(&mut self, output: &Path, listing: Option<&SegmentDirListing>) -> bool {
        self.inspect(output, listing)
            .is_some_and(LeadingOutputEvidence::holds_speech)
    }

    fn first_nonblank_record(
        &mut self,
        paths: &[PathBuf],
        listing: Option<&SegmentDirListing>,
    ) -> Option<Value> {
        for path in paths {
            if let Some(record) = self
                .inspect(path, listing)
                .and_then(|ev| ev.first_nonblank_record.as_ref())
            {
                return Some(record.clone());
            }
        }
        None
    }
}

pub(crate) fn detect_data_state_in(
    journal: Option<&Path>,
    segment_path: &Path,
    stream_parent_name: &str,
    now: Timestamp,
) -> Result<(DataStateMap, BTreeMap<String, Option<i64>>), HealthError> {
    let mut cache = journal.map(PhotosStreamCache::new);
    detect_data_state_inner(segment_path, stream_parent_name, now, true, cache.as_mut())
}

fn detect_data_state_inner(
    segment_path: &Path,
    stream_parent_name: &str,
    now: Timestamp,
    need_mtimes: bool,
    photos_cache: Option<&mut PhotosStreamCache>,
) -> Result<(DataStateMap, BTreeMap<String, Option<i64>>), HealthError> {
    let mut evidence_cache = EvidenceCache::default();
    detect_data_state_with_cache(
        segment_path,
        stream_parent_name,
        now,
        need_mtimes,
        photos_cache,
        &mut evidence_cache,
    )
}

fn detect_data_state_with_cache(
    segment_path: &Path,
    stream_parent_name: &str,
    now: Timestamp,
    need_mtimes: bool,
    mut photos_cache: Option<&mut PhotosStreamCache>,
    evidence_cache: &mut EvidenceCache,
) -> Result<(DataStateMap, BTreeMap<String, Option<i64>>), HealthError> {
    let listing = SegmentDirListing::read(segment_path)?;
    if listing.has_glow_json
        && let Some(glow) = solstone_core_segment::glow::load(segment_path)
    {
        let state = glow_data_state(segment_path, &glow, now);
        return Ok((
            DataStateMap(BTreeMap::from([(
                "glow".to_owned(),
                state.as_str().to_owned(),
            )])),
            BTreeMap::new(),
        ));
    }
    if listing
        .files
        .iter()
        .any(|path| file_name(path) == Some("transaction_rows.jsonl"))
    {
        let state = if listing.has_regular_file(&segment_path.join("transaction_summary.md")) {
            DataState::Analyzed
        } else if segment_path.join("talents/transaction_failed").is_file() {
            DataState::Failed
        } else {
            DataState::Pending
        };
        return Ok((
            DataStateMap(BTreeMap::from([(
                "transaction".into(),
                state.as_str().into(),
            )])),
            BTreeMap::new(),
        ));
    }
    if listing.has_deterministic_or_tombstone
        && solstone_core_segment::is_deterministic_dir(segment_path)
    {
        return Ok((
            DataStateMap(BTreeMap::from([(
                if listing.has_regular_file(&segment_path.join("home_transcript.md")) {
                    "home"
                } else if solstone_core_segment::is_connections_dir(segment_path) {
                    "markdown"
                } else {
                    "transactions"
                }
                .to_owned(),
                DataState::Analyzed.as_str().to_owned(),
            )])),
            BTreeMap::new(),
        ));
    }
    if is_markdown_only_body_card_segment(stream_parent_name, &listing.files) {
        return Ok((
            DataStateMap(BTreeMap::from([(
                "markdown".to_owned(),
                DataState::Analyzed.as_str().to_owned(),
            )])),
            BTreeMap::new(),
        ));
    }
    if listing.has_talents_dir && solstone_core_segment::is_activity_only_folder_dir(segment_path) {
        return Ok((
            DataStateMap(BTreeMap::from([(
                "folder_activity".to_owned(),
                DataState::Analyzed.as_str().to_owned(),
            )])),
            BTreeMap::new(),
        ));
    }

    let audio_raw_paths: Vec<&PathBuf> = listing
        .files
        .iter()
        .filter(|path| media_kind_for(path) == Some(MediaKind::Audio))
        .collect();
    let mut audio_jsonl_cache: Option<Vec<PathBuf>> = None;
    let audio = if listing.has_audio_archive_placement {
        let placement_path = segment_path.join(AUDIO_ARCHIVE_PLACEMENT_FILENAME);
        let journal = photos_cache.as_ref().map(|cache| cache.journal());
        fs::read(&placement_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<AudioArchivePlacement>(&bytes).ok())
            .map_or(DataState::Pending, |placement| {
                archive_audio_state(journal, segment_path, &placement, now)
            })
    } else {
        match originals_state_inner(
            segment_path,
            "audio",
            &listing.files,
            now,
            Some(&listing),
            evidence_cache,
        ) {
            Some(judged) => judged.state,
            None => {
                let audio_jsonl = audio_jsonl_cache.get_or_insert_with(|| {
                    listing
                        .files
                        .iter()
                        .filter(|path| evidence_cache.is_audio_jsonl(path, Some(&listing)))
                        .cloned()
                        .collect()
                });
                let markdown = markdown_transcript_files(&listing.files);
                let record = evidence_cache.first_nonblank_record(audio_jsonl, Some(&listing));
                let (has_analyzing, has_failed) = listing.marker_hints("audio");
                let has_words = audio_jsonl
                    .iter()
                    .any(|path| evidence_cache.holds_words("audio", path, Some(&listing)))
                    || markdown.iter().any(|path| has_nonempty_text(path));
                let state = derive_modality_state_with_markers(
                    segment_path,
                    "audio",
                    has_words,
                    !audio_jsonl.is_empty(),
                    !audio_raw_paths.is_empty(),
                    record.as_ref(),
                    now,
                    has_analyzing,
                    has_failed,
                );
                // A recordless, unfinished sidecar without an original has nothing
                // for Sense to transcribe. Keep content, outcomes and analysis markers.
                if state == DataState::Pending && audio_raw_paths.is_empty() && record.is_none() {
                    DataState::Absent
                } else {
                    state
                }
            }
        }
    };

    let screen_jsonl = listing
        .files
        .iter()
        .filter(|path| is_screen_jsonl(path))
        .cloned()
        .collect::<Vec<_>>();
    let screen_raw_paths: Vec<&PathBuf> = listing
        .files
        .iter()
        .filter(|path| media_kind_for(path) == Some(MediaKind::Video) || is_screenshot(path))
        .collect();
    let screen = match originals_state_inner(
        segment_path,
        "screen",
        &listing.files,
        now,
        Some(&listing),
        evidence_cache,
    ) {
        Some(judged) => judged.state,
        // Retained sidecars and terminal text have no raw input for Sense to repair.
        None => {
            let record = evidence_cache.first_nonblank_record(&screen_jsonl, Some(&listing));
            let has_words = screen_jsonl
                .iter()
                .any(|path| evidence_cache.holds_words("screen", path, Some(&listing)));
            let (has_analyzing, has_failed) = listing.marker_hints("screen");
            derive_modality_state_with_markers(
                segment_path,
                "screen",
                has_words,
                !screen_jsonl.is_empty(),
                !screen_raw_paths.is_empty(),
                record.as_ref(),
                now,
                has_analyzing,
                has_failed,
            )
        }
    };

    let image_state = unclaimed_image_state_from_files(
        segment_path,
        stream_parent_name,
        &listing.files,
        listing.has_photo_observation,
        now,
        Some(&listing),
        evidence_cache,
    );
    // Include processing-only Photos in work discovery without exposing their
    // pixels through unclaimed_image_state, also used by transcript readers.
    let is_photos_source_kept = stream_parent_name == solstone_core_segment::PHOTOS_SOURCE
        && (listing.has_library_photo_result || listing.has_photo_observation)
        && !listing.is_library_photo_private(segment_path)
        && (listing.has_library_photo_result
            || solstone_core_segment::photo_observation::read_photo_observation(segment_path)
                .is_some());
    let is_bound_kept_photo = !is_photos_source_kept
        && (listing.has_library_photo_result || listing.has_photo_observation)
        && photos_cache
            .as_mut()
            .is_some_and(|cache| cache.is_photos_stream(stream_parent_name))
        && !listing.is_library_photo_private(segment_path)
        && (listing.has_library_photo_result
            || solstone_core_segment::photo_observation::read_photo_observation(segment_path)
                .is_some());
    let (image, image_raw_paths) = if is_photos_source_kept || is_bound_kept_photo {
        // A published still remains useful while optional work, such as a
        // failed local face check, is due for another attempt.
        (
            DataState::Analyzed,
            if need_mtimes {
                vec![segment_path.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME)]
            } else {
                Vec::new()
            },
        )
    } else if stream_parent_name == solstone_core_segment::PHOTOS_SOURCE
        && audio == DataState::Absent
        && screen == DataState::Absent
        && (listing.has_library_photo_input
            || listing.has_library_photo_result
            || listing.has_photo_observation)
        && solstone_core_segment::photo_observation::library_photo_is_pending(segment_path)
    {
        (
            DataState::Pending,
            if need_mtimes {
                vec![segment_path.join(solstone_core_format::content::LIBRARY_PHOTO_INPUT)]
            } else {
                Vec::new()
            },
        )
    } else {
        (image_state.state, image_state.raw_paths)
    };

    let browser_analyzed = listing
        .files
        .iter()
        .filter(|path| is_browser_jsonl(path))
        .any(|path| has_nonempty_text(path));
    let desktop_activity_analyzed = listing
        .files
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with("_desktop_activity.jsonl"))
        })
        .any(|path| has_nonempty_text(path));
    let mut states = BTreeMap::new();
    let mut modality_input_mtime_ms = BTreeMap::new();
    if audio != DataState::Absent {
        states.insert("audio".to_owned(), audio.as_str().to_owned());
        if need_mtimes {
            let mtime = if !audio_raw_paths.is_empty() {
                newest_input_mtime_ms(&audio_raw_paths)
            } else {
                let audio_jsonl = audio_jsonl_cache.get_or_insert_with(|| {
                    listing
                        .files
                        .iter()
                        .filter(|path| evidence_cache.is_audio_jsonl(path, Some(&listing)))
                        .cloned()
                        .collect()
                });
                if !audio_jsonl.is_empty() {
                    newest_input_mtime_ms(&audio_jsonl.iter().collect::<Vec<_>>())
                } else {
                    None
                }
            };
            modality_input_mtime_ms.insert("audio".to_owned(), mtime);
        }
    }
    if screen != DataState::Absent {
        states.insert("screen".to_owned(), screen.as_str().to_owned());
        if need_mtimes {
            let mtime = if !screen_raw_paths.is_empty() {
                newest_input_mtime_ms(&screen_raw_paths)
            } else if !screen_jsonl.is_empty() {
                newest_input_mtime_ms(&screen_jsonl.iter().collect::<Vec<_>>())
            } else {
                None
            };
            modality_input_mtime_ms.insert("screen".to_owned(), mtime);
        }
    }
    if image != DataState::Absent {
        states.insert("image".to_owned(), image.as_str().to_owned());
        if need_mtimes {
            modality_input_mtime_ms.insert(
                "image".to_owned(),
                newest_input_mtime_ms(&image_raw_paths.iter().collect::<Vec<_>>()),
            );
        }
    }
    if browser_analyzed {
        states.insert(
            "browser".to_owned(),
            DataState::Analyzed.as_str().to_owned(),
        );
    }
    if desktop_activity_analyzed {
        states.insert(
            "desktop_activity".to_owned(),
            DataState::Analyzed.as_str().to_owned(),
        );
    }
    if solstone_core_format::content::segment_items::thinking_waits_for_attachments(
        stream_parent_name,
    ) {
        let pending =
            solstone_core_format::content::segment_items::pending_raw_attachments(segment_path);
        if !pending.unread.is_empty() {
            states.insert(
                "attachments".to_owned(),
                DataState::Pending.as_str().to_owned(),
            );
            if need_mtimes {
                let unread_paths: Vec<PathBuf> =
                    pending.unread.into_iter().map(|item| item.path).collect();
                modality_input_mtime_ms.insert(
                    "attachments".to_owned(),
                    newest_input_mtime_ms(&unread_paths.iter().collect::<Vec<_>>()),
                );
            }
        }
    }
    Ok((DataStateMap(states), modality_input_mtime_ms))
}

/// What a segment's originals of one kind add up to.
#[derive(Debug, Clone, PartialEq)]
pub struct OriginalsState {
    pub state: DataState,
    /// The processing record of the file that decided `state`.
    pub record: Option<Value>,
}

/// Judge `"audio"` or `"screen"` original by original, each by the output Sense
/// writes for it, so a finished file can't hide one beside it that isn't.
///
/// `files` are the segment's own files. Finished text no original is named
/// after, like a note taken during the recording, doesn't count for one.
///
/// `None` leaves the answer to the caller's own rule: there is no original
/// here, a separate placement record says which there were, or the only outputs
/// are ones Sense would never open again and can't be called finished. Such an
/// output has no say beside others either, because work nobody will do must not
/// hold back the recording it is in.
pub fn originals_state(
    segment_path: &Path,
    modality: &str,
    files: &[PathBuf],
    now: Timestamp,
) -> Option<OriginalsState> {
    let mut cache = EvidenceCache::default();
    originals_state_inner(segment_path, modality, files, now, None, &mut cache)
}

fn originals_state_inner(
    segment_path: &Path,
    modality: &str,
    files: &[PathBuf],
    now: Timestamp,
    listing: Option<&SegmentDirListing>,
    cache: &mut EvidenceCache,
) -> Option<OriginalsState> {
    let audio = modality == "audio";
    let handler = if audio {
        vocab::HANDLER_TRANSCRIBE
    } else {
        vocab::HANDLER_DESCRIBE
    };
    let mut outputs = files
        .iter()
        .filter(|path| {
            (if audio {
                media_kind_for(path) == Some(MediaKind::Audio)
            } else {
                media_kind_for(path) == Some(MediaKind::Video) || is_screenshot(path)
            })
                // Sense passes over a hidden file.
                && file_name(path).is_some_and(|name| !name.starts_with('.'))
                && match listing {
                    Some(dir) => dir.is_non_symlink_file(path),
                    None => fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file()),
                }
        })
        .map(|raw| {
            let output = if audio {
                if let Some(dir) = listing {
                    let own = raw.with_extension("jsonl");
                    if dir.has_any_entry(&own) {
                        own
                    } else {
                        outputs_naming_in(raw, &dir.files, |candidate| {
                            cache.inspect(candidate, Some(dir)).cloned()
                        })
                        .into_iter()
                        .next()
                        .unwrap_or(own)
                    }
                } else {
                    output_under_another_name(raw).unwrap_or_else(|| raw.with_extension("jsonl"))
                }
            } else {
                raw.with_extension("jsonl")
            };
            (output, raw.clone())
        })
        .collect::<BTreeMap<_, _>>();
    if outputs.is_empty()
        || (audio
            && listing.map_or_else(
                || {
                    files
                        .iter()
                        .any(|path| file_name(path) == Some(AUDIO_ARCHIVE_PLACEMENT_FILENAME))
                },
                |dir| dir.has_audio_archive_placement,
            ))
    {
        return None;
    }
    if !audio {
        // A video that shares its name with a sound file or its transcript is
        // never described, so there's nothing to wait for.
        outputs.retain(|output, _| {
            let has_sound = match listing {
                Some(dir) => dir.has_sound_beside(output),
                None => sound_beside(output),
            };
            !(has_sound || cache.holds_speech(output, listing))
                || cache.holds_words("screen", output, listing)
        });
    }
    let (has_analyzing, has_failed) =
        listing.map_or((None, None), |dir| dir.marker_hints(modality));
    let judge_one = |output: &Path, raw: Option<&Path>, cache: &mut EvidenceCache| {
        let has_raw = raw.is_some();
        let has_output = match listing {
            Some(dir) => dir.has_regular_file(output),
            None => output.is_file(),
        };
        let ev = cache.inspect(output, listing).cloned();
        let record = if has_raw {
            ev.as_ref().and_then(|e| e.header_record.clone())
        } else {
            ev.as_ref().and_then(|e| e.first_nonblank_record.clone())
        };
        // Speech in a file transcribe can't have written isn't its transcript.
        let raw_words = ev.as_ref().is_some_and(|e| {
            if audio {
                e.has_audio_transcript_row || e.has_granola_row
            } else {
                e.has_screen_analysis_row
            }
        });
        let words = raw_words && (!audio || cache.is_audio_jsonl(output, listing));
        let state = derive_modality_state_with_markers(
            segment_path,
            modality,
            words,
            has_output,
            has_raw,
            record.as_ref(),
            now,
            has_analyzing,
            has_failed,
        );
        let state = match raw {
            Some(raw) if audio => pending_or_waiting_for_language(segment_path, state, raw),
            _ => state,
        };
        // A failure counts only while Sense would open it again, or for good.
        let counts = crate::SENSED_TERMINAL_STATES.contains(&state.as_str())
            || (has_raw
                && (!has_output
                    || should_reenter_analysis_output_with(
                        ev.as_ref(),
                        record.as_ref(),
                        output,
                        handler,
                    )));
        counts.then_some(OriginalsState { state, record })
    };
    let mut judged = outputs
        .iter()
        .filter_map(|(output, raw)| judge_one(output, Some(raw), cache))
        .collect::<Vec<_>>();
    // Orphans only produce SENSED_TERMINAL_STATES (FailedFinal, Analyzed, Empty;
    // never WaitingForLanguage since raw is None). When `outputs` already judged
    // any state at or above FailedFinal, first-match-wins precedence guarantees
    // an orphan cannot outrank it.
    let orphan_can_outrank = !judged.iter().any(|entry| {
        matches!(
            entry.state,
            DataState::Failed
                | DataState::Analyzing
                | DataState::Pending
                | DataState::WaitingForLanguage
                | DataState::FailedFinal
        )
    });
    if orphan_can_outrank {
        // Released originals keep their terminal evidence, including exhausted
        // failures, but an orphan cannot owe work that Sense has no source to run.
        let orphan_paths: Vec<&PathBuf> = files
            .iter()
            .filter(|path| {
                !outputs.contains_key(*path)
                    && if audio {
                        cache.is_audio_jsonl(path, listing)
                    } else {
                        is_screen_jsonl(path)
                    }
            })
            .collect();
        judged.extend(
            orphan_paths
                .into_iter()
                .filter_map(|output| judge_one(output, None, cache))
                .filter(|kept| crate::SENSED_TERMINAL_STATES.contains(&kept.state.as_str())),
        );
    }
    if outputs.is_empty() && judged.is_empty() {
        return Some(OriginalsState {
            state: DataState::Absent,
            record: None,
        });
    }
    // Unfinished work wins over terminal siblings. With every input terminal,
    // preserve exhausted failures for completion and health consumers.
    let mut decided = [
        DataState::Failed,
        DataState::Analyzing,
        DataState::Pending,
        DataState::WaitingForLanguage,
        DataState::FailedFinal,
        DataState::Analyzed,
        DataState::Empty,
    ]
    .into_iter()
    .find_map(|state| judged.iter().find(|file| file.state == state))?
    .clone();
    // A run that is going now outranks what the last one recorded.
    if matches!(
        decided.state,
        DataState::Failed | DataState::Pending | DataState::FailedFinal
    ) && analysis_is_running_if_present(segment_path, modality, now, has_analyzing)
    {
        decided.state = DataState::Analyzing;
    }
    Some(decided)
}

fn archive_audio_state(
    journal: Option<&Path>,
    directory: &Path,
    placement: &AudioArchivePlacement,
    now: Timestamp,
) -> DataState {
    let mut states = Vec::new();
    let mut recorded_deletions: Option<BTreeMap<String, solstone_core_retention::RawReleaseClass>> =
        None;
    let segment_rel = journal.and_then(|root| journal_relative_slash(root, directory));
    for part in &placement.parts {
        let raw = directory.join(&part.stored_name);
        let output = raw.with_extension("jsonl");
        let metadata = match fs::symlink_metadata(&raw) {
            Ok(metadata) if metadata.file_type().is_file() => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                // Separate processing state from original custody: a missing raw
                // file only reads as Purged when an intentional deletion is
                // recorded or the original is held in recoverable trash.
                if jsonl_has_row_with_key(&output, vocab::AUDIO_TRANSCRIPT_ROW_KEY) {
                    states.push(DataState::Analyzed);
                    continue;
                }
                let record = read_processing_record_header(&output);
                if record
                    .as_ref()
                    .and_then(|r| r.get("state"))
                    .and_then(Value::as_str)
                    == Some(vocab::STATE_EMPTY)
                {
                    states.push(DataState::Empty);
                    continue;
                }
                let deletions = recorded_deletions.get_or_insert_with(|| {
                    solstone_core_retention::recorded_original_deletions(directory)
                });
                let intentionally_deleted = deletions.contains_key(&part.stored_name)
                    || journal
                        .zip(segment_rel.as_deref())
                        .is_some_and(|(root, rel)| {
                            solstone_core_retention::original_trash::in_trash(
                                root,
                                rel,
                                &part.stored_name,
                            )
                        });
                states.push(if intentionally_deleted {
                    DataState::Purged
                } else {
                    DataState::Absent
                });
                continue;
            }
            _ => {
                states.push(DataState::Pending);
                continue;
            }
        };
        let record = read_processing_record_header(&output);
        let state =
            if evaluate_terminal_proof(record.as_ref(), vocab::HANDLER_TRANSCRIBE, metadata.len())
                == TerminalProofOutcome::Held
            {
                if record
                    .as_ref()
                    .and_then(|r| r.get("state"))
                    .and_then(Value::as_str)
                    == Some(vocab::STATE_EMPTY)
                {
                    DataState::Empty
                } else {
                    DataState::Analyzed
                }
            } else if record.is_none()
                && jsonl_has_row_with_key(&output, vocab::AUDIO_TRANSCRIPT_ROW_KEY)
            {
                DataState::Analyzed
            } else {
                derive_modality_state(
                    directory,
                    "audio",
                    false,
                    output.is_file(),
                    true,
                    record.as_ref().filter(|r| {
                        r.get("input_size").and_then(Value::as_u64) == Some(metadata.len())
                    }),
                    now,
                )
            };
        states.push(pending_or_waiting_for_language(directory, state, &raw));
    }
    // A first member's terminal header cannot hide an unsensed later member.
    for state in [
        DataState::Pending,
        DataState::Analyzing,
        DataState::Failed,
        DataState::WaitingForLanguage,
        DataState::FailedFinal,
        DataState::Analyzed,
        DataState::Empty,
        DataState::Purged,
    ] {
        if states.contains(&state) {
            return state;
        }
    }
    if states.is_empty() {
        DataState::Pending
    } else {
        DataState::Absent
    }
}

/// The streams that held body day-summary cards, retired but still in journals.
const RETIRED_BODY_CARD_STREAMS: [&str; 3] =
    ["import.apple_health", "import.oura", "import.strava"];

fn is_markdown_only_body_card_segment(stream_parent_name: &str, files: &[PathBuf]) -> bool {
    if !RETIRED_BODY_CARD_STREAMS.contains(&stream_parent_name)
        || !markdown_transcript_files(files)
            .iter()
            .any(|path| has_nonempty_text(path))
    {
        return false;
    }
    if files
        .iter()
        .any(|path| is_audio_jsonl(path) || is_screen_jsonl(path))
    {
        return false;
    }
    !files.iter().any(|path| is_body_content_file(path))
}

fn segment_files(segment_path: &Path) -> Result<Vec<PathBuf>, HealthError> {
    let entries = fs::read_dir(segment_path).map_err(|error| HealthError::Directory {
        path: segment_path.to_path_buf(),
        message: error.to_string(),
    })?;
    let private =
        solstone_core_segment::photo_observation::private_library_photo_segment(segment_path);
    let mut files = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| HealthError::Directory {
            path: segment_path.to_path_buf(),
            message: error.to_string(),
        })?
        .into_iter()
        .filter(|path| {
            path.is_file()
                && (!private || solstone_core_processing_record::media::independent_recording(path))
        })
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}

fn markdown_transcript_files(files: &[PathBuf]) -> Vec<PathBuf> {
    files
        .iter()
        .filter(|path| {
            file_name(path).is_some_and(solstone_core_format::content::markdown_transcript_name)
        })
        .cloned()
        .collect()
}

pub fn is_audio_jsonl(path: &Path) -> bool {
    file_name(path).is_some_and(solstone_core_format::content::speech_transcript_name)
        || (!is_screen_jsonl(path) && is_transcribe_output(path))
}

/// A screenshot is a screen, read as one frame, never a photo.
fn is_screenshot(path: &Path) -> bool {
    file_name(path).is_some_and(solstone_core_format::screenshots::is_screen_still_file_name)
}

fn is_screen_jsonl(path: &Path) -> bool {
    file_name(path).is_some_and(|name| name == "screen.jsonl" || name.ends_with("_screen.jsonl"))
}

fn is_browser_jsonl(path: &Path) -> bool {
    file_name(path).is_some_and(|name| name.starts_with("browser_") && name.ends_with(".jsonl"))
}

pub fn unclaimed_image_state(
    segment_path: &Path,
    stream_parent_name: &str,
    now: Timestamp,
) -> Result<UnclaimedImageState, HealthError> {
    if stream_parent_name.starts_with("import.")
        || stream_parent_name == "photos"
        || segment_path
            .join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME)
            .is_file()
    {
        return Ok(UnclaimedImageState {
            state: DataState::Absent,
            raw_paths: Vec::new(),
        });
    }
    let files = segment_files(segment_path)?;
    let mut cache = EvidenceCache::default();
    Ok(unclaimed_image_state_from_files(
        segment_path,
        stream_parent_name,
        &files,
        false,
        now,
        None,
        &mut cache,
    ))
}

fn unclaimed_image_state_from_files(
    segment_path: &Path,
    stream_parent_name: &str,
    files: &[PathBuf],
    has_photo_observation: bool,
    now: Timestamp,
    listing: Option<&SegmentDirListing>,
    cache: &mut EvidenceCache,
) -> UnclaimedImageState {
    if stream_parent_name.starts_with("import.")
        || stream_parent_name == "photos"
        || has_photo_observation
    {
        return UnclaimedImageState {
            state: DataState::Absent,
            raw_paths: Vec::new(),
        };
    }
    let raw_paths = files
        .iter()
        .filter(|path| {
            media_kind_for(path) == Some(MediaKind::Image)
                && !is_screenshot(path)
                && !claimed_by_non_depict_handler(path, listing, cache)
        })
        .cloned()
        .collect::<Vec<_>>();
    let state = aggregate_image_state(segment_path, &raw_paths, now, listing, cache);
    UnclaimedImageState { state, raw_paths }
}

fn aggregate_image_state(
    segment_path: &Path,
    image_raw_paths: &[PathBuf],
    now: Timestamp,
    listing: Option<&SegmentDirListing>,
    cache: &mut EvidenceCache,
) -> DataState {
    if image_raw_paths.is_empty() {
        return DataState::Absent;
    }
    let states = image_raw_paths
        .iter()
        .map(|raw| {
            let output = raw.with_extension("jsonl");
            let has_output = match listing {
                Some(dir) => dir.has_regular_file(&output),
                None => output.is_file(),
            };
            let ev = cache.inspect(&output, listing);
            let has_chunks = ev.is_some_and(|e| e.has_image_analysis_row);
            let record = ev.and_then(|e| e.first_nonblank_record.clone());
            derive_modality_state(
                segment_path,
                "image",
                has_chunks,
                has_output,
                true,
                record.as_ref(),
                now,
            )
        })
        .collect::<Vec<_>>();
    if states.contains(&DataState::Failed) {
        return DataState::Failed;
    }
    if states.contains(&DataState::Analyzing) {
        return DataState::Analyzing;
    }
    if states.contains(&DataState::Pending) {
        return DataState::Pending;
    }
    if states.contains(&DataState::FailedFinal) {
        return DataState::FailedFinal;
    }
    if states.iter().all(|state| *state == DataState::Empty) {
        return DataState::Empty;
    }
    if states.iter().all(|state| *state == DataState::Purged) {
        return DataState::Purged;
    }
    DataState::Analyzed
}

fn claimed_by_non_depict_handler(
    raw: &Path,
    listing: Option<&SegmentDirListing>,
    cache: &mut EvidenceCache,
) -> bool {
    let output = raw.with_extension("jsonl");
    let Some(ev) = cache.inspect(&output, listing) else {
        return false;
    };
    let Some(record) = ev.first_nonblank_record.as_ref() else {
        return false;
    };
    let Some(handler) = record.get("handler").and_then(Value::as_str) else {
        return false;
    };
    handler != vocab::HANDLER_DEPICT
        && analysis_row_key(handler).is_some()
        && ev.has_handler_row(handler)
}

fn has_nonempty_text(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.len() > 0)
}

/// The newest modification time, in epoch milliseconds, among a segment's input files.
///
/// Input is every regular file directly in the segment directory except what
/// thinking itself writes there (`events.jsonl`), the ingest manifest
/// (`ingest.json`), non-content photo and import bookkeeping sidecars, and
/// transient lock sidecars and dot-named temporaries.  The manifest and photo
/// bookkeeping files only record processing or metadata beside the content
/// files, which carry their own times, so duplicate uploads or deferred photo
/// maintenance rewrite them without changing segment input time.  Talent output
/// lives under `talents/` and is not read.  `None` when the segment holds no
/// input file.
pub fn newest_segment_input_ms(segment_path: &Path) -> Result<Option<i64>, HealthError> {
    let files = segment_files(segment_path)?;
    let inputs = files
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name != "events.jsonl"
                        && name != "transaction_summary.md"
                        && name != "ingest.json"
                        && name != solstone_core_format::content::LIBRARY_PHOTO_RESULT
                        && name != solstone_core_format::content::LIBRARY_PHOTO_INPUT
                        && name != solstone_core_format::content::LIBRARY_PHOTO_READ
                        && name != solstone_core_format::content::LIBRARY_PHOTO_RAW
                        && !solstone_core_segment::photo_observation::is_library_photo_original_filename(
                            name,
                        )
                        && name != solstone_core_format::content::PHOTO_OBSERVATION_FILENAME
                        && name != solstone_core_format::content::IMAGE_META_FILENAME
                        && name != solstone_core_format::content::IMPORT_KIND_FILENAME
                        && solstone_core_format::content::segment_items::parse_raw_attachment_name(
                            name,
                        )
                        .is_none()
                        && !name.ends_with(".lock")
                        && !name.starts_with('.')
                })
        })
        .collect::<Vec<_>>();
    let published_items =
        solstone_core_format::content::segment_items::list(segment_path).unwrap_or_default();
    let mut all_inputs = inputs;
    all_inputs.extend(published_items.iter());
    Ok(newest_input_mtime_ms(&all_inputs))
}

fn newest_input_mtime_ms(paths: &[&PathBuf]) -> Option<i64> {
    paths
        .iter()
        .filter_map(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
        .filter_map(|modified| Timestamp::try_from(modified).ok())
        .map(Timestamp::as_millisecond)
        .max()
}

fn is_body_content_file(path: &Path) -> bool {
    media_kind_for(path).is_some() || has_pdf_extension(path)
}

fn has_pdf_extension(path: &Path) -> bool {
    extension(path)
        .map(|value| value.to_ascii_lowercase())
        .is_some_and(|value| {
            PDF_EXTENSIONS.contains(&value.as_str())
                || solstone_core_doc_extract::is_supported_extension(&value)
        })
}

fn media_kind_for(path: &Path) -> Option<MediaKind> {
    media_kind(extension(path)?.to_ascii_lowercase().as_str())
}

fn extension(path: &Path) -> Option<&str> {
    path.extension().and_then(|extension| extension.to_str())
}

fn file_name(path: &Path) -> Option<&str> {
    path.file_name().and_then(|name| name.to_str())
}

/// Timeline audio ranges after an owner reader has identified the files in each segment.
pub fn ranges_for_segment_keys<'a>(keys: impl Iterator<Item = &'a str>) -> Vec<TimeRange> {
    let slots = keys
        .filter_map(segment_start_and_end_seconds)
        .map(|(times, end)| {
            let (seconds, _, _) = segment_start_and_end(times, end);
            seconds / 900 * 900
        })
        .collect::<BTreeSet<_>>();
    slots_to_ranges(slots.into_iter().collect())
}

fn slots_to_ranges(slots: Vec<u64>) -> Vec<TimeRange> {
    let Some((&first, rest)) = slots.split_first() else {
        return Vec::new();
    };
    let mut ranges = Vec::new();
    let mut start = first;
    let mut previous = first;
    for &current in rest {
        if current - previous == 900 {
            previous = current;
            continue;
        }
        ranges.push((format_time(start), format_time(previous + 900)));
        start = current;
        previous = current;
    }
    // A range that runs to midnight ends at `24:00`, never `00:00`: an end
    // before its start overlaps no segment, so readers would drop the range.
    ranges.push((format_time(start), format_time(previous + 900)));
    ranges
}

fn format_time(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 3_600, (seconds % 3_600) / 60)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::SystemTime;

    use tempfile::TempDir;

    use super::*;
    use crate::FilesystemSegmentSource;

    fn write_file(path: &Path, name: &str, contents: &str) {
        fs::write(path.join(name), contents).unwrap();
    }

    #[test]
    fn segment_input_is_what_thinking_reads_not_what_it_writes() {
        let segment = TempDir::new().unwrap();
        let at = |seconds: u64| std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
        let place = |name: &str, seconds: u64| {
            let path = segment.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "x").unwrap();
            fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(at(seconds))
                .unwrap();
        };
        assert_eq!(newest_segment_input_ms(segment.path()).unwrap(), None);
        place("audio.m4a", 100);
        place("audio.jsonl", 200);
        place("events.jsonl", 900);
        place("audio.jsonl.lock", 900);
        place(".describe-1-0.jsonl.tmp", 900);
        place("talents/sense.json", 900);
        place("ingest.json", 900);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(200_000)
        );
        place("screen.jsonl", 300);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(300_000)
        );
    }

    #[test]
    fn photo_bookkeeping_sidecars_do_not_advance_segment_input_time() {
        let segment = TempDir::new().unwrap();
        let at = |seconds: u64| std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
        let place = |name: &str, seconds: u64| {
            let path = segment.path().join(name);
            fs::write(&path, "x").unwrap();
            fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(at(seconds))
                .unwrap();
        };

        place("original.jpg", 100);
        place("image_transcript.md", 200);
        place(
            solstone_core_format::content::PHOTO_OBSERVATION_FILENAME,
            900,
        );
        place(solstone_core_format::content::LIBRARY_PHOTO_RESULT, 900);
        place(solstone_core_format::content::LIBRARY_PHOTO_INPUT, 900);
        place(solstone_core_format::content::LIBRARY_PHOTO_READ, 900);
        place(solstone_core_format::content::LIBRARY_PHOTO_RAW, 900);
        place(solstone_core_format::content::IMAGE_META_FILENAME, 900);
        place(solstone_core_format::content::IMPORT_KIND_FILENAME, 900);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(200_000)
        );

        // Positive bounds: actual content inputs (including images and genuine
        // content JSON files) still advance segment input time.
        place("original.jpg", 1_000);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(1_000_000)
        );
        place("image_transcript.md", 1_100);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(1_100_000)
        );
        place("workout.json", 1_200);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(1_200_000)
        );
    }

    #[test]
    fn a_duplicate_upload_rewriting_only_the_manifest_is_not_new_input() {
        let segment = TempDir::new().unwrap();
        let place = |name: &str, seconds: u64| {
            let path = segment.path().join(name);
            fs::write(&path, "x").unwrap();
            fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds))
                .unwrap();
        };
        place("audio.m4a", 100);
        place("ingest.json", 101);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(100_000)
        );
        // The same bytes arrive again: only the manifest is rewritten.
        place("ingest.json", 5_000);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(100_000)
        );
        // Different bytes arrive: the content file itself is newer.
        place("audio.m4a", 6_000);
        place("ingest.json", 6_001);
        assert_eq!(
            newest_segment_input_ms(segment.path()).unwrap(),
            Some(6_000_000)
        );
    }

    #[test]
    fn home_moments_are_readable_on_the_day_without_audio_or_screen_ranges() {
        let tmp = TempDir::new().unwrap();
        let day = "20261213";
        let dir = tmp
            .path()
            .join("chronicle")
            .join(day)
            .join(format!("import.home-assistant.{}", "a".repeat(64)))
            .join("231018_1");
        fs::create_dir_all(&dir).unwrap();
        write_file(&dir, "home_transcript.md", "23:10:18 Garden door");
        let (audio, screen, segments) =
            scan_day(&FilesystemSegmentSource, tmp.path(), day, Timestamp::now()).unwrap();
        assert!(audio.is_empty() && screen.is_empty());
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].types, ["markdown"]);
        assert!(segments[0].data_state.0.contains_key("home"));
    }
    #[test]
    fn health_card_streams_registry_scan_exemption() {
        let streams = RETIRED_BODY_CARD_STREAMS.to_vec();
        assert!(streams.contains(&"import.apple_health"));
        assert!(streams.contains(&"import.oura"));

        let day = "20990202";
        let now = Timestamp::now();

        for stream in &streams {
            let temporary = TempDir::new().unwrap();
            let root = temporary.path();
            let seg_dir = root
                .join("chronicle")
                .join(day)
                .join(stream)
                .join("090000_300");
            fs::create_dir_all(&seg_dir).unwrap();
            write_file(&seg_dir, "imported.md", "card\n");

            let (_, _, segments) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
            assert_eq!(segments.len(), 1, "stream {stream} should yield 1 segment");
            assert_eq!(
                segments[0].types,
                vec!["markdown".to_owned()],
                "stream {stream} should be markdown-only"
            );
            assert_eq!(segments[0].data_state.0.len(), 1);
            assert_eq!(
                segments[0].data_state.0.get("markdown").map(|s| s.as_str()),
                Some("analyzed")
            );
        }

        // import.notes with only nonempty imported.md has types == ["audio"]
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let notes_dir = root
            .join("chronicle")
            .join(day)
            .join("import.notes")
            .join("090000_300");
        fs::create_dir_all(&notes_dir).unwrap();
        write_file(&notes_dir, "imported.md", "notes\n");
        let (_, _, segments) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_eq!(segments[0].types, vec!["audio".to_owned()]);

        // card stream with imported.md plus attachment.PDF is not exempted (types == ["audio"])
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let pdf_dir = root
            .join("chronicle")
            .join(day)
            .join("import.apple_health")
            .join("090000_300");
        fs::create_dir_all(&pdf_dir).unwrap();
        write_file(&pdf_dir, "imported.md", "card\n");
        write_file(&pdf_dir, "attachment.PDF", "pdf-data\n");
        let (_, _, segments) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_eq!(segments[0].types, vec!["audio".to_owned()]);

        // card stream with imported.md plus audio.jsonl or screen.jsonl is not exempted
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let audio_dir = root
            .join("chronicle")
            .join(day)
            .join("import.oura")
            .join("090000_300");
        fs::create_dir_all(&audio_dir).unwrap();
        write_file(&audio_dir, "imported.md", "card\n");
        write_file(&audio_dir, "audio.jsonl", "{}\n{\"start\":0}\n");
        let (_, _, segments) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_ne!(segments[0].types, vec!["markdown".to_owned()]);

        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let screen_dir = root
            .join("chronicle")
            .join(day)
            .join("import.apple_health")
            .join("090000_300");
        fs::create_dir_all(&screen_dir).unwrap();
        write_file(&screen_dir, "imported.md", "card\n");
        write_file(&screen_dir, "screen.jsonl", "{\"start\":0}\n");
        let (_, _, segments) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_ne!(segments[0].types, vec!["markdown".to_owned()]);
    }

    const STILL_PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    struct RefusingWire;

    impl solstone_core_depict::WireClient for RefusingWire {
        fn execute(
            &self,
            _: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            Ok(solstone_core_generate::GenerateResponse::Refused(
                solstone_core_generate::RefusedResponse {
                    id: None,
                    reason: solstone_core_generate::RefusalReason::IncompleteText,
                    reason_code: Some(solstone_core_generate::ReasonCodeValue::Known(
                        solstone_core_generate::ReasonCode::new("incomplete_text_length")
                            .expect("known reason"),
                    )),
                    retryable: false,
                    blocking: false,
                    reset_at_ms: None,
                    provider: None,
                    detail: "wire detail".to_owned(),
                },
            ))
        }
    }

    struct SilentDetector;

    impl solstone_core_depict::Detector for SilentDetector {
        fn detect(&self, _: &[u8]) -> Result<Option<serde_json::Value>, String> {
            Ok(None)
        }
    }

    #[test]
    fn writer_failed_depict_record_is_failed_not_pending() {
        let temporary = TempDir::new().unwrap();
        let segment_dir = temporary
            .path()
            .join("chronicle")
            .join("20260101")
            .join("field")
            .join("120000_60");
        fs::create_dir_all(&segment_dir).unwrap();
        let image = segment_dir.join("photo.png");
        fs::write(&image, STILL_PNG).unwrap();
        assert!(
            solstone_core_depict::run_with_clients(&image, false, &RefusingWire, &SilentDetector)
                .is_err()
        );
        let now = Timestamp::UNIX_EPOCH;
        let (states, _) = detect_data_state(&segment_dir, "field", now).unwrap();
        assert_eq!(states.0.get("image").map(String::as_str), Some("failed"));
    }

    // Captured from a phone journal: a recording named `note-0.wav`, its
    // transcript `note-0.jsonl` and the segment's own `events.jsonl`.
    const NOTE_TRANSCRIPT: &str = concat!(
        r#"{"raw":"note-0.wav","backend":"parakeet-cpp","model":"tdt-0.6b-v3-q8_0","duration":11.05,"_solstone_processing":{"schema":"solstone.processing.v1","state":"analyzed","reason_code":"ok","handler":"transcribe","input_size":353678,"attempted_at":"2026-10-24T15:46:08Z"}}"#,
        "\n",
        r#"{"start":"14:00:00","text":"Maya checked the orchard irrigation pump this morning.","sentence_id":1}"#,
        "\n",
    );

    fn note_segment(transcript: &str) -> (TempDir, std::path::PathBuf) {
        let temporary = TempDir::new().unwrap();
        let segment_dir = temporary
            .path()
            .join("chronicle")
            .join("20261023")
            .join("device_audio")
            .join("140000_12");
        fs::create_dir_all(&segment_dir).unwrap();
        fs::write(segment_dir.join("note-0.wav"), vec![0_u8; 353_678]).unwrap();
        fs::write(segment_dir.join("note-0.jsonl"), transcript).unwrap();
        fs::write(
            segment_dir.join("events.jsonl"),
            "{\"record_type\":\"device_ingest\",\"outcome\":\"accepted\"}\n",
        )
        .unwrap();
        (temporary, segment_dir)
    }

    #[test]
    fn a_transcript_named_after_any_recording_completes_its_speech() {
        let now = Timestamp::UNIX_EPOCH;
        let (_temporary, segment_dir) = note_segment(NOTE_TRANSCRIPT);
        let (states, _) = detect_data_state(&segment_dir, "device_audio", now).unwrap();
        assert_eq!(states.0.get("audio").map(String::as_str), Some("analyzed"));

        // A JSONL that transcribe did not write never stands in for the speech.
        let (_temporary, segment_dir) =
            note_segment("{\"start\":\"14:00:00\",\"text\":\"not a transcript\"}\n");
        let (states, _) = detect_data_state(&segment_dir, "device_audio", now).unwrap();
        assert_eq!(states.0.get("audio").map(String::as_str), Some("pending"));
    }

    #[test]
    fn a_transcript_from_before_the_processing_record_completes_its_speech() {
        // An early desktop recording: `capture.m4a`, transcribed before the
        // processing record into `capture.jsonl`, beside a screen video that
        // never finished writing.
        let now = Timestamp::UNIX_EPOCH;
        let temporary = tempfile::tempdir().unwrap();
        let segment_dir = temporary.path().join("093732_305");
        fs::create_dir_all(&segment_dir).unwrap();
        fs::write(segment_dir.join("capture.m4a"), vec![0_u8; 64]).unwrap();
        fs::write(
            segment_dir.join("capture.jsonl"),
            concat!(
                r#"{"raw":"capture.m4a","model":"medium.en","device":"cuda","compute_type":"float32","topics":"pump","setting":"workplace"}"#,
                "\n",
                r#"{"start":"09:37:32","text":"Maya checked the orchard irrigation pump."}"#,
                "\n",
            ),
        )
        .unwrap();
        fs::write(segment_dir.join("center_1_screen.mov"), vec![0_u8; 64]).unwrap();
        fs::write(
            segment_dir.join("center_1_screen.jsonl"),
            "{\"_solstone_processing\":{\"schema\":\"solstone.processing.v1\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\",\"handler\":\"describe\",\"attempts\":1}}\n",
        )
        .unwrap();
        let (states, _) = detect_data_state(&segment_dir, "20260113", now).unwrap();
        assert_eq!(states.0.get("audio").map(String::as_str), Some("analyzed"));
        assert_eq!(
            states.0.get("screen").map(String::as_str),
            Some("failed_final")
        );
        assert!(crate::segment_fully_sensed(&states));
    }

    fn device_ingest_event_line(stream: &str, day: &str, segment: &str) -> String {
        serde_json::json!({
            "record_type": "device_ingest",
            "record_version": 1,
            "outcome": "accepted",
            "protocol_version": 3,
            "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "source": "",
            "stream": stream,
            "day": day,
            "segment": segment,
            "files": [],
            "meta": {},
        })
        .to_string()
            + "\n"
    }

    #[test]
    fn producer_shaped_day_scan_day_equality_with_and_without_location() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20260101";
        let now = Timestamp::now();

        let loc_dir = root
            .join("chronicle")
            .join(day)
            .join("field")
            .join("120000_60");
        fs::create_dir_all(&loc_dir).unwrap();
        write_file(&loc_dir, "location.jsonl", "{\"lat\":0.0}\n");
        write_file(&loc_dir, "stream.json", "{\"stream\":\"field\"}\n");
        write_file(
            &loc_dir,
            "events.jsonl",
            &device_ingest_event_line("field", day, "120000_60"),
        );

        let mix_dir = root
            .join("chronicle")
            .join(day)
            .join("field")
            .join("120500_60");
        fs::create_dir_all(&mix_dir).unwrap();
        write_file(
            &mix_dir,
            "audio.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n{\"row_type\":\"audio_transcript\"}\n",
        );
        write_file(&mix_dir, "location.jsonl", "{\"lat\":0.0}\n");
        write_file(&mix_dir, "stream.json", "{\"stream\":\"field\"}\n");
        write_file(
            &mix_dir,
            "events.jsonl",
            &device_ingest_event_line("field", day, "120500_60"),
        );

        let with_location = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();

        fs::remove_file(loc_dir.join("location.jsonl")).unwrap();
        fs::remove_file(mix_dir.join("location.jsonl")).unwrap();

        let without_location = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_eq!(with_location, without_location);
    }

    #[test]
    fn location_only_partition_against_scan_day() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20260101";
        let now = Timestamp::now();
        let stream = "phone";

        // 1. location.jsonl alone -> location-only
        let d1 = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("090000_60");
        fs::create_dir_all(&d1).unwrap();
        write_file(&d1, "location.jsonl", "{\"lat\":0.0}\n");

        // 2. beside audio.jsonl -> scan_day
        let d2 = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("090100_60");
        fs::create_dir_all(&d2).unwrap();
        write_file(&d2, "location.jsonl", "{\"lat\":0.0}\n");
        write_file(&d2, "audio.jsonl", "{\"row_type\":\"audio_transcript\"}\n");

        // 3. beside fresh .analyzing_audio -> scan_day
        let d3 = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("090200_60");
        fs::create_dir_all(&d3).unwrap();
        write_file(&d3, "location.jsonl", "{\"lat\":0.0}\n");
        let marker = d3.join(".analyzing_audio");
        write_file(&d3, ".analyzing_audio", "{}\n");
        filetime::set_file_mtime(
            &marker,
            filetime::FileTime::from_system_time(SystemTime::try_from(now).unwrap()),
        )
        .unwrap();

        // 4. beside .analyze_failed_audio -> scan_day
        let d4 = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("090300_60");
        fs::create_dir_all(&d4).unwrap();
        write_file(&d4, "location.jsonl", "{\"lat\":0.0}\n");
        write_file(&d4, ".analyze_failed_audio", "{}\n");

        // 5. beside raw audio.m4a -> scan_day
        let d5 = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("090400_60");
        fs::create_dir_all(&d5).unwrap();
        write_file(&d5, "location.jsonl", "{\"lat\":0.0}\n");
        write_file(&d5, "audio.m4a", "fake-audio");

        // 6. beside nonempty *_transcript.md on a normal stream -> scan_day
        let d6 = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("090500_60");
        fs::create_dir_all(&d6).unwrap();
        write_file(&d6, "location.jsonl", "{\"lat\":0.0}\n");
        write_file(&d6, "mic_transcript.md", "transcript contents");

        // 7. beside *_transcript.jsonl on a normal stream -> scan_day
        let d7 = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("090600_60");
        fs::create_dir_all(&d7).unwrap();
        write_file(&d7, "location.jsonl", "{\"lat\":0.0}\n");
        write_file(&d7, "mic_transcript.jsonl", "{}\n");

        let (_, _, timeline) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        let location_only =
            list_location_only_segments(&FilesystemSegmentSource, root, day, now).unwrap();

        let timeline_keys: BTreeSet<String> = timeline.into_iter().map(|seg| seg.key).collect();
        let location_keys: BTreeSet<String> =
            location_only.into_iter().map(|row| row.key).collect();

        let all_keys = [
            "090000_60",
            "090100_60",
            "090200_60",
            "090300_60",
            "090400_60",
            "090500_60",
            "090600_60",
        ];

        for key in all_keys {
            let in_timeline = timeline_keys.contains(key);
            let in_location = location_keys.contains(key);
            assert!(
                in_timeline ^ in_location,
                "key {key} must be in exactly one set: timeline={in_timeline}, location={in_location}"
            );
        }
        assert!(location_keys.contains("090000_60"));
    }

    #[test]
    fn ambiguous_named_default_dropped_from_location_list_and_sibling_returns() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20260101";
        let now = Timestamp::now();

        let default_named = root
            .join("chronicle")
            .join(day)
            .join("_default")
            .join("120000_60");
        fs::create_dir_all(&default_named).unwrap();
        write_file(&default_named, "location.jsonl", "{\"lat\":0.0}\n");

        let phone_named = root
            .join("chronicle")
            .join(day)
            .join("phone")
            .join("120000_60");
        fs::create_dir_all(&phone_named).unwrap();
        write_file(&phone_named, "location.jsonl", "{\"lat\":0.0}\n");

        let location_only =
            list_location_only_segments(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_eq!(location_only.len(), 1);
        assert_eq!(location_only[0].stream, "phone");
        assert_eq!(location_only[0].key, "120000_60");

        // scan_day skips both because neither has timeline modality, returning Ok(empty)
        assert!(scan_day(&FilesystemSegmentSource, root, day, now).is_ok());
    }

    #[test]
    fn direct_layout_location_only_listed_with_default_stream() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20260101";
        let now = Timestamp::now();

        let direct = root.join("chronicle").join(day).join("120000_60");
        fs::create_dir_all(&direct).unwrap();
        write_file(&direct, "location.jsonl", "{\"lat\":0.0}\n");

        let location_only =
            list_location_only_segments(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_eq!(location_only.len(), 1);
        assert_eq!(
            location_only[0].stream,
            solstone_core_journal_io::DEFAULT_STREAM
        );
        assert_eq!(location_only[0].key, "120000_60");
    }

    #[test]
    fn unparseable_directory_skipped_and_missing_day_is_empty() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20260101";
        let now = Timestamp::now();

        let invalid = root
            .join("chronicle")
            .join(day)
            .join("phone")
            .join("invalid_segment_name");
        fs::create_dir_all(&invalid).unwrap();
        write_file(&invalid, "location.jsonl", "{\"lat\":0.0}\n");

        let rows = list_location_only_segments(&FilesystemSegmentSource, root, day, now).unwrap();
        assert!(rows.is_empty());

        let missing =
            list_location_only_segments(&FilesystemSegmentSource, root, "20260102", now).unwrap();
        assert!(missing.is_empty());
    }

    #[test]
    fn placement_audio_analyzed_contract() {
        let temporary = TempDir::new().unwrap();
        let segment_dir = temporary
            .path()
            .join("chronicle/20260811/import.archive/120000_300");
        fs::create_dir_all(&segment_dir).unwrap();
        let now = Timestamp::now();

        // 1. Two raws and a two-part placement, one "start" jsonl -> audio not analyzed
        let raw1 = segment_dir.join("p0000_0123456789abcdef.opus");
        let raw2 = segment_dir.join("p0001_0123456789abcdef.opus");
        fs::write(&raw1, b"raw1").unwrap();
        fs::write(&raw2, b"raw2").unwrap();

        let placement_json = serde_json::json!({
            "version": 1,
            "parts": [
                {
                    "stored_name": "p0000_0123456789abcdef.opus",
                    "original_occurrence": "rec1",
                    "origin_ms": 0,
                    "offset_ms": 0,
                    "length_ms": 1000
                },
                {
                    "stored_name": "p0001_0123456789abcdef.opus",
                    "original_occurrence": "rec2",
                    "origin_ms": 0,
                    "offset_ms": 1000,
                    "length_ms": 1000
                }
            ]
        });
        fs::write(
            segment_dir.join("placement.json"),
            placement_json.to_string(),
        )
        .unwrap();

        let jsonl1 = segment_dir.join("p0000_0123456789abcdef.jsonl");
        fs::write(&jsonl1, "{\"start\":\"12:00:00\",\"text\":\"hello\"}\n").unwrap();

        let (states, _) = detect_data_state(&segment_dir, "import.archive", now).unwrap();
        assert_ne!(states.0.get("audio").map(String::as_str), Some("analyzed"));

        // 2. Both parts terminal (both have "start" jsonl) -> analyzed
        let jsonl2 = segment_dir.join("p0001_0123456789abcdef.jsonl");
        fs::write(&jsonl2, "{\"start\":\"12:00:01\",\"text\":\"world\"}\n").unwrap();

        let (states, _) = detect_data_state(&segment_dir, "import.archive", now).unwrap();
        assert_eq!(states.0.get("audio").map(String::as_str), Some("analyzed"));

        // 3. A missing raw plus the other part's "start" jsonl -> analyzed
        fs::remove_file(&raw2).unwrap();
        fs::remove_file(&jsonl2).unwrap();

        let (states, _) = detect_data_state(&segment_dir, "import.archive", now).unwrap();
        assert_eq!(states.0.get("audio").map(String::as_str), Some("analyzed"));

        // 4. A directory with no placement and one audio.jsonl that has "start" -> analyzed
        let no_placement_dir = temporary.path().join("chronicle/20260811/notes/120000_60");
        fs::create_dir_all(&no_placement_dir).unwrap();
        fs::write(no_placement_dir.join("audio.wav"), b"audio").unwrap();
        fs::write(
            no_placement_dir.join("audio.jsonl"),
            "{\"start\":\"12:00:00\",\"text\":\"hello\"}\n",
        )
        .unwrap();

        let (states, _) = detect_data_state(&no_placement_dir, "notes", now).unwrap();
        assert_eq!(states.0.get("audio").map(String::as_str), Some("analyzed"));
    }
    #[cfg(feature = "full-tests")]
    #[test]
    fn an_empty_first_archive_member_does_not_hide_an_unsensed_later_one() {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path();
        let mut parts = Vec::new();
        for (index, hash) in ["0123456789abcdef", "fedcba9876543210"]
            .into_iter()
            .enumerate()
        {
            let name = format!("p0000_{hash}.ogg");
            fs::write(directory.join(&name), b"audio").unwrap();
            parts.push(
                solstone_core_format::audio_archive::AudioArchivePlacementPart {
                    stored_name: name,
                    original_occurrence: format!("occ-{index}"),
                    original_time_ms: None,
                    origin_ms: 0,
                    offset_ms: index as i64 * 10_000,
                    length_ms: 1000,
                },
            );
        }
        let placement = AudioArchivePlacement { version: 1, parts };
        let header = serde_json::json!({"_solstone_processing":{"schema":vocab::SCHEMA,
            "state":"empty","handler":"transcribe","input_size":5}});
        let first = directory
            .join(&placement.parts[0].stored_name)
            .with_extension("jsonl");
        fs::write(&first, format!("{header}\n")).unwrap();
        assert_eq!(
            archive_audio_state(None, directory, &placement, Timestamp::now()),
            DataState::Pending
        );
        let second = directory
            .join(&placement.parts[1].stored_name)
            .with_extension("jsonl");
        fs::write(
            &second,
            "{}\n{\"start\":\"12:00:10\",\"text\":\"speech\"}\n",
        )
        .unwrap();
        assert_eq!(
            archive_audio_state(None, directory, &placement, Timestamp::now()),
            DataState::Analyzed
        );
        fs::write(&second, format!("{header}\n")).unwrap();
        assert_eq!(
            archive_audio_state(None, directory, &placement, Timestamp::now()),
            DataState::Empty
        );
    }

    #[test]
    fn archive_audio_missing_raw_never_claims_purged_without_deletion_or_trash() {
        let root = tempfile::tempdir().unwrap();
        let segment = root
            .path()
            .join("chronicle/20260920/import.archive/120000_60");
        fs::create_dir_all(&segment).unwrap();
        let stored_name = "p0000_0123456789abcdef.ogg".to_owned();
        let placement = AudioArchivePlacement {
            version: 1,
            parts: vec![
                solstone_core_format::audio_archive::AudioArchivePlacementPart {
                    stored_name: stored_name.clone(),
                    original_occurrence: "occ-0".to_owned(),
                    original_time_ms: None,
                    origin_ms: 0,
                    offset_ms: 0,
                    length_ms: 1000,
                },
            ],
        };

        // 1. Missing raw, no transcript, no original_deleted event -> Absent, never Purged.
        assert_eq!(
            archive_audio_state(Some(root.path()), &segment, &placement, Timestamp::now()),
            DataState::Absent
        );

        // 2. Recorded original_deleted event -> Purged.
        fs::write(
            segment.join("events.jsonl"),
            format!(
                "{}\n",
                serde_json::json!({
                    "tract": "retention",
                    "event": "original_deleted",
                    "name": stored_name,
                    "class": "owner_raw_release",
                })
            ),
        )
        .unwrap();
        assert_eq!(
            archive_audio_state(Some(root.path()), &segment, &placement, Timestamp::now()),
            DataState::Purged
        );

        // 3. Missing raw with existing transcript -> Analyzed (processing state).
        fs::write(
            segment.join("p0000_0123456789abcdef.jsonl"),
            "{\"start\":\"12:00:00\",\"text\":\"hello\"}\n",
        )
        .unwrap();
        assert_eq!(
            archive_audio_state(Some(root.path()), &segment, &placement, Timestamp::now()),
            DataState::Analyzed
        );
    }

    #[test]
    fn transaction_evidence_is_ready_for_sense_even_when_short_or_retrying() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20260910";
        let dir = root.join("chronicle/20260910/lunchmoney.123/120000_300");
        fs::create_dir_all(dir.join("talents")).unwrap();
        let rows = dir.join("transaction_rows.jsonl");
        fs::write(&rows, r#"{"payee":"SQ *CAFE #123"}"#).unwrap();
        let fingerprint =
            || solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
        let before = fingerprint();
        let modified = newest_segment_input_ms(&dir).unwrap();
        assert!(modified.is_some());
        let check = |state: &str| {
            let (_, _, segments) =
                scan_day(&FilesystemSegmentSource, root, day, Timestamp::now()).unwrap();
            assert_eq!(segments.len(), 1);
            let segment = &segments[0];
            assert_eq!(segment.types, vec!["transaction"]);
            assert_eq!(segment.data_state.0["transaction"], state);
            assert!(crate::segment_fully_sensed(&segment.data_state));
            assert_eq!(
                crate::segment_readiness(root, day, segment, &std::collections::BTreeMap::new())
                    .unwrap(),
                crate::SegmentReadiness::Owed
            );
            assert_eq!(newest_segment_input_ms(&dir).unwrap(), modified);
            assert_eq!(fingerprint(), before);
        };
        check("pending");
        fs::write(dir.join("talents/transaction_failed"), "true").unwrap();
        check("failed");
        fs::write(dir.join("transaction_summary.md"), "Cafe").unwrap();
        check("analyzed");
        fs::write(rows, r#"{"payee":"SQ *DELI #123"}"#).unwrap();
        assert_ne!(fingerprint(), before);
    }

    #[test]
    fn desktop_activity_segment_scan_day_sensed_and_readiness() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20260910";
        let now = Timestamp::now();
        let act_dir = root
            .join("chronicle")
            .join(day)
            .join("desk")
            .join("120000_60");
        fs::create_dir_all(&act_dir).unwrap();
        write_file(
            &act_dir,
            "120000_60_desktop_activity.jsonl",
            "{\"v\":1,\"t\":\"desktop_activity\",\"kind\":\"foreground\",\"method\":\"nsworkspace\",\"ts\":1000,\"end_ts\":2000,\"app\":\"Code\"}\n",
        );

        let (_, _, segments) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_eq!(segments.len(), 1);
        let segment = &segments[0];
        assert_eq!(segment.types, vec!["desktop_activity".to_owned()]);
        assert_eq!(
            segment
                .data_state
                .0
                .get("desktop_activity")
                .map(String::as_str),
            Some("analyzed")
        );
        assert!(crate::segment_fully_sensed(&segment.data_state));

        let progress = std::collections::BTreeMap::new();
        let readiness = crate::segment_readiness(root, day, segment, &progress).expect("readiness");
        assert_eq!(readiness, crate::SegmentReadiness::Owed);

        // A segment that also has screen.jsonl or audio still has those keys
        write_file(&act_dir, "screen.jsonl", "{\"start\":0}\n");
        let (_, _, segments_multi) = scan_day(&FilesystemSegmentSource, root, day, now).unwrap();
        assert_eq!(segments_multi.len(), 1);
        assert!(
            segments_multi[0]
                .types
                .contains(&"desktop_activity".to_owned())
        );
        assert!(segments_multi[0].types.contains(&"screen".to_owned()));
        assert!(
            segments_multi[0]
                .data_state
                .0
                .contains_key("desktop_activity")
        );
        assert!(segments_multi[0].data_state.0.contains_key("screen"));
    }

    #[test]
    fn glow_expired_skip_remains_bound_to_one_frame() {
        use sha2::{Digest, Sha256};
        use solstone_core_segment::glow;
        if !glow::ENABLED {
            return;
        }
        let root = tempfile::tempdir().unwrap();
        let path = glow::fixture_camera(root.path(), "front", b"abc");
        let dir = path.parent().unwrap();
        let manifest = glow::load(dir).unwrap();
        let state = || glow_data_state(dir, &manifest, Timestamp::now());
        let write = |digest: &[u8]| {
            let header = serde_json::json!({"raw":"glow-0.gframe","_solstone_processing":{
                "state":"empty","schema":vocab::SCHEMA,"handler":"depict","input_size":3,
                "glow_selection_v1":"skip","input_sha256":format!("{:x}",Sha256::digest(digest))
            }});
            fs::write(glow::output(&path), format!("{header}\n")).unwrap();
        };
        write(b"abc");
        assert_eq!(state(), DataState::Empty);
        fs::write(&path, b"xyz").unwrap();
        assert_eq!(state(), DataState::FailedFinal);
        fs::remove_file(&path).unwrap();
        assert_eq!(state(), DataState::Empty);
        write(b"xyz");
        assert_eq!(state(), DataState::FailedFinal);
    }

    #[test]
    fn glow_data_state_covers_all_states_order_independence_missing_raw_and_symlinks() {
        use crate::completion::segment_fully_sensed;
        use serde_json::json;
        use solstone_core_segment::glow::Glow;

        let now = Timestamp::now();
        let make_glow = |text: &str, media: serde_json::Value| -> Glow {
            serde_json::from_value(json!({
                "source": "glow",
                "owner": true,
                "id": "12345678-abcd-4abc-8def-113456789012",
                "opened_at": "2026-12-12T09:00:00.000-07:00",
                "duration_ms": 5000,
                "text": text,
                "typing_ms": [],
                "text_at_ms": null,
                "media": media,
            }))
            .unwrap()
        };
        let write_gtext =
            |dir: &Path, name: &str, record: serde_json::Value, body: Option<&str>| {
                let header = json!({ "_solstone_processing": record });
                let content = match body {
                    Some(row) => format!("{header}\n{row}\n"),
                    None => format!("{header}\n"),
                };
                fs::write(dir.join(name), content).unwrap();
            };
        let as_map = |state: DataState| {
            DataStateMap(BTreeMap::from([(
                "glow".to_owned(),
                state.as_str().to_owned(),
            )]))
        };

        // 1. Typing-only glow -> Analyzed.
        let dir = tempfile::tempdir().unwrap();
        let typing_only = make_glow("quiet thought", json!([]));
        assert_eq!(
            glow_data_state(dir.path(), &typing_only, now),
            DataState::Analyzed
        );

        // 1b. Watch tap-only and empty-voice + tapped-notes -> Analyzed;
        //     pending/failed/failed_final voice + tapped-notes preserves voice state.
        let make_watch_glow = |media: serde_json::Value| -> Glow {
            serde_json::from_value(json!({
                "source": "glow",
                "device": "watch",
                "owner": true,
                "id": "12345678-abcd-4abc-8def-113456789013",
                "opened_at": "2026-12-12T09:00:00.000-07:00",
                "duration_ms": 5000,
                "text": "",
                "typing_ms": [],
                "text_at_ms": null,
                "notes": [{
                    "id": "22222222-2222-4222-8222-222222222222",
                    "at_ms": 0,
                    "text": "i feel calm",
                    "category": "feel",
                    "parts": ["feel", "calm"]
                }],
                "media": media,
            }))
            .unwrap()
        };
        let watch_tap_only = make_watch_glow(json!([]));
        assert_eq!(
            glow_data_state(dir.path(), &watch_tap_only, now),
            DataState::Analyzed
        );
        let watch_with_voice =
            make_watch_glow(json!([{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}]));
        assert_eq!(
            fold_glow_item_states(&watch_with_voice, &[DataState::Empty]),
            DataState::Analyzed
        );
        for non_empty_state in [
            DataState::Pending,
            DataState::Failed,
            DataState::FailedFinal,
        ] {
            assert_eq!(
                fold_glow_item_states(&watch_with_voice, &[non_empty_state]),
                non_empty_state,
                "non-empty voice state {non_empty_state:?} must not collapse to Analyzed when notes exist"
            );
        }

        // 2. Unprocessed raw -> Pending; active marker -> Analyzing; corrupt/stale marker -> Failed.
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("glow-0.gwav"), b"raw-audio").unwrap();
        let single = make_glow(
            "",
            json!([{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}]),
        );
        assert_eq!(
            glow_data_state(dir.path(), &single, now),
            DataState::Pending
        );

        fs::write(dir.path().join(".analyzing_glow"), b"{}").unwrap();
        assert_eq!(
            glow_data_state(dir.path(), &single, now),
            DataState::Analyzing
        );
        let stale_now = now + jiff::SignedDuration::from_hours(3);
        assert_eq!(
            glow_data_state(dir.path(), &single, stale_now),
            DataState::Failed
        );

        fs::write(dir.path().join(".analyzing_glow"), b"{corrupt").unwrap();
        assert_eq!(glow_data_state(dir.path(), &single, now), DataState::Failed);
        assert_eq!(
            glow_item_data_state(dir.path(), &single.media[0], now),
            DataState::Failed
        );
        fs::remove_file(dir.path().join(".analyzing_glow")).unwrap();

        // 3. Retryable failure -> Failed; exhausted failure -> FailedFinal.
        let raw_len = b"raw-audio".len() as u64;
        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": "decode_transient",
                "attempts": 1,
                "input_size": raw_len,
            }),
            None,
        );
        assert_eq!(glow_data_state(dir.path(), &single, now), DataState::Failed);

        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": "decode_transient",
                "attempts": 3,
                "input_size": raw_len,
            }),
            None,
        );
        assert_eq!(
            glow_data_state(dir.path(), &single, now),
            DataState::FailedFinal
        );

        // 4. Stale failed .gtext (wrong input_size) -> Pending.
        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": "decode_transient",
                "attempts": 3,
                "input_size": raw_len + 1,
            }),
            None,
        );
        assert_eq!(
            glow_data_state(dir.path(), &single, now),
            DataState::Pending
        );

        // 5. Header-only STATE_ANALYZED .gtext with zero non-empty text rows -> FailedFinal.
        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_ANALYZED,
                "input_size": raw_len,
            }),
            None,
        );
        assert_eq!(
            glow_data_state(dir.path(), &single, now),
            DataState::FailedFinal
        );

        // 6. Valid analyzed .gtext -> Analyzed; empty media without text -> Empty; with text -> Analyzed.
        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_ANALYZED,
                "input_size": raw_len,
            }),
            Some(r#"{"text":"spoken"}"#),
        );
        assert_eq!(
            glow_data_state(dir.path(), &single, now),
            DataState::Analyzed
        );

        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_EMPTY,
                "input_size": raw_len,
            }),
            None,
        );
        assert_eq!(glow_data_state(dir.path(), &single, now), DataState::Empty);
        let empty_media_with_text = make_glow(
            "typed note",
            json!([{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}]),
        );
        assert_eq!(
            glow_data_state(dir.path(), &empty_media_with_text, now),
            DataState::Analyzed
        );

        // 7. Order independence across multi-item combinations.
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("glow-0.gwav"), b"pending-raw").unwrap();
        fs::write(dir.path().join("glow-1.gframe"), b"failed-raw").unwrap();
        fs::write(dir.path().join("glow-2.gframe"), b"final-raw").unwrap();
        fs::write(dir.path().join("glow-3.gframe"), b"ok-raw").unwrap();
        write_gtext(
            dir.path(),
            "glow-1.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_DEPICT,
                "state": vocab::STATE_FAILED,
                "reason_code": "decode_transient",
                "attempts": 1,
                "input_size": b"failed-raw".len() as u64,
            }),
            None,
        );
        write_gtext(
            dir.path(),
            "glow-2.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_DEPICT,
                "state": vocab::STATE_FAILED,
                "reason_code": "corrupt_input",
                "attempts": 1,
                "input_size": b"final-raw".len() as u64,
            }),
            None,
        );
        write_gtext(
            dir.path(),
            "glow-3.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_DEPICT,
                "state": vocab::STATE_ANALYZED,
                "input_size": b"ok-raw".len() as u64,
            }),
            Some(r#"{"text":"cedar"}"#),
        );
        let item_pending = json!({"kind": "voice", "file": "glow-0.gwav", "at_ms": 0});
        let item_failed = json!({"kind": "rear", "file": "glow-1.gframe", "at_ms": 100});
        let item_final = json!({"kind": "rear", "file": "glow-2.gframe", "at_ms": 200});
        let item_ok = json!({"kind": "rear", "file": "glow-3.gframe", "at_ms": 300});

        assert_eq!(
            glow_data_state(
                dir.path(),
                &make_glow("", json!([item_pending.clone(), item_failed.clone()])),
                now
            ),
            DataState::Failed
        );
        assert_eq!(
            glow_data_state(
                dir.path(),
                &make_glow("", json!([item_failed, item_pending.clone()])),
                now
            ),
            DataState::Failed
        );
        assert_eq!(
            glow_data_state(
                dir.path(),
                &make_glow("", json!([item_final.clone(), item_pending.clone()])),
                now
            ),
            DataState::Pending
        );
        assert_eq!(
            glow_data_state(
                dir.path(),
                &make_glow("", json!([item_pending, item_final.clone()])),
                now
            ),
            DataState::Pending
        );
        assert_eq!(
            glow_data_state(
                dir.path(),
                &make_glow("", json!([item_final.clone(), item_ok.clone()])),
                now
            ),
            DataState::FailedFinal
        );
        assert_eq!(
            glow_data_state(
                dir.path(),
                &make_glow("", json!([item_ok, item_final])),
                now
            ),
            DataState::FailedFinal
        );

        // 8. Missing raw (retention expiry): valid analyzed -> Analyzed; failed/absent/mismatched -> FailedFinal (terminal!).
        let dir = tempfile::tempdir().unwrap();
        let missing_voice = make_glow(
            "",
            json!([{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}]),
        );
        // Absent raw + absent .gtext -> FailedFinal + terminal for completion.
        let s = glow_data_state(dir.path(), &missing_voice, now);
        assert_eq!(s, DataState::FailedFinal);
        assert!(segment_fully_sensed(&as_map(s)));

        // Absent raw + non-exhausted STATE_FAILED .gtext -> FailedFinal (cannot retry without raw).
        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": "decode_transient",
                "attempts": 1,
                "input_size": 10,
            }),
            None,
        );
        let s = glow_data_state(dir.path(), &missing_voice, now);
        assert_eq!(s, DataState::FailedFinal);
        assert!(segment_fully_sensed(&as_map(s)));

        // Absent raw + handler-mismatched analyzed .gtext -> FailedFinal.
        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_DEPICT,
                "state": vocab::STATE_ANALYZED,
                "input_size": 10,
            }),
            Some(r#"{"text":"wrong handler"}"#),
        );
        assert_eq!(
            glow_data_state(dir.path(), &missing_voice, now),
            DataState::FailedFinal
        );

        // Absent raw + valid analyzed .gtext -> Analyzed.
        write_gtext(
            dir.path(),
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_ANALYZED,
                "input_size": 10,
            }),
            Some(r#"{"text":"retained reading"}"#),
        );
        assert_eq!(
            glow_data_state(dir.path(), &missing_voice, now),
            DataState::Analyzed
        );

        // 9. Symlinked raw or symlinked .gtext -> FailedFinal (never follows symlinks).
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = tempfile::tempdir().unwrap();
            let target_raw = outside.path().join("outside.gwav");
            let target_text = outside.path().join("outside.gtext");
            fs::write(&target_raw, b"outside").unwrap();
            write_gtext(
                outside.path(),
                "outside.gtext",
                json!({
                    "schema": vocab::SCHEMA,
                    "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_ANALYZED,
                    "input_size": b"outside".len() as u64,
                }),
                Some(r#"{"text":"escaped"}"#),
            );

            let dir_sym_raw = tempfile::tempdir().unwrap();
            symlink(&target_raw, dir_sym_raw.path().join("glow-0.gwav")).unwrap();
            write_gtext(
                dir_sym_raw.path(),
                "glow-0.gtext",
                json!({
                    "schema": vocab::SCHEMA,
                    "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_ANALYZED,
                    "input_size": b"outside".len() as u64,
                }),
                Some(r#"{"text":"ignored"}"#),
            );
            let s = glow_data_state(dir_sym_raw.path(), &missing_voice, now);
            assert_eq!(s, DataState::FailedFinal);
            assert!(segment_fully_sensed(&as_map(s)));

            let dir_sym_text = tempfile::tempdir().unwrap();
            fs::write(dir_sym_text.path().join("glow-0.gwav"), b"outside").unwrap();
            symlink(&target_text, dir_sym_text.path().join("glow-0.gtext")).unwrap();
            let s = glow_data_state(dir_sym_text.path(), &missing_voice, now);
            assert_eq!(s, DataState::FailedFinal);
            assert!(segment_fully_sensed(&as_map(s)));
        }

        // 10. Non-NotFound I/O error on .gtext when raw is a regular file returns retryable Failed
        // (not terminal FailedFinal), while NonRegular returns terminal FailedFinal.
        let dir = tempfile::tempdir().unwrap();
        let out_path = dir.path().join("glow-0.gtext");
        assert_eq!(
            classify_output_stat(Err(std::io::Error::from(
                std::io::ErrorKind::PermissionDenied
            ))),
            OutputStat::Error
        );
        assert_eq!(
            resolve_glow_item_with_regular_raw(
                dir.path(),
                &out_path,
                OutputStat::Error,
                vocab::HANDLER_TRANSCRIBE,
                9,
                now,
            ),
            DataState::Failed
        );
        assert_eq!(
            resolve_glow_item_with_regular_raw(
                dir.path(),
                &out_path,
                OutputStat::NonRegular,
                vocab::HANDLER_TRANSCRIBE,
                9,
                now,
            ),
            DataState::FailedFinal
        );
    }

    #[test]
    fn glow_voice_data_state_folds_voice_items_only() {
        use serde_json::json;
        use solstone_core_segment::glow::Glow;

        let now = Timestamp::now();
        let glow = |text: &str, media: serde_json::Value| -> Glow {
            serde_json::from_value(json!({
                "source": "glow", "owner": true,
                "id": "12345678-abcd-4abc-8def-113456789012",
                "opened_at": "2026-12-12T09:00:00.000-07:00",
                "duration_ms": 5000, "text": text, "typing_ms": [],
                "text_at_ms": null, "media": media,
            }))
            .unwrap()
        };
        let empty_transcript = |dir: &Path, name: &str, len: usize| {
            let header = json!({"raw": name.replace("gtext", "gwav"), "_solstone_processing": {
                "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_EMPTY, "input_size": len,
            }});
            fs::write(dir.join(name), format!("{header}\n")).unwrap();
        };

        // No voice item: typed only, or a photo only.
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            glow_voice_data_state(dir.path(), &glow("typed", json!([])), now),
            None
        );
        fs::write(dir.path().join("glow-0.gframe"), b"frame").unwrap();
        let photo = glow(
            "",
            json!([{"kind": "front", "file": "glow-0.gframe", "at_ms": 0}]),
        );
        assert_eq!(glow_voice_data_state(dir.path(), &photo, now), None);

        // A silent recording beside typed text stays empty here, where the
        // segment-level fold reports the Glow analyzed.
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("glow-0.gwav"), b"silence").unwrap();
        empty_transcript(dir.path(), "glow-0.gtext", b"silence".len());
        let silent = glow(
            "typed",
            json!([{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}]),
        );
        assert_eq!(
            glow_data_state(dir.path(), &silent, now),
            DataState::Analyzed
        );
        assert_eq!(
            glow_voice_data_state(dir.path(), &silent, now),
            Some(DataState::Empty)
        );

        // An unprocessed voice item beside a settled photo reads pending.
        fs::write(dir.path().join("glow-1.gwav"), b"later").unwrap();
        fs::write(dir.path().join("glow-2.gframe"), b"frame").unwrap();
        let mixed = glow(
            "",
            json!([
                {"kind": "voice", "file": "glow-0.gwav", "at_ms": 0},
                {"kind": "voice", "file": "glow-1.gwav", "at_ms": 3000},
                {"kind": "front", "file": "glow-2.gframe", "at_ms": 4000}
            ]),
        );
        assert_eq!(
            glow_voice_data_state(dir.path(), &mixed, now),
            Some(DataState::Pending)
        );
    }

    #[test]
    fn scan_day_for_backlog_matches_scan_day_across_modalities_and_edges() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let day = "20261215";
        let now = Timestamp::now();

        // Bind a custom photos stream to verify PhotosStreamCache + is_bound_kept_photo.
        fs::create_dir_all(journal.join("streams")).unwrap();
        fs::write(
            journal.join("streams/camera_sync.json"),
            r#"{"name":"camera_sync","kind":"observer","host":null,"platform":null,"created_at":1,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"photos"}"#,
        )
        .unwrap();

        let mk = |rel: &str| {
            let dir = journal.join("chronicle").join(day).join(rel);
            fs::create_dir_all(&dir).unwrap();
            dir
        };

        // 1. Tombstoned deterministic segments (transaction, home, connections).
        let det_tx = mk("mail/080000_0");
        write_file(
            &det_tx,
            "tombstone.json",
            r#"{"manifest":["transaction_transcript.md","stream.json"]}"#,
        );
        let det_home = mk("home_s/080000_0");
        write_file(
            &det_home,
            "tombstone.json",
            r#"{"manifest":["home_transcript.md"]}"#,
        );
        let live_home = mk("home_live/080000_0");
        write_file(&live_home, "home_transcript.md", "# home\n");
        let det_conn = mk("conn_s/080000_0");
        write_file(
            &det_conn,
            "tombstone.json",
            r#"{"manifest":["connections_transcript.md"]}"#,
        );
        let det_conn_rows = mk("conn_rows/080000_0");
        write_file(
            &det_conn_rows,
            "tombstone.json",
            r#"{"manifest":["connections.jsonl","stream.json"]}"#,
        );

        // 2. Activity-only folder dir (positive + negative twin with sense.json).
        let folder_ok = mk("folder_a/081500_0");
        fs::create_dir_all(folder_ok.join("talents")).unwrap();
        write_file(&folder_ok, "talents/folder_activity.json", "{}");
        let folder_with_sense = mk("folder_b/081500_0");
        fs::create_dir_all(folder_with_sense.join("talents")).unwrap();
        write_file(&folder_with_sense, "talents/folder_activity.json", "{}");
        write_file(&folder_with_sense, "talents/sense.json", "{}");

        // Under Unix, a symlinked `talents/` directory must NOT match activity-only folder.
        #[cfg(unix)]
        {
            let linked_talents_target = journal.join("outside-talents");
            fs::create_dir_all(&linked_talents_target).unwrap();
            write_file(&linked_talents_target, "folder_activity.json", "{}");
            let folder_sym = mk("folder_sym/081500_0");
            std::os::unix::fs::symlink(&linked_talents_target, folder_sym.join("talents")).unwrap();
        }

        // 3. Multi-stream same-minute ordering (`090000_60` across `z_stream`, `a_stream`, direct).
        let seg_z = mk("z_stream/090000_60");
        write_file(&seg_z, "screen.jsonl", "{}\n{\"timestamp\":0}\n");
        let seg_a = mk("a_stream/090000_60");
        write_file(
            &seg_a,
            "audio.jsonl",
            "{}\n{\"start\":\"00:00:00\",\"text\":\"hi\"}\n",
        );
        let seg_direct = mk("090000_60");
        write_file(
            &seg_direct,
            "browser_chrome.jsonl",
            "{\"url\":\"https://example.com\"}\n",
        );

        // 4. Desktop activity + unclaimed image segment.
        let seg_desk = mk("desk/091500_60");
        write_file(
            &seg_desk,
            "mac_desktop_activity.jsonl",
            "{\"app\":\"editor\"}\n",
        );
        write_file(&seg_desk, "photo.png", "pngbytes");

        // 5. `import.email` pending raw attachment (`att_<64 hex>.pdf` + `conversation_transcript.jsonl`).
        let seg_email = mk("import.email/093000_0");
        write_file(
            &seg_email,
            "conversation_transcript.jsonl",
            "{\"source\":\"email\"}\n{\"start\":\"09:30:00\",\"text\":\"email body\"}\n",
        );
        write_file(
            &seg_email,
            &format!("att_{}.pdf", "44".repeat(32)),
            "pdfbytes",
        );

        // 6. Empty segment under named `_default/` must be skipped BEFORE record_identity()
        //    so it never raises AmbiguousNamedDefault.
        let _empty_named_default = mk("_default/094500_60");

        // 7. Glow inside `photos/` (private library photo must not hide glow.json!).
        let seg_glow_photos = mk("photos/100000_60");
        let glow_id = "12345678-abcd-4abc-8def-113456789012";
        let glow_bytes = format!(
            r#"{{"source":"glow","owner":true,"id":"{glow_id}","opened_at":"2026-12-15T10:00:00.000Z","duration_ms":5000,"text":"typed note","typing_ms":[],"text_at_ms":null,"media":[]}}"#
        );
        let glow_sha = {
            use sha2::Digest;
            format!("{:x}", sha2::Sha256::digest(glow_bytes.as_bytes()))
        };
        write_file(&seg_glow_photos, "glow.json", &glow_bytes);
        write_file(
            &seg_glow_photos,
            "events.jsonl",
            &format!(
                "{{\"record_type\":\"device_ingest\",\"source\":\"glow\",\"cid\":\"cid-glow\",\"segment\":\"100000_60\",\"day\":\"{day}\",\"stream\":\"photos\",\"files\":[{{\"written\":\"glow.json\",\"size\":{},\"sha256\":\"{glow_sha}\"}}]}}\n",
                glow_bytes.len()
            ),
        );
        fs::create_dir_all(journal.join("config/glow/received")).unwrap();
        fs::write(
            journal.join("config/glow/received").join(glow_id),
            format!(
                r#"{{"done":true,"day":"{day}","stream":"photos","key":"100000_60","cid":"cid-glow"}}"#
            ),
        )
        .unwrap();
        write_file(&seg_glow_photos, "library_photo_input.json", "{}");

        // 8. Private, kept, and pending library photos in `photos/` + bound kept photo in `camera_sync/`.
        let photo_private = mk("photos/101500_0");
        write_file(
            &photo_private,
            solstone_core_format::content::LIBRARY_PHOTO_RESULT,
            r#"{"status":"left_out"}"#,
        );
        write_file(&photo_private, "original.jpg", "jpg");

        let photo_kept = mk("photos/102000_0");
        write_file(
            &photo_kept,
            solstone_core_format::content::LIBRARY_PHOTO_RESULT,
            r#"{"status":"kept"}"#,
        );

        let photo_pending = mk("photos/102500_0");
        write_file(
            &photo_pending,
            solstone_core_format::content::LIBRARY_PHOTO_INPUT,
            "{}",
        );

        let photo_bound_kept = mk("camera_sync/103000_0");
        write_file(
            &photo_bound_kept,
            solstone_core_format::content::LIBRARY_PHOTO_RESULT,
            r#"{"status":"kept"}"#,
        );

        // 9. Symlink to regular file inside a segment (Unix).
        #[cfg(unix)]
        {
            let target = journal.join("linked-audio.jsonl");
            fs::write(
                &target,
                "{}\n{\"start\":\"00:00:00\",\"text\":\"linked\"}\n",
            )
            .unwrap();
            let seg_sym = mk("sym_stream/104500_60");
            std::os::unix::fs::symlink(&target, seg_sym.join("audio.jsonl")).unwrap();
        }

        let source = FilesystemSegmentSource;
        let (_, _, expected_segments) = scan_day(&source, journal, day, now).unwrap();
        let expected: Vec<SegmentInput> = expected_segments
            .into_iter()
            .map(SegmentInput::from)
            .collect();

        let mut photos_cache = PhotosStreamCache::new(journal);
        let actual = scan_day_for_backlog(&source, day, now, &mut photos_cache).unwrap();

        assert_eq!(actual, expected);

        // Positive/negative assertions on key edge cases so tests cannot pass vacuously.
        // Tombstoned `transaction_transcript.md` / `home_transcript.md` return
        // `"transactions": "analyzed"` directly from `detect_data_state` (filtered out of
        // `timeline_types`), while live `home_transcript.md` emits `"home": "analyzed"` and
        // tombstoned `connections_transcript.md` / `connections.jsonl` emit `"markdown": "analyzed"`.
        assert_eq!(
            detect_data_state(&det_tx, "mail", now)
                .unwrap()
                .0
                .0
                .get("transactions")
                .map(String::as_str),
            Some("analyzed")
        );
        assert_eq!(
            detect_data_state(&det_home, "home_s", now)
                .unwrap()
                .0
                .0
                .get("transactions")
                .map(String::as_str),
            Some("analyzed")
        );
        assert!(!actual.iter().any(|s| s.stream == "mail"));
        assert!(!actual.iter().any(|s| s.stream == "home_s"));
        assert!(actual.iter().any(|s| {
            s.stream == "home_live"
                && s.key == "080000_0"
                && s.data_state.0.get("home").map(String::as_str) == Some("analyzed")
        }));
        assert!(actual.iter().any(|s| {
            s.stream == "conn_s"
                && s.key == "080000_0"
                && s.data_state.0.get("markdown").map(String::as_str) == Some("analyzed")
        }));
        assert!(actual.iter().any(|s| {
            s.stream == "conn_rows"
                && s.key == "080000_0"
                && s.data_state.0.get("markdown").map(String::as_str) == Some("analyzed")
        }));
        assert!(actual.iter().any(|s| {
            s.stream == "folder_a"
                && s.data_state.0.get("folder_activity").map(String::as_str) == Some("analyzed")
        }));
        assert!(!actual.iter().any(|s| s.stream == "folder_b"));
        #[cfg(unix)]
        assert!(!actual.iter().any(|s| s.stream == "folder_sym"));
        assert!(actual.iter().any(|s| {
            s.stream == "import.email"
                && s.data_state.0.get("attachments").map(String::as_str) == Some("pending")
        }));
        // Verify raw listing observes `glow.json` before private-photo filtering
        // regardless of whether `glow-dev` is compiled in, and assert the live
        // Glow state when `glow::ENABLED` is true.
        assert!(
            SegmentDirListing::read(&seg_glow_photos)
                .unwrap()
                .has_glow_json
        );
        if solstone_core_segment::glow::ENABLED {
            assert!(actual.iter().any(|s| {
                s.stream == "photos"
                    && s.key == "100000_60"
                    && s.data_state.0.get("glow").map(String::as_str) == Some("analyzed")
            }));
        }
        assert!(actual.iter().any(|s| {
            s.stream == "photos"
                && s.key == "102000_0"
                && s.data_state.0.get("image").map(String::as_str) == Some("analyzed")
        }));
        assert!(actual.iter().any(|s| {
            s.stream == "photos"
                && s.key == "102500_0"
                && s.data_state.0.get("image").map(String::as_str) == Some("pending")
        }));
        assert!(actual.iter().any(|s| {
            s.stream == "camera_sync"
                && s.key == "103000_0"
                && s.data_state.0.get("image").map(String::as_str) == Some("analyzed")
        }));
        assert!(
            !actual
                .iter()
                .any(|s| s.stream == "photos" && s.key == "101500_0")
        );
        #[cfg(unix)]
        assert!(actual.iter().any(|s| {
            s.stream == "sym_stream"
                && s.data_state.0.get("audio").map(String::as_str) == Some("analyzed")
        }));
    }

    #[test]
    fn evidence_cache_opens_each_sidecar_once_and_skips_json_parse_on_events() {
        let now = Timestamp::now();

        // Active raw + sidecars + events.jsonl segment.
        let dir = TempDir::new().unwrap();
        let seg = dir.path();
        write_file(seg, "audio.flac", "raw-audio");
        write_file(
            seg,
            "audio.jsonl",
            "{\"raw\":\"audio.flac\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":\"00:00:00\",\"text\":\"hello\"}\n",
        );
        write_file(seg, "screen.mp4", "raw-video");
        write_file(
            seg,
            "screen.jsonl",
            "{\"raw\":\"screen.mp4\",\"_solstone_processing\":{\"handler\":\"describe\",\"state\":\"analyzed\"}}\n{\"timestamp\":0.5,\"text\":\"desktop\"}\n",
        );
        write_file(seg, "events.jsonl", "{\"event\":\"ingest\",\"ts\":1}\n");

        let mut cache = EvidenceCache::default();
        let (states, _) =
            detect_data_state_with_cache(seg, "_default", now, false, None, &mut cache).unwrap();
        assert_eq!(states.0.get("audio").map(String::as_str), Some("analyzed"));
        assert_eq!(states.0.get("screen").map(String::as_str), Some("analyzed"));
        assert_eq!(
            cache.inspect_counts.get(&seg.join("audio.jsonl")).copied(),
            Some(1)
        );
        assert_eq!(
            cache.inspect_counts.get(&seg.join("screen.jsonl")).copied(),
            Some(1)
        );
        assert_eq!(
            cache.inspect_counts.get(&seg.join("events.jsonl")).copied(),
            None
        );
        assert_eq!(
            cache
                .fast_transcribe_counts
                .get(&seg.join("events.jsonl"))
                .copied(),
            Some(1)
        );
        assert_eq!(
            cache
                .fast_transcribe_counts
                .get(&seg.join("audio.jsonl"))
                .copied(),
            None
        );
        assert_eq!(
            cache
                .fast_transcribe_counts
                .get(&seg.join("screen.jsonl"))
                .copied(),
            None
        );

        // Purged segment (`originals_state == None` path): audio.jsonl + screen.jsonl + events.jsonl.
        let purged_dir = TempDir::new().unwrap();
        let pseg = purged_dir.path();
        write_file(
            pseg,
            "audio.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"empty\"}}\n",
        );
        write_file(
            pseg,
            "screen.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"describe\",\"state\":\"analyzed\"}}\n{\"timestamp\":1.0}\n",
        );
        write_file(pseg, "events.jsonl", "{\"event\":\"retention\",\"ts\":2}\n");

        let mut purged_cache = EvidenceCache::default();
        let (pstates, _) =
            detect_data_state_with_cache(pseg, "_default", now, false, None, &mut purged_cache)
                .unwrap();
        assert_eq!(pstates.0.get("audio").map(String::as_str), Some("empty"));
        assert_eq!(
            pstates.0.get("screen").map(String::as_str),
            Some("analyzed")
        );
        assert_eq!(
            purged_cache
                .inspect_counts
                .get(&pseg.join("audio.jsonl"))
                .copied(),
            Some(1)
        );
        assert_eq!(
            purged_cache
                .inspect_counts
                .get(&pseg.join("screen.jsonl"))
                .copied(),
            Some(1)
        );
        assert_eq!(
            purged_cache
                .inspect_counts
                .get(&pseg.join("events.jsonl"))
                .copied(),
            None
        );
        assert_eq!(
            purged_cache
                .fast_transcribe_counts
                .get(&pseg.join("events.jsonl"))
                .copied(),
            Some(1)
        );
    }

    #[test]
    fn segment_dir_listing_answers_ascii_checks_from_memory_and_matches_os_on_non_ascii() {
        let dir = TempDir::new().unwrap();
        let seg = dir.path();
        write_file(seg, "audio.flac", "raw");
        write_file(seg, "screen.mp4", "raw");
        write_file(seg, "screen.jsonl", "{}\n");

        let listing = SegmentDirListing::read(seg).unwrap();
        // Mutate directory after read to prove fast paths do not hit disk.
        write_file(seg, "screen.flac", "added-after-listing");
        assert!(!listing.has_sound_beside(&seg.join("screen.jsonl")));
        #[cfg(unix)]
        {
            fs::remove_file(seg.join("audio.flac")).unwrap();
            std::os::unix::fs::symlink(seg.join("screen.mp4"), seg.join("audio.flac")).unwrap();
            assert!(listing.is_non_symlink_file(&seg.join("audio.flac")));
        }

        // ASCII-only directory exercises the ASCII case-insensitive fallback branches
        // without `has_non_ascii_entry` short-circuiting them.
        let ascii_dir = TempDir::new().unwrap();
        let aseg = ascii_dir.path();
        write_file(aseg, "Clip.JSONL", "{}\n");
        write_file(aseg, "Screen.FLAC", "audio");
        let alisting = SegmentDirListing::read(aseg).unwrap();
        assert!(!alisting.has_non_ascii_entry);
        for probe in [
            aseg.join("clip.jsonl"),
            aseg.join("Clip.JSONL"),
            aseg.join("screen.jsonl"),
            aseg.join("Screen.FLAC"),
            aseg.join("screen.flac"),
        ] {
            assert_eq!(alisting.has_regular_file(&probe), probe.is_file());
            assert_eq!(alisting.has_any_entry(&probe), probe.exists());
            assert_eq!(
                alisting.is_non_symlink_file(&probe),
                fs::symlink_metadata(&probe).is_ok_and(|metadata| metadata.is_file())
            );
            assert_eq!(alisting.has_sound_beside(&probe), sound_beside(&probe));
        }

        // Non-ASCII names match live OS primitives on every OS.
        let unicode_dir = TempDir::new().unwrap();
        let useg = unicode_dir.path();
        write_file(useg, "Caf\u{00e9}.mp4", "video");
        write_file(useg, "Cafe\u{0301}.m4a", "audio");
        let ulisting = SegmentDirListing::read(useg).unwrap();
        assert!(ulisting.has_non_ascii_entry);
        for probe in [
            useg.join("Caf\u{00e9}.jsonl"),
            useg.join("Cafe\u{0301}.jsonl"),
        ] {
            assert_eq!(ulisting.has_regular_file(&probe), probe.is_file());
            assert_eq!(ulisting.has_any_entry(&probe), probe.exists());
            assert_eq!(ulisting.has_sound_beside(&probe), sound_beside(&probe));
        }
    }

    #[cfg(unix)]
    #[test]
    fn listing_symlink_and_directory_edges_preserve_originals_state_contract() {
        let now = Timestamp::now();

        // Broken symlink at `raw.with_extension("jsonl")` must NOT suppress `output_under_another_name_in`.
        let broken_dir = TempDir::new().unwrap();
        let bseg = broken_dir.path();
        write_file(bseg, "rec.m4a", "audio");
        std::os::unix::fs::symlink(bseg.join("missing.jsonl"), bseg.join("rec.jsonl")).unwrap();
        write_file(
            bseg,
            "audio.jsonl",
            "{\"raw\":\"rec.m4a\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":\"00:00:00\"}\n",
        );
        let blisting = SegmentDirListing::read(bseg).unwrap();
        assert!(!blisting.has_any_entry(&bseg.join("rec.jsonl")));
        let mut bcache = EvidenceCache::default();
        let bstate = originals_state_inner(
            bseg,
            "audio",
            &blisting.files,
            now,
            Some(&blisting),
            &mut bcache,
        );
        let bref = originals_state(bseg, "audio", &blisting.files, now);
        assert_eq!(bstate, bref);
        assert_eq!(bstate.unwrap().state, DataState::Analyzed);

        // Negative twin 1: valid symlink at `rec.jsonl` suppresses `output_under_another_name_in`.
        let valid_dir = TempDir::new().unwrap();
        let vseg = valid_dir.path();
        write_file(vseg, "rec.m4a", "audio");
        write_file(vseg, "target.jsonl", "{}\n");
        std::os::unix::fs::symlink(vseg.join("target.jsonl"), vseg.join("rec.jsonl")).unwrap();
        write_file(
            vseg,
            "audio.jsonl",
            "{\"raw\":\"rec.m4a\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":\"00:00:00\"}\n",
        );
        let vlisting = SegmentDirListing::read(vseg).unwrap();
        assert!(vlisting.has_any_entry(&vseg.join("rec.jsonl")));
        assert!(vlisting.has_regular_file(&vseg.join("rec.jsonl")));
        let mut vcache = EvidenceCache::default();
        assert_eq!(
            originals_state_inner(
                vseg,
                "audio",
                &vlisting.files,
                now,
                Some(&vlisting),
                &mut vcache
            ),
            originals_state(vseg, "audio", &vlisting.files, now),
        );

        // Negative twin 2: directory at `rec.jsonl` suppresses `output_under_another_name_in`.
        let dir_own = TempDir::new().unwrap();
        let dseg = dir_own.path();
        write_file(dseg, "rec.m4a", "audio");
        fs::create_dir(dseg.join("rec.jsonl")).unwrap();
        write_file(
            dseg,
            "audio.jsonl",
            "{\"raw\":\"rec.m4a\",\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":\"00:00:00\"}\n",
        );
        let dlisting = SegmentDirListing::read(dseg).unwrap();
        assert!(dlisting.has_any_entry(&dseg.join("rec.jsonl")));
        assert!(!dlisting.has_regular_file(&dseg.join("rec.jsonl")));
        let mut dcache = EvidenceCache::default();
        assert_eq!(
            originals_state_inner(
                dseg,
                "audio",
                &dlisting.files,
                now,
                Some(&dlisting),
                &mut dcache
            ),
            originals_state(dseg, "audio", &dlisting.files, now),
        );

        // Symlinked raw audio is ignored by `originals_state_inner`.
        let sym_raw_dir = TempDir::new().unwrap();
        let sseg = sym_raw_dir.path();
        write_file(sseg, "real.bin", "audio");
        std::os::unix::fs::symlink(sseg.join("real.bin"), sseg.join("audio.wav")).unwrap();
        let slisting = SegmentDirListing::read(sseg).unwrap();
        assert!(!slisting.is_non_symlink_file(&sseg.join("audio.wav")));
        let mut scache = EvidenceCache::default();
        assert_eq!(
            originals_state_inner(
                sseg,
                "audio",
                &slisting.files,
                now,
                Some(&slisting),
                &mut scache
            ),
            None
        );
    }

    #[test]
    fn private_photo_listing_retains_filtered_outputs_and_markers_in_entries() {
        let root = TempDir::new().unwrap();
        let seg = root
            .path()
            .join("chronicle/20261228")
            .join(solstone_core_segment::PHOTOS_SOURCE)
            .join("090000_300");
        fs::create_dir_all(&seg).unwrap();
        write_file(
            &seg,
            solstone_core_format::content::LIBRARY_PHOTO_INPUT,
            "{\"privacy\":\"private\"}\n",
        );
        write_file(&seg, "clip.mp4", "video");
        write_file(
            &seg,
            "clip.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"describe\",\"state\":\"analyzed\"}}\n{\"timestamp\":0.5}\n",
        );
        write_file(&seg, ".analyzing_screen", "{}");
        write_file(&seg, ".analyze_failed_screen", "err");

        let listing = SegmentDirListing::read(&seg).unwrap();
        // `clip.jsonl` and markers live in `entries` even when filtered from `listing.files`.
        assert!(listing.has_regular_file(&seg.join("clip.jsonl")));
        assert_eq!(listing.marker_hints("screen"), (Some(true), Some(true)));
        let now = Timestamp::now();
        let mut cache = EvidenceCache::default();
        assert_eq!(
            originals_state_inner(
                &seg,
                "screen",
                &listing.files,
                now,
                Some(&listing),
                &mut cache
            ),
            originals_state(&seg, "screen", &listing.files, now)
        );
    }

    #[test]
    fn orphan_precedence_and_deferred_audio_jsonl_mtimes_match_contract() {
        let now = Timestamp::now();

        // Orphan FailedFinal outranks Analyzed output and carries its own record.
        let dir1 = TempDir::new().unwrap();
        let seg1 = dir1.path();
        write_file(seg1, "a.flac", "audio");
        write_file(
            seg1,
            "a.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\",\"tag\":\"a\"}}\n{\"start\":\"00:00:00\"}\n",
        );
        write_file(
            seg1,
            "b_audio.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"attempts\":3,\"tag\":\"orphan\"}}\n",
        );
        let listing1 = SegmentDirListing::read(seg1).unwrap();
        let mut cache1 = EvidenceCache::default();
        let judged1 = originals_state_inner(
            seg1,
            "audio",
            &listing1.files,
            now,
            Some(&listing1),
            &mut cache1,
        )
        .unwrap();
        assert_eq!(judged1.state, DataState::FailedFinal);
        assert_eq!(judged1.record.as_ref().unwrap()["tag"], "orphan");

        // Negative twin: when `outputs` already yields FailedFinal, it wins over orphan FailedFinal.
        let dir2 = TempDir::new().unwrap();
        let seg2 = dir2.path();
        write_file(seg2, "a.flac", "audio");
        write_file(
            seg2,
            "a.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"attempts\":3,\"tag\":\"output\"}}\n",
        );
        write_file(
            seg2,
            "b_audio.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"attempts\":3,\"tag\":\"orphan\"}}\n",
        );
        let listing2 = SegmentDirListing::read(seg2).unwrap();
        let mut cache2 = EvidenceCache::default();
        let judged2 = originals_state_inner(
            seg2,
            "audio",
            &listing2.files,
            now,
            Some(&listing2),
            &mut cache2,
        )
        .unwrap();
        assert_eq!(judged2.state, DataState::FailedFinal);
        assert_eq!(judged2.record.as_ref().unwrap()["tag"], "output");

        // Deferred audio_jsonl with `need_mtimes = true`:
        // (1) purged audio segment (audio.jsonl only)
        let purged = TempDir::new().unwrap();
        let pseg = purged.path();
        write_file(
            pseg,
            "audio.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":\"00:00:00\"}\n",
        );
        let (pstates, pmtimes) =
            detect_data_state_inner(pseg, "_default", now, true, None).unwrap();
        assert_eq!(pstates.0.get("audio").map(String::as_str), Some("analyzed"));
        assert!(pmtimes.get("audio").and_then(|v| *v).is_some());

        // (2) audio_archive_placement with no raw audio present (only sidecar)
        let placed = TempDir::new().unwrap();
        let aseg = placed.path();
        let placement_json = serde_json::json!({
            "version": 1,
            "parts": [
                {
                    "stored_name": "p0000_0123456789abcdef.opus",
                    "original_occurrence": "rec1",
                    "origin_ms": 0,
                    "offset_ms": 0,
                    "length_ms": 1000
                }
            ]
        });
        write_file(
            aseg,
            AUDIO_ARCHIVE_PLACEMENT_FILENAME,
            &placement_json.to_string(),
        );
        write_file(
            aseg,
            "p0000_0123456789abcdef.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"start\":\"00:00:00\"}\n",
        );
        let (astates, amtimes) =
            detect_data_state_inner(aseg, "_default", now, true, None).unwrap();
        assert_eq!(astates.0.get("audio").map(String::as_str), Some("analyzed"));
        assert!(amtimes.get("audio").and_then(|v| *v).is_some());

        // (3) raw audio beside non-reenterable 2-row recordless sidecar (`originals_state == None`)
        let non_reenter = TempDir::new().unwrap();
        let nseg = non_reenter.path();
        write_file(nseg, "note.wav", "audio");
        write_file(
            nseg,
            "note.jsonl",
            "{\"raw\":\"note.wav\"}\n{\"topics\":\"keep\"}\n",
        );
        let (nstates, nmtimes) =
            detect_data_state_inner(nseg, "_default", now, true, None).unwrap();
        assert_eq!(nstates.0.get("audio").map(String::as_str), Some("pending"));
        assert!(nmtimes.get("audio").and_then(|v| *v).is_some());
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod multi_file_tests {
    use std::{fs, path::Path};

    use jiff::Timestamp;
    use tempfile::TempDir;

    use crate::{FilesystemSegmentSource, scan_day, segment_fully_sensed};

    const DAY: &str = "20260101";

    fn segment(root: &Path) -> std::path::PathBuf {
        let segment = root
            .join("chronicle")
            .join(DAY)
            .join("device")
            .join("120000_300");
        fs::create_dir_all(&segment).unwrap();
        segment
    }

    fn analyzed(path: &Path, row: &str) {
        let handler = if row == "timestamp" {
            "describe"
        } else {
            "transcribe"
        };
        let header = serde_json::json!({"raw":path.file_name().unwrap().to_str().unwrap(), "_solstone_processing":{
            "schema":"solstone.processing.v1", "handler":handler, "state":"analyzed", "reason_code":"ok"
        }});
        let entry = serde_json::json!({row:"12:00:00", "text":"fixture"});
        fs::write(path.with_extension("jsonl"), format!("{header}\n{entry}\n")).unwrap();
    }

    fn scan(root: &Path) -> crate::DaySegment {
        let (_, _, mut segments) =
            scan_day(&FilesystemSegmentSource, root, DAY, Timestamp::now()).unwrap();
        assert_eq!(segments.len(), 1);
        segments.remove(0)
    }

    /// Only the offer can move it, so nothing else waits with it. Work somebody can still do
    /// beside it is still owed.
    #[test]
    fn a_recording_waiting_for_its_language_is_no_unfinished_work() {
        use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
        use solstone_core_system::speech_routing::{
            bind_intent_at_admission, hash_raw_file, unit_for_segment_raw,
        };
        let root = TempDir::new().unwrap();
        let segment = segment(root.path());
        let bind = |name: &str, language: &str| {
            let digest = hash_raw_file(&segment.join(name)).unwrap();
            bind_intent_at_admission(
                root.path(),
                &unit_for_segment_raw(DAY, "device", "120000_300", name, false).unwrap(),
                name,
                &digest.sha256,
                digest.size,
                language,
                SpeechLanguageOrigin::JournalFollow,
            )
            .unwrap();
        };
        let audio = || {
            let state = scan(root.path()).data_state;
            (state.0["audio"].clone(), segment_fully_sensed(&state))
        };
        fs::write(segment.join("mic_audio.flac"), "speech").unwrap();
        assert_eq!(audio(), ("pending".to_owned(), false));
        assert_eq!(crate::day_waiting_speech(root.path(), DAY), None);
        bind("mic_audio.flac", "mr");
        assert_eq!(audio(), ("waiting_for_language".to_owned(), true));
        // The day can say which words it lacks.
        assert_eq!(
            crate::day_waiting_speech(root.path(), DAY),
            Some(serde_json::json!({"entries": 1, "language": "मराठी", "tag": "mr"}))
        );

        // Another language beside it still has a transcriber to run.
        fs::write(segment.join("sys_audio.flac"), "more speech").unwrap();
        bind("sys_audio.flac", "te");
        assert_eq!(audio(), ("pending".to_owned(), false));
        // Finished words beside it don't hide that it waits.
        analyzed(&segment.join("sys_audio.flac"), "start");
        assert_eq!(audio(), ("waiting_for_language".to_owned(), true));
        // Its own words finish it.
        analyzed(&segment.join("mic_audio.flac"), "start");
        assert_eq!(audio(), ("analyzed".to_owned(), true));
        assert_eq!(crate::day_waiting_speech(root.path(), DAY), None);
    }

    #[test]
    fn a_voice_note_waiting_for_its_language_says_so_too() {
        use crate::{DataState, scan::fold_glow_item_states, scan::glow_data_state};
        use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
        use solstone_core_processing_record::vocab;
        use solstone_core_segment::glow;
        use solstone_core_system::speech_routing::{bind_intent_at_admission, hash_raw_file};
        if !glow::ENABLED {
            return;
        }
        let root = TempDir::new().unwrap();
        let segment = segment(root.path());
        let note = segment.join("glow-0.gwav");
        fs::write(&note, "speech").unwrap();
        let said: glow::Glow = serde_json::from_value(serde_json::json!({
            "source": "glow", "owner": true, "id": "12345678-abcd-4abc-8def-113456789012",
            "opened_at": "2026-01-01T12:00:00Z", "duration_ms": 60000, "text": "", "typing_ms": [],
            "media": [{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}],
        }))
        .unwrap();
        let state = || glow_data_state(&segment, &said, Timestamp::now());
        assert_eq!(state(), DataState::Pending);
        let digest = hash_raw_file(&note).unwrap();
        bind_intent_at_admission(
            root.path(),
            &solstone_core_system::work_retry::raw::unit_for_output(
                root.path(),
                &glow::output(&note),
                vocab::HANDLER_TRANSCRIBE,
            )
            .unwrap(),
            "glow-0.gwav",
            &digest.sha256,
            digest.size,
            "mr",
            SpeechLanguageOrigin::JournalFollow,
        )
        .unwrap();
        assert_eq!(state(), DataState::WaitingForLanguage);
        // A photo still to be read is work; a part that failed for good is not.
        for (other, folded) in [
            (DataState::Pending, DataState::Pending),
            (DataState::FailedFinal, DataState::WaitingForLanguage),
        ] {
            assert_eq!(
                fold_glow_item_states(&said, &[DataState::WaitingForLanguage, other]),
                folded
            );
        }
    }

    #[test]
    fn an_audio_only_orphan_does_not_hold_its_direct_layout_sibling() {
        for (state, rows) in [
            (
                "analyzed",
                "{\"start\":\"12:00:00\",\"text\":\"fixture speech\"}\n",
            ),
            ("empty", ""),
        ] {
            let root = TempDir::new().unwrap();
            let named = segment(root.path());
            let direct = root.path().join("chronicle").join(DAY).join("120000_300");
            fs::create_dir_all(&direct).unwrap();
            for dir in [&named, &direct] {
                fs::write(dir.join("stream.json"), "{\"stream\":\"device\"}\n").unwrap();
                fs::write(
                    dir.join("audio.jsonl"),
                    "{\"topics\":\"\",\"setting\":\"\",\"raw\":\"raw.flac\"}\n",
                )
                .unwrap();
            }
            fs::write(direct.join("raw.flac"), "recording").unwrap();
            let header = serde_json::json!({"raw":"raw.flac", "_solstone_processing":{
                "schema":"solstone.processing.v1", "handler":"transcribe", "state":state,
                "reason_code":if state == "empty" { "no_transcript" } else { "ok" }
            }});
            fs::write(direct.join("raw.jsonl"), format!("{header}\n{rows}")).unwrap();

            let (_, _, found) =
                scan_day(&FilesystemSegmentSource, root.path(), DAY, Timestamp::now()).unwrap();
            assert_eq!(
                found.len(),
                1,
                "the named orphan must not owe transcription"
            );
            assert_eq!(
                found[0].stream_layout,
                solstone_core_journal_io::SegmentLayout::Direct
            );
            assert_eq!(found[0].data_state.0["audio"], state);
            let named_state = crate::read_segment_data_state(
                root.path(),
                DAY,
                "120000_300",
                Some("device"),
                Timestamp::now(),
            );
            assert!(!named_state.0.contains_key("audio"));
            assert!(segment_fully_sensed(&named_state));
            assert!(
                solstone_core_sense::batch::scan_unprocessed(
                    root.path(),
                    &root.path().join("chronicle").join(DAY),
                    None,
                    None,
                    None,
                )
                .unwrap()
                .is_empty()
            );

            // A source arriving later is real pending work, independently of
            // the finished direct-layout recording with the same key.
            fs::write(named.join("raw.flac"), "another recording").unwrap();
            assert_eq!(
                crate::read_segment_data_state(
                    root.path(),
                    DAY,
                    "120000_300",
                    Some("device"),
                    Timestamp::now(),
                )
                .0["audio"],
                "pending"
            );
        }
    }

    /// A segment another program sent whole: a recording beside a sidecar
    /// that says no transcript came with it, one described photo, and a
    /// screen sidecar already holding its frame. Only the recording is owed,
    /// and Sense picks it up, so the segment can finish.
    #[test]
    fn a_recording_sent_with_a_speechless_sidecar_is_still_to_transcribe() {
        let root = TempDir::new().unwrap();
        let dir = root
            .path()
            .join("chronicle")
            .join(DAY)
            .join("bridge-live")
            .join("192700_60");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("audio.wav"), "recording").unwrap();
        fs::write(
            dir.join("audio.jsonl"),
            concat!(
                r#"{"raw": "audio.wav", "backend": "bridge", "model": "bridge-raw-audio", "source": "bridge-notes", "observer": "bridge-live", "stream": "bridge-live", "modality": "raw_audio", "transcript_status": "not_emitted_by_bridge"}"#,
                "\n"
            ),
        )
        .unwrap();
        fs::write(dir.join("bridge-photo-1781573276993.jpg"), "photo").unwrap();
        fs::write(
            dir.join("bridge-photo-1781573276993.jsonl"),
            concat!(
                r#"{"raw": "bridge-photo-1781573276993.jpg", "kind": "image", "stream": "bridge-live"}"#,
                "\n",
                r#"{"start": "00:00:00", "text": "xxx"}"#,
                "\n"
            ),
        )
        .unwrap();
        fs::write(
            dir.join("screen.jsonl"),
            concat!(
                r#"{"raw": "bridge-photo-1781573276993.jpg", "source": "bridge-notes", "observer": "bridge-live", "modality": "photo", "mime_type": "image/jpeg"}"#,
                "\n",
                r#"{"frame_id": 1781573276993, "timestamp": 56, "raw": "bridge-photo-1781573276993.jpg", "analysis": {"primary": "media", "visual_description": "xxx"}, "content": {"media": {"description": "xxx", "photo_url": "", "photo_file": "bridge-photo-1781573276993.jpg", "mime_type": "image/jpeg"}}}"#,
                "\n"
            ),
        )
        .unwrap();
        fs::write(
            dir.join("signals.jsonl"),
            concat!(
                r#"{"source": "bridge-notes", "observer": "bridge-live", "modality": "signal", "note": "xxx"}"#,
                "\n"
            ),
        )
        .unwrap();
        fs::write(
            dir.join("stream.json"),
            r#"{"stream": "bridge-live", "prev_day": "20260615", "prev_segment": "192800_60", "seq": 513}"#,
        )
        .unwrap();

        let state = crate::read_segment_data_state(
            root.path(),
            DAY,
            "192700_60",
            Some("bridge-live"),
            Timestamp::now(),
        );
        assert_eq!(state.0["audio"], "pending");
        assert_eq!(state.0["screen"], "analyzed");
        assert_eq!(state.0["image"], "analyzed");
        assert_eq!(state.0.len(), 3, "{:?}", state.0);
        assert!(!segment_fully_sensed(&state));

        let work = solstone_core_sense::batch::scan_unprocessed(
            root.path(),
            &root.path().join("chronicle").join(DAY),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(work.len(), 1, "{work:?}");
        assert_eq!(work[0].path, dir.join("audio.wav"));
        assert_eq!(work[0].handler, "transcribe");
    }

    #[test]
    fn source_absent_audio_keeps_its_content_outcomes_and_analysis_markers() {
        for (header, rows, marker, expected) in [
            (
                "{}",
                "{\"start\":0,\"text\":\"retained speech\"}\n",
                None,
                "analyzed",
            ),
            (
                "{\"_solstone_processing\":{\"state\":\"empty\"}}",
                "",
                None,
                "empty",
            ),
            (
                "{\"_solstone_processing\":{\"state\":\"analyzed\"}}",
                "",
                None,
                "pending",
            ),
            (
                "{\"_solstone_processing\":{\"state\":\"failed\",\"handler\":\"transcribe\",\"reason_code\":\"server_not_ready\"}}",
                "",
                None,
                "failed",
            ),
            (
                "{\"_solstone_processing\":{\"state\":\"failed\",\"handler\":\"transcribe\",\"reason_code\":\"corrupt_input\"}}",
                "",
                None,
                "failed_final",
            ),
            ("{}", "", Some(".analyzing_audio"), "analyzing"),
            ("{}", "", Some(".analyze_failed_audio"), "failed"),
        ] {
            let root = TempDir::new().unwrap();
            let dir = segment(root.path());
            fs::write(dir.join("audio.jsonl"), format!("{header}\n{rows}")).unwrap();
            if let Some(marker) = marker {
                fs::write(dir.join(marker), "{}").unwrap();
            }
            let state = scan(root.path()).data_state;
            assert_eq!(state.0["audio"], expected);
            assert_eq!(
                segment_fully_sensed(&state),
                matches!(expected, "analyzed" | "empty" | "failed_final")
            );
        }
    }

    #[derive(Default)]
    struct FixtureWriter(std::sync::Mutex<Vec<std::path::PathBuf>>);

    impl solstone_core_sense::dispatch::SenseExecutor for FixtureWriter {
        fn execute(
            &self,
            handler: &str,
            path: &Path,
            _context: &solstone_core_sense::work::SegmentContext,
            _attempt: Option<&solstone_core_system::work_retry::Attempt>,
            _cancel: &std::sync::atomic::AtomicBool,
        ) -> solstone_core_sense::dispatch::SenseJobResult {
            analyzed(
                path,
                match handler {
                    "describe" => "timestamp",
                    "transcribe" => "start",
                    other => panic!("no fixture for {other}"),
                },
            );
            self.0.lock().unwrap().push(path.to_path_buf());
            solstone_core_sense::dispatch::SenseJobResult::Finished(0)
        }
    }

    #[test]
    fn a_missing_file_is_owed_until_sense_finishes_it() {
        // Two monitors, and a Linux recording's microphone and system sound
        // stopped between the two, in either order.
        for (done, waiting, modality) in [
            ("a_screen.webm", "b_screen.webm", "screen"),
            ("mic_audio.flac", "sys_audio.flac", "audio"),
            ("sys_audio.flac", "mic_audio.flac", "audio"),
        ] {
            missing_file_is_owed(done, waiting, modality);
        }
    }

    fn missing_file_is_owed(done: &str, waiting: &str, modality: &str) {
        let (row_key, handler) = if modality == "screen" {
            ("timestamp", "describe")
        } else {
            ("start", "transcribe")
        };
        let root = TempDir::new().unwrap();
        let dir = segment(root.path());
        let left = dir.join(done);
        let right = dir.join(waiting);
        fs::write(&left, "raw").unwrap();
        fs::write(&right, "raw").unwrap();
        analyzed(&left, row_key);
        let original_left = fs::read(left.with_extension("jsonl")).unwrap();
        let backlog_not_sensed = || {
            let view = crate::read_backlog_view(
                &crate::FilesystemHealthLogSource::new(root.path()),
                &FilesystemSegmentSource,
                root.path(),
                1,
                Timestamp::now() + jiff::SignedDuration::from_hours(24 * 2),
            )
            .unwrap();
            assert_eq!(view.days.len(), 1);
            assert!(view.errors.is_empty(), "{view:?}");
            assert!(view.days[0].error.is_none(), "{view:?}");
            view.days[0].not_sensed
        };
        assert_eq!(backlog_not_sensed(), 1);
        let row = scan(root.path());
        assert!(
            !segment_fully_sensed(&row.data_state),
            "a finished sibling hides a missing output"
        );
        assert_eq!(row.types, [modality]);
        assert_eq!(row.data_state.0[modality], "pending");
        let work = solstone_core_sense::batch::scan_unprocessed(
            root.path(),
            &root.path().join("chronicle").join(DAY),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(work.len(), 1);
        assert_eq!(work[0].path, right);
        assert_eq!(work[0].handler, handler);

        // Exercise the real batch scanner/dispatcher; replace only the model handler.
        let writer = std::sync::Arc::new(FixtureWriter::default());
        let request = solstone_core_sense::batch::BatchRequest {
            day: DAY.into(),
            jobs: 1,
            reprocess: None,
            segment: None,
            stream: None,
            dry_run: false,
            verbose: false,
            debug: false,
        };
        solstone_core_sense::batch::run_batch_with_executor(
            root.path(),
            &request,
            &solstone_core_system::process::ChildLaunchContext::default(),
            Some(std::time::Duration::from_secs(30)),
            writer.clone(),
            solstone_core_sense::dispatch::BatchMarkerPolicy::AdvanceStream,
        )
        .unwrap();
        solstone_core_sense::batch::run_batch_with_executor(
            root.path(),
            &request,
            &solstone_core_system::process::ChildLaunchContext::default(),
            Some(std::time::Duration::from_secs(30)),
            writer.clone(),
            solstone_core_sense::dispatch::BatchMarkerPolicy::AdvanceStream,
        )
        .unwrap();
        assert_eq!(*writer.0.lock().unwrap(), [right]);
        assert_eq!(
            fs::read(left.with_extension("jsonl")).unwrap(),
            original_left
        );
        assert_eq!(backlog_not_sensed(), 0);
        for _ in 0..2 {
            assert!(segment_fully_sensed(&scan(root.path()).data_state));
            assert!(
                solstone_core_sense::batch::scan_unprocessed(
                    root.path(),
                    &root.path().join("chronicle").join(DAY),
                    None,
                    None,
                    None
                )
                .unwrap()
                .is_empty()
            );
        }
    }

    #[test]
    fn each_terminal_header_belongs_only_to_its_own_source() {
        for (extension, modality, row_key, handler) in [
            ("webm", "screen", "timestamp", "describe"),
            ("flac", "audio", "start", "transcribe"),
        ] {
            for terminal_first in [false, true] {
                for (state, reason, attempts, expected) in [
                    ("empty", "no_decodable_frames", 1, "empty"),
                    ("failed", "corrupt_input", 1, "failed_final"),
                    ("failed", "decode_transient", 1, "failed"),
                ] {
                    let root = TempDir::new().unwrap();
                    let dir = segment(root.path());
                    let terminal = dir.join(format!(
                        "{}_{modality}.{extension}",
                        if terminal_first { "a" } else { "b" }
                    ));
                    let other = dir.join(format!(
                        "{}_{modality}.{extension}",
                        if terminal_first { "b" } else { "a" }
                    ));
                    fs::write(&terminal, "raw").unwrap();
                    fs::write(&other, "raw").unwrap();
                    fs::write(
                    terminal.with_extension("jsonl"),
                    format!(
                        "{}\n",
                        serde_json::json!({"_solstone_processing":{
                            "schema":"solstone.processing.v1", "state":state, "reason_code":reason,
                            "handler":handler, "attempts":attempts,
                        }})
                    ),
                )
                .unwrap();
                    // Neither an empty nor an exhausted first header completes its sibling.
                    assert!(!segment_fully_sensed(&scan(root.path()).data_state));
                    let work = solstone_core_sense::batch::scan_unprocessed(
                        root.path(),
                        &root.path().join("chronicle").join(DAY),
                        None,
                        None,
                        None,
                    )
                    .unwrap();
                    assert!(work.iter().any(|item| item.path == other));
                    assert_eq!(work.len(), if expected == "failed" { 2 } else { 1 });
                    analyzed(&other, row_key);
                    let scanned = scan(root.path());
                    let aggregate = if expected == "empty" {
                        "analyzed"
                    } else {
                        expected
                    };
                    assert_eq!(scanned.data_state.0[modality], aggregate);
                    assert_eq!(
                        segment_fully_sensed(&scanned.data_state),
                        expected != "failed"
                    );
                    let completion =
                        crate::classify_segment_completion(&[scanned.into()], &Default::default());
                    assert_eq!(
                        completion.exhausted.len(),
                        usize::from(expected == "failed_final")
                    );
                    let work = solstone_core_sense::batch::scan_unprocessed(
                        root.path(),
                        &root.path().join("chronicle").join(DAY),
                        None,
                        None,
                        None,
                    )
                    .unwrap();
                    assert_eq!(work.len(), usize::from(expected == "failed"));
                }
            }
        }
    }

    /// Outputs Sense can find beside an original.
    fn outputs(handler: &str, row_key: &str) -> Vec<(&'static str, Option<String>)> {
        let record = |state: &str, reason: &str, attempts: u32| {
            format!(
                "{}\n",
                serde_json::json!({"_solstone_processing":{
                    "schema":"solstone.processing.v1", "handler":handler, "state":state,
                    "reason_code":reason, "attempts":attempts,
                }})
            )
        };
        let row = format!("{}\n", serde_json::json!({row_key:0, "text":"fixture"}));
        vec![
            ("none", None),
            (
                "finished",
                Some(format!("{}{row}", record("analyzed", "ok", 1))),
            ),
            ("empty", Some(record("empty", "no_speech", 1))),
            ("tries left", Some(record("failed", "decode_transient", 1))),
            ("tries used", Some(record("failed", "decode_transient", 3))),
            (
                "failed for good",
                Some(record("failed", "corrupt_input", 1)),
            ),
            ("header only", Some(record("analyzed", "ok", 1))),
            (
                "bare record",
                Some("{\"_solstone_processing\":{\"state\":\"empty\"}}\n".into()),
            ),
            (
                "bare failure",
                Some("{\"_solstone_processing\":{\"state\":\"failed\",\"attempts\":1}}\n".into()),
            ),
            ("damaged", Some("not json\n".into())),
            ("no bytes", Some(String::new())),
            (
                "someone else's",
                Some("{\"note\":1}\n{\"note\":2}\n".into()),
            ),
        ]
    }

    #[test]
    fn a_pair_is_unfinished_exactly_when_sense_would_run_one_of_them() {
        for (extension, modality, row_key, handler) in [
            ("webm", "screen", "timestamp", "describe"),
            ("flac", "audio", "start", "transcribe"),
        ] {
            let outputs = outputs(handler, row_key);
            for (first, first_output) in &outputs {
                for (second, second_output) in &outputs {
                    let root = TempDir::new().unwrap();
                    let dir = segment(root.path());
                    for (name, output) in [("a", first_output), ("b", second_output)] {
                        let raw = dir.join(format!("{name}_{modality}.{extension}"));
                        fs::write(&raw, "raw").unwrap();
                        if let Some(output) = output {
                            fs::write(raw.with_extension("jsonl"), output).unwrap();
                        }
                    }
                    let state = scan(root.path()).data_state.0[modality].clone();
                    let work = solstone_core_sense::batch::scan_unprocessed(
                        root.path(),
                        &root.path().join("chronicle").join(DAY),
                        None,
                        None,
                        None,
                    )
                    .unwrap();
                    let files = crate::scan::segment_files(&dir).unwrap();
                    // Two outputs Sense won't open and can't call finished
                    // read the way one always has.
                    if crate::originals_state(&dir, modality, &files, Timestamp::now()).is_none() {
                        assert!(work.is_empty(), "{modality}: {first} + {second}");
                        continue;
                    }
                    assert_eq!(
                        matches!(state.as_str(), "pending" | "failed"),
                        !work.is_empty(),
                        "{modality}: {first} + {second} reads {state}"
                    );
                    if work.is_empty() && [first, second].contains(&&"finished") {
                        let lost = [first, second]
                            .iter()
                            .any(|name| ["tries used", "failed for good"].contains(name));
                        assert_eq!(state, if lost { "failed_final" } else { "analyzed" });
                    }
                }
            }
        }
    }

    #[test]
    fn a_transcript_kept_without_its_original_neither_finishes_nor_holds_the_rest() {
        let root = TempDir::new().unwrap();
        let dir = segment(root.path());
        let removed = dir.join("mic_audio.flac");
        analyzed(&removed, "start");
        assert_eq!(scan(root.path()).data_state.0["audio"], "analyzed");
        let waiting = dir.join("sys_audio.flac");
        fs::write(&waiting, "raw").unwrap();
        assert_eq!(scan(root.path()).data_state.0["audio"], "pending");
        analyzed(&waiting, "start");
        assert_eq!(scan(root.path()).data_state.0["audio"], "analyzed");
    }

    fn waiting(root: &Path) -> Vec<std::path::PathBuf> {
        solstone_core_sense::batch::scan_unprocessed(
            root,
            &root.join("chronicle").join(DAY),
            None,
            None,
            None,
        )
        .unwrap()
        .into_iter()
        .map(|item| item.path)
        .collect()
    }

    #[test]
    fn a_note_beside_a_recording_does_not_finish_it() {
        let root = TempDir::new().unwrap();
        let dir = segment(root.path());
        fs::write(dir.join("activity_transcript.md"), "a note\n").unwrap();
        let sound = dir.join("mic_audio.flac");
        fs::write(&sound, "raw").unwrap();
        assert_eq!(scan(root.path()).data_state.0["audio"], "pending");
        assert_eq!(waiting(root.path()), std::slice::from_ref(&sound));
        analyzed(&sound, "start");
        assert_eq!(scan(root.path()).data_state.0["audio"], "analyzed");
        assert!(waiting(root.path()).is_empty());
    }

    #[test]
    fn a_transcript_that_names_its_recording_finishes_it_whatever_its_own_name() {
        for transcripts in [
            &["audio.jsonl"][..],
            &["mic_audio.jsonl", "sys_audio.jsonl"],
        ] {
            let root = TempDir::new().unwrap();
            let dir = segment(root.path());
            let sound = dir.join("raw.flac");
            fs::write(&sound, "raw").unwrap();
            let header = "{\"raw\":\"raw.flac\",\"model\":\"m\"}\n";
            for name in transcripts {
                fs::write(dir.join(name), header).unwrap();
            }
            // A header alone made no words, so the recording still waits.
            assert_eq!(scan(root.path()).data_state.0["audio"], "pending");
            assert_eq!(waiting(root.path()), std::slice::from_ref(&sound));
            for name in transcripts {
                fs::write(
                    dir.join(name),
                    format!("{header}{{\"start\":\"12:00:00\",\"text\":\"hi\"}}\n"),
                )
                .unwrap();
            }
            assert_eq!(scan(root.path()).data_state.0["audio"], "analyzed");
            assert!(waiting(root.path()).is_empty());
            // One that Sense would open again hasn't finished it.
            let half = dir.join(transcripts[0]);
            let finished = fs::read(&half).unwrap();
            fs::write(
                &half,
                "{\"raw\":\"raw.flac\",\"_solstone_processing\":{\"state\":\"failed\",\"handler\":\"transcribe\",\"attempts\":1}}\n{\"start\":0}\n",
            )
            .unwrap();
            if transcripts.len() == 1 {
                assert_eq!(scan(root.path()).data_state.0["audio"], "pending");
                assert_eq!(waiting(root.path()), std::slice::from_ref(&sound));
            }
            fs::write(&half, finished).unwrap();
            // Nor has a file that no transcript is called.
            fs::write(
                dir.join("notes.jsonl"),
                "{\"raw\":\"other.flac\"}\n{\"start\":0}\n",
            )
            .unwrap();
            let unread = dir.join("other.flac");
            fs::write(&unread, "raw").unwrap();
            assert_eq!(scan(root.path()).data_state.0["audio"], "pending");
            assert_eq!(waiting(root.path()), std::slice::from_ref(&unread));
            fs::remove_file(unread).unwrap();
            // A hidden file is nobody's recording.
            fs::write(dir.join("._raw.flac"), "raw").unwrap();
            assert_eq!(scan(root.path()).data_state.0["audio"], "analyzed");
            assert!(waiting(root.path()).is_empty());
            // Another recording there is still judged on its own.
            let other = dir.join("phone_audio.m4a");
            fs::write(&other, "raw").unwrap();
            assert_eq!(scan(root.path()).data_state.0["audio"], "pending");
            assert_eq!(waiting(root.path()), [other]);
        }
    }

    #[test]
    fn a_video_that_shares_its_name_with_a_transcript_never_replaces_the_words() {
        let root = TempDir::new().unwrap();
        let dir = segment(root.path());
        fs::write(dir.join("audio.mp4"), "raw").unwrap();
        fs::write(
            dir.join("audio.jsonl"),
            "{\"raw\":\"audio.m4a\"}\n{\"start\":\"12:00:00\",\"text\":\"hi\"}\n",
        )
        .unwrap();
        let states = scan(root.path()).data_state.0;
        assert_eq!(states["audio"], "analyzed");
        assert!(!states.contains_key("screen"), "{states:?}");
        assert!(waiting(root.path()).is_empty());
        // Nor when the transcript records a failure that could be tried again.
        fs::write(
            dir.join("audio.jsonl"),
            concat!(
                "{\"raw\":\"audio.m4a\",\"_solstone_processing\":{\"state\":\"failed\",\"handler\":\"transcribe\",\"attempts\":1}}\n",
                "{\"start\":\"12:00:00\",\"text\":\"hi\"}\n",
            ),
        )
        .unwrap();
        assert!(!scan(root.path()).data_state.0.contains_key("screen"));
        assert!(waiting(root.path()).is_empty());
        // Nor before there are any words: the sound file comes first.
        let sound = dir.join("audio.m4a");
        fs::write(&sound, "raw").unwrap();
        fs::remove_file(dir.join("audio.jsonl")).unwrap();
        let states = scan(root.path()).data_state.0;
        assert_eq!(states["audio"], "pending");
        assert!(!states.contains_key("screen"), "{states:?}");
        assert_eq!(waiting(root.path()), std::slice::from_ref(&sound));
        // Another video there is still described.
        let screen = dir.join("a_screen.webm");
        fs::write(&screen, "raw").unwrap();
        assert_eq!(scan(root.path()).data_state.0["screen"], "pending");
        assert_eq!(waiting(root.path()), [screen, sound]);
    }

    #[test]
    fn a_picture_that_shares_a_videos_name_does_not_stop_the_video() {
        let root = TempDir::new().unwrap();
        let dir = segment(root.path());
        let video = dir.join("moment.mov");
        fs::write(&video, "raw").unwrap();
        fs::write(dir.join("moment.png"), "raw").unwrap();
        fs::write(
            dir.join("moment.jsonl"),
            "{\"raw\":\"moment.png\",\"_solstone_processing\":{\"state\":\"analyzed\",\"handler\":\"depict\"}}\n{\"start\":\"00:00:00\",\"text\":\"a garden\"}\n",
        )
        .unwrap();
        assert_eq!(scan(root.path()).data_state.0["screen"], "pending");
        assert_eq!(waiting(root.path()), [video]);
    }

    #[test]
    fn a_run_in_progress_shows_over_what_the_last_one_recorded() {
        let root = TempDir::new().unwrap();
        let dir = segment(root.path());
        let failed = dir.join("mic_audio.flac");
        let finished = dir.join("sys_audio.flac");
        for raw in [&failed, &finished] {
            fs::write(raw, "raw").unwrap();
        }
        analyzed(&finished, "start");
        for (name, output) in outputs("transcribe", "start") {
            if !["none", "tries left", "tries used", "failed for good"].contains(&name) {
                continue;
            }
            match output {
                Some(output) => fs::write(failed.with_extension("jsonl"), output).unwrap(),
                None => drop(fs::remove_file(failed.with_extension("jsonl"))),
            }
            let marker = dir.join(".analyzing_audio");
            fs::write(&marker, "{}").unwrap();
            assert_eq!(
                scan(root.path()).data_state.0["audio"],
                "analyzing",
                "{name}"
            );
            fs::remove_file(marker).unwrap();
            assert_ne!(
                scan(root.path()).data_state.0["audio"],
                "analyzing",
                "{name}"
            );
        }
        // The reason that goes with a state is the deciding file's own.
        let files = crate::scan::segment_files(&dir).unwrap();
        let judged = crate::originals_state(&dir, "audio", &files, Timestamp::now()).unwrap();
        assert_eq!(judged.state, crate::DataState::FailedFinal);
        assert_eq!(judged.record.unwrap()["reason_code"], "corrupt_input");
    }

    #[test]
    fn phone_video_screenshot_and_carried_output_are_screen_members() {
        for name in ["phone.mp4", "tablet_screen.mov", "screenshot_screen.png"] {
            let root = TempDir::new().unwrap();
            let dir = segment(root.path());
            let carried = dir.join("a_screen.webm");
            let missing = dir.join(name);
            fs::write(&carried, "raw").unwrap();
            fs::write(&missing, "raw").unwrap();
            fs::write(carried.with_extension("jsonl"), "{\"_solstone_processing\":{\"state\":\"analyzed\",\"handler\":\"describe\"}}\n{\"timestamp\":0,\"carried_from\":{\"segment\":\"115500_300\"}}\n").unwrap();
            let scanned = scan(root.path());
            assert_eq!(scanned.types, ["screen"]);
            assert!(!segment_fully_sensed(&scanned.data_state));
            analyzed(&missing, "timestamp");
            assert_eq!(scan(root.path()).data_state.0["screen"], "analyzed");
            // A retained sidecar still describes its own released raw original.
            fs::remove_file(&carried).unwrap();
            assert!(segment_fully_sensed(&scan(root.path()).data_state));
        }
    }

    #[test]
    fn a_sidecar_without_its_source_does_not_owe_an_unrepairable_screen() {
        let root = TempDir::new().unwrap();
        let dir = segment(root.path());
        let current = dir.join("current_screen.webm");
        fs::write(&current, "raw").unwrap();
        analyzed(&current, "timestamp");
        fs::write(dir.join("orphan_screen.jsonl"), "not-json\n").unwrap();
        assert!(segment_fully_sensed(&scan(root.path()).data_state));
        assert!(
            solstone_core_sense::batch::scan_unprocessed(
                root.path(),
                &root.path().join("chronicle").join(DAY),
                None,
                None,
                None
            )
            .unwrap()
            .is_empty()
        );
        fs::write(dir.join("released_screen.jsonl"), "{\"_solstone_processing\":{\"state\":\"failed\",\"handler\":\"describe\",\"reason_code\":\"corrupt_input\"}}\n").unwrap();
        let scanned = scan(root.path());
        assert_eq!(scanned.data_state.0["screen"], "failed_final");
        assert_eq!(
            crate::classify_segment_completion(&[scanned.into()], &Default::default()).exhausted,
            ["120000_300"]
        );
        fs::remove_file(current).unwrap();
        assert!(segment_fully_sensed(&scan(root.path()).data_state));
    }

    #[test]
    fn a_header_without_screen_evidence_is_real_repair_work() {
        for state in ["analyzed", "unknown"] {
            let root = TempDir::new().unwrap();
            let dir = segment(root.path());
            let ready = dir.join("a_screen.webm");
            let incomplete = dir.join("b_screen.webm");
            fs::write(&ready, "raw").unwrap();
            fs::write(&incomplete, "raw").unwrap();
            analyzed(&ready, "timestamp");
            fs::write(
                incomplete.with_extension("jsonl"),
                format!(
                    "{}\n",
                    serde_json::json!({"_solstone_processing":{
                        "schema":"solstone.processing.v1", "handler":"describe", "state":state
                    }})
                ),
            )
            .unwrap();
            assert!(!segment_fully_sensed(&scan(root.path()).data_state));
            let work = solstone_core_sense::batch::scan_unprocessed(
                root.path(),
                &root.path().join("chronicle").join(DAY),
                None,
                None,
                None,
            )
            .unwrap();
            assert_eq!(
                work.iter().map(|item| &item.path).collect::<Vec<_>>(),
                [&incomplete]
            );
        }
    }

    #[test]
    fn raw_screen_health_and_sense_read_the_same_first_header() {
        for contents in [
            "\n{\"_solstone_processing\":{\"state\":\"empty\"}}\n",
            "{\"_solstone_processing\":{\"state\":\"empty\"}}",
        ] {
            let root = TempDir::new().unwrap();
            let dir = segment(root.path());
            let raw = dir.join("screen.webm");
            fs::write(&raw, "raw").unwrap();
            fs::write(raw.with_extension("jsonl"), contents).unwrap();
            assert!(!segment_fully_sensed(&scan(root.path()).data_state));
            assert_eq!(
                solstone_core_sense::batch::scan_unprocessed(
                    root.path(),
                    &root.path().join("chronicle").join(DAY),
                    None,
                    None,
                    None
                )
                .unwrap()
                .len(),
                1
            );
        }
    }

    #[test]
    fn email_attachments_mark_pending_only_when_unread_and_ignore_raw_in_newest_mtime() {
        use crate::{newest_segment_input_ms, scan::detect_data_state_in};
        use solstone_core_format::content::segment_items::{
            AttachmentStateRecord, ITEMS_DIR, STATE_FILE,
        };

        let root = TempDir::new().unwrap();
        let seg = root
            .path()
            .join("chronicle")
            .join(DAY)
            .join("import.email/101600_0");
        fs::create_dir_all(&seg).unwrap();
        let transcript = seg.join("conversation_transcript.jsonl");
        fs::write(&transcript, "{\"source\":\"email\"}\n").unwrap();
        let baseline_mtime = newest_segment_input_ms(&seg).unwrap().unwrap();

        let id = "33".repeat(32);
        let raw = seg.join(format!("att_{id}.pdf"));
        fs::write(&raw, b"raw pdf").unwrap();
        let future = std::time::SystemTime::now() + std::time::Duration::from_secs(600);
        fs::File::options()
            .write(true)
            .open(&raw)
            .unwrap()
            .set_modified(future)
            .unwrap();

        // Raw att_* does not perturb newest_segment_input_ms, and marks attachments: pending.
        assert_eq!(newest_segment_input_ms(&seg).unwrap(), Some(baseline_mtime));
        let now = Timestamp::now();
        let (state_unread, _) =
            detect_data_state_in(Some(root.path()), &seg, "import.email", now).unwrap();
        assert_eq!(
            state_unread.0.get("attachments").map(String::as_str),
            Some("pending")
        );
        assert!(!segment_fully_sensed(&state_unread));

        // Waiting (blocked) does NOT block thinking.
        let item_dir = seg.join(ITEMS_DIR).join(&id);
        fs::create_dir_all(&item_dir).unwrap();
        fs::write(
            item_dir.join(STATE_FILE),
            serde_json::to_vec(&AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("blocked".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let (state_wait, _) =
            detect_data_state_in(Some(root.path()), &seg, "import.email", now).unwrap();
        assert!(!state_wait.0.contains_key("attachments"));
        assert!(segment_fully_sensed(&state_wait));

        // Published item transcript IS included in newest_segment_input_ms (and survives raw unlink).
        let doc = item_dir.join("document_transcript.md");
        fs::write(&doc, "# doc\n").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(1200);
        fs::File::options()
            .write(true)
            .open(&doc)
            .unwrap()
            .set_modified(later)
            .unwrap();
        let with_doc = newest_segment_input_ms(&seg).unwrap().unwrap();
        assert!(with_doc > baseline_mtime);
        fs::remove_file(&raw).unwrap();
        assert_eq!(newest_segment_input_ms(&seg).unwrap(), Some(with_doc));
    }

    #[test]
    fn legacy_photos_observation_is_analyzed_only_when_parseable() {
        use crate::scan::detect_data_state_in;
        let root = tempfile::tempdir().unwrap();
        let now = Timestamp::now();

        let valid_seg = root.path().join("chronicle/20261129/photos/120000_0");
        fs::create_dir_all(&valid_seg).unwrap();
        fs::write(valid_seg.join("original.jpg"), b"jpg").unwrap();
        fs::write(
            valid_seg.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            serde_json::json!({
                "schema": 1,
                "observation_revision": 1,
                "source": {
                    "day": "20261129",
                    "stream": "photos",
                    "segment": "120000_0",
                    "artifact_selector": "original.jpg",
                    "source_sha256": "deadbeef"
                },
                "time": {
                    "placed_at": "2026-11-29T12:00:00",
                    "precision": "second",
                    "provenance": "library_metadata",
                    "time_source": "capture"
                },
                "state": "transient_failure",
                "retry_count": 1,
                "updated_at": "2020-01-01T00:00:00Z"
            })
            .to_string(),
        )
        .unwrap();
        let (valid_state, _) =
            detect_data_state_in(Some(root.path()), &valid_seg, "photos", now).unwrap();
        assert_eq!(
            valid_state.0.get("image").map(String::as_str),
            Some("analyzed")
        );
        assert!(segment_fully_sensed(&valid_state));

        // Corrupt JSON without a transcript must not be reported analyzed.
        let corrupt_seg = root.path().join("chronicle/20261129/photos/120500_0");
        fs::create_dir_all(&corrupt_seg).unwrap();
        fs::write(
            corrupt_seg.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            b"{bad",
        )
        .unwrap();
        let (corrupt_state, _) =
            detect_data_state_in(Some(root.path()), &corrupt_seg, "photos", now).unwrap();
        assert_ne!(
            corrupt_state.0.get("image").map(String::as_str),
            Some("analyzed")
        );
    }

    #[test]
    fn scan_day_with_location_stays_strict_while_partial_records_unreadable_segment_dirs() {
        use crate::{
            HealthError, SegmentSource, scan_day_with_location, scan_day_with_location_partial,
        };
        struct MixedSource {
            segments: Vec<solstone_core_journal_io::Segment>,
        }
        impl SegmentSource for MixedSource {
            fn segments(
                &self,
                _journal: &Path,
                _day: &str,
            ) -> Result<Vec<solstone_core_journal_io::Segment>, HealthError> {
                Ok(self.segments.clone())
            }
        }

        let root = tempfile::tempdir().unwrap();
        let day = "20260917";
        let now: Timestamp = "2026-09-17T23:00:00Z".parse().unwrap();
        let readable = root.path().join("chronicle/20260917/sample/180000_300");
        fs::create_dir_all(&readable).unwrap();
        fs::write(
            readable.join("audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"readable\"}\n",
        )
        .unwrap();
        // Create a real segment dir, resolve it, then replace it with a regular file so
        // `SegmentDirListing::read` fails with `HealthError::Directory` cross-platform.
        let broken = root.path().join("chronicle/20260917/sample/170000_300");
        fs::create_dir_all(&broken).unwrap();
        let enumerated = FilesystemSegmentSource.segments(root.path(), day).unwrap();
        assert_eq!(enumerated.len(), 2);
        fs::remove_dir(&broken).unwrap();
        fs::write(&broken, b"not a directory").unwrap();

        let source = MixedSource {
            segments: enumerated,
        };
        let strict_err = scan_day_with_location(&source, root.path(), day, now).unwrap_err();
        assert!(
            matches!(strict_err, HealthError::Directory { ref path, .. } if path == &broken),
            "unexpected strict error: {strict_err:?}"
        );

        let partial = scan_day_with_location_partial(&source, root.path(), day, now).unwrap();
        assert_eq!(partial.scan.segments.len(), 1);
        assert_eq!(partial.scan.segments[0].key, "180000_300");
        assert_eq!(partial.readable_enumerated.len(), 1);
        assert_eq!(partial.readable_enumerated[0].key, "180000_300");
        assert_eq!(partial.unreadable.len(), 1);
        assert_eq!(partial.unreadable[0].stream, "sample");
        assert_eq!(partial.unreadable[0].key, "170000_300");
        assert_eq!(partial.unreadable[0].path, broken);
        assert!(!partial.unreadable[0].message.is_empty());

        // Ambiguous `_default` directory must still hard-fail even when its segment folder cannot be read.
        let ambig_root = tempfile::tempdir().unwrap();
        let ambig_ok = ambig_root
            .path()
            .join("chronicle/20260917/sample/180000_300");
        fs::create_dir_all(&ambig_ok).unwrap();
        fs::write(
            ambig_ok.join("audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"ok\"}\n",
        )
        .unwrap();
        let ambig_bad = ambig_root
            .path()
            .join("chronicle/20260917/_default/170000_300");
        fs::create_dir_all(&ambig_bad).unwrap();
        let ambig_segments = FilesystemSegmentSource
            .segments(ambig_root.path(), day)
            .unwrap();
        fs::remove_dir(&ambig_bad).unwrap();
        fs::write(&ambig_bad, b"not a directory").unwrap();
        let ambig_source = MixedSource {
            segments: ambig_segments,
        };
        let ambig_err =
            scan_day_with_location_partial(&ambig_source, ambig_root.path(), day, now).unwrap_err();
        assert!(
            matches!(ambig_err, HealthError::AmbiguousNamedDefault { .. }),
            "expected AmbiguousNamedDefault, got {ambig_err:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn scan_day_with_location_partial_unix_permissions_and_enumeration_boundaries() {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::PermissionsExt;

        use crate::{HealthError, scan_day_with_location, scan_day_with_location_partial};

        let root = tempfile::tempdir().unwrap();
        let day = "20260917";
        let now: Timestamp = "2026-09-17T23:00:00Z".parse().unwrap();
        let day_dir = root.path().join("chronicle").join(day);
        let ok_dir = day_dir.join("sample/180000_300");
        let bad_dir = day_dir.join("sample/170000_300");
        fs::create_dir_all(&ok_dir).unwrap();
        fs::create_dir_all(&bad_dir).unwrap();
        fs::write(
            ok_dir.join("audio.jsonl"),
            "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"readable\"}\n",
        )
        .unwrap();
        fs::write(bad_dir.join("audio.jsonl"), "{}\n").unwrap();

        fs::set_permissions(&bad_dir, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(&bad_dir).is_ok() {
            let _ = fs::set_permissions(&bad_dir, fs::Permissions::from_mode(0o755));
            return;
        }

        // Strict scan fails; partial scan returns readable sibling + unreadable record.
        let strict = scan_day_with_location(&FilesystemSegmentSource, root.path(), day, now);
        assert!(matches!(strict, Err(HealthError::Directory { .. })));

        let partial =
            scan_day_with_location_partial(&FilesystemSegmentSource, root.path(), day, now)
                .unwrap();
        assert_eq!(partial.scan.segments.len(), 1);
        assert_eq!(partial.scan.segments[0].key, "180000_300");
        assert_eq!(partial.unreadable.len(), 1);
        assert_eq!(partial.unreadable[0].key, "170000_300");
        assert_eq!(partial.unreadable[0].stream, "sample");
        assert!(!partial.unreadable[0].message.is_empty());

        fs::set_permissions(&bad_dir, fs::Permissions::from_mode(0o755)).unwrap();

        // Stream directory unreadable -> hard fail even in partial mode.
        let stream_dir = day_dir.join("sample");
        fs::set_permissions(&stream_dir, fs::Permissions::from_mode(0o000)).unwrap();
        let stream_err =
            scan_day_with_location_partial(&FilesystemSegmentSource, root.path(), day, now);
        fs::set_permissions(&stream_dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(stream_err.is_err());

        // Day directory unreadable -> hard fail even in partial mode.
        fs::set_permissions(&day_dir, fs::Permissions::from_mode(0o000)).unwrap();
        let day_err =
            scan_day_with_location_partial(&FilesystemSegmentSource, root.path(), day, now);
        fs::set_permissions(&day_dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(day_err.is_err());

        // Non-UTF8 segment name -> hard fail with UnrepresentableSegment.
        let bad_name = std::ffi::OsStr::from_bytes(b"170000_300_\xff");
        let non_utf8_dir = stream_dir.join(bad_name);
        if fs::create_dir(&non_utf8_dir).is_ok() {
            let utf8_err =
                scan_day_with_location_partial(&FilesystemSegmentSource, root.path(), day, now)
                    .unwrap_err();
            let _ = fs::remove_dir(&non_utf8_dir);
            assert!(
                matches!(utf8_err, HealthError::UnrepresentableSegment { .. }),
                "expected UnrepresentableSegment, got {utf8_err:?}"
            );
        }

        // Non-UTF8 stream directory -> hard fail with UnrepresentableSegment both when readable
        // and when its segment child is mode 000 (identity check runs before tolerant directory read).
        let bad_stream_dir = day_dir.join(std::ffi::OsStr::from_bytes(b"bad_\xff"));
        let bad_stream_seg = bad_stream_dir.join("170000_300");
        if fs::create_dir_all(&bad_stream_seg).is_ok() {
            let stream_utf8_err =
                scan_day_with_location_partial(&FilesystemSegmentSource, root.path(), day, now)
                    .unwrap_err();
            assert!(
                matches!(stream_utf8_err, HealthError::UnrepresentableSegment { .. }),
                "expected UnrepresentableSegment for non-UTF8 stream, got {stream_utf8_err:?}"
            );

            fs::set_permissions(&bad_stream_seg, fs::Permissions::from_mode(0o000)).unwrap();
            let stream_utf8_mode0_err =
                scan_day_with_location_partial(&FilesystemSegmentSource, root.path(), day, now)
                    .unwrap_err();
            fs::set_permissions(&bad_stream_seg, fs::Permissions::from_mode(0o755)).unwrap();
            let _ = fs::remove_dir_all(&bad_stream_dir);
            assert!(
                matches!(
                    stream_utf8_mode0_err,
                    HealthError::UnrepresentableSegment { .. }
                ),
                "expected UnrepresentableSegment for mode-000 child under non-UTF8 stream, got {stream_utf8_mode0_err:?}"
            );
        }
    }
}
