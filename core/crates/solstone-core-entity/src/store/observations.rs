// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use caseless::default_case_fold_str;
use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::{Offset, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use solstone_core_entity_matching::{entity_slug, normalize_resolution_query};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, LockError, PathError, ReadError, path_lexists, read_text,
    write_text,
};
use unicode_normalization::UnicodeNormalization;

use super::error::EntityStoreError;
use super::facet_links::{LinkDirs, LinkFolderError};
use super::identity::read_entity_identity;
use super::map::read_identity_map;
use crate::trust_lock::{FacetTrustLockError, hold_facet_trust_lock};

const OBSERVATION_RETRY_ATTEMPTS: usize = 3;

/// Source of observation text being parsed.
#[derive(Debug, Clone, Copy)]
pub enum ObservationParseSource<'a> {
    Path(&'a Path),
    CapturedSnapshot,
}

/// Error source for parse error formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservationErrorSource {
    Path(PathBuf),
    CapturedSnapshot,
}

impl fmt::Display for ObservationErrorSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(path) => write!(formatter, "{}", path.display()),
            Self::CapturedSnapshot => write!(formatter, "captured snapshot"),
        }
    }
}

/// Failure while reading or inspecting observation state.
#[derive(Debug)]
pub enum ObservationStoreError {
    Read(ReadError),
    Path(PathError),
    MalformedObservation {
        source: ObservationErrorSource,
        line: usize,
        reason: &'static str,
    },
    CorruptObservation {
        source: ObservationErrorSource,
        detail: String,
    },
    Other(String),
}

impl fmt::Display for ObservationStoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => error.fmt(formatter),
            Self::Path(error) => error.fmt(formatter),
            Self::MalformedObservation {
                source,
                line,
                reason,
            } => {
                write!(
                    formatter,
                    "malformed observation in {source} at line {line}: {reason}"
                )
            }
            Self::CorruptObservation { source, detail } => {
                write!(formatter, "corrupt observation in {source}: {detail}")
            }
            Self::Other(detail) => write!(formatter, "{detail}"),
        }
    }
}

impl Error for ObservationStoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            Self::Path(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ReadError> for ObservationStoreError {
    fn from(error: ReadError) -> Self {
        Self::Read(error)
    }
}

impl From<PathError> for ObservationStoreError {
    fn from(error: PathError) -> Self {
        Self::Path(error)
    }
}

/// Failure while performing observation mutations.
#[derive(Debug)]
pub enum ObservationWriteError {
    TrustLock(FacetTrustLockError),
    Read(ObservationStoreError),
    Write(AtomicWriteError),
    SearchUpdate(std::io::Error),
    Resolve(String),
    EmptyContent,
    Conflict {
        message: String,
    },
    /// The entity was merged away or deleted. Its notes are not written, and
    /// this is not a failure: the name simply no longer has an entity.
    Retired {
        entity_id: String,
    },
}

impl fmt::Display for ObservationWriteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TrustLock(error) => error.fmt(formatter),
            Self::Read(error) => error.fmt(formatter),
            Self::Write(error) => error.fmt(formatter),
            Self::SearchUpdate(error) => {
                write!(formatter, "the search update could not be queued: {error}")
            }
            Self::Resolve(message) => write!(formatter, "{message}"),
            Self::EmptyContent => write!(formatter, "Observation content cannot be blank"),
            Self::Conflict { message } => write!(formatter, "{message}"),
            Self::Retired { entity_id } => write!(
                formatter,
                "'{entity_id}' was merged away or isn't in your journal, so no notes are added for it"
            ),
        }
    }
}

impl Error for ObservationWriteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TrustLock(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::SearchUpdate(error) => Some(error),
            _ => None,
        }
    }
}

impl From<FacetTrustLockError> for ObservationWriteError {
    fn from(error: FacetTrustLockError) -> Self {
        Self::TrustLock(error)
    }
}

impl From<ObservationStoreError> for ObservationWriteError {
    fn from(error: ObservationStoreError) -> Self {
        Self::Read(error)
    }
}

impl From<AtomicWriteError> for ObservationWriteError {
    fn from(error: AtomicWriteError) -> Self {
        Self::Write(error)
    }
}

impl From<PathError> for ObservationWriteError {
    fn from(error: PathError) -> Self {
        Self::Read(ObservationStoreError::Path(error))
    }
}

impl ObservationWriteError {
    pub fn is_lock_timeout(&self) -> bool {
        matches!(
            self,
            Self::TrustLock(FacetTrustLockError::Lock(LockError::Timeout(_)))
        )
    }

    pub fn is_retryable_io(&self) -> bool {
        matches!(
            self,
            Self::TrustLock(FacetTrustLockError::Lock(LockError::Io { .. }))
                | Self::TrustLock(FacetTrustLockError::Path(PathError::Io { .. }))
                | Self::Read(ObservationStoreError::Read(ReadError::Io { .. }))
                | Self::Read(ObservationStoreError::Path(PathError::Io { .. }))
                | Self::Write(AtomicWriteError::Io { .. })
                | Self::SearchUpdate(_)
        )
    }
}

/// Failure while looking up observations.
#[derive(Debug)]
pub enum ObservationLookupError {
    Store(ObservationStoreError),
    Resolve(String),
}

impl fmt::Display for ObservationLookupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => error.fmt(formatter),
            Self::Resolve(message) => write!(formatter, "{message}"),
        }
    }
}

impl Error for ObservationLookupError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ObservationStoreError> for ObservationLookupError {
    fn from(error: ObservationStoreError) -> Self {
        Self::Store(error)
    }
}

impl From<ReadError> for ObservationLookupError {
    fn from(error: ReadError) -> Self {
        Self::Store(ObservationStoreError::Read(error))
    }
}

impl From<PathError> for ObservationLookupError {
    fn from(error: PathError) -> Self {
        Self::Store(ObservationStoreError::Path(error))
    }
}

impl From<EntityStoreError> for ObservationLookupError {
    fn from(error: EntityStoreError) -> Self {
        match error {
            EntityStoreError::Read(r) => Self::Store(ObservationStoreError::Read(r)),
            EntityStoreError::Path(p) => Self::Store(ObservationStoreError::Path(p)),
            other => Self::Resolve(other.to_string()),
        }
    }
}

/// History entry recording a prior state of an observation before an update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub content: String,
    pub observed_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_day: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// Retirement metadata for dropped, deduplicated, hidden or moved observations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retired {
    pub at: i64,
    pub by: String,
    /// The facet an owner moved this note to. A moved row is retired by the
    /// owner like a hide, so detections never re-add it here, but it is not
    /// hidden: owner surfaces never list it as hidden or restore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_to: Option<String>,
}

impl Retired {
    /// The owner hid this row, and Restore may bring it back.
    pub fn is_owner_hidden(&self) -> bool {
        self.by == "owner" && self.moved_to.is_none()
    }
}

/// One on-disk observation row with provenance, revision history, and lifecycle status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationRow {
    pub id: u64,
    pub content: String,
    pub observed_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_day: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<HistoryEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retired: Option<Retired>,
    #[serde(skip)]
    pub raw_json: Option<Map<String, Value>>,
}

/// An incoming observation row for batch append.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingObservationRow {
    pub content: String,
    pub observed_at: i64,
    pub source_day: Option<String>,
    pub relation: Option<Value>,
}

/// Parsed observations container preserving full row ordering and providing live views.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedObservations {
    pub full_rows: Vec<ObservationRow>,
}

impl ParsedObservations {
    pub fn live_rows(&self) -> impl Iterator<Item = &ObservationRow> {
        self.full_rows.iter().filter(|r| r.retired.is_none())
    }

    pub fn live_count(&self) -> usize {
        self.live_rows().count()
    }
}

/// Direction for ordering live observation queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationReadOrder {
    Newest,
    Oldest,
}

/// Query parameters for owner observation reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationReadQuery {
    pub order: ObservationReadOrder,
    pub limit: usize,
    pub offset: Option<usize>,
    pub after_id: Option<u64>,
}

impl Default for ObservationReadQuery {
    fn default() -> Self {
        Self {
            order: ObservationReadOrder::Newest,
            limit: 50,
            offset: None,
            after_id: None,
        }
    }
}

/// A public page item returned by owner observation reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationPageItem {
    pub id: u64,
    pub content: String,
    pub observed_at: i64,
    pub source_day: Option<String>,
    pub relation: Option<Value>,
    pub by: Option<String>,
}

/// A paginated collection of live observations with metadata.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationPage {
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
    pub has_more: bool,
    pub items: Vec<ObservationPageItem>,
}

/// Summary metrics for an entity's live observations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationSummary {
    pub count: u64,
    pub latest_observed_at: Option<i64>,
    /// The latest journal-local day the live observations are about.
    pub latest_day: Option<String>,
    /// Latest parseable source day on or before today in the owner zone, normalized to `YYYYMMDD`, not the day the row was written, independent of `latest_day`.
    pub latest_source_day: Option<String>,
}

/// Closed set of mutation operations against an entity's observation store.
#[derive(Debug, Clone, PartialEq)]
pub enum ObservationChange {
    Append {
        content: String,
        source_day: Option<String>,
        relation: Option<Value>,
        actor: &'static str,
    },
    AppendMany {
        rows: Vec<IncomingObservationRow>,
        actor: &'static str,
    },
    EditInPlace {
        full_set_index: usize,
        rewrite: Value,
    },
    ApplyOps {
        ops: Vec<Value>,
        source_day: Option<String>,
    },
    ReplaceFullSet {
        rows: Vec<ObservationRow>,
    },
    RemoveFile,
}

/// Outcome of applying an observation change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservationWriteOutcome {
    Appended { id: u64, count: usize },
    AlreadyPresent { count: usize },
    AppendedMany { count: usize },
    Edited,
    OpsApplied { counts: ObservationOperationCounts },
    Replaced,
    Removed,
    NoOp,
}

/// Result of resolving a name-or-id observation query to a relationship directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservationEntityResolution {
    Resolved { entity_dir: String },
    NoSuchEntity,
}

/// Result of looking up observations through a name-or-id query.
#[derive(Debug, Clone, PartialEq)]
pub enum ObservationLookup {
    Unresolvable,
    Resolved {
        entity_dir: String,
        observations: Vec<Value>,
    },
}

/// Counts returned after applying observation operations.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationOperationCounts {
    pub update: usize,
    pub replace: usize,
    pub add: usize,
    pub drop: usize,
    pub keep: usize,
    pub skip: usize,
    pub skipped: usize,
    pub refused: usize,
}

