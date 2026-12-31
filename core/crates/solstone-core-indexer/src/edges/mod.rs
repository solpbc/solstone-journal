// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

mod activity;
pub mod candidates;
mod copresence;
pub mod discovery;
mod document;
mod event;
mod former;
mod hidden;
mod observation;
pub mod registry;
mod screen;
mod speaker;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use jiff::SignedDuration;
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;
use serde_json::{Map, Value};
use solstone_core_time::{LocalResult, from_local};

use crate::edges::candidates::{EdgeLookup, EdgeResolver};
use crate::edges::registry::{EdgeSourceKind, edge_source_for_rel};
use crate::metadata::extract_path_metadata;
use solstone_core_format::segment::{segment_key, segment_parse};
use solstone_core_journal::python_strip;
use solstone_core_journal_config::{get_journal_config_path, read_journal_config};

type JsonObject = Map<String, Value>;

// Native edge extraction retains the retired Python implementation's source-row
// normalization, with one deliberate divergence: container-valued passthrough
// edge fields fail during extraction. The old implementation could leak earlier
// rows when sqlite `executemany` later hit a bind error; Rust keeps the store
// savepoint all-or-nothing and rejects those values before insertion.

// Rust-owned kind vocabulary retained from the retired Python implementation.
pub const KINDS: &[&str] = &[
    "attended-with",
    "co-present",
    "spoke-with",
    "mentioned",
    "works-with",
    "works-at",
    "reports-to",
    "family-of",
    "knows",
    "uses",
    "created",
    "other",
    "messaged-with",
    "scheduled-with",
    "party-of",
];