/// Prepared two-phase commit batch for entity observations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedObservationBatch {
    pub facet: String,
    pub facet_id: String,
    pub entity_id: String,
    pub relationship: Value,
    pub entity_dir: String,
    pub before: Option<String>,
    pub after: String,
    pub counts: ObservationOperationCounts,
}

/// Normalize observation content for duplicate comparison.
/// Case-folds, collapses internal whitespace, and strips trailing '.' and '!'.
pub fn normalize_observation_content(content: &str) -> String {
    let folded = default_case_fold_str(content.trim());
    let trimmed = folded.trim_end_matches(['.', '!']);
    trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Below this share of common text, a model's replacement says something else
/// rather than correcting the note it targets.
const DIFFERENT_FACT_BELOW: f64 = 0.30;

/// Three-character runs a note needs before its overlap means anything. Below
/// this, "Retired" and "Not working" look unrelated.
const COMPARABLE_RUNS: usize = 10;

/// Whether two notes share almost no text: how much of the shorter one's
/// three-character runs the other also has, ignoring case and punctuation.
/// Measuring against the shorter note lets a correction add as much detail as
/// it likes. Runs of characters need no word boundaries, so one measure serves
/// every language.
fn states_a_different_fact(note: &str, replacement: &str) -> bool {
    fn runs(content: &str) -> (HashMap<[char; 3], usize>, usize) {
        let folded = default_case_fold_str(&content.nfkc().collect::<String>());
        let words = folded
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let chars: Vec<char> = words.chars().collect();
        let mut runs = HashMap::new();
        for run in chars.windows(3) {
            *runs.entry([run[0], run[1], run[2]]).or_default() += 1;
        }
        (runs, chars.len().saturating_sub(2))
    }
    let ((note, note_runs), (replacement, replacement_runs)) = (runs(note), runs(replacement));
    let shorter = note_runs.min(replacement_runs);
    if shorter < COMPARABLE_RUNS {
        return false;
    }
    let shared: usize = note
        .iter()
        .map(|(run, count)| (*count).min(replacement.get(run).copied().unwrap_or(0)))
        .sum();
    (shared as f64) < DIFFERENT_FACT_BELOW * shorter as f64
}

/// When a saved line was observed: a number, text, or the start of its
/// `source_day` when it says neither.
fn saved_observed_at(line: &Map<String, Value>) -> i64 {
    match line.get("observed_at") {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        Some(Value::String(s)) => s
            .parse::<i64>()
            .ok()
            .or_else(|| day_start_utc_ms(s))
            .or_else(|| {
                solstone_core_time::parse_rfc3339(s)
                    .ok()
                    .map(|dt| dt.timestamp().as_millisecond())
            })
            .unwrap_or(0),
        _ => line
            .get("source_day")
            .and_then(Value::as_str)
            .and_then(day_start_utc_ms)
            .unwrap_or(0),
    }
}

/// Strictly parse JSONL observation records, deriving missing IDs and projecting §6 deduplication collapse.
pub fn parse_observation_file(
    text: &str,
    source: ObservationParseSource<'_>,
) -> Result<ParsedObservations, ObservationStoreError> {
    let source_err = match source {
        ObservationParseSource::Path(path) => ObservationErrorSource::Path(path.to_path_buf()),
        ObservationParseSource::CapturedSnapshot => ObservationErrorSource::CapturedSnapshot,
    };

    let mut raw_rows = Vec::new();

    for (index, line) in text.lines().enumerate() {
        let line_num = index + 1;
        let parsed: Value = serde_json::from_str(line).map_err(|_| {
            ObservationStoreError::MalformedObservation {
                source: source_err.clone(),
                line: line_num,
                reason: "invalid JSON",
            }
        })?;
        let obj =
            parsed
                .as_object()
                .ok_or_else(|| ObservationStoreError::MalformedObservation {
                    source: source_err.clone(),
                    line: line_num,
                    reason: "expected an object with nonblank string content",
                })?;

        let content = obj
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned();
        let relation = obj.get("relation").filter(|v| !v.is_null()).cloned();
        if content.is_empty() && relation.is_none() {
            return Err(ObservationStoreError::MalformedObservation {
                source: source_err.clone(),
                line: line_num,
                reason: "expected an object with nonblank string content or relation",
            });
        }

        let observed_at = saved_observed_at(obj);

        let explicit_id = match obj.get("id") {
            Some(Value::Number(n)) => n.as_u64(),
            Some(_) => {
                return Err(ObservationStoreError::MalformedObservation {
                    source: source_err.clone(),
                    line: line_num,
                    reason: "id must be an unsigned integer",
                });
            }
            None => None,
        };

        let source_day = obj
            .get("source_day")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let by = obj.get("by").and_then(Value::as_str).map(str::to_owned);

        let history: Vec<HistoryEntry> = if let Some(h) = obj.get("history") {
            serde_json::from_value(h.clone()).map_err(|_| {
                ObservationStoreError::MalformedObservation {
                    source: source_err.clone(),
                    line: line_num,
                    reason: "invalid history field",
                }
            })?
        } else {
            Vec::new()
        };

        let retired: Option<Retired> = if let Some(r) = obj.get("retired").filter(|v| !v.is_null())
        {
            Some(serde_json::from_value(r.clone()).map_err(|_| {
                ObservationStoreError::MalformedObservation {
                    source: source_err.clone(),
                    line: line_num,
                    reason: "invalid retired field",
                }
            })?)
        } else {
            None
        };

        raw_rows.push((
            explicit_id,
            content,
            observed_at,
            source_day,
            relation,
            by,
            history,
            retired,
            obj.clone(),
        ));
    }

    let max_explicit_id = raw_rows.iter().filter_map(|(id, ..)| *id).max();
    let mut next_derived_id = max_explicit_id.unwrap_or(0) + 1;

    let mut full_rows = Vec::with_capacity(raw_rows.len());
    for (explicit_id, content, observed_at, source_day, relation, by, history, retired, raw_json) in
        raw_rows
    {
        let id = match explicit_id {
            Some(id) => id,
            None => {
                let derived = next_derived_id;
                next_derived_id += 1;
                derived
            }
        };
        full_rows.push(ObservationRow {
            id,
            content,
            observed_at,
            source_day,
            relation,
            by,
            history,
            retired,
            raw_json: Some(raw_json),
        });
    }

    // §6 Historical deduplication projection:
    // If multiple unretired rows have identical normalized content AND source_day is present and equal,
    // retire the later rows with by = "dedup" and at = observed_at.
    let mut seen_keys: HashSet<(String, String, Option<String>)> = HashSet::new();
    for row in &mut full_rows {
        if row.retired.is_none()
            && let Some(ref day) = row.source_day
        {
            let norm = normalize_observation_content(&row.content);
            let rel_key = row
                .relation
                .as_ref()
                .map(|v| serde_json::to_string(v).unwrap_or_default());
            let key = (norm, day.clone(), rel_key);
            if !seen_keys.insert(key) {
                row.retired = Some(Retired {
                    at: row.observed_at,
                    by: "dedup".to_string(),
                    moved_to: None,
                });
            }
        }
    }

    Ok(ParsedObservations { full_rows })
}

/// Strictly parse observation content from an in-memory string.
pub fn parse_observation_content(text: &str) -> Result<ParsedObservations, ObservationStoreError> {
    parse_observation_file(text, ObservationParseSource::CapturedSnapshot)
}

/// Serialize observation rows to canonical JSONL text.
pub fn serialize_observation_rows(rows: &[ObservationRow]) -> String {
    let mut out = String::new();
    for row in rows {
        let map = if let Some(ref raw) = row.raw_json {
            let mut m = raw.clone();
            // Every write materializes the row's id, derived or explicit, so a
            // legacy row's id cannot shift once anything is appended after it.
            m.insert("id".to_string(), Value::Number(row.id.into()));
            if m.contains_key("content") || !row.content.is_empty() {
                m.insert("content".to_string(), Value::String(row.content.clone()));
            }
            if let Some(ref rel) = row.relation {
                m.insert("relation".to_string(), rel.clone());
            } else {
                m.remove("relation");
            }
            if let Some(ref sd) = row.source_day {
                m.insert("source_day".to_string(), Value::String(sd.clone()));
            } else if m.contains_key("source_day") {
                m.remove("source_day");
            }
            if let Some(ref by) = row.by {
                m.insert("by".to_string(), Value::String(by.clone()));
            } else if m.contains_key("by") {
                m.remove("by");
            }
            if !row.history.is_empty() {
                m.insert(
                    "history".to_string(),
                    serde_json::to_value(&row.history).expect("history serializes"),
                );
            } else if m.contains_key("history") {
                m.remove("history");
            }
            if let Some(ref ret) = row.retired {
                m.insert(
                    "retired".to_string(),
                    serde_json::to_value(ret).expect("retired serializes"),
                );
            } else if m.contains_key("retired") {
                m.remove("retired");
            }
            // Only a time this line wouldn't already be read as: a note that
            // wasn't touched keeps its bytes, and gains no made-up time.
            if saved_observed_at(&m) != row.observed_at {
                m.insert(
                    "observed_at".to_string(),
                    Value::Number(row.observed_at.into()),
                );
            }
            m
        } else {
            let mut m = Map::new();
            m.insert("id".to_string(), Value::Number(row.id.into()));
            m.insert("content".to_string(), Value::String(row.content.clone()));
            m.insert(
                "observed_at".to_string(),
                Value::Number(row.observed_at.into()),
            );
            if let Some(ref sd) = row.source_day {
                m.insert("source_day".to_string(), Value::String(sd.clone()));
            }
            if let Some(ref rel) = row.relation {
                m.insert("relation".to_string(), rel.clone());
            }
            if let Some(ref by) = row.by {
                m.insert("by".to_string(), Value::String(by.clone()));
            }
            if !row.history.is_empty() {
                m.insert(
                    "history".to_string(),
                    serde_json::to_value(&row.history).expect("history serializes"),
                );
            }
            if let Some(ref ret) = row.retired {
                m.insert(
                    "retired".to_string(),
                    serde_json::to_value(ret).expect("retired serializes"),
                );
            }
            m
        };
        out.push_str(&serde_json::to_string(&map).expect("row serializes"));
        out.push('\n');
    }
    out
}

pub fn facet_entity_observations_path(
    journal_root: &Path,
    facet: &str,
    entity_dir: &str,
) -> Result<PathBuf, PathError> {
    LinkDirs::for_facet(journal_root, facet).observations_path(entity_dir)
}

fn write_facet_entity_observations(
    journal_root: &Path,
    facet: &str,
    entity_dir: &str,
    content: &str,
) -> Result<(), ObservationWriteError> {
    let target = facet_entity_observations_path(journal_root, facet, entity_dir)?;
    write_text(&target, content, AtomicWriteOptions::default())
        .map_err(ObservationWriteError::Write)?;
    enqueue_observation(journal_root, &target)
}

fn enqueue_observation(journal: &Path, path: &Path) -> Result<(), ObservationWriteError> {
    solstone_core_indexer_todo::enqueue_path(journal, path)
        .map_err(ObservationWriteError::SearchUpdate)?;
    solstone_core_indexer_todo::enqueue_token(
        journal,
        solstone_core_indexer_todo::Token::EntitySearch,
    )
    .map_err(ObservationWriteError::SearchUpdate)
}

/// Single entry point for modifying facet-scoped entity observations.
#[expect(
    clippy::disallowed_methods,
    reason = "no product caller removes a whole observation file; an owner path that adds one goes through the deletion route"
)]
pub fn apply_observation_change(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    change: ObservationChange,
) -> Result<ObservationWriteOutcome, ObservationWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let path = facet_entity_observations_path(journal_root, facet_dir, entity_dir)?;

    let (mut parsed, file_existed) = if path_lexists(&path).map_err(ObservationStoreError::from)? {
        let text = read_text(&path, String::new()).map_err(ObservationStoreError::from)?;
        let parsed = parse_observation_file(&text, ObservationParseSource::Path(&path))?;
        (parsed, true)
    } else {
        (
            ParsedObservations {
                full_rows: Vec::new(),
            },
            false,
        )
    };

    match change {
        ObservationChange::Append {
            content,
            source_day,
            relation,
            actor,
        } => {
            let content = content.trim();
            if content.is_empty() {
                return Err(ObservationWriteError::EmptyContent);
            }
            let clean_day = source_day.filter(|s| !s.trim().is_empty());
            let normalized = normalize_observation_content(content);
            if parsed.full_rows.iter().any(|r| {
                r.retired.is_none()
                    && normalize_observation_content(&r.content) == normalized
                    && (clean_day.is_none() || r.source_day.is_none() || r.source_day == clean_day)
            }) {
                return Ok(ObservationWriteOutcome::AlreadyPresent {
                    count: parsed.live_count(),
                });
            }

            let next_id = parsed.full_rows.iter().map(|r| r.id).max().unwrap_or(0) + 1;

            let new_row = ObservationRow {
                id: next_id,
                content: content.to_owned(),
                observed_at: Timestamp::now().as_millisecond(),
                source_day: clean_day,
                relation: relation.filter(|v| !v.is_null()),
                by: Some(actor.to_owned()),
                history: Vec::new(),
                retired: None,
                raw_json: None,
            };

            parsed.full_rows.push(new_row);
            let serialized = serialize_observation_rows(&parsed.full_rows);
            write_facet_entity_observations(journal_root, facet_dir, entity_dir, &serialized)?;

            Ok(ObservationWriteOutcome::Appended {
                id: next_id,
                count: parsed.live_count(),
            })
        }
        ObservationChange::AppendMany { rows, actor } => {
            if rows.is_empty() {
                return Ok(ObservationWriteOutcome::NoOp);
            }

            // Retired rows count too, and so does what a row said before it
            // was edited: a note the owner removed or reworded is not written
            // again because the same evidence was read again.
            let mut seen: std::collections::BTreeSet<(String, Option<String>)> = parsed
                .full_rows
                .iter()
                .flat_map(|r| {
                    std::iter::once((r.content.as_str(), r.source_day.as_deref())).chain(
                        r.history
                            .iter()
                            .map(|was| (was.content.as_str(), was.source_day.as_deref())),
                    )
                })
                .map(|(content, day)| {
                    (
                        normalize_observation_content(content),
                        day.and_then(normalize_day).map(solstone_core_time::day_key),
                    )
                })
                .collect();
            let mut deduped = Vec::with_capacity(rows.len());
            for incoming in rows {
                let norm = normalize_observation_content(&incoming.content);
                if norm.is_empty() {
                    continue;
                }
                let sd_key = incoming
                    .source_day
                    .as_deref()
                    .and_then(normalize_day)
                    .map(solstone_core_time::day_key);
                if seen.insert((norm, sd_key)) {
                    deduped.push(incoming);
                }
            }
            if deduped.is_empty() {
                return Ok(ObservationWriteOutcome::NoOp);
            }

            let next_id = parsed.full_rows.iter().map(|r| r.id).max().unwrap_or(0) + 1;

            for (id, incoming) in (next_id..).zip(deduped) {
                parsed.full_rows.push(ObservationRow {
                    id,
                    content: incoming.content,
                    observed_at: incoming.observed_at,
                    source_day: incoming.source_day,
                    relation: incoming.relation,
                    by: Some(actor.to_owned()),
                    history: Vec::new(),
                    retired: None,
                    raw_json: None,
                });
            }

            let serialized = serialize_observation_rows(&parsed.full_rows);
            write_facet_entity_observations(journal_root, facet_dir, entity_dir, &serialized)?;

            Ok(ObservationWriteOutcome::AppendedMany {
                count: parsed.live_count(),
            })
        }
        ObservationChange::EditInPlace {
            full_set_index,
            rewrite,
        } => {
            if full_set_index >= parsed.full_rows.len() {
                return Err(ObservationWriteError::Conflict {
                    message: format!("full set index {full_set_index} out of bounds"),
                });
            }
            let target_row = &mut parsed.full_rows[full_set_index];
            if let Some(obj) = rewrite.as_object() {
                if let Some(target_id) = obj.get("target_entity_id") {
                    if let Some(Value::Object(ref mut map)) = target_row.relation {
                        map.insert("target_entity_id".to_string(), target_id.clone());
                    } else {
                        target_row.relation = Some(rewrite);
                    }
                } else if let Some(rel) = obj.get("relation") {
                    target_row.relation = if rel.is_null() {
                        None
                    } else {
                        Some(rel.clone())
                    };
                } else {
                    target_row.relation = Some(rewrite);
                }
            } else {
                target_row.relation = Some(rewrite);
            }

            let serialized = serialize_observation_rows(&parsed.full_rows);
            write_facet_entity_observations(journal_root, facet_dir, entity_dir, &serialized)?;

            Ok(ObservationWriteOutcome::Edited)
        }
        ObservationChange::ApplyOps { ops, source_day } => {
            let zone = solstone_core_journal_config::owner_zone(journal_root);
            let (after_rows, counts, changed) =
                apply_ops_to_parsed(&parsed, &ops, source_day.as_deref(), &zone)?;
            if changed {
                let serialized = serialize_observation_rows(&after_rows);
                write_facet_entity_observations(journal_root, facet_dir, entity_dir, &serialized)?;
            }
            Ok(ObservationWriteOutcome::OpsApplied { counts })
        }
        ObservationChange::ReplaceFullSet { rows } => {
            let serialized = serialize_observation_rows(&rows);
            write_facet_entity_observations(journal_root, facet_dir, entity_dir, &serialized)?;
            Ok(ObservationWriteOutcome::Replaced)
        }
        ObservationChange::RemoveFile => {
            if file_existed {
                let rel = LinkDirs::for_facet(journal_root, facet_dir).observations_rel(entity_dir);
                solstone_core_journal_io::remove_file(journal_root, &rel)?;
            }
            enqueue_observation(journal_root, &path)?;
            Ok(ObservationWriteOutcome::Removed)
        }
    }
}