// Rust-owned directed-kind subset retained from the retired Python implementation.
pub const DIRECTED_KINDS: &[&str] = &["mentioned", "works-at", "reports-to", "uses", "created"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeContext {
    pub path: String,
    pub day: String,
    pub facet: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EdgeValue {
    Null,
    Text(String),
    Int(i64),
    Float(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct EdgeRow {
    pub src: String,
    pub dst: String,
    pub kind: String,
    pub src_name: EdgeValue,
    pub dst_name: EdgeValue,
    pub day: Option<String>,
    pub facet: Option<String>,
    pub source: String,
    pub path: String,
    pub anchor: Option<String>,
    pub label: EdgeValue,
    pub ts: EdgeValue,
    pub weight: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedEdge {
    pub src: String,
    pub dst: String,
    pub kind: String,
    pub directed: i64,
    pub src_name: EdgeValue,
    pub dst_name: EdgeValue,
    pub day: Option<String>,
    pub facet: Option<String>,
    pub source: String,
    pub path: String,
    pub anchor: Option<String>,
    pub label: EdgeValue,
    pub ts: EdgeValue,
    pub weight: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EdgeFileRows {
    pub rows: Vec<NormalizedEdge>,
    pub invalid_segment: Option<String>,
    pub warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    /// The names this file resolved, with their answers.
    pub lookups: Vec<EdgeLookup>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgeError {
    Io(String),
    /// What a facet keeps hidden can't be read, so a name there may be anyone's.
    HiddenNames(String),
    JournalConfigCorrupt {
        path: PathBuf,
        message: String,
    },
    UnknownKind(String),
    MissingSrc,
    MissingDst,
    InvalidDay(String),
    InvalidObservationPath(String),
    MissingObservationRelationKind,
    InvalidObservationTargetEntityId,
    InvalidJsonPayload {
        source: &'static str,
        value_type: &'static str,
    },
    MalformedJson {
        path: String,
        error: String,
    },
    InvalidEdgeKindType {
        source: &'static str,
        value_type: &'static str,
    },
    UnsupportedEdgeValue {
        field: &'static str,
        value_type: &'static str,
    },
    UnrepresentableEdgeStringValue {
        field: &'static str,
        value_type: &'static str,
    },
    EdgeIntegerOutOfRange {
        field: &'static str,
    },
    EventTimestampOutOfRange,
    InvalidSegmentDay(String),
    InvalidSegmentKey(String),
    SegmentTimestampOutOfRange,
}

impl fmt::Display for EdgeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EdgeError::Io(error) | EdgeError::HiddenNames(error) => write!(formatter, "{error}"),
            EdgeError::JournalConfigCorrupt { message, .. } => formatter.write_str(message),
            EdgeError::UnknownKind(kind) => write!(formatter, "Unknown edge kind: {kind:?}"),
            EdgeError::MissingSrc => formatter.write_str("edge row requires non-empty string src"),
            EdgeError::MissingDst => formatter.write_str("edge row requires non-empty string dst"),
            EdgeError::InvalidDay(day) => write!(formatter, "Invalid edge day: {day:?}"),
            EdgeError::InvalidObservationPath(path) => {
                write!(formatter, "invalid observations path: {path}")
            }
            EdgeError::MissingObservationRelationKind => {
                formatter.write_str("observation relation is missing kind")
            }
            EdgeError::InvalidObservationTargetEntityId => formatter
                .write_str("observation relation target_entity_id must be a non-empty string"),
            EdgeError::InvalidJsonPayload { source, value_type } => {
                write!(
                    formatter,
                    "{source} payload must be a JSON object, got {value_type}"
                )
            }
            EdgeError::MalformedJson { path, error } => {
                write!(
                    formatter,
                    "edge source JSON parse failed for {path}: {error}"
                )
            }
            EdgeError::InvalidEdgeKindType { source, value_type } => {
                write!(
                    formatter,
                    "edge kind for {source} must be a string, got {value_type}"
                )
            }
            EdgeError::UnsupportedEdgeValue { field, value_type } => {
                write!(
                    formatter,
                    "edge field {field} does not support {value_type}"
                )
            }
            EdgeError::UnrepresentableEdgeStringValue { field, value_type } => {
                write!(
                    formatter,
                    "cannot reproduce Python str() for {field} value of type {value_type}"
                )
            }
            EdgeError::EdgeIntegerOutOfRange { field } => {
                write!(formatter, "edge integer field {field} is outside i64 range")
            }
            EdgeError::EventTimestampOutOfRange => {
                formatter.write_str("event timestamp is outside i64 range")
            }
            EdgeError::InvalidSegmentDay(day) => write!(formatter, "Invalid segment day: {day:?}"),
            EdgeError::InvalidSegmentKey(segment) => {
                write!(formatter, "Invalid segment key: {segment:?}")
            }
            EdgeError::SegmentTimestampOutOfRange => {
                formatter.write_str("segment timestamp is outside i64 range")
            }
        }
    }
}

impl std::error::Error for EdgeError {}

pub fn extract_file_edges(
    _journal: &Path,
    rel: &str,
    path: &Path,
    resolver: &mut EdgeResolver,
) -> Result<EdgeFileRows, EdgeError> {
    let Some(kind) = edge_source_for_rel(rel)? else {
        return Ok(EdgeFileRows {
            rows: Vec::new(),
            invalid_segment: None,
            warnings: Vec::new(),
            lookups: Vec::new(),
        });
    };
    // Day-rooted edge sources have an exact day/origin/segment shape. Validate
    // the whole segment component: searching for a numeric substring misses
    // unfinished drafts and accepts valid-looking prefixes of malformed names.
    let segment = match kind {
        EdgeSourceKind::Screen | EdgeSourceKind::Document | EdgeSourceKind::Speaker => {
            rel.replace('\\', "/").split('/').nth(2).map(str::to_owned)
        }
        _ => segment_key(rel),
    };
    if let Some(segment) = segment
        && segment_parse(&segment).is_none()
    {
        return Ok(EdgeFileRows {
            rows: Vec::new(),
            invalid_segment: Some(segment),
            warnings: Vec::new(),
            lookups: Vec::new(),
        });
    }

    let metadata = extract_path_metadata(rel);
    let context = EdgeContext {
        path: rel.to_string(),
        day: metadata.day,
        facet: metadata.facet,
    };
    let warnings = Vec::new();
    let rows = match kind {
        EdgeSourceKind::Activity => {
            let mut entries = read_jsonl_objects(path)?;
            // A record naming a recording that went to the trash keeps no
            // connections, as its row keeps no search entry. One whose recording
            // just isn't on disk keeps them: nothing would bring them back when
            // its day returns.
            if let Some(journal) = path.ancestors().nth(4) {
                let mut gone_segments =
                    solstone_core_segment::GoneSegments::new(journal, &context.day);
                entries.retain(|entry| !gone_segments.record_names_removed_segment(entry));
            }
            activity::extract_activity_edges(&entries, &context, resolver)?
        }
        EdgeSourceKind::Observation => {
            let entries = read_jsonl_objects(path)?;
            observation::extract_observation_edges(&entries, &context, resolver.drops_mut())?
        }
        EdgeSourceKind::Copresence => {
            let entries = read_jsonl_objects(path)?;
            copresence::extract_copresence_edges(&entries, &context, resolver)?
        }
        EdgeSourceKind::EventLegacy => {
            let entries = read_jsonl_objects(path)?;
            event::extract_event_edges(&entries, &context, resolver)?
        }
        EdgeSourceKind::Screen => {
            let entries = read_jsonl_objects(path)?;
            screen::extract_screen_edges(&entries, &context, resolver)?
        }
        EdgeSourceKind::Document => {
            let payload = read_json_object(path, "documents")?;
            document::extract_document_edges(&payload, &context, resolver)?
        }
        EdgeSourceKind::Speaker => {
            let mut payload = read_json_object(path, "speaker labels")?;
            if let Some(dir) = path.parent().and_then(Path::parent) {
                let source = solstone_core_transcripts::labelled_audio_source(dir);
                let view = solstone_core_transcripts::load_who_spoke(
                    dir,
                    source.as_deref(),
                    Some(4 * 1024 * 1024),
                );
                payload.insert(
                    "labels".into(),
                    Value::Array(view.rows.into_iter().map(Value::Object).collect()),
                );
            }
            speaker::extract_speaker_edges(&payload, &context, resolver)?
        }
    };
    Ok(EdgeFileRows {
        rows: normalize_edges(rows)?,
        invalid_segment: None,
        warnings,
        lookups: resolver.take_lookups(),
    })
}

pub fn normalize_edges(rows: Vec<EdgeRow>) -> Result<Vec<NormalizedEdge>, EdgeError> {
    let mut prepared = Vec::new();
    for row in rows {
        if !KINDS.contains(&row.kind.as_str()) {
            return Err(EdgeError::UnknownKind(row.kind));
        }
        if row.src.is_empty() {
            return Err(EdgeError::MissingSrc);
        }
        if row.dst.is_empty() {
            return Err(EdgeError::MissingDst);
        }
        if let Some(day) = row.day.as_deref()
            && !valid_edge_day(day)
        {
            return Err(EdgeError::InvalidDay(day.to_string()));
        }

        let directed = if DIRECTED_KINDS.contains(&row.kind.as_str()) {
            1
        } else {
            0
        };
        let mut src = row.src;
        let mut dst = row.dst;
        let mut src_name = row.src_name;
        let mut dst_name = row.dst_name;
        if directed == 0 && src.as_str() > dst.as_str() {
            std::mem::swap(&mut src, &mut dst);
            std::mem::swap(&mut src_name, &mut dst_name);
        }
        let facet = row.facet.map(|facet| {
            if facet.is_empty() {
                facet
            } else {
                facet.to_lowercase()
            }
        });
        prepared.push(NormalizedEdge {
            src,
            dst,
            kind: row.kind,
            directed,
            src_name,
            dst_name,
            day: row.day,
            facet,
            source: row.source,
            path: row.path,
            anchor: row.anchor,
            label: row.label,
            ts: row.ts,
            weight: row.weight,
        });
    }
    Ok(prepared)
}

pub(crate) enum PythonIntParse {
    Value(i64),
    Invalid,
    OutOfRange,
}

pub(crate) fn json_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_f64() != Some(0.0),
        Some(Value::String(value)) => !value.is_empty(),
        Some(Value::Array(value)) => !value.is_empty(),
        Some(Value::Object(value)) => !value.is_empty(),
    }
}

pub(crate) fn python_str(value: &Value, field: &'static str) -> Result<String, EdgeError> {
    match value {
        Value::String(value) => Ok(value.clone()),
        Value::Bool(value) => Ok(if *value { "True" } else { "False" }.to_string()),
        Value::Number(value) => {
            if let Some(value) = value.as_i64() {
                return Ok(value.to_string());
            }
            if let Some(value) = value.as_u64() {
                return Ok(value.to_string());
            }
            Err(EdgeError::UnrepresentableEdgeStringValue {
                field,
                value_type: "float",
            })
        }
        Value::Null | Value::Array(_) | Value::Object(_) => {
            Err(EdgeError::UnrepresentableEdgeStringValue {
                field,
                value_type: json_type_name(value),
            })
        }
    }
}

pub(crate) fn edge_str(value: Option<&Value>, field: &'static str) -> Result<String, EdgeError> {
    if !json_truthy(value) {
        return Ok(String::new());
    }
    let Some(value) = value else {
        return Ok(String::new());
    };
    python_str(value, field).map(|value| python_strip(&value).to_string())
}

/// Mirrors Python's cased-boundary `.title()` behavior for simple cased chars.
///
/// Accepted divergence: Rust std exposes uppercase/lowercase mappings but not
/// full Unicode titlecase data, so titlecase-only chars such as `ß` and `ǆ`
/// differ from CPython. Machine-generated activity IDs are expected to be ASCII
/// plus ordinary cased Unicode letters.
pub(crate) fn python_title(value: &str) -> String {
    let mut titled = String::new();
    let mut prev_is_cased = false;
    for ch in value.replace('_', " ").chars() {
        if char_is_cased(ch) {
            if prev_is_cased {
                titled.extend(ch.to_lowercase());
            } else {
                titled.extend(ch.to_uppercase());
            }
            prev_is_cased = true;
        } else {
            titled.push(ch);
            prev_is_cased = false;
        }
    }
    titled
}

fn char_is_cased(ch: char) -> bool {
    ch.to_lowercase().to_string() != ch.to_uppercase().to_string()
}

pub(crate) fn edge_int(value: Option<&Value>, field: &'static str) -> Result<i64, EdgeError> {
    match value {
        None | Some(Value::Null) => Ok(0),
        Some(Value::Bool(value)) => Ok(i64::from(*value)),
        Some(Value::Number(value)) => number_to_edge_int(value, field),
        Some(Value::String(value)) => {
            if value.is_empty() {
                return Ok(0);
            }
            match parse_python_int_literal(value) {
                PythonIntParse::Value(value) => Ok(value),
                PythonIntParse::Invalid => Ok(0),
                PythonIntParse::OutOfRange => Err(EdgeError::EdgeIntegerOutOfRange { field }),
            }
        }
        Some(Value::Array(_)) | Some(Value::Object(_)) => Ok(0),
    }
}

fn number_to_edge_int(value: &serde_json::Number, field: &'static str) -> Result<i64, EdgeError> {
    if let Some(value) = value.as_i64() {
        return Ok(value);
    }
    if let Some(value) = value.as_u64() {
        return i64::try_from(value).map_err(|_error| EdgeError::EdgeIntegerOutOfRange { field });
    }
    let Some(value) = value.as_f64() else {
        return Err(EdgeError::EdgeIntegerOutOfRange { field });
    };
    if value == 0.0 {
        return Ok(0);
    }
    let truncated = value.trunc();
    if truncated < i64::MIN as f64 || truncated >= 9_223_372_036_854_776_000.0 {
        return Err(EdgeError::EdgeIntegerOutOfRange { field });
    }
    Ok(truncated as i64)
}

/// Parses the numeric-string subset produced by journal JSON for Python `int()`.
///
/// Accepted divergence: CPython also accepts digit-group underscores and
/// Unicode decimal digits in strings. Those are not generated by the journal's
/// activity/event writers, and a partial clone risks adding new parser drift.
pub(crate) fn parse_python_int_literal(value: &str) -> PythonIntParse {
    let trimmed = python_strip(value);
    if trimmed.is_empty() {
        return PythonIntParse::Invalid;
    }
    let digits = trimmed
        .strip_prefix(['+', '-'])
        .filter(|rest| !rest.is_empty())
        .unwrap_or(trimmed);
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return PythonIntParse::Invalid;
    }
    match trimmed.parse::<i128>() {
        Ok(value) => match i64::try_from(value) {
            Ok(value) => PythonIntParse::Value(value),
            Err(_error) => PythonIntParse::OutOfRange,
        },
        Err(_error) => PythonIntParse::OutOfRange,
    }
}

pub(crate) fn edge_value_for_text(
    value: Option<&Value>,
    field: &'static str,
) -> Result<EdgeValue, EdgeError> {
    match value {
        None | Some(Value::Null) => Ok(EdgeValue::Null),
        Some(Value::String(value)) => Ok(EdgeValue::Text(value.clone())),
        Some(Value::Bool(value)) => Ok(EdgeValue::Text(if *value { "1" } else { "0" }.to_string())),
        Some(Value::Number(value)) => edge_value_number(value, field),
        Some(Value::Array(_)) => Err(EdgeError::UnsupportedEdgeValue {
            field,
            value_type: "array",
        }),
        Some(Value::Object(_)) => Err(EdgeError::UnsupportedEdgeValue {
            field,
            value_type: "object",
        }),
    }
}

pub(crate) fn edge_value_for_ts(
    value: Option<&Value>,
    field: &'static str,
) -> Result<EdgeValue, EdgeError> {
    match value {
        Some(Value::Bool(value)) => Ok(EdgeValue::Int(i64::from(*value))),
        _ => edge_value_for_text(value, field),
    }
}

fn edge_value_number(
    value: &serde_json::Number,
    field: &'static str,
) -> Result<EdgeValue, EdgeError> {
    if let Some(value) = value.as_i64() {
        return Ok(EdgeValue::Int(value));
    }
    if let Some(value) = value.as_u64() {
        return i64::try_from(value)
            .map(EdgeValue::Int)
            .map_err(|_error| EdgeError::EdgeIntegerOutOfRange { field });
    }
    let Some(value) = value.as_f64() else {
        return Err(EdgeError::EdgeIntegerOutOfRange { field });
    };
    Ok(EdgeValue::Float(value))
}

pub(crate) fn json_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(value) if value.as_i64().is_some() || value.as_u64().is_some() => "int",
        Value::Number(_) => "float",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

pub fn valid_edge_day(day: &str) -> bool {
    if day.len() != 8 || !day.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    match solstone_core_time::parse_day(day) {
        Some(date) => (1..=9999).contains(&date.year()),
        None => false,
    }
}

fn read_jsonl_objects(path: &Path) -> Result<Vec<JsonObject>, EdgeError> {
    let text = fs::read_to_string(path).map_err(|error| {
        EdgeError::Io(format!(
            "edge source read failed for {}: {error}",
            path.display()
        ))
    })?;
    Ok(text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            match serde_json::from_str::<Value>(trimmed) {
                Ok(Value::Object(record)) => Some(record),
                Ok(_) | Err(_) => None,
            }
        })
        .collect())
}