/// Read parsed live and retired observations for a single facet link directory.
pub fn read_parsed_observations(
    journal_root: &Path,
    facet: &str,
    entity_dir: &str,
) -> Result<ParsedObservations, ObservationStoreError> {
    let path = facet_entity_observations_path(journal_root, facet, entity_dir)?;
    if !path_lexists(&path)? {
        return Ok(ParsedObservations {
            full_rows: Vec::new(),
        });
    }
    let text = read_text(&path, String::new())?;
    parse_observation_file(&text, ObservationParseSource::Path(&path))
}

/// Edit one live observation row's text as the owner, recording its earlier
/// wording in `history` and tagging the row `by: "owner"` so daily model
/// updates preserve it. Returns `None` if the entity or observation is absent.
pub fn edit_observation_by_owner(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    obs_id: u64,
    new_content: &str,
) -> Result<Option<ObservationRow>, ObservationWriteError> {
    let trimmed = new_content.trim();
    if trimmed.is_empty() {
        return Err(ObservationWriteError::EmptyContent);
    }
    let _trust = hold_facet_trust_lock(journal_root)?;
    let Some(link) = LinkDirs::for_facet(journal_root, facet_dir)
        .find(entity_id)
        .map_err(|error| ObservationWriteError::Resolve(error.to_string()))?
    else {
        return Ok(None);
    };
    let mut parsed = read_parsed_observations(journal_root, facet_dir, &link.dir)?;
    let Some(row) = parsed
        .full_rows
        .iter_mut()
        .find(|row| row.id == obs_id && row.retired.is_none())
    else {
        return Ok(None);
    };
    if row.content != trimmed {
        let prior = HistoryEntry {
            content: row.content.clone(),
            observed_at: row.observed_at,
            source_day: row.source_day.clone(),
            relation: row.relation.clone(),
            by: row.by.clone(),
        };
        row.history.push(prior);
        row.content = trimmed.to_owned();
    }
    row.by = Some("owner".to_owned());
    let updated = row.clone();
    let serialized = serialize_observation_rows(&parsed.full_rows);
    write_facet_entity_observations(journal_root, facet_dir, &link.dir, &serialized)?;
    Ok(Some(updated))
}

/// Hide (`hide = true`) or restore (`hide = false`) one observation row as the
/// owner. Only owner-hidden rows are restored by `hide = false`. Returns `None`
/// if the entity or row is absent.
pub fn set_observation_hidden_by_owner(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    obs_id: u64,
    hide: bool,
) -> Result<Option<ObservationRow>, ObservationWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let Some(link) = LinkDirs::for_facet(journal_root, facet_dir)
        .find(entity_id)
        .map_err(|error| ObservationWriteError::Resolve(error.to_string()))?
    else {
        return Ok(None);
    };
    let mut parsed = read_parsed_observations(journal_root, facet_dir, &link.dir)?;
    let Some(row) = parsed.full_rows.iter_mut().find(|row| row.id == obs_id) else {
        return Ok(None);
    };
    let mut changed = false;
    if hide {
        if row.retired.is_none() {
            row.retired = Some(Retired {
                at: Timestamp::now().as_millisecond(),
                by: "owner".to_owned(),
                moved_to: None,
            });
            changed = true;
        }
    } else if row.retired.as_ref().is_some_and(Retired::is_owner_hidden) {
        row.retired = None;
        changed = true;
    } else if row.retired.is_some() {
        // Retired by a detection, or moved to another facet: there is
        // nothing here to restore.
        return Ok(None);
    }
    let updated = row.clone();
    if changed {
        let serialized = serialize_observation_rows(&parsed.full_rows);
        write_facet_entity_observations(journal_root, facet_dir, &link.dir, &serialized)?;
    }
    Ok(Some(updated))
}