fn read_json_object(path: &Path, source: &'static str) -> Result<JsonObject, EdgeError> {
    let text = fs::read_to_string(path).map_err(|error| {
        EdgeError::Io(format!(
            "edge source read failed for {}: {error}",
            path.display()
        ))
    })?;
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(record)) => Ok(record),
        Ok(value) => Err(EdgeError::InvalidJsonPayload {
            source,
            value_type: json_type_name(&value),
        }),
        Err(error) => Err(EdgeError::MalformedJson {
            path: path.display().to_string(),
            error: error.to_string(),
        }),
    }
}

/// The journal's owner zone. A config that exists but does not parse fails
/// the scan rather than guessing; a missing or unknown zone falls back to this
/// computer's zone.
pub fn owner_timezone_for_journal(journal: &Path) -> Result<TimeZone, EdgeError> {
    read_journal_config(journal).map_err(|error| EdgeError::JournalConfigCorrupt {
        path: get_journal_config_path(journal),
        message: error.to_string(),
    })?;
    Ok(solstone_core_journal_config::owner_zone(journal))
}

pub(crate) fn segment_start_ts_ms(
    day: &str,
    segment: &str,
    timezone: &TimeZone,
) -> Result<i64, EdgeError> {
    let Some(times) = segment_parse(segment) else {
        return Err(EdgeError::InvalidSegmentKey(segment.to_string()));
    };
    if day.len() != 8 || !day.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(EdgeError::InvalidSegmentDay(day.to_string()));
    }
    let year = day[0..4]
        .parse::<i16>()
        .map_err(|_error| EdgeError::InvalidSegmentDay(day.to_string()))?;
    let month = day[4..6]
        .parse::<i8>()
        .map_err(|_error| EdgeError::InvalidSegmentDay(day.to_string()))?;
    let day_of_month = day[6..8]
        .parse::<i8>()
        .map_err(|_error| EdgeError::InvalidSegmentDay(day.to_string()))?;
    let Ok(date) = Date::new(year, month, day_of_month) else {
        return Err(EdgeError::InvalidSegmentDay(day.to_string()));
    };
    let field = |value: u8| i8::try_from(value).ok();
    let Some(time) = field(times.hour)
        .zip(field(times.minute))
        .zip(field(times.second))
        .and_then(|((hour, minute), second)| Time::new(hour, minute, second, 0).ok())
    else {
        return Err(EdgeError::InvalidSegmentKey(segment.to_string()));
    };
    local_timestamp_ms(timezone, date.to_datetime(time))
}

fn local_timestamp_ms(timezone: &TimeZone, local: DateTime) -> Result<i64, EdgeError> {
    match event::select_local_result(from_local(timezone, local)) {
        event::LocalSelection::EpochMillis(ts) => Ok(ts),
        event::LocalSelection::Gap => gap_pre_transition_timestamp_ms(timezone, local),
    }
}

fn gap_pre_transition_timestamp_ms(timezone: &TimeZone, local: DateTime) -> Result<i64, EdgeError> {
    for seconds in 1..=172_800 {
        let Ok(candidate) = local.checked_sub(SignedDuration::from_secs(seconds)) else {
            break;
        };
        let offset_seconds = match from_local(timezone, candidate) {
            LocalResult::Single(value) => value.offset().seconds(),
            LocalResult::Ambiguous(left, right) => {
                let selected = if left.timestamp() <= right.timestamp() {
                    left
                } else {
                    right
                };
                selected.offset().seconds()
            }
            LocalResult::None => continue,
        };
        return timestamp_with_pre_gap_offset(local, offset_seconds);
    }
    Err(EdgeError::SegmentTimestampOutOfRange)
}

fn timestamp_with_pre_gap_offset(local: DateTime, offset_seconds: i32) -> Result<i64, EdgeError> {
    const UNIX_EPOCH: DateTime = jiff::civil::date(1970, 1, 1).at(0, 0, 0, 0);
    let offset_ms = i64::from(offset_seconds)
        .checked_mul(1000)
        .ok_or(EdgeError::SegmentTimestampOutOfRange)?;
    let local_ms = i64::try_from(local.duration_since(UNIX_EPOCH).as_millis())
        .map_err(|_error| EdgeError::SegmentTimestampOutOfRange)?;
    local_ms
        .checked_sub(offset_ms)
        .ok_or(EdgeError::SegmentTimestampOutOfRange)
}