/// Retire one live observation row as moved by the owner to `to_facet`,
/// under an active facet trust lock. Returns `None` if the entity or live
/// row is absent.
pub fn retire_moved_observation_locked(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    obs_id: u64,
    to_facet: &str,
) -> Result<Option<ObservationRow>, ObservationWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let Some(link) = LinkDirs::for_facet(journal_root, facet_dir)
        .find(entity_id)
        .map_err(|error| ObservationWriteError::Resolve(error.to_string()))?
    else {
        return Ok(None);
    };
    let mut parsed = read_parsed_observations(journal_root, facet_dir, &link.dir)?;
    let Some(row) = parsed
        .full_rows
        .iter_mut()
        .find(|row| row.id == obs_id && row.retired.is_none())
    else {
        return Ok(None);
    };
    row.retired = Some(Retired {
        at: Timestamp::now().as_millisecond(),
        by: "owner".to_owned(),
        moved_to: Some(to_facet.to_owned()),
    });
    let updated = row.clone();
    let serialized = serialize_observation_rows(&parsed.full_rows);
    write_facet_entity_observations(journal_root, facet_dir, &link.dir, &serialized)?;
    Ok(Some(updated))
}

/// Append a note moved from another facet into `relationship_dir` under an
/// active facet trust lock, preserving its timestamps, `source_day`, `relation`,
/// and `history` while tagging `by: "owner"`. Idempotent on live matching
/// content + `source_day`.
pub fn append_moved_observation_locked(
    journal_root: &Path,
    facet_dir: &str,
    relationship_dir: &str,
    source: &ObservationRow,
) -> Result<u64, ObservationWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let mut parsed = read_parsed_observations(journal_root, facet_dir, relationship_dir)?;
    let norm = normalize_observation_content(&source.content);
    let src_day = source.source_day.as_deref().and_then(normalize_day);
    if let Some(existing) = parsed.full_rows.iter().find(|row| {
        row.retired.is_none()
            && normalize_observation_content(&row.content) == norm
            && row.source_day.as_deref().and_then(normalize_day) == src_day
            && row.relation == source.relation
    }) {
        return Ok(existing.id);
    }
    let next_id = parsed.full_rows.iter().map(|r| r.id).max().unwrap_or(0) + 1;
    parsed.full_rows.push(ObservationRow {
        id: next_id,
        content: source.content.clone(),
        observed_at: source.observed_at,
        source_day: source.source_day.clone(),
        relation: source.relation.clone(),
        by: Some("owner".to_owned()),
        history: source.history.clone(),
        retired: None,
        raw_json: None,
    });
    let serialized = serialize_observation_rows(&parsed.full_rows);
    write_facet_entity_observations(journal_root, facet_dir, relationship_dir, &serialized)?;
    Ok(next_id)
}

/// Read live observations for owner surfaces with sorting and pagination.
pub fn read_live_observations(
    journal_root: &Path,
    facet: &str,
    entity_dir: &str,
    query: ObservationReadQuery,
) -> Result<ObservationPage, ObservationStoreError> {
    let path = facet_entity_observations_path(journal_root, facet, entity_dir)?;
    if !path_lexists(&path)? {
        return Ok(ObservationPage {
            total: 0,
            offset: query.offset.unwrap_or(0),
            limit: query.limit,
            has_more: false,
            items: Vec::new(),
        });
    }

    let zone = solstone_core_journal_config::owner_zone(journal_root);
    let text = read_text(&path, String::new())?;
    let parsed = parse_observation_file(&text, ObservationParseSource::Path(&path))?;
    let mut live: Vec<&ObservationRow> = parsed.live_rows().collect();

    match query.order {
        ObservationReadOrder::Newest => {
            live.sort_by_key(|b| std::cmp::Reverse(temporal_sort_key(b, &zone)));
        }
        ObservationReadOrder::Oldest => {
            live.sort_by_key(|a| temporal_sort_key(a, &zone));
        }
    }

    let total = live.len();
    if let Some(after_id) = query.after_id {
        // Cursor pages walk live rows by ascending id, independent of the
        // requested order: an update keeps its id, an append takes a higher
        // one, and a retirement removes nothing from the sequence, so a walk
        // by id skips no row that stays live and repeats none.
        let mut cursor: Vec<&ObservationRow> =
            live.iter().copied().filter(|r| r.id > after_id).collect();
        cursor.sort_by_key(|r| r.id);
        let has_more = cursor.len() > query.limit;
        cursor.truncate(query.limit);
        let items = cursor
            .iter()
            .map(|r| ObservationPageItem {
                id: r.id,
                content: r.content.clone(),
                observed_at: r.observed_at,
                source_day: r.source_day.clone(),
                relation: r.relation.clone(),
                by: r.by.clone(),
            })
            .collect();
        return Ok(ObservationPage {
            total,
            offset: 0,
            limit: query.limit,
            has_more,
            items,
        });
    }
    let offset = query.offset.unwrap_or(0);

    let items = if offset >= total {
        Vec::new()
    } else {
        let end = (offset + query.limit).min(total);
        live[offset..end]
            .iter()
            .map(|r| ObservationPageItem {
                id: r.id,
                content: r.content.clone(),
                observed_at: r.observed_at,
                source_day: r.source_day.clone(),
                relation: r.relation.clone(),
                by: r.by.clone(),
            })
            .collect()
    };

    let has_more = (offset + items.len()) < total;

    Ok(ObservationPage {
        total,
        offset,
        limit: query.limit,
        has_more,
        items,
    })
}

/// Parse a journal day spelled `YYYYMMDD` or `YYYY-MM-DD`.
fn normalize_day(day: &str) -> Option<Date> {
    solstone_core_time::parse_day(day).or_else(|| Date::strptime("%Y-%m-%d", day).ok())
}

/// Midnight UTC of a day, in epoch milliseconds: the stand-in recording time
/// for an observation stored without one.
fn day_start_utc_ms(day: &str) -> Option<i64> {
    let midnight = normalize_day(day)?.to_datetime(Time::midnight());
    Offset::UTC
        .to_timestamp(midnight)
        .ok()
        .map(Timestamp::as_millisecond)
}

/// The journal day an observation is about: its `source_day`, else the
/// day it was recorded on the owner zone. `None` when it carries neither.
fn observation_day(row: &ObservationRow, zone: &TimeZone) -> Option<String> {
    row.source_day
        .as_deref()
        .and_then(normalize_day)
        .map(solstone_core_time::day_key)
        .or_else(|| {
            (row.observed_at > 0)
                .then(|| Timestamp::from_millisecond(row.observed_at).ok())
                .flatten()
                .map(|value| {
                    solstone_core_time::day_key(value.to_zoned_datetime(zone.clone()).date())
                })
        })
}

fn temporal_sort_key(row: &ObservationRow, zone: &TimeZone) -> (String, i64, u64) {
    (
        observation_day(row, zone).unwrap_or_default(),
        row.observed_at,
        row.id,
    )
}

/// Compute live observation metrics for an attached entity.
pub fn observation_summary(
    journal_root: &Path,
    facet: &str,
    entity_dir: &str,
) -> Result<ObservationSummary, ObservationStoreError> {
    let parsed = read_parsed_observations(journal_root, facet, entity_dir)?;
    Ok(parsed.summary(&solstone_core_journal_config::owner_zone(journal_root)))
}

impl ParsedObservations {
    /// Compute the same metrics when a caller also needs the live rows.
    pub fn summary(&self, zone: &TimeZone) -> ObservationSummary {
        let live_rows: Vec<&ObservationRow> = self.live_rows().collect();
        let count = live_rows.len() as u64;
        let latest_observed_at = live_rows.iter().map(|r| r.observed_at).max();
        let latest_day = live_rows
            .iter()
            .filter_map(|r| observation_day(r, zone))
            .max();
        // A day still to come has not been lived yet, so it never hides an earlier one.
        let today = Timestamp::now().to_zoned_datetime(zone.clone()).date();
        let latest_source_day = live_rows
            .iter()
            .filter_map(|r| r.source_day.as_deref().and_then(normalize_day))
            .filter(|day| *day <= today)
            .max()
            .map(solstone_core_time::day_key);

        ObservationSummary {
            count,
            latest_observed_at,
            latest_day,
            latest_source_day,
        }
    }
}

/// Count live observations for an entity relationship.
pub fn count_observations(
    journal_root: &Path,
    facet: &str,
    entity_dir: &str,
) -> Result<usize, ObservationStoreError> {
    let path = facet_entity_observations_path(journal_root, facet, entity_dir)?;
    if !path_lexists(&path)? {
        return Ok(0);
    }
    let text = read_text(&path, String::new())?;
    let parsed = parse_observation_file(&text, ObservationParseSource::Path(&path))?;
    Ok(parsed.live_count())
}

/// Compute day-by-day observation counts for an entity relationship.
pub fn observation_day_counts(
    journal_root: &Path,
    facet: &str,
    entity_dir: &str,
) -> Result<BTreeMap<String, usize>, ObservationStoreError> {
    let path = facet_entity_observations_path(journal_root, facet, entity_dir)?;
    if !path_lexists(&path)? {
        return Ok(BTreeMap::new());
    }
    let zone = solstone_core_journal_config::owner_zone(journal_root);
    let text = read_text(&path, String::new())?;
    let parsed = parse_observation_file(&text, ObservationParseSource::Path(&path))?;
    let mut day_counts = BTreeMap::new();
    for day in parsed.live_rows().filter_map(|r| observation_day(r, &zone)) {
        *day_counts.entry(day).or_insert(0) += 1;
    }
    Ok(day_counts)
}

/// Every folder under a facet's `entities/`, link or orphan.
pub fn list_facet_entity_directories(
    journal_root: &Path,
    facet: &str,
) -> Result<Vec<String>, ObservationStoreError> {
    Ok(LinkDirs::for_facet(journal_root, facet).all_folders()?)
}