#[cfg(test)]
mod former_tests;
#[cfg(test)]
mod hidden_tests;
#[cfg(test)]
mod place_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edges::candidates::EdgeResolver;
    use crate::test_support::reserve_temp_path;
    use serde_json::json;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn temp_root(name: &str) -> PathBuf {
        reserve_temp_path(&format!("solstone-core-indexer-edges-{name}"))
    }

    fn write_json(root: &Path, rel: &str, value: Value) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("test path should have parent"))
            .expect("create parent");
        fs::write(path, serde_json::to_string(&value).expect("encode json")).expect("write json");
    }

    fn write_jsonl(root: &Path, rel: &str, values: &[Value]) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("test path should have parent"))
            .expect("create parent");
        let mut text = String::new();
        for value in values {
            text.push_str(&serde_json::to_string(value).expect("encode jsonl value"));
            text.push('\n');
        }
        fs::write(path, text).expect("write jsonl");
    }

    fn seed_entity(root: &Path, entity_id: &str, name: &str) {
        write_json(
            root,
            &format!("entities/{entity_id}/entity.json"),
            json!({"name": name, "type": "Person"}),
        );
        write_json(
            root,
            &format!("facets/work/entities/{entity_id}/entity.json"),
            json!({}),
        );
    }

    fn seed_entity_value(root: &Path, entity_id: &str, value: Value) {
        write_json(root, &format!("entities/{entity_id}/entity.json"), value);
    }

    fn row(src: &str, dst: &str, kind: &str, day: Option<&str>) -> EdgeRow {
        EdgeRow {
            src: src.to_string(),
            dst: dst.to_string(),
            kind: kind.to_string(),
            src_name: EdgeValue::Text(format!("{src} name")),
            dst_name: EdgeValue::Text(format!("{dst} name")),
            day: day.map(str::to_string),
            facet: Some("Work".to_string()),
            source: "test".to_string(),
            path: "synthetic".to_string(),
            anchor: Some("anchor".to_string()),
            label: EdgeValue::Text(String::new()),
            ts: EdgeValue::Int(0),
            weight: 1,
        }
    }

    fn edge_context(rel: &str, day: &str, facet: &str) -> EdgeContext {
        EdgeContext {
            path: rel.to_string(),
            day: day.to_string(),
            facet: facet.to_string(),
        }
    }

    #[test]
    fn day_validation_matches_python_date_bounds() {
        assert!(valid_edge_day("20240229"));
        assert!(!valid_edge_day("20230229"));
        assert!(!valid_edge_day("20240230"));
        assert!(!valid_edge_day("20241301"));
        assert!(!valid_edge_day("00000101"));
    }

    #[test]
    fn normalization_validates_whole_batch_and_swaps_undirected_names() {
        let normalized =
            normalize_edges(vec![row("zeta", "alpha", "co-present", Some("20260430"))])
                .expect("normalize valid row");
        assert_eq!(normalized[0].src, "alpha");
        assert_eq!(normalized[0].dst, "zeta");
        assert_eq!(
            normalized[0].src_name,
            EdgeValue::Text("alpha name".to_string())
        );
        assert_eq!(
            normalized[0].dst_name,
            EdgeValue::Text("zeta name".to_string())
        );
        assert_eq!(normalized[0].facet.as_deref(), Some("work"));
        assert_eq!(normalized[0].directed, 0);

        let observation = normalize_edges(vec![EdgeRow {
            src: "z_source".to_string(),
            dst: "a_target".to_string(),
            kind: "works-with".to_string(),
            src_name: EdgeValue::Null,
            dst_name: EdgeValue::Text("Target Name".to_string()),
            day: Some("20260430".to_string()),
            facet: Some("Work".to_string()),
            source: "observation".to_string(),
            path: "synthetic".to_string(),
            anchor: Some("1".to_string()),
            label: EdgeValue::Null,
            ts: EdgeValue::Int(1),
            weight: 1,
        }])
        .expect("normalize observation");
        assert_eq!(observation[0].src, "a_target");
        assert_eq!(observation[0].dst, "z_source");
        assert_eq!(
            observation[0].src_name,
            EdgeValue::Text("Target Name".to_string())
        );
        assert_eq!(observation[0].dst_name, EdgeValue::Null);

        let directed = normalize_edges(vec![row("zeta", "alpha", "mentioned", Some("20260430"))])
            .expect("normalize directed row");
        assert_eq!(directed[0].src, "zeta");
        assert_eq!(directed[0].dst, "alpha");
        assert_eq!(
            directed[0].src_name,
            EdgeValue::Text("zeta name".to_string())
        );
        assert_eq!(
            directed[0].dst_name,
            EdgeValue::Text("alpha name".to_string())
        );
        assert_eq!(directed[0].directed, 1);

        let error = normalize_edges(vec![
            row("alpha", "zeta", "co-present", Some("20260430")),
            row("alpha", "zeta", "not-a-kind", Some("20260430")),
        ])
        .expect_err("bad kind should abort batch");
        assert_eq!(error, EdgeError::UnknownKind("not-a-kind".to_string()));
    }

    #[test]
    fn normalization_rejects_bad_src_dst_and_days() {
        assert_eq!(
            normalize_edges(vec![row("", "zeta", "co-present", Some("20260430"))])
                .expect_err("missing src"),
            EdgeError::MissingSrc
        );
        assert_eq!(
            normalize_edges(vec![row("alpha", "", "co-present", Some("20260430"))])
                .expect_err("missing dst"),
            EdgeError::MissingDst
        );
        assert_eq!(
            normalize_edges(vec![row("alpha", "zeta", "co-present", Some("20240230"))])
                .expect_err("invalid day"),
            EdgeError::InvalidDay("20240230".to_string())
        );
        assert!(normalize_edges(vec![row("alpha", "zeta", "co-present", None)]).is_ok());
    }

    #[test]
    fn edge_int_coercion_matches_python_table_and_overflows_loudly() {
        let cases = [
            (Value::Null, 0),
            (json!(0), 0),
            (json!(""), 0),
            (json!(false), 0),
            (json!(true), 1),
            (json!(12), 12),
            (json!(-12), -12),
            (json!(1.9), 1),
            (json!(-1.9), -1),
            (json!("12"), 12),
            (json!(" 12 "), 12),
            (json!("12.5"), 0),
            (json!("0x10"), 0),
            (json!([]), 0),
            (json!({}), 0),
            (json!("abc"), 0),
        ];
        for (value, expected) in cases {
            assert_eq!(
                edge_int(Some(&value), "created_at"),
                Ok(expected),
                "{value}"
            );
        }
        assert_eq!(
            edge_int(Some(&json!(1e19)), "created_at"),
            Err(EdgeError::EdgeIntegerOutOfRange {
                field: "created_at"
            })
        );
        assert_eq!(
            edge_int(Some(&json!("999999999999999999999")), "created_at"),
            Err(EdgeError::EdgeIntegerOutOfRange {
                field: "created_at"
            })
        );
    }

    #[test]
    fn python_stringification_and_edge_str_keep_falsy_first_semantics() {
        assert_eq!(python_str(&json!(true), "title"), Ok("True".to_string()));
        assert_eq!(
            python_str(&json!(123), "observed_at"),
            Ok("123".to_string())
        );
        assert_eq!(edge_str(Some(&json!(false)), "title"), Ok(String::new()));
        assert_eq!(edge_str(Some(&json!(0)), "title"), Ok(String::new()));
        assert_eq!(edge_str(Some(&json!(0.0)), "title"), Ok(String::new()));
        assert_eq!(edge_str(Some(&json!([])), "title"), Ok(String::new()));
        assert_eq!(edge_str(Some(&json!({})), "title"), Ok(String::new()));
        assert_eq!(
            edge_str(Some(&json!("  named  ")), "title"),
            Ok("named".to_string())
        );
        assert_eq!(
            edge_str(Some(&json!(1.5)), "title"),
            Err(EdgeError::UnrepresentableEdgeStringValue {
                field: "title",
                value_type: "float"
            })
        );
        assert_eq!(
            edge_str(Some(&json!([1])), "title"),
            Err(EdgeError::UnrepresentableEdgeStringValue {
                field: "title",
                value_type: "array"
            })
        );
        assert_eq!(
            edge_str(Some(&json!({"a": 1})), "title"),
            Err(EdgeError::UnrepresentableEdgeStringValue {
                field: "title",
                value_type: "object"
            })
        );
    }

    #[test]
    fn python_title_matches_cased_boundary_behavior() {
        assert_eq!(python_title("edge_sync_review"), "Edge Sync Review");
        assert_eq!(python_title("don't_ship"), "Don'T Ship");
        assert_eq!(python_title("q3-plan"), "Q3-Plan");
        assert_eq!(python_title("a1b2"), "A1B2");
        assert_eq!(python_title("ünicode_thing"), "Ünicode Thing");
    }

    #[test]
    fn python_title_documents_accepted_unicode_titlecase_divergence() {
        // Known divergence: CPython returns "Ss" and "ǅungla" here.
        assert_eq!(python_title("ß"), "SS");
        assert_eq!(python_title("ǆungla"), "Ǆungla");
    }

    #[test]
    fn parse_python_int_literal_documents_accepted_string_subset() {
        // Known divergence: CPython int() accepts both of these as decimal 1000/12.
        assert!(matches!(
            parse_python_int_literal("1_000"),
            PythonIntParse::Invalid
        ));
        assert!(matches!(
            parse_python_int_literal("１２"),
            PythonIntParse::Invalid
        ));
    }

    #[test]
    fn observation_edges_preserve_skip_drop_and_passthrough_swap() {
        let root = temp_root("observation");
        let rel = "facets/work/entities/z_source/observations.jsonl";
        write_jsonl(
            &root,
            rel,
            &[
                json!({"observed_at":1777556000000_i64,"source_day":"20260430","relation":{"kind":"works-with","target_entity_id":"a_target","target_name":"Target Name","note":"Plans"}}),
                json!({"observed_at":1777556100000_i64,"source_day":"20260430","relation":{"kind":"knows","target_entity_id":null,"target_name":"Nobody","note":"drop"}}),
                json!({"observed_at":1777556150000_i64,"source_day":"20260430","relation":{"kind":"knows","target_entity_id":"","target_name":"Blank","note":"drop"}}),
                json!({"observed_at":1777556200000_i64,"source_day":"20260430","relation":{"kind":"knows","target_entity_id":"z_source","target_name":"Self","note":"skip"}}),
                json!({"observed_at":true,"source_day":"not-a-day","relation":{"kind":"reports-to","target_entity_id":"b_directed","target_name":false,"note":true}}),
            ],
        );
        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted = extract_file_edges(&root, rel, &root.join(rel), &mut resolver)
            .expect("extract observation edges");
        assert_eq!(resolver.drops(), 2);
        assert_eq!(extracted.rows.len(), 2);
        let row = &extracted.rows[0];
        assert_eq!(row.src, "a_target");
        assert_eq!(row.dst, "z_source");
        assert_eq!(row.src_name, EdgeValue::Text("Target Name".to_string()));
        assert_eq!(row.dst_name, EdgeValue::Null);
        assert_eq!(row.anchor.as_deref(), Some("1777556000000"));
        assert_eq!(row.label, EdgeValue::Text("Plans".to_string()));
        assert_eq!(row.ts, EdgeValue::Int(1777556000000));
        let directed = &extracted.rows[1];
        assert_eq!(directed.src, "z_source");
        assert_eq!(directed.dst, "b_directed");
        assert_eq!(directed.src_name, EdgeValue::Null);
        assert_eq!(directed.dst_name, EdgeValue::Text("0".to_string()));
        assert_eq!(directed.anchor.as_deref(), Some("True"));
        assert_eq!(directed.label, EdgeValue::Text("1".to_string()));
        assert_eq!(directed.ts, EdgeValue::Int(1));
        assert_eq!(directed.day, None);
        fs::remove_dir_all(root).expect("cleanup observation root");
    }

    #[test]
    fn observation_failures_are_typed_before_insert() {
        let context = edge_context(
            "facets/work/entities/z_source/observations.jsonl",
            "",
            "work",
        );
        let mut drops = crate::edges::candidates::EdgeDropCounter::default();
        let missing_kind = vec![
            json!({"relation":{"target_entity_id":"a_target"}})
                .as_object()
                .expect("object")
                .clone(),
        ];
        assert_eq!(
            observation::extract_observation_edges(&missing_kind, &context, &mut drops),
            Err(EdgeError::MissingObservationRelationKind)
        );

        let non_string_target = vec![
            json!({"relation":{"kind":"works-with","target_entity_id":123}})
                .as_object()
                .expect("object")
                .clone(),
        ];
        assert_eq!(
            observation::extract_observation_edges(&non_string_target, &context, &mut drops),
            Err(EdgeError::InvalidObservationTargetEntityId)
        );

        let container_label = vec![
            json!({"observed_at":1,"relation":{"kind":"works-with","target_entity_id":"a_target","note":{"bad":true}}})
                .as_object()
                .expect("object")
                .clone(),
        ];
        assert!(matches!(
            observation::extract_observation_edges(&container_label, &context, &mut drops),
            Err(EdgeError::UnsupportedEdgeValue {
                field: "label",
                value_type: "object"
            })
        ));
    }

    #[test]
    fn a_hidden_activity_keeps_no_edges_and_its_visible_sibling_keeps_its_own() {
        let rel = "facets/work/activities/20260430.jsonl";
        let context = edge_context(rel, "20260430", "work");
        let record = |id: &str, hidden: bool| {
            json!({
                "id": id,
                "title": id,
                "created_at": 1777554000000_i64,
                "hidden": hidden,
                "participation": [
                    {"role": "attendee", "entity_id": "edge_zoe"},
                    {"role": "attendee", "entity_id": "edge_ada"}
                ],
            })
            .as_object()
            .expect("object")
            .clone()
        };
        let rows = activity::extract_activity_edges(
            &[record("shown", false), record("muted", true)],
            &context,
            &mut EdgeResolver::new(Path::new("/nonexistent")),
        )
        .expect("activity edges");
        assert!(!rows.is_empty());
        assert!(
            rows.iter()
                .all(|row| row.anchor.as_deref() != Some("muted")),
            "{rows:?}"
        );
        assert!(
            rows.iter()
                .any(|row| row.anchor.as_deref() == Some("shown"))
        );
        let none = activity::extract_activity_edges(
            &[record("muted", true)],
            &context,
            &mut EdgeResolver::new(Path::new("/nonexistent")),
        )
        .expect("hidden only");
        assert!(none.is_empty(), "{none:?}");
    }

    #[test]
    fn activity_edges_cover_participation_story_relations_and_titles() {
        let rel = "facets/work/activities/20260430.jsonl";
        let context = edge_context(rel, "20260430", "work");
        let rows = activity::extract_activity_edges(
            &[json!({
                "id":"story-commitments-1",
                "created_at":1777554000000_i64,
                "activity":"don't_ship",
                "participation":[
                    {"role":"attendee","entity_id":"edge_zoe"},
                    {"role":"attendee","entity_id":"edge_ada"},
                    {"role":"attendee","entity_id":"edge_mike"},
                    {"role":"attendee","entity_id":"edge_ada"},
                    {"role":"mentioned","entity_id":"edge_tessa"}
                ],
                "relations":[{"from":"Zoe Edge","to":"Ada Edge","from_entity_id":"edge_zoe","to_entity_id":"edge_ada","kind":"works-with","note":"Runs planning together","quote":"Let's pair on this"}]
            })
            .as_object()
            .expect("object")
            .clone()],
            &context,
            &mut EdgeResolver::new(Path::new("/nonexistent")),
        )
        .expect("activity edges");
        let summary: Vec<_> = rows
            .iter()
            .map(|row| {
                (
                    row.source.as_str(),
                    row.src.as_str(),
                    row.dst.as_str(),
                    row.kind.as_str(),
                    row.src_name.clone(),
                    row.dst_name.clone(),
                    row.anchor.as_deref(),
                    row.label.clone(),
                    row.ts.clone(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                (
                    "participation",
                    "edge_zoe",
                    "edge_ada",
                    "attended-with",
                    EdgeValue::Null,
                    EdgeValue::Null,
                    Some("story-commitments-1"),
                    EdgeValue::Text("Don'T Ship".to_string()),
                    EdgeValue::Int(1777554000000),
                ),
                (
                    "participation",
                    "edge_zoe",
                    "edge_mike",
                    "attended-with",
                    EdgeValue::Null,
                    EdgeValue::Null,
                    Some("story-commitments-1"),
                    EdgeValue::Text("Don'T Ship".to_string()),
                    EdgeValue::Int(1777554000000),
                ),
                (
                    "participation",
                    "edge_ada",
                    "edge_mike",
                    "attended-with",
                    EdgeValue::Null,
                    EdgeValue::Null,
                    Some("story-commitments-1"),
                    EdgeValue::Text("Don'T Ship".to_string()),
                    EdgeValue::Int(1777554000000),
                ),
                (
                    "relation",
                    "edge_zoe",
                    "edge_ada",
                    "works-with",
                    EdgeValue::Text("Zoe Edge".to_string()),
                    EdgeValue::Text("Ada Edge".to_string()),
                    Some("story-commitments-1"),
                    EdgeValue::Text("Runs planning together — \"Let's pair on this\"".to_string()),
                    EdgeValue::Int(1777554000000),
                ),
            ]
        );

        let untitled = activity::extract_activity_edges(
            &[json!({
                "id":"edge_sync_review",
                "activity":"   ",
                "participation":[
                    {"role":"attendee","entity_id":"a"},
                    {"role":"attendee","entity_id":"b"}
                ]
            })
            .as_object()
            .expect("object")
            .clone()],
            &context,
            &mut EdgeResolver::new(Path::new("/nonexistent")),
        )
        .expect("untitled activity edges");
        assert_eq!(
            untitled[0].label,
            EdgeValue::Text("untitled activity".to_string())
        );
    }

    #[test]
    fn activity_edges_cover_participation_excludes_heard_role() {
        let rel = "facets/work/activities/20260430.jsonl";
        let context = edge_context(rel, "20260430", "work");

        // 1. One attendee pair plus a heard entity id: attended-with rows exist only between attendees
        let rows1 = activity::extract_activity_edges(
            &[json!({
                "id": "act-1",
                "created_at": 1777554000000_i64,
                "activity": "meeting",
                "participation": [
                    {"role": "attendee", "entity_id": "edge_zoe"},
                    {"role": "attendee", "entity_id": "edge_ada"},
                    {"role": "heard", "entity_id": "edge_heidi"},
                ],
            })
            .as_object()
            .unwrap()
            .clone()],
            &context,
            &mut EdgeResolver::new(Path::new("/nonexistent")),
        )
        .expect("activity edges");

        let attended_with1: Vec<_> = rows1.iter().filter(|r| r.kind == "attended-with").collect();
        assert_eq!(attended_with1.len(), 1);
        assert_eq!(attended_with1[0].src, "edge_zoe");
        assert_eq!(attended_with1[0].dst, "edge_ada");
        assert!(
            !rows1
                .iter()
                .any(|r| r.src == "edge_heidi" || r.dst == "edge_heidi")
        );

        // 2. Two heard ids and no second attendee: emit no attended-with row
        let rows2 = activity::extract_activity_edges(
            &[json!({
                "id": "act-2",
                "created_at": 1777554000000_i64,
                "activity": "conversation",
                "participation": [
                    {"role": "attendee", "entity_id": "edge_zoe"},
                    {"role": "heard", "entity_id": "edge_heidi"},
                    {"role": "heard", "entity_id": "edge_henry"},
                ],
            })
            .as_object()
            .unwrap()
            .clone()],
            &context,
            &mut EdgeResolver::new(Path::new("/nonexistent")),
        )
        .expect("activity edges");

        let attended_with2: Vec<_> = rows2.iter().filter(|r| r.kind == "attended-with").collect();
        assert!(attended_with2.is_empty());
    }

    #[test]
    fn legacy_event_edges_skip_only_unoccurred_schedule_rows() {
        let root = temp_root("event-plans");
        write_json(
            &root,
            "config/journal.json",
            json!({"identity":{"timezone":"UTC"}}),
        );
        seed_entity(&root, "ada", "Ada Vale");
        seed_entity(&root, "mina", "Mina Ray");
        let context = edge_context("facets/work/events/20260416.jsonl", "20260416", "work");
        let mut resolver = EdgeResolver::new(&root);
        let entries = [
            json!({"title":"retired plan","agent":"schedule","occurred":false,"start":"999999999999999999999"}),
            json!({"title":"timeline history","agent":"timeline","occurred":false}),
            json!({"title":"flow history","agent":"flow","occurred":false}),
            json!({"title":"graph history","agent":"knowledge_graph","occurred":false}),
            json!({"title":"unspecified agent","occurred":false}),
            json!({"title":"occurred schedule","agent":"schedule","occurred":true}),
            json!({"title":"unspecified occurrence","agent":"schedule"}),
            json!({"title":"string occurrence","agent":"schedule","occurred":"false"}),
        ]
        .into_iter()
        .map(|entry| {
            let mut entry = entry.as_object().unwrap().clone();
            entry.insert("participants".to_string(), json!(["Ada Vale", "Mina Ray"]));
            entry
        })
        .collect::<Vec<_>>();

        let rows = event::extract_event_edges(&entries, &context, &mut resolver).unwrap();
        assert_eq!(
            rows.iter().map(|row| row.label.clone()).collect::<Vec<_>>(),
            [
                "timeline history",
                "flow history",
                "graph history",
                "unspecified agent",
                "occurred schedule",
                "unspecified occurrence",
                "string occurrence",
            ]
            .map(|label| EdgeValue::Text(label.to_string()))
        );
        assert!(rows.iter().all(|row| row.kind == "attended-with"
            && row.source == "event-legacy"
            && row.src == "ada"
            && row.dst == "mina"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn event_edges_use_shared_title_stringification_and_surface_errors() {
        let root = temp_root("event");
        write_json(
            &root,
            "config/journal.json",
            json!({"identity":{"timezone":"Asia/Tokyo"}}),
        );
        seed_entity(&root, "zoe", "Zoe Vale");
        seed_entity(&root, "mina", "Mina Ray");
        seed_entity(&root, "ada", "Ada Vale");
        let context = edge_context("facets/work/events/20260430.jsonl", "20260430", "work");
        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();

        let rows = event::extract_event_edges(
            &[
                json!({"title":123,"start":"01:02:03","participants":[" Zoe Vale ","Mina Ray","Ada Vale","mina ray","Unknown"]})
                    .as_object()
                    .expect("object")
                    .clone(),
                json!({"title":"","participants":["Zoe Vale","Mina Ray"]})
                    .as_object()
                    .expect("object")
                    .clone(),
            ],
            &context,
            &mut resolver,
        )
        .expect("event edges");
        let summary: Vec<_> = rows
            .iter()
            .map(|row| {
                (
                    row.source.as_str(),
                    row.src.as_str(),
                    row.dst.as_str(),
                    row.kind.as_str(),
                    row.src_name.clone(),
                    row.dst_name.clone(),
                    row.anchor.as_deref(),
                    row.label.clone(),
                )
            })
            .collect();
        // 01:02:03 on 2026-04-30 in Tokyo, the journal's zone.
        assert!(
            rows.iter()
                .all(|row| row.ts == EdgeValue::Int(1_777_474_800_000 + 3_723_000))
        );
        assert_eq!(
            summary,
            vec![
                (
                    "event-legacy",
                    "zoe",
                    "mina",
                    "attended-with",
                    EdgeValue::Text("Zoe Vale".to_string()),
                    EdgeValue::Text("Mina Ray".to_string()),
                    Some(""),
                    EdgeValue::Text("123".to_string()),
                ),
                (
                    "event-legacy",
                    "zoe",
                    "ada",
                    "attended-with",
                    EdgeValue::Text("Zoe Vale".to_string()),
                    EdgeValue::Text("Ada Vale".to_string()),
                    Some(""),
                    EdgeValue::Text("123".to_string()),
                ),
                (
                    "event-legacy",
                    "mina",
                    "ada",
                    "attended-with",
                    EdgeValue::Text("Mina Ray".to_string()),
                    EdgeValue::Text("Ada Vale".to_string()),
                    Some(""),
                    EdgeValue::Text("123".to_string()),
                ),
            ]
        );

        let float_title = [json!({"title":1.5,"participants":["Zoe Vale","Mina Ray"]})
            .as_object()
            .expect("object")
            .clone()];
        assert_eq!(
            event::extract_event_edges(&float_title, &context, &mut resolver),
            Err(EdgeError::UnrepresentableEdgeStringValue {
                field: "title",
                value_type: "float"
            })
        );

        let container_title = [json!({"title":[1],"participants":["Zoe Vale","Mina Ray"]})
            .as_object()
            .expect("object")
            .clone()];
        assert_eq!(
            event::extract_event_edges(&container_title, &context, &mut resolver),
            Err(EdgeError::UnrepresentableEdgeStringValue {
                field: "title",
                value_type: "array"
            })
        );
        fs::remove_dir_all(root).expect("cleanup event root");
    }

    #[test]
    fn copresence_extracts_pairs_without_deduping_resolved_entries() {
        let root = temp_root("copresence");
        seed_entity(&root, "alice", "Alice Edge");
        seed_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write_jsonl(
            &root,
            rel,
            &[
                json!({"name":" Alice Edge ","segments":["s1","s2"]}),
                json!({"name":"Alice Edge","segments":["s1"]}),
                json!({"name":"Bob Edge","segments":["s1","s2"]}),
            ],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join(rel), &mut resolver).expect("extract edges");
        assert_eq!(resolver.drops(), 0);
        assert_eq!(extracted.rows.len(), 2);
        assert_eq!(extracted.rows[0].src, "alice");
        assert_eq!(extracted.rows[0].dst, "bob");
        assert_eq!(extracted.rows[0].anchor.as_deref(), Some("s1"));
        assert_eq!(extracted.rows[0].weight, 2);
        assert_eq!(
            extracted.rows[0].src_name,
            EdgeValue::Text("Alice Edge".to_string())
        );
        assert_eq!(extracted.rows[0].label, EdgeValue::Text(String::new()));
        assert_eq!(extracted.rows[0].ts, EdgeValue::Int(0));
        assert_eq!(extracted.rows[1].src, "alice");
        assert_eq!(extracted.rows[1].dst, "bob");
        assert_eq!(extracted.rows[1].weight, 1);
        fs::remove_dir_all(root).expect("cleanup copresence root");
    }

    #[test]
    fn copresence_emits_no_edges_without_shared_segments() {
        let root = temp_root("copresence-no-shared");
        seed_entity(&root, "alice", "Alice Edge");
        seed_entity(&root, "bob", "Bob Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write_jsonl(
            &root,
            rel,
            &[
                json!({"name":"Alice Edge","segments":["s1"]}),
                json!({"name":"Bob Edge","segments":["s2"]}),
            ],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join(rel), &mut resolver).expect("extract edges");
        assert_eq!(resolver.drops(), 0);
        assert!(extracted.rows.is_empty());
        fs::remove_dir_all(root).expect("cleanup no shared root");
    }

    #[test]
    fn copresence_filters_inputs_and_counts_resolution_drops() {
        let root = temp_root("copresence-drops");
        seed_entity(&root, "alice", "Alice Edge");
        let rel = "facets/work/entities/20260304.jsonl";
        write_jsonl(
            &root,
            rel,
            &[
                json!({"name":"","segments":["s1"]}),
                json!({"name":"No Match","segments":["s1"]}),
                json!({"name":"Alice Edge","segments":[]}),
                json!({"name":"Alice Edge","segments":["s1"]}),
            ],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join(rel), &mut resolver).expect("extract edges");
        assert_eq!(resolver.drops(), 1);
        assert!(extracted.rows.is_empty());
        fs::remove_dir_all(root).expect("cleanup copresence drops root");
    }

    #[test]
    fn invalid_segment_guard_skips_before_reading() {
        let root = temp_root("invalid-segment");
        let rel = "facets/999999_300/entities/20260304.jsonl";
        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted = extract_file_edges(&root, rel, &root.join(rel), &mut resolver)
            .expect("invalid segment is a skipped result");
        assert_eq!(extracted.invalid_segment.as_deref(), Some("999999_300"));
        assert!(extracted.rows.is_empty());
        assert_eq!(resolver.drops(), 0);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn segment_start_uses_the_owner_zone_with_gap_semantics_and_host_fallback() {
        let configured = temp_root("configured-timezone");
        write_json(
            &configured,
            "config/journal.json",
            json!({"identity":{"timezone":"America/Denver"}}),
        );
        let timezone = owner_timezone_for_journal(&configured).expect("read configured timezone");
        assert_eq!(
            segment_start_ts_ms("20260308", "023000_300", &timezone)
                .expect("compute denver spring gap timestamp"),
            1_772_962_200_000
        );
        assert_eq!(
            segment_start_ts_ms("20261101", "013000_300", &timezone)
                .expect("compute denver fall ambiguous timestamp"),
            1_793_518_200_000
        );

        let fallback = temp_root("host-timezone");
        assert_eq!(
            owner_timezone_for_journal(&fallback).expect("read missing config defaults"),
            solstone_core_journal_config::host_zone()
        );
        let invalid = temp_root("invalid-timezone");
        write_json(
            &invalid,
            "config/journal.json",
            json!({"identity":{"timezone":"Not/A_Zone"}}),
        );
        assert_eq!(
            owner_timezone_for_journal(&invalid).expect("read invalid zone config"),
            solstone_core_journal_config::host_zone()
        );
        let corrupt = temp_root("corrupt-timezone");
        let corrupt_path = corrupt.join("config").join("journal.json");
        fs::create_dir_all(corrupt_path.parent().expect("config parent"))
            .expect("create corrupt config parent");
        fs::write(&corrupt_path, b"{\"identity\":{\"timezone\":NaN}}")
            .expect("write corrupt config");
        let error = owner_timezone_for_journal(&corrupt).expect_err("NaN config must fail");
        assert!(matches!(
            error,
            EdgeError::JournalConfigCorrupt { ref path, ref message }
                if path == &corrupt_path && message.starts_with("your settings file")
        ));

        let unreadable = temp_root("directory-timezone");
        let unreadable_path = unreadable.join("config").join("journal.json");
        fs::create_dir_all(&unreadable_path).expect("create directory config fixture");
        assert!(matches!(
            owner_timezone_for_journal(&unreadable),
            Err(EdgeError::JournalConfigCorrupt { path, .. }) if path == unreadable_path
        ));

        fs::remove_dir_all(configured).expect("cleanup configured timezone root");
        let _ = fs::remove_dir_all(fallback);
        fs::remove_dir_all(invalid).expect("cleanup invalid timezone root");
        fs::remove_dir_all(corrupt).expect("cleanup corrupt timezone root");
        fs::remove_dir_all(unreadable).expect("cleanup directory timezone root");
    }

    #[test]
    fn whole_file_json_loader_reports_file_level_failures() {
        let root = temp_root("whole-json-failure");
        let rel = "20260430/default/090000_300/talents/documents.json";
        let path = root.join("chronicle").join(rel);
        fs::create_dir_all(path.parent().expect("documents path should have parent"))
            .expect("create documents parent");
        fs::write(&path, "{not json").expect("write malformed json");

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        assert!(matches!(
            extract_file_edges(&root, rel, &path, &mut resolver),
            Err(EdgeError::MalformedJson { .. })
        ));

        fs::write(&path, "[]").expect("write non-object json");
        resolver.begin_file();
        assert_eq!(
            extract_file_edges(&root, rel, &path, &mut resolver).expect_err("reject non-object"),
            EdgeError::InvalidJsonPayload {
                source: "documents",
                value_type: "array"
            }
        );
        fs::remove_dir_all(root).expect("cleanup whole-json-failure root");
    }

    #[test]
    fn screen_edges_match_messaging_and_calendar_parity_details() {
        let root = temp_root("screen");
        // Fixture segment keys are UTC wall time; the journal says so.
        write_json(
            &root,
            "config/journal.json",
            json!({"identity":{"timezone":"UTC"}}),
        );
        seed_entity(&root, "edge_ada", "Ada Edge");
        seed_entity(&root, "edge_bob", "Bob Edge");
        seed_entity(&root, "edge_cora", "Cora Edge");
        let rel = "20260430/default/090000_300/screen.jsonl";
        write_jsonl(
            &root,
            &format!("chronicle/{rel}"),
            &[
                json!({"content":{"messaging":{"view":"conversation","app":"Chat","thread":"Alpha","messages":[
                    {"sender":"Ada Edge","timestamp":7,"subject":"S","text":"Hello"},
                    {"sender":"Ada Edge","timestamp":7,"subject":"S","text":"Hello"},
                    {"sender":"Ada Edge","timestamp":"7","subject":"S","text":"Hello"},
                    {"sender":"Bob Edge","timestamp":8,"subject":"S","text":"Hi"}
                ]}}}),
                json!({"content":{"calendar":{"app":"Calendar","events":[
                    {"title":"Planning","start":"2026-05-01T09:00:00","end":"2026-05-01T10:00:00","calendar":"Work","guests":["Ada Edge","Bob Edge"]},
                    {"title":"Planning","start":"2026-05-01T09:00:00","end":"2026-05-01T10:00:00","calendar":"Work","guests":["Bob Edge","Cora Edge"]}
                ]}}}),
            ],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join("chronicle").join(rel), &mut resolver)
                .expect("extract screen edges");
        assert!(extracted.warnings.is_empty());
        assert_eq!(resolver.drops(), 0);
        assert_eq!(extracted.rows.len(), 2);

        let messaging = &extracted.rows[0];
        assert_eq!(messaging.kind, "messaged-with");
        assert_eq!(messaging.src, "edge_ada");
        assert_eq!(messaging.dst, "edge_bob");
        assert_eq!(messaging.source, "messaging");
        assert_eq!(
            messaging.anchor.as_deref(),
            Some("20260430/default/090000_300")
        );
        assert_eq!(messaging.label, EdgeValue::Text("Alpha".to_string()));
        assert_eq!(messaging.ts, EdgeValue::Int(1_777_539_600_000));
        assert_eq!(messaging.weight, 3);

        let calendar = &extracted.rows[1];
        assert_eq!(calendar.kind, "scheduled-with");
        assert_eq!(calendar.src, "edge_bob");
        assert_eq!(calendar.dst, "edge_cora");
        assert_eq!(calendar.source, "calendar");
        assert_eq!(calendar.day.as_deref(), Some("20260501"));
        assert_eq!(calendar.facet.as_deref(), Some(""));
        assert_eq!(calendar.label, EdgeValue::Text("Planning".to_string()));
        assert_eq!(calendar.weight, 1);
        fs::remove_dir_all(root).expect("cleanup screen root");
    }

    #[test]
    fn a_screen_calendar_guest_links_only_to_a_person_named_in_full() {
        let root = temp_root("screen-calendar-first-name");
        write_json(
            &root,
            "config/journal.json",
            json!({"identity":{"timezone":"UTC"}}),
        );
        seed_entity(&root, "edge_ada", "Ada Edge");
        seed_entity(&root, "edge_sam", "Sam Rivera");
        let rel = "20260430/default/093000_300/screen.jsonl";
        write_jsonl(
            &root,
            &format!("chronicle/{rel}"),
            &[json!({"content":{"calendar":{"app":"Calendar","events":[
                {"title":"Planning","start":"2026-05-01T09:00:00","end":"2026-05-01T10:00:00","calendar":"Work","guests":["Ada Edge","Sam"]},
                {"title":"Review","start":"2026-05-01T11:00:00","end":"2026-05-01T12:00:00","calendar":"Work","guests":["ada edge","Sam Rivera"]}
            ]}}})],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join("chronicle").join(rel), &mut resolver)
                .expect("extract screen edges");
        let linked = extracted
            .rows
            .iter()
            .map(|row| (row.src.as_str(), row.dst.as_str(), &row.label))
            .collect::<Vec<_>>();
        assert_eq!(
            linked,
            [(
                "edge_ada",
                "edge_sam",
                &EdgeValue::Text("Review".to_string())
            )]
        );
        fs::remove_dir_all(root).expect("cleanup screen root");
    }

    #[test]
    fn screen_messaging_timestamp_key_matches_python_numeric_equality() {
        let root = temp_root("screen-timestamp-key");
        seed_entity(&root, "edge_ada", "Ada Edge");
        seed_entity(&root, "edge_bob", "Bob Edge");
        let rel = "20260430/default/091000_300/screen.jsonl";
        write_jsonl(
            &root,
            &format!("chronicle/{rel}"),
            &[
                json!({"content":{"messaging":{"view":"conversation","app":"Chat","thread":"Numeric","messages":[
                    {"sender":"Ada Edge","timestamp":1,"subject":"S","text":"Same"},
                    {"sender":"Ada Edge","timestamp":1.0,"subject":"S","text":"Same"},
                    {"sender":"Ada Edge","timestamp":true,"subject":"S","text":"Same"},
                    {"sender":"Ada Edge","timestamp":1.5,"subject":"S","text":"Same"},
                    {"sender":"Bob Edge","timestamp":2,"subject":"S","text":"Reply"}
                ]}}}),
            ],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join("chronicle").join(rel), &mut resolver)
                .expect("extract numeric timestamp messaging edges");
        assert!(extracted.warnings.is_empty());
        assert_eq!(extracted.rows.len(), 1);
        let row = &extracted.rows[0];
        assert_eq!(row.kind, "messaged-with");
        assert_eq!(row.src, "edge_ada");
        assert_eq!(row.dst, "edge_bob");
        assert_eq!(row.label, EdgeValue::Text("Numeric".to_string()));
        assert_eq!(row.weight, 3);
        fs::remove_dir_all(root).expect("cleanup screen timestamp key root");
    }

    #[test]
    fn document_edges_dedupe_by_resolved_id_and_keep_first_name() {
        let root = temp_root("document");
        // Fixture segment keys are UTC wall time; the journal says so.
        write_json(
            &root,
            "config/journal.json",
            json!({"identity":{"timezone":"UTC"}}),
        );
        seed_entity_value(
            &root,
            "edge_ada",
            json!({"name":"Ada Edge","type":"Person","aka":["A. Edge"]}),
        );
        seed_entity(&root, "edge_byron", "Byron Edge");
        let rel = "20260430/default/090000_300/talents/documents.json";
        write_json(
            &root,
            &format!("chronicle/{rel}"),
            json!({"parties":[
                {"name":" A. Edge "},
                {"name":"Ada Edge"},
                {"name":"Byron Edge"}
            ]}),
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join("chronicle").join(rel), &mut resolver)
                .expect("extract document edges");
        assert_eq!(extracted.rows.len(), 1);
        let row = &extracted.rows[0];
        assert_eq!(row.kind, "party-of");
        assert_eq!(row.src, "edge_ada");
        assert_eq!(row.dst, "edge_byron");
        assert_eq!(row.src_name, EdgeValue::Text("A. Edge".to_string()));
        assert_eq!(row.dst_name, EdgeValue::Text("Byron Edge".to_string()));
        assert_eq!(row.facet.as_deref(), Some(""));
        assert_eq!(row.ts, EdgeValue::Int(1_777_539_600_000));
        fs::remove_dir_all(root).expect("cleanup document root");
    }

    #[test]
    fn speaker_edges_emit_spoke_with_only_for_admitted_people() {
        let root = temp_root("speaker-spoke");
        // Fixture segment keys are UTC wall time; the journal says so.
        write_json(
            &root,
            "config/journal.json",
            json!({"identity":{"timezone":"UTC"}}),
        );
        seed_entity_value(
            &root,
            "speaker_a",
            json!({"name":"Ada Speaker","type":"Person"}),
        );
        seed_entity_value(
            &root,
            "speaker_b",
            json!({"name":"Bea Speaker","type":"Person"}),
        );
        seed_entity_value(
            &root,
            "speaker_2",
            json!({"name":"Speaker 2","type":"Person"}),
        );
        seed_entity_value(
            &root,
            "speaker_tool",
            json!({"name":"Speaker Tool","type":"Tool"}),
        );
        seed_entity_value(
            &root,
            "speaker_blocked",
            json!({"name":"Speaker Blocked","type":"Person","blocked":true}),
        );
        seed_entity_value(
            &root,
            "candidate",
            json!({"name":"Carol Candidate","type":"Person"}),
        );
        write_jsonl(
            &root,
            "chronicle/20260430/default/120000_300/audio.jsonl",
            &[json!({"start":"00:00:00","text":"Hello"})],
        );
        let rel = "20260430/default/120000_300/talents/speaker_labels.json";
        write_json(
            &root,
            &format!("chronicle/{rel}"),
            json!({"labels":[
                {"method":"user_assigned","confidence":"high","speaker":"speaker_b","sentence_id":1},
                {"method":"user_assigned","confidence":"high","speaker":"speaker_a","sentence_id":2},
                {"method":"user_assigned","confidence":"high","speaker":"speaker_tool","sentence_id":3},
                {"method":"user_assigned","confidence":"high","speaker":"speaker_2","sentence_id":4},
                {"method":"user_assigned","confidence":"high","speaker":"speaker_blocked","sentence_id":5},
                {"method":"acoustic","confidence":"medium","speaker":"candidate","sentence_id":6},
                {"method":"acoustic","confidence":"medium","speaker":null,"candidate":"candidate","sentence_id":7},
                {"method":"user_assigned","confidence":"high","speaker":"","sentence_id":8},
                {"speaker":123,"sentence_id":9}
            ]}),
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join("chronicle").join(rel), &mut resolver)
                .expect("extract speaker spoke edges");
        assert!(extracted.warnings.is_empty());
        assert_eq!(extracted.rows.len(), 1);
        let row = &extracted.rows[0];
        assert_eq!(row.kind, "spoke-with");
        assert_eq!(row.src, "speaker_a");
        assert_eq!(row.dst, "speaker_b");
        assert_eq!(row.source, "speaker");
        assert_eq!(row.directed, 0);
        assert_eq!(row.ts, EdgeValue::Int(1_777_550_400_000));
        fs::remove_dir_all(root).expect("cleanup speaker spoke root");
    }

    #[test]
    fn speaker_edges_do_not_emit_transcript_mentions_for_entity_names_or_contractions() {
        let root = temp_root("speaker-no-mentions");
        seed_entity_value(
            &root,
            "edge_speaker",
            json!({"name":"Alice Speaker","type":"Person","aka":["Captain A"]}),
        );
        seed_entity_value(
            &root,
            "edge_partner",
            json!({"name":"Bob Speaker","type":"Person"}),
        );
        seed_entity_value(
            &root,
            "edge_target",
            json!({"name":"Cora Target","type":"Person","aka":["Project Zephyr"]}),
        );
        seed_entity_value(&root, "don", json!({"name":"Don","type":"Person"}));
        seed_entity_value(&root, "just", json!({"name":"just","type":"Tool"}));
        let rel = "20260430/default/120000_300/talents/speaker_labels.json";
        write_json(
            &root,
            &format!("chronicle/{rel}"),
            json!({"labels":[
                {"method":"user_assigned","confidence":"high","speaker":"edge_speaker","sentence_id":1},
                {"method":"user_assigned","confidence":"high","speaker":"edge_partner","sentence_id":2}
            ]}),
        );
        write_jsonl(
            &root,
            "chronicle/20260430/default/120000_300/audio.jsonl",
            &[
                json!({"header":true}),
                json!({"text":"I don't just think Project Zephyr met Cora Target."}),
                json!({"text":"We don't need just that either."}),
            ],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join("chronicle").join(rel), &mut resolver)
                .expect("extract speaker edges");
        assert!(extracted.warnings.is_empty());
        assert_eq!(extracted.rows.len(), 1);
        assert_eq!(extracted.rows[0].kind, "spoke-with");
        assert_eq!(extracted.rows[0].src, "edge_partner");
        assert_eq!(extracted.rows[0].dst, "edge_speaker");
        assert!(extracted.rows.iter().all(|row| row.kind != "mentioned"));
        fs::remove_dir_all(root).expect("cleanup speaker no-mentions root");
    }

    #[test]
    fn speaker_edges_emit_no_transcript_warnings_when_audio_is_absent() {
        let root = temp_root("speaker-no-transcript-warnings");
        seed_entity_value(&root, "edge_a", json!({"name":"Alice One","type":"Person"}));
        seed_entity_value(&root, "edge_b", json!({"name":"Bob Two","type":"Person"}));
        let rel = "20260430/default/121000_300/talents/speaker_labels.json";
        write_json(
            &root,
            &format!("chronicle/{rel}"),
            json!({"labels":[
                {"method":"user_assigned","confidence":"high","speaker":"edge_a","sentence_id":1},
                {"method":"user_assigned","confidence":"high","speaker":"edge_b","sentence_id":2}
            ]}),
        );
        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join("chronicle").join(rel), &mut resolver)
                .expect("extract without transcript");
        assert!(extracted.warnings.is_empty());
        assert_eq!(extracted.rows.len(), 1);
        assert_eq!(extracted.rows[0].kind, "spoke-with");
        fs::remove_dir_all(root).expect("cleanup speaker no-warning root");
    }

    #[test]
    fn messaging_me_resolves_to_principal_while_copresence_and_document_stay_isolated() {
        let root = temp_root("messaging-me-isolation");
        seed_entity_value(
            &root,
            "owner_alice",
            json!({"name":"Alice Owner","type":"Person","is_principal":true}),
        );
        seed_entity_value(
            &root,
            "bob",
            json!({"name":"Bob Colleague","type":"Person"}),
        );
        seed_entity_value(&root, "me", json!({"name":"Me","type":"Person"}));
        write_json(
            &root,
            "facets/work/entities/owner_alice/entity.json",
            json!({}),
        );
        write_json(&root, "facets/work/entities/bob/entity.json", json!({}));

        // Screen messaging resolves "Me" -> owner_alice (ignoring entities/me), with Null names.
        let screen_rel = "20260430/default/120000_300/screen.jsonl";
        write_jsonl(
            &root,
            &format!("chronicle/{screen_rel}"),
            &[json!({
                "content": {
                    "messaging": {
                        "view": "conversation",
                        "app": "Messages",
                        "thread": "Bob",
                        "messages": [
                            {"sender": "Me", "timestamp": 1, "text": "hi"},
                            {"sender": "Bob Colleague", "timestamp": 2, "text": "hey"}
                        ]
                    }
                }
            })],
        );
        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let screen = extract_file_edges(
            &root,
            screen_rel,
            &root.join("chronicle").join(screen_rel),
            &mut resolver,
        )
        .expect("screen edges");
        assert_eq!(screen.rows.len(), 1);
        assert_eq!(screen.rows[0].kind, "messaged-with");
        assert_eq!(screen.rows[0].src, "bob");
        assert_eq!(screen.rows[0].dst, "owner_alice");
        assert_eq!(screen.rows[0].src_name, EdgeValue::Null);
        assert_eq!(screen.rows[0].dst_name, EdgeValue::Null);

        // Facet-scoped copresence does NOT remap "Me" to owner_alice or store src_name = "Me".
        let cop_rel = "facets/work/entities/20260430.jsonl";
        write_jsonl(
            &root,
            cop_rel,
            &[
                json!({"name": "Me", "segments": ["s1"]}),
                json!({"name": "Bob Colleague", "segments": ["s1"]}),
            ],
        );
        resolver.begin_file();
        let cop = extract_file_edges(&root, cop_rel, &root.join(cop_rel), &mut resolver)
            .expect("copresence edges");
        assert!(
            cop.rows.is_empty(),
            "copresence must not map 'Me' onto owner_alice: {:?}",
            cop.rows
        );

        // Document parties do NOT remap "I" onto owner_alice.
        let doc_rel = "20260430/default/120000_300/talents/documents.json";
        write_json(
            &root,
            &format!("chronicle/{doc_rel}"),
            json!({"parties": [{"name": "I"}, {"name": "Bob Colleague"}]}),
        );
        resolver.begin_file();
        let doc = extract_file_edges(
            &root,
            doc_rel,
            &root.join("chronicle").join(doc_rel),
            &mut resolver,
        )
        .expect("document edges");
        assert!(
            doc.rows.is_empty(),
            "document parties must not map 'I' onto owner_alice: {:?}",
            doc.rows
        );

        fs::remove_dir_all(root).expect("cleanup messaging isolation root");
    }

    #[test]
    fn streamless_named_stream_tombstoned_activity_omits_edges_while_live_sibling_stays() {
        let root =
            std::env::temp_dir().join(format!("solstone-edges-streamless-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("chronicle/20260430/phone/090000_300")).unwrap();
        fs::create_dir_all(root.join("chronicle/20260430/phone/090500_300")).unwrap();
        fs::write(
            root.join("chronicle/20260430/phone/090500_300/tombstone.json"),
            b"{}",
        )
        .unwrap();
        let rel = "facets/work/activities/20260430.jsonl";
        write_jsonl(
            &root,
            rel,
            &[
                json!({
                    "id": "kept_narrowed",
                    "title": "Kept",
                    "created_at": 1777554000000_i64,
                    "segments": ["090000_300"],
                    "participation": [
                        {"role": "attendee", "entity_id": "edge_zoe"},
                        {"role": "attendee", "entity_id": "edge_ada"}
                    ],
                }),
                json!({
                    "id": "gone_streamless",
                    "title": "Gone",
                    "created_at": 1777554000000_i64,
                    "segments": ["090000_300", "090500_300"],
                    "participation": [
                        {"role": "attendee", "entity_id": "edge_zoe"},
                        {"role": "attendee", "entity_id": "edge_bob"}
                    ],
                }),
            ],
        );
        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let extracted =
            extract_file_edges(&root, rel, &root.join(rel), &mut resolver).expect("edges");
        assert!(
            extracted
                .rows
                .iter()
                .any(|row| row.anchor.as_deref() == Some("kept_narrowed")),
            "{:?}",
            extracted.rows
        );
        assert!(
            extracted
                .rows
                .iter()
                .all(|row| row.anchor.as_deref() != Some("gone_streamless")),
            "{:?}",
            extracted.rows
        );
        fs::remove_dir_all(root).expect("cleanup streamless edge root");
    }

    #[test]
    fn an_activity_whose_day_is_missing_keeps_its_edges_and_a_trashed_one_does_not() {
        let root =
            std::env::temp_dir().join(format!("solstone-edges-missing-day-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let activity = |id: &str, day_key: &str, who: &str| {
            json!({
                "id": id,
                "title": id,
                "created_at": 1777554000000_i64,
                "stream": "phone",
                "segments": [day_key],
                "participation": [
                    {"role": "attendee", "entity_id": who},
                    {"role": "attendee", "entity_id": "edge_bob"}
                ],
            })
        };
        let missing_rel = "facets/work/activities/20260430.jsonl";
        write_jsonl(
            &root,
            missing_rel,
            &[activity("on_missing_day", "090000_300", "edge_zoe")],
        );
        fs::create_dir_all(root.join("chronicle/20260501/phone/090000_300")).unwrap();
        fs::write(
            root.join("chronicle/20260501/phone/090000_300/tombstone.json"),
            b"{}",
        )
        .unwrap();
        let trashed_rel = "facets/work/activities/20260501.jsonl";
        write_jsonl(
            &root,
            trashed_rel,
            &[activity("trashed", "090000_300", "edge_ada")],
        );

        let mut resolver = EdgeResolver::new(&root);
        resolver.begin_file();
        let missing =
            extract_file_edges(&root, missing_rel, &root.join(missing_rel), &mut resolver)
                .expect("edges for the missing day");
        assert!(
            missing
                .rows
                .iter()
                .any(|row| row.anchor.as_deref() == Some("on_missing_day")),
            "{:?}",
            missing.rows
        );
        resolver.begin_file();
        let trashed =
            extract_file_edges(&root, trashed_rel, &root.join(trashed_rel), &mut resolver)
                .expect("edges for the trashed recording");
        assert!(
            trashed
                .rows
                .iter()
                .all(|row| row.anchor.as_deref() != Some("trashed")),
            "{:?}",
            trashed.rows
        );
        fs::remove_dir_all(root).expect("cleanup missing-day edge root");
    }
}