fn lookup_error(error: LinkFolderError) -> ObservationLookupError {
    match error {
        LinkFolderError::Path(error) => ObservationLookupError::Store(error.into()),
        LinkFolderError::Read(error) => ObservationLookupError::Store(error.into()),
        LinkFolderError::Observations(error) => ObservationLookupError::Store(error),
        other => ObservationLookupError::Resolve(other.to_string()),
    }
}

/// The folder holding a facet's notes about `entity_query`.
///
/// A query that names a linked entity -- by link id, by the directory its
/// identity lives in, by folder, or by display name -- resolves to that
/// entity's link folder, preferring the folder named by its id. A query naming
/// no link falls back to an existing folder named by its slug, which is where
/// notes for an unlinked name live.
pub fn resolve_observation_entity_dir(
    journal_root: &Path,
    facet: &str,
    entity_query: &str,
) -> Result<ObservationEntityResolution, ObservationLookupError> {
    let map = read_identity_map(journal_root)?;
    resolve_observation_entity_dir_with_resolved_ids(
        journal_root,
        facet,
        entity_query,
        &map.resolved,
    )
}

/// [`resolve_observation_entity_dir`] reusing an already-loaded identity map
/// so batch callers avoid rescanning `entities/*/identity.json` per lookup.
pub fn resolve_observation_entity_dir_with_resolved_ids(
    journal_root: &Path,
    facet: &str,
    entity_query: &str,
    resolved_ids: &std::collections::HashMap<String, String>,
) -> Result<ObservationEntityResolution, ObservationLookupError> {
    let dirs = LinkDirs::for_facet(journal_root, facet);
    let (links, _) = dirs.scan().map_err(lookup_error)?;
    let mut scoped = Vec::new();
    for link in links.into_iter().filter(|link| link.id_written) {
        let entity_dir = resolved_ids.get(&link.entity_id).cloned();
        let identity = entity_dir
            .as_ref()
            .and_then(|edir| read_entity_identity(journal_root, edir).ok().flatten());
        let field = |key: &str| {
            identity
                .as_ref()
                .and_then(|identity| identity.value().get(key).and_then(Value::as_str))
                .map(str::to_owned)
        };
        let named = field("name").map(|name| (name, field("type")));
        scoped.push((link.dir, link.entity_id, entity_dir, named));
    }
    // A matched link resolves to its entity's preferred folder.
    let preferred = |link_id: &str| -> String {
        scoped
            .iter()
            .find(|(dir, id, _, _)| id == link_id && dir == link_id)
            .or_else(|| scoped.iter().find(|(_, id, _, _)| id == link_id))
            .map(|(dir, _, _, _)| dir.clone())
            .expect("a matched link id has a folder")
    };
    let resolved = |entity_dir: String| Ok(ObservationEntityResolution::Resolved { entity_dir });

    if scoped.iter().any(|(_, id, _, _)| id == entity_query) {
        return resolved(preferred(entity_query));
    }
    if let Some((_, id, _, _)) = scoped
        .iter()
        .find(|(_, _, edir, _)| edir.as_deref() == Some(entity_query))
    {
        return resolved(preferred(id));
    }
    if let Some((rel_dir, _, _, _)) = scoped
        .iter()
        .find(|(rel_dir, _, _, _)| rel_dir == entity_query)
    {
        return resolved(rel_dir.clone());
    }
    let wanted = normalize_resolution_query(entity_query);
    let mut named = scoped.iter().filter_map(|(_, id, _, named)| {
        let (name, entity_type) = named.as_ref()?;
        (normalize_resolution_query(name) == wanted).then_some((id, entity_type.as_deref()))
    });
    if let Some((id, entity_type)) = named.next() {
        // Neither a person nor a thing that share the name is the obvious one.
        let is_person = solstone_core_entity_matching::entity_type_is_person;
        if let Some((other, _)) =
            named.find(|(_, other)| is_person(*other) != is_person(entity_type))
        {
            return Err(ObservationLookupError::Resolve(format!(
                "several share the name {entity_query:?}: use an entity id, {id} or {other}"
            )));
        }
        return resolved(preferred(id));
    }

    let derived = entity_slug(entity_query);
    if !derived.is_empty()
        && dirs
            .all_folders()?
            .iter()
            .any(|entity_dir| entity_dir == &derived)
    {
        return resolved(derived);
    }

    Ok(ObservationEntityResolution::NoSuchEntity)
}

pub fn load_observations_for_query(
    journal_root: &Path,
    facet: &str,
    entity_query: &str,
) -> Result<ObservationLookup, ObservationLookupError> {
    let entity_dir = match resolve_observation_entity_dir(journal_root, facet, entity_query)? {
        ObservationEntityResolution::Resolved { entity_dir } => entity_dir,
        ObservationEntityResolution::NoSuchEntity => return Ok(ObservationLookup::Unresolvable),
    };

    let path = facet_entity_observations_path(journal_root, facet, &entity_dir)?;
    if !path_lexists(&path)? {
        return Ok(ObservationLookup::Resolved {
            entity_dir,
            observations: Vec::new(),
        });
    }

    let zone = solstone_core_journal_config::owner_zone(journal_root);
    let text = read_text(&path, String::new())?;
    let parsed = parse_observation_file(&text, ObservationParseSource::Path(&path))?;
    let mut live: Vec<&ObservationRow> = parsed.live_rows().collect();
    live.sort_by_key(|b| std::cmp::Reverse(temporal_sort_key(b, &zone)));

    let observations = live
        .into_iter()
        .map(|r| {
            let mut obj = Map::new();
            obj.insert("id".to_string(), Value::Number(r.id.into()));
            obj.insert("content".to_string(), Value::String(r.content.clone()));
            obj.insert(
                "observed_at".to_string(),
                Value::Number(r.observed_at.into()),
            );
            if let Some(ref sd) = r.source_day {
                obj.insert("source_day".to_string(), Value::String(sd.clone()));
            }
            if let Some(ref rel) = r.relation {
                obj.insert("relation".to_string(), rel.clone());
            }
            if let Some(ref by) = r.by {
                obj.insert("by".to_string(), Value::String(by.clone()));
            }
            Value::Object(obj)
        })
        .collect();

    Ok(ObservationLookup::Resolved {
        entity_dir,
        observations,
    })
}

/// Append an observation row for an entity relationship with retry.
pub fn add_observation(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    content: &str,
    source_day: Option<&str>,
    relation: Option<&Value>,
) -> Result<(Vec<Value>, usize, bool), ObservationWriteError> {
    let content = content.trim();
    if content.is_empty() {
        return Err(ObservationWriteError::EmptyContent);
    }
    retry_add_operation(|| {
        let outcome = apply_observation_change(
            journal_root,
            facet_dir,
            entity_dir,
            ObservationChange::Append {
                content: content.to_owned(),
                source_day: source_day.map(str::to_owned),
                relation: relation.cloned(),
                actor: "owner",
            },
        )?;
        let (count, already_present) = match outcome {
            ObservationWriteOutcome::Appended { count, .. } => (count, false),
            ObservationWriteOutcome::AlreadyPresent { count } => (count, true),
            _ => (0, false),
        };
        let page = read_live_observations(
            journal_root,
            facet_dir,
            entity_dir,
            ObservationReadQuery {
                limit: 50,
                ..Default::default()
            },
        )?;
        let values = page
            .items
            .into_iter()
            .map(|item| {
                json!({
                    "id": item.id,
                    "content": item.content,
                    "observed_at": item.observed_at,
                    "source_day": item.source_day,
                    "relation": item.relation,
                    "by": item.by,
                })
            })
            .collect();
        Ok((values, count, already_present))
    })
}

fn ensure_facet_relationship_internal(
    journal_root: &Path,
    facet: &str,
    entity_id: &str,
    name: &str,
) -> Result<String, ObservationWriteError> {
    let slug = solstone_core_entity_matching::written_entity_id(entity_id);
    let entity_dir = if slug.is_empty() {
        entity_slug(name)
    } else {
        slug
    };
    // Its link would sit beside the entity folders, where nothing reads it.
    if entity_dir.is_empty() {
        return Err(ObservationWriteError::Resolve(
            "the entity has no name to file it under".to_owned(),
        ));
    }
    let target = LinkDirs::for_facet(journal_root, facet).link_path(&entity_dir)?;
    if !path_lexists(&target).map_err(ObservationStoreError::from)? {
        let payload = json!({
            "entity_id": entity_id,
            "created_at": Timestamp::now().as_millisecond(),
        });
        write_text(
            &target,
            &serde_json::to_string_pretty(&payload).unwrap(),
            AtomicWriteOptions::default(),
        )?;
    }
    Ok(entity_dir)
}

/// The `entity_id` a facet link folder's `entity.json` names, if it has one.
fn linked_entity_id(journal_root: &Path, facet_dir: &str, folder: &str) -> Option<String> {
    LinkDirs::for_facet(journal_root, facet_dir)
        .read_link(folder)
        .ok()
        .flatten()
        .filter(|link| link.id_written)
        .map(|link| link.entity_id)
}

/// Append an owner's note about a linked entity, finding its folder and
/// writing under one hold of the facet trust lock, so a folder renamed or
/// folded between the two can never receive the note. `None` when the facet
/// does not link the entity.
pub fn add_observation_for_entity(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    content: &str,
    source_day: Option<&str>,
    relation: Option<&Value>,
) -> Result<Option<(Vec<Value>, usize, bool)>, ObservationWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let found = LinkDirs::for_facet(journal_root, facet_dir)
        .find(entity_id)
        .map_err(|error| ObservationWriteError::Resolve(error.to_string()))?;
    let Some(link) = found else {
        return Ok(None);
    };
    add_observation(
        journal_root,
        facet_dir,
        &link.dir,
        content,
        source_day,
        relation,
    )
    .map(Some)
}

/// Apply batch observation operations with strict JSON validation under the facet trust lock.
pub fn record_observation_ops_strict(
    journal_root: &Path,
    facet_dir: &str,
    entity_query: &str,
    operations: &[Value],
    source_day: Option<&str>,
) -> Result<ObservationOperationCounts, ObservationWriteError> {
    retry_record_operation(|| {
        let _trust = hold_facet_trust_lock(journal_root)?;
        let entity_dir = match resolve_observation_entity_dir(journal_root, facet_dir, entity_query)
            .map_err(|e| ObservationWriteError::Resolve(e.to_string()))?
        {
            ObservationEntityResolution::Resolved { entity_dir } => {
                // A folder whose link names a merged or deleted entity (or an
                // orphan folder named by one) is not a match: notes written
                // there would sit where nothing lists them.
                let linked = linked_entity_id(journal_root, facet_dir, &entity_dir)
                    .unwrap_or_else(|| entity_dir.clone());
                if super::retired::retired_state(journal_root, &linked)
                    .map_err(ObservationWriteError::Resolve)?
                    .is_some()
                {
                    return Err(ObservationWriteError::Retired { entity_id: linked });
                }
                entity_dir
            }
            ObservationEntityResolution::NoSuchEntity => {
                let entity_id = solstone_core_entity_matching::written_entity_id(entity_query);
                // A merged or deleted entity is never recreated, not even as a
                // bare link its observations would be hidden behind.
                if super::retired::retired_state(journal_root, &entity_id)
                    .map_err(ObservationWriteError::Resolve)?
                    .is_some()
                {
                    return Err(ObservationWriteError::Retired { entity_id });
                }
                ensure_facet_relationship_internal(
                    journal_root,
                    facet_dir,
                    &entity_id,
                    entity_query,
                )?
            }
        };
        let outcome = apply_observation_change(
            journal_root,
            facet_dir,
            &entity_dir,
            ObservationChange::ApplyOps {
                ops: operations.to_vec(),
                source_day: source_day.map(str::to_owned),
            },
        )?;
        match outcome {
            ObservationWriteOutcome::OpsApplied { counts } => Ok(counts),
            _ => Ok(ObservationOperationCounts::default()),
        }
    })
}

/// Recovery must use the same calendar day and owner protections as a fresh operation.
pub fn same_observation_day(source: Option<&str>, day: &str) -> Option<bool> {
    Some(normalize_day(source?)? == normalize_day(day)?)
}

pub fn observation_protected(rows: &[ObservationRow], planned: &ObservationRow, day: &str) -> bool {
    let content = normalize_observation_content(&planned.content);
    superseded_by_owner_or_history(rows, &content, Some(day))
        || rows.iter().any(|row| {
            (row.id != planned.id || row.retired.is_some())
                && same_observation_day(row.source_day.as_deref(), day) == Some(true)
                && normalize_observation_content(&row.content) == content
                && (row.relation == planned.relation || row.retired.is_some())
        })
}

fn superseded_by_owner_or_history(
    rows: &[ObservationRow],
    candidate_norm: &str,
    source_day: Option<&str>,
) -> bool {
    let op_day = source_day.and_then(normalize_day);
    let same_day = |row_day: Option<&str>| match op_day {
        Some(day) => row_day.and_then(normalize_day) == Some(day),
        None => true,
    };
    rows.iter().any(|row| {
        let owner_retired = row
            .retired
            .as_ref()
            .is_some_and(|retired| retired.by == "owner")
            && normalize_observation_content(&row.content) == candidate_norm
            && same_day(row.source_day.as_deref());
        let in_history = row.history.iter().any(|prior| {
            normalize_observation_content(&prior.content) == candidate_norm
                && same_day(prior.source_day.as_deref())
        });
        owner_retired || in_history
    })
}

/// `zone` is the owner's: a note that names no day is from the day it was
/// observed there.
pub fn apply_ops_to_parsed(
    parsed: &ParsedObservations,
    operations: &[Value],
    source_day: Option<&str>,
    zone: &TimeZone,
) -> Result<(Vec<ObservationRow>, ObservationOperationCounts, bool), ObservationWriteError> {
    let mut rows = parsed.full_rows.clone();
    let mut counts = ObservationOperationCounts::default();
    let mut changed = false;

    let now = Timestamp::now().as_millisecond();
    let next_id_start = rows.iter().map(|r| r.id).max().unwrap_or(0) + 1;
    let mut next_id = next_id_start;

    for op_val in operations {
        let Some(op_obj) = op_val.as_object() else {
            counts.refused += 1;
            counts.skipped += 1;
            continue;
        };
        let op_type = op_obj.get("op").and_then(Value::as_str).unwrap_or("");

        if op_type == "add" {
            let content = op_obj
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if content.is_empty() {
                counts.refused += 1;
                counts.skipped += 1;
                continue;
            }

            let rel_val = op_obj.get("relation").filter(|v| !v.is_null());
            let candidate_norm = normalize_observation_content(content);

            // A duplicate is a still-live row whose normalized content, source day
            // and relation all match what this add would produce — the same triple
            // §6 dedups on, "present and equal" included. A now-retired row (e.g.
            // dropped earlier in this same batch), a distinct relation, or a day
            // that isn't both present and equal is not a duplicate; matching
            // content alone here silently swallowed legitimate repeats.
            let already_present = source_day.is_some()
                && rows.iter().any(|r| {
                    r.retired.is_none()
                        && normalize_observation_content(&r.content) == candidate_norm
                        && r.source_day.as_deref() == source_day
                        && r.relation.as_ref() == rel_val
                });

            if already_present || superseded_by_owner_or_history(&rows, &candidate_norm, source_day)
            {
                counts.keep += 1;
                continue;
            }

            rows.push(ObservationRow {
                id: next_id,
                content: content.to_owned(),
                observed_at: now,
                source_day: source_day.map(str::to_owned),
                relation: rel_val.cloned(),
                by: Some("model".to_owned()),
                history: Vec::new(),
                retired: None,
                raw_json: None,
            });
            next_id += 1;
            counts.add += 1;
            changed = true;
            continue;
        }

        if op_type == "skip" {
            counts.skip += 1;
            counts.skipped += 1;
            continue;
        }

        if op_type == "keep" {
            counts.keep += 1;
            continue;
        }

        if !matches!(op_type, "replace" | "update" | "drop") {
            counts.refused += 1;
            counts.skipped += 1;
            continue;
        }

        let target_id_opt = op_obj.get("target_id").and_then(Value::as_u64);
        let full_idx_opt = if let Some(target_id) = target_id_opt {
            rows.iter()
                .position(|r| r.id == target_id && r.retired.is_none())
        } else {
            None
        };

        let target_quote_val = op_obj.get("target_quote").and_then(Value::as_str);

        let Some(full_idx) = full_idx_opt else {
            counts.refused += 1;
            counts.skipped += 1;
            continue;
        };

        let candidate = &rows[full_idx];
        if let Some(target_quote) = target_quote_val {
            if !matches_quote(&candidate.content, target_quote) {
                counts.refused += 1;
                counts.skipped += 1;
                continue;
            }
        } else {
            // A `target_id` alone is a positional reference into a batch's own
            // snapshot, not an identity check — every indexed op, drop included,
            // needs the quote to confirm it is touching the row it thinks it is.
            counts.refused += 1;
            counts.skipped += 1;
            continue;
        }

        let op_date_opt = source_day.and_then(normalize_day);
        let target_date_opt = observation_day(candidate, zone).and_then(|d| normalize_day(&d));
        let older_than_target = op_date_opt
            .zip(target_date_opt)
            .is_some_and(|(op_date, target_date)| op_date < target_date);

        match op_type {
            "replace" | "update" => {
                let content = op_obj
                    .get("content")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim();
                if content.is_empty() {
                    counts.refused += 1;
                    counts.skipped += 1;
                    continue;
                }
                // A replacement that says something else is a new note, and the
                // one it targets stays. A note the owner wrote is refused below.
                let different_fact = candidate.by.as_deref() != Some("owner")
                    && states_a_different_fact(&candidate.content, content);
                if older_than_target || different_fact {
                    let rel_val = op_obj.get("relation").filter(|v| !v.is_null());
                    let candidate_norm = normalize_observation_content(content);
                    let already_present = rows.iter().any(|r| {
                        r.retired.is_none()
                            && normalize_observation_content(&r.content) == candidate_norm
                            && r.source_day.as_deref().and_then(normalize_day) == op_date_opt
                            && r.relation.as_ref() == rel_val
                    });
                    if already_present
                        || superseded_by_owner_or_history(&rows, &candidate_norm, source_day)
                    {
                        counts.keep += 1;
                        continue;
                    }
                    rows.push(ObservationRow {
                        id: next_id,
                        content: content.to_owned(),
                        observed_at: now,
                        source_day: source_day.map(str::to_owned),
                        relation: rel_val.cloned(),
                        by: Some("model".to_owned()),
                        history: Vec::new(),
                        retired: None,
                        raw_json: None,
                    });
                    next_id += 1;
                    counts.add += 1;
                    changed = true;
                    continue;
                }
                let target_row = &mut rows[full_idx];
                // Daily model updates never overwrite notes written or edited by the owner.
                if target_row.by.as_deref() == Some("owner") {
                    counts.refused += 1;
                    counts.skipped += 1;
                    continue;
                }
                let old_history = HistoryEntry {
                    content: target_row.content.clone(),
                    observed_at: target_row.observed_at,
                    source_day: target_row.source_day.clone(),
                    relation: target_row.relation.clone(),
                    by: target_row.by.clone(),
                };
                target_row.history.push(old_history);
                target_row.content = content.to_owned();
                target_row.observed_at = now;
                target_row.source_day = source_day.map(str::to_owned);
                if let Some(rel) = op_obj.get("relation").filter(|v| !v.is_null()) {
                    target_row.relation = Some(rel.clone());
                }
                target_row.by = Some("model".to_owned());
                counts.replace += 1;
                counts.update += 1;
                changed = true;
            }
            "drop" => {
                if older_than_target || rows[full_idx].by.as_deref() == Some("owner") {
                    counts.refused += 1;
                    counts.skipped += 1;
                    continue;
                }
                rows[full_idx].retired = Some(Retired {
                    at: now,
                    by: "model".to_owned(),
                    moved_to: None,
                });
                counts.drop += 1;
                changed = true;
            }
            _ => unreachable!(),
        }
    }

    Ok((rows, counts, changed))
}

/// A quote without a letter or digit, in any script, names no note.
fn matches_quote(candidate_content: &str, target_quote: &str) -> bool {
    if !target_quote.chars().any(char::is_alphanumeric) {
        return false;
    }
    let cand_norm = normalize_observation_content(candidate_content);
    let quote_norm = normalize_observation_content(target_quote);
    cand_norm.contains(&quote_norm)
}

fn retry_add_operation<T>(
    mut operation: impl FnMut() -> Result<T, ObservationWriteError>,
) -> Result<T, ObservationWriteError> {
    for attempt in 0..OBSERVATION_RETRY_ATTEMPTS {
        match operation() {
            Ok(result) => return Ok(result),
            Err(ObservationWriteError::Write(AtomicWriteError::Io { .. }))
                if attempt + 1 < OBSERVATION_RETRY_ATTEMPTS =>
            {
                jitter_sleep(25 * (attempt + 1));
            }
            Err(other) => return Err(other),
        }
    }
    operation()
}

fn retry_record_operation<T>(
    mut operation: impl FnMut() -> Result<T, ObservationWriteError>,
) -> Result<T, ObservationWriteError> {
    for attempt in 0..OBSERVATION_RETRY_ATTEMPTS {
        match operation() {
            Ok(result) => return Ok(result),
            Err(
                ObservationWriteError::TrustLock(_)
                | ObservationWriteError::Write(AtomicWriteError::Io { .. }),
            ) if attempt + 1 < OBSERVATION_RETRY_ATTEMPTS => {
                jitter_sleep(25 * (attempt + 1));
            }
            Err(other) => return Err(other),
        }
    }
    operation()
}

pub fn retry_add_for_test<T>(
    operation: impl FnMut() -> Result<T, ObservationWriteError>,
) -> Result<T, ObservationWriteError> {
    retry_add_operation(operation)
}

pub fn retry_record_for_test<T>(
    operation: impl FnMut() -> Result<T, ObservationWriteError>,
) -> Result<T, ObservationWriteError> {
    retry_record_operation(operation)
}

fn jitter_sleep(maximum_ms: usize) {
    let entropy = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        ^ u128::from(std::process::id());
    thread::sleep(Duration::from_millis(
        1 + (entropy % (maximum_ms as u128)) as u64,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn removing_notes_queues_the_absent_path_and_propagates_queue_failure() {
        for blocked in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let path = root
                .path()
                .join("facets/work/entities/alice/observations.jsonl");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(
                &path,
                "{\"id\":1,\"content\":\"saved fact\",\"observed_at\":1000}\n",
            )
            .unwrap();
            if blocked {
                std::fs::create_dir(root.path().join("indexer")).unwrap();
                std::fs::write(root.path().join("indexer/todo"), "blocked directory").unwrap();
            }
            let result = apply_observation_change(
                root.path(),
                "work",
                "alice",
                ObservationChange::RemoveFile,
            );
            assert!(!path.exists());
            assert_eq!(result.is_err(), blocked);
            if !blocked {
                let status = solstone_core_indexer_todo::inspect(root.path()).unwrap();
                assert!(
                    status
                        .keys
                        .contains(&"facets/work/entities/alice/observations.jsonl".to_owned())
                );
                assert!(status.keys.contains(&"@entity-search".to_owned()));
            }
        }
    }

    #[test]
    fn parser_handles_strict_legacy_and_derived_ids() {
        let legacy_jsonl = "{\"content\":\"First fact\",\"observed_at\":1000}\n{\"content\":\"Second fact\",\"observed_at\":2000}\n";
        let parsed =
            parse_observation_file(legacy_jsonl, ObservationParseSource::CapturedSnapshot).unwrap();
        assert_eq!(parsed.full_rows.len(), 2);
        assert_eq!(parsed.full_rows[0].id, 1);
        assert_eq!(parsed.full_rows[0].content, "First fact");
        assert_eq!(parsed.full_rows[0].by, None);
        assert_eq!(parsed.full_rows[1].id, 2);
        assert_eq!(parsed.full_rows[1].content, "Second fact");
    }

    #[test]
    fn parser_respects_explicit_ids_and_derives_above_max() {
        let jsonl = "{\"id\":5,\"content\":\"Explicit 5\",\"observed_at\":1000}\n{\"content\":\"Derived 6\",\"observed_at\":2000}\n";
        let parsed =
            parse_observation_file(jsonl, ObservationParseSource::CapturedSnapshot).unwrap();
        assert_eq!(parsed.full_rows[0].id, 5);
        assert_eq!(parsed.full_rows[1].id, 6);
    }

    #[test]
    fn parser_collapses_same_content_and_same_day() {
        let jsonl = "{\"content\":\"Fact A\",\"observed_at\":1000,\"source_day\":\"20260101\"}\n{\"content\":\"Fact A\",\"observed_at\":2000,\"source_day\":\"20260101\"}\n{\"content\":\"Fact A\",\"observed_at\":3000,\"source_day\":\"20260102\"}\n";
        let parsed =
            parse_observation_file(jsonl, ObservationParseSource::CapturedSnapshot).unwrap();
        assert_eq!(parsed.full_rows.len(), 3);
        assert!(parsed.full_rows[0].retired.is_none());
        assert_eq!(
            parsed.full_rows[1].retired,
            Some(Retired {
                at: 2000,
                by: "dedup".to_string(),
                moved_to: None,
            })
        );
        assert!(parsed.full_rows[2].retired.is_none());
        assert_eq!(parsed.live_count(), 2);
    }

    #[test]
    fn parser_rejects_malformed_lines() {
        let bad_json = "not json";
        assert!(matches!(
            parse_observation_file(bad_json, ObservationParseSource::CapturedSnapshot),
            Err(ObservationStoreError::MalformedObservation { line: 1, .. })
        ));

        let not_object = "12345";
        assert!(matches!(
            parse_observation_file(not_object, ObservationParseSource::CapturedSnapshot),
            Err(ObservationStoreError::MalformedObservation { line: 1, .. })
        ));

        let invalid_id = "{\"id\":\"abc\",\"content\":\"Fact\"}";
        assert!(matches!(
            parse_observation_file(invalid_id, ObservationParseSource::CapturedSnapshot),
            Err(ObservationStoreError::MalformedObservation { line: 1, .. })
        ));
    }

    #[test]
    fn normalized_duplicate_guard_matches() {
        let base = "Prefers async communication!";
        assert_eq!(
            normalize_observation_content(base),
            normalize_observation_content("  prefers   async COMMUNICATION.  ")
        );
    }

    #[test]
    fn apply_ops_to_parsed_by_target_id() {
        let jsonl = "{\"id\":1,\"content\":\"Original fact one\",\"observed_at\":1000}\n{\"id\":2,\"content\":\"Original fact two\",\"observed_at\":2000}\n";
        let parsed =
            parse_observation_file(jsonl, ObservationParseSource::CapturedSnapshot).unwrap();

        // 1. Unknown target_id -> refused
        let ops = vec![
            json!({"op": "replace", "target_id": 99, "target_quote": "Original", "content": "New content"}),
        ];
        let (_rows, counts, changed) =
            apply_ops_to_parsed(&parsed, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
        assert_eq!(counts.refused, 1);
        assert!(!changed);

        // 2. Mismatched target_quote -> refused
        let ops = vec![
            json!({"op": "replace", "target_id": 1, "target_quote": "Nonexistent quote", "content": "New content"}),
        ];
        let (_rows, counts, changed) =
            apply_ops_to_parsed(&parsed, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
        assert_eq!(counts.refused, 1);
        assert!(!changed);

        // 3. Valid replace -> replaced, preserves id=1, records history
        let ops = vec![
            json!({"op": "replace", "target_id": 1, "target_quote": "Original fact one", "content": "Updated fact one"}),
        ];
        let (rows, counts, changed) =
            apply_ops_to_parsed(&parsed, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
        assert_eq!(counts.replace, 1);
        assert!(changed);
        assert_eq!(rows[0].id, 1);
        assert_eq!(rows[0].content, "Updated fact one");
        assert_eq!(rows[0].history.len(), 1);
        assert_eq!(rows[0].history[0].content, "Original fact one");

        // 4. Valid drop -> retired
        let ops = vec![json!({"op": "drop", "target_id": 2, "target_quote": "Original fact two"})];
        let (rows, counts, changed) =
            apply_ops_to_parsed(&parsed, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
        assert_eq!(counts.drop, 1);
        assert!(changed);
        assert_eq!(rows[1].id, 2);
        assert!(rows[1].retired.is_some());

        // 5. Same content, but row 1 carries no source_day — §6 only dedups a day
        // that is present and equal, so an add naming a day is not a duplicate of
        // an undated row and must go through.
        let ops = vec![json!({"op": "add", "content": "original fact one"})];
        let (rows, counts, changed) =
            apply_ops_to_parsed(&parsed, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
        assert_eq!(counts.add, 1);
        assert!(changed);
        assert_eq!(rows.last().unwrap().content, "original fact one");

        // 6. Same content, same day and same (absent) relation as an already-live
        // row -> the write-time guard mirrors §6 and keeps the one row.
        let same_day = "{\"id\":1,\"content\":\"Original fact one\",\"observed_at\":1000,\"source_day\":\"20260910\"}\n";
        let dated =
            parse_observation_file(same_day, ObservationParseSource::CapturedSnapshot).unwrap();
        let ops = vec![json!({"op": "add", "content": "original fact one"})];
        let (rows, counts, changed) =
            apply_ops_to_parsed(&dated, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
        assert_eq!(counts.keep, 1);
        assert!(!changed);
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn a_replaced_note_is_saved_with_its_new_time_and_no_other_line_changes() {
        // The time as a number, as text, from the day alone, and not there.
        let text: String = [
            json!({"id": 1, "content": "Keeps bees", "observed_at": 1000}),
            json!({"id": 2, "content": "Bakes bread", "observed_at": "2026-09-01"}),
            json!({"id": 3, "content": "Plays chess", "source_day": "20260901"}),
            json!({"id": 4, "content": "Likes tea"}),
        ]
        .iter()
        .map(|line| format!("{line}\n"))
        .collect();
        let parsed =
            parse_observation_file(&text, ObservationParseSource::CapturedSnapshot).unwrap();
        assert_eq!(serialize_observation_rows(&parsed.full_rows), text);
        let contents = ["Keeps bees", "Bakes bread", "Plays chess", "Likes tea"];
        for (index, content) in contents.into_iter().enumerate() {
            let ops = [json!({
                "op": "replace", "target_id": index + 1, "target_quote": content,
                "content": format!("{content} on weekends"),
            })];
            let (rows, counts, _) =
                apply_ops_to_parsed(&parsed, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
            assert_eq!(counts.replace, 1, "{content}");
            let saved = serialize_observation_rows(&rows);
            for (at, (was, now)) in text.lines().zip(saved.lines()).enumerate() {
                assert_eq!(was == now, at != index, "{content}: line {at}");
            }
            let read =
                parse_observation_file(&saved, ObservationParseSource::CapturedSnapshot).unwrap();
            assert_eq!(
                read.full_rows[index].observed_at, rows[index].observed_at,
                "{content}"
            );
            assert_eq!(serialize_observation_rows(&read.full_rows), saved);
        }
    }

    /// The quote shows which note the change is about, so one that names no
    /// word names no note.
    #[test]
    fn a_change_whose_quote_has_no_letter_or_digit_is_refused() {
        let line = json!({"id": 1, "content": "東京に住む。 Really...", "observed_at": 1000});
        let parsed = parse_observation_content(&format!("{line}\n")).unwrap();
        for (quote, applied) in [
            ("", false),
            ("  ", false),
            ("...", false),
            ("!!!", false),
            ("。", false),
            ("東京", true),
            ("REALLY", true),
        ] {
            for op in ["replace", "drop"] {
                let ops = [json!({
                    "op": op, "target_id": 1, "target_quote": quote, "content": "京都に住む。",
                })];
                let (_, counts, changed) =
                    apply_ops_to_parsed(&parsed, &ops, Some("20260910"), &TimeZone::UTC).unwrap();
                assert_eq!(
                    (changed, counts.refused),
                    (applied, usize::from(!applied)),
                    "{op} {quote:?}"
                );
            }
        }
    }

    #[test]
    fn notes_about_a_name_with_nothing_to_file_them_under_write_nothing() {
        let root = tempfile::tempdir().unwrap();
        let entities = root.path().join("facets/work/entities");
        #[allow(clippy::disallowed_methods)]
        std::fs::create_dir_all(&entities).unwrap();
        let add = [json!({"op": "add", "content": "Likes tea"})];
        let saved = |name: &str| {
            record_observation_ops_strict(root.path(), "work", name, &add, Some("20260910"))
        };
        assert!(saved("!!!").is_err());
        #[allow(clippy::disallowed_methods)]
        let written = std::fs::read_dir(&entities).unwrap().count();
        assert_eq!(written, 0);
        assert_eq!(saved("Ada").unwrap().add, 1);
    }

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn observations_order_by_source_day_and_refuse_anachronistic_clobber() {
        let root = tempfile::tempdir().unwrap();
        let path = root
            .path()
            .join("facets/work/entities/alice/observations.jsonl");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            "{\"id\":1,\"content\":\"Staff engineer at Acme Corp\",\"observed_at\":1000,\"source_day\":\"20260910\"}\n",
        )
        .unwrap();

        // Backfilling 2014 later (observed_at > 1000) cannot overwrite or drop 2026 facts.
        let ops = vec![
            json!({"op": "replace", "target_id": 1, "target_quote": "Staff engineer", "content": "Intern at Kestrel Robotics"}),
            json!({"op": "drop", "target_id": 1, "target_quote": "Staff engineer"}),
        ];
        let outcome = apply_observation_change(
            root.path(),
            "work",
            "alice",
            ObservationChange::ApplyOps {
                ops,
                source_day: Some("20140615".to_owned()),
            },
        )
        .unwrap();
        let ObservationWriteOutcome::OpsApplied { counts } = outcome else {
            panic!("expected OpsApplied");
        };
        assert_eq!(counts.replace, 0);
        assert_eq!(counts.add, 1);
        assert_eq!(counts.refused, 1);

        let newest = read_live_observations(
            root.path(),
            "work",
            "alice",
            ObservationReadQuery {
                order: ObservationReadOrder::Newest,
                limit: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(newest.items.len(), 2);
        assert_eq!(newest.items[0].source_day.as_deref(), Some("20260910"));
        assert_eq!(newest.items[0].content, "Staff engineer at Acme Corp");
        assert_eq!(newest.items[1].source_day.as_deref(), Some("20140615"));
        assert_eq!(newest.items[1].content, "Intern at Kestrel Robotics");

        // Undated 2026 live/owner observation (source_day: None, observed_at in 2026) is also protected.
        let ts_2026 = 1_790_000_000_000_i64;
        apply_observation_change(
            root.path(),
            "work",
            "alice",
            ObservationChange::AppendMany {
                rows: vec![
                    IncomingObservationRow {
                        content: "Lives in Denver".to_owned(),
                        observed_at: ts_2026,
                        source_day: None,
                        relation: None,
                    },
                    IncomingObservationRow {
                        content: "Lives in Denver".to_owned(),
                        observed_at: ts_2026,
                        source_day: None,
                        relation: None,
                    },
                ],
                actor: "owner",
            },
        )
        .unwrap();
        let undated_ops = vec![
            json!({"op": "drop", "target_id": 3, "target_quote": "Lives in Denver"}),
            json!({"op": "replace", "target_id": 3, "target_quote": "Lives in Denver", "content": "Lived in Boston"}),
        ];
        let out2 = apply_observation_change(
            root.path(),
            "work",
            "alice",
            ObservationChange::ApplyOps {
                ops: undated_ops,
                source_day: Some("20150501".to_owned()),
            },
        )
        .unwrap();
        let ObservationWriteOutcome::OpsApplied { counts: c2 } = out2 else {
            panic!("expected OpsApplied");
        };
        assert_eq!(
            c2.refused, 1,
            "2015 backfill cannot drop undated 2026 observation"
        );
        assert_eq!(
            c2.replace, 0,
            "2015 backfill cannot overwrite undated 2026 observation"
        );
        assert_eq!(
            c2.add, 1,
            "2015 replacement converts into dated historical addition"
        );
    }

    #[test]
    fn a_replacement_that_says_something_else_keeps_the_note_and_adds_its_own() {
        let note = |content: &str| {
            let row =
                json!({"id": 1, "content": content, "observed_at": 1000, "source_day": "20260910"});
            parse_observation_file(
                &format!("{row}\n"),
                ObservationParseSource::CapturedSnapshot,
            )
            .unwrap()
        };
        let relation =
            json!({"kind": "knows", "target_name": "Bo", "target_entity_id": "bo", "note": null});
        let replace = |before: &str, after: &str, day: &str| {
            let ops = [
                json!({"op": "replace", "target_id": 1, "target_quote": before, "content": after, "relation": relation}),
            ];
            let (rows, counts, _) =
                apply_ops_to_parsed(&note(before), &ops, Some(day), &TimeZone::UTC).unwrap();
            (rows, counts)
        };

        for day in ["20260910", "20260911"] {
            for (before, after) in [
                (
                    "Works as a nurse at a clinic in Leeds",
                    "Prefers email over phone calls",
                ),
                (
                    "週に二回ヨガ教室に通っている",
                    "大阪の設計事務所で働いている",
                ),
            ] {
                let (rows, counts) = replace(before, after, day);
                assert_eq!((counts.add, counts.replace), (1, 0), "{day} {after}");
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0], note(before).full_rows[0], "{day} {after}");
                assert_eq!(rows[1].id, 2);
                assert_eq!(rows[1].content, after);
                assert_eq!(rows[1].source_day.as_deref(), Some(day));
                assert_eq!(rows[1].relation.as_ref(), Some(&relation));
                assert_eq!(rows[1].by.as_deref(), Some("model"));
            }

            for (before, after) in [
                // Reworded, then corrected in detail.
                ("週に二回ヨガ教室に通っている", "ヨガ教室に週2回通っている"),
                (
                    "Works as a nurse at a clinic in Leeds",
                    "Is a nurse at a children's clinic in York",
                ),
                // Said again at much greater length.
                (
                    "Works at Acme",
                    "Works at Acme as a staff engineer on the payments platform, leading reliability work across three regions",
                ),
                // Too short to compare.
                ("Retired", "Not working"),
                ("営業担当", "営業を担当"),
            ] {
                let (rows, counts) = replace(before, after, day);
                assert_eq!((counts.add, counts.replace), (0, 1), "{day} {after}");
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].content, after);
                assert_eq!(rows[0].history[0].content, before);
            }
        }
    }

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn apply_ops_preserves_owner_edits_and_skips_readding_history_or_owner_hidden() {
        let root = tempfile::tempdir().unwrap();
        let link_dir = root.path().join("facets/work/entities/alice");
        std::fs::create_dir_all(&link_dir).unwrap();
        std::fs::write(link_dir.join("entity.json"), r#"{"entity_id":"alice"}"#).unwrap();

        // Seed a model-written note, then edit it as the owner.
        apply_observation_change(
            root.path(),
            "work",
            "alice",
            ObservationChange::AppendMany {
                rows: vec![IncomingObservationRow {
                    content: "Works at OldCo".to_owned(),
                    observed_at: 1_700_000_000_000,
                    source_day: Some("20260901".to_owned()),
                    relation: None,
                }],
                actor: "model",
            },
        )
        .unwrap();

        let edited = edit_observation_by_owner(root.path(), "work", "alice", 1, "Works at NewCo")
            .unwrap()
            .expect("edited row");
        assert_eq!(edited.content, "Works at NewCo");
        assert_eq!(edited.by.as_deref(), Some("owner"));
        assert_eq!(edited.history.len(), 1);
        assert_eq!(edited.history[0].content, "Works at OldCo");

        // Daily model update trying to overwrite, drop, or re-add the earlier wording is blocked.
        let outcome = apply_observation_change(
            root.path(),
            "work",
            "alice",
            ObservationChange::ApplyOps {
                ops: vec![
                    json!({"op": "replace", "target_id": 1, "target_quote": "Works at NewCo", "content": "Model overwrite"}),
                    json!({"op": "drop", "target_id": 1, "target_quote": "Works at NewCo"}),
                    json!({"op": "add", "content": "Works at OldCo"}),
                ],
                source_day: Some("20260901".to_owned()),
            },
        )
        .unwrap();
        let ObservationWriteOutcome::OpsApplied { counts } = outcome else {
            panic!("expected OpsApplied");
        };
        assert_eq!(counts.replace, 0);
        assert_eq!(counts.drop, 0);
        assert_eq!(counts.add, 0);
        assert_eq!(counts.refused, 2);
        assert_eq!(counts.keep, 1);

        // Hide the note as owner; re-running the day must not re-add it.
        set_observation_hidden_by_owner(root.path(), "work", "alice", 1, true)
            .unwrap()
            .expect("hidden");
        let after_hide = apply_observation_change(
            root.path(),
            "work",
            "alice",
            ObservationChange::ApplyOps {
                ops: vec![json!({"op": "add", "content": "Works at NewCo"})],
                source_day: Some("20260901".to_owned()),
            },
        )
        .unwrap();
        let ObservationWriteOutcome::OpsApplied { counts: c_hide } = after_hide else {
            panic!("expected OpsApplied");
        };
        assert_eq!(c_hide.add, 0);
        assert_eq!(c_hide.keep, 1);

        // Restore as owner makes it live again.
        let restored = set_observation_hidden_by_owner(root.path(), "work", "alice", 1, false)
            .unwrap()
            .expect("restored");
        assert!(restored.retired.is_none());
    }
}
