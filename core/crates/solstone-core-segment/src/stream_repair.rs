// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Tolerant stream-registry inspection and targeted stream-tail repair.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use solstone_core_journal_io::{
    LockOptions, MalformedPolicy, bump_stream_marker, hold_lock, read_json,
};

use crate::stream_record::{
    REGISTRY_LOCK_NAME, registry_json_paths, stream_record_path, write_stream_record,
};
use crate::{
    Kind, OwnerDeletionState, SegmentDir, SegmentError, StreamAdvance, StreamRecord,
    is_safe_stream_component, list_days, owner_deletion_state,
};

/// The tail derived from validated segment markers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarkerTail<'a> {
    pub last_day: &'a str,
    pub last_segment: &'a str,
    pub max_seq: u64,
}

/// Why a marker-driven repair made no change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnchangedReason {
    AlreadyCurrent,
    RecordAhead,
}

/// The result of a marker-driven stream-tail repair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepairOutcome {
    Repaired,
    Unchanged(UnchangedReason),
    NoRecord,
    Malformed,
    Locked,
    WriteFailed,
}

/// A registry entry that the tolerant scan could not use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamRecordAnomaly {
    Malformed,
}

/// A tolerant registry scan: valid object records and isolated bad files.
#[derive(Debug, Default)]
pub struct TolerantStreamRecords {
    pub records: Vec<(String, Value)>,
    pub anomalies: Vec<(PathBuf, StreamRecordAnomaly)>,
}

/// Read one registry record without normalizing its keys or values.
pub fn read_stream_record(journal: &Path, name: &str) -> Result<Option<Value>, SegmentError> {
    if !is_safe_stream_component(name) {
        return Ok(None);
    }
    read_stream_record_value(&stream_record_path(journal, name))
}

/// Read every registry record independently, preserving valid raw objects when
/// another record is malformed.
pub fn list_stream_records_tolerant(journal: &Path) -> Result<TolerantStreamRecords, SegmentError> {
    let mut result = TolerantStreamRecords::default();
    for path in registry_json_paths(journal)? {
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_owned();
        match read_stream_record_value(&path) {
            Ok(Some(value)) if value.is_object() => result.records.push((name, value)),
            Ok(Some(_)) | Ok(None) | Err(_) => {
                result
                    .anomalies
                    .push((path, StreamRecordAnomaly::Malformed));
            }
        }
    }
    Ok(result)
}

/// Repair an existing registry record from a marker-derived tail. The initial
/// existence check intentionally precedes lock acquisition so a marker-only
/// stream never creates the registry directory or a lock sidecar.
pub fn repair_stream_tail_from_markers(
    journal: &Path,
    stream: &str,
    marker_tail: &MarkerTail<'_>,
    lock_options: LockOptions,
) -> RepairOutcome {
    if !is_safe_stream_component(stream) {
        return RepairOutcome::NoRecord;
    }
    let path = stream_record_path(journal, stream);
    if !path.exists() {
        return RepairOutcome::NoRecord;
    }
    let _lock = match hold_lock(&path, lock_options) {
        Ok(lock) => lock,
        Err(_) => return RepairOutcome::Locked,
    };
    repair_held_stream_tail(&path, marker_tail, None)
}

/// [`repair_stream_tail_from_markers`] for a caller already holding the lock.
/// `own` is the tail's own marker, when the caller knows which one that is: the
/// copy the record already keeps of it stays.
pub(crate) fn repair_held_stream_tail(
    path: &Path,
    marker_tail: &MarkerTail<'_>,
    own: Option<&StreamAdvance>,
) -> RepairOutcome {
    let value = match read_stream_record_value(path) {
        Ok(Some(value)) if value.is_object() => value,
        Ok(Some(_)) | Ok(None) | Err(_) => return RepairOutcome::Malformed,
    };
    let record: StreamRecord = match serde_json::from_value(value.clone()) {
        Ok(record) => record,
        Err(_) => return RepairOutcome::Malformed,
    };
    if record.seq > marker_tail.max_seq {
        return RepairOutcome::Unchanged(UnchangedReason::RecordAhead);
    }
    if record.seq == marker_tail.max_seq
        && record.last_day.as_deref() == Some(marker_tail.last_day)
        && record.last_segment.as_deref() == Some(marker_tail.last_segment)
    {
        return RepairOutcome::Unchanged(UnchangedReason::AlreadyCurrent);
    }
    let mut value = value;
    set_tail_fields(&mut value, marker_tail);
    if let Some(copy) = record.last_marker.filter(|copy| own == Some(copy)) {
        value["last_marker"] = json!(copy);
    }
    match write_stream_record(path, &value) {
        Ok(()) => RepairOutcome::Repaired,
        Err(_) => RepairOutcome::WriteFailed,
    }
}

/// The exact marker a stream record keeps for its tail, taken out while that
/// marker is rewritten. A device's stream accepts the marker on disk when its
/// record keeps no copy, so a stop at any point leaves one that can advance.
pub(crate) struct TailMarkerCopy {
    path: PathBuf,
    value: Value,
}

impl TailMarkerCopy {
    /// Take the copy out when the record's tail is `day`/`segment` and the copy
    /// is exactly `marker`. One that already disagrees is left as it is: that
    /// stream refuses to advance, and a move is no proof that it should.
    /// The caller holds the record's lock.
    pub(crate) fn take(
        path: &Path,
        day: &str,
        segment: &str,
        marker: &StreamAdvance,
    ) -> Result<Option<Self>, SegmentError> {
        // The tail repair that follows reports a record it can't use.
        let Ok(Some(mut value)) = read_stream_record_value(path) else {
            return Ok(None);
        };
        let Ok(record) = serde_json::from_value::<StreamRecord>(value.clone()) else {
            return Ok(None);
        };
        if record.last_day.as_deref() != Some(day)
            || record.last_segment.as_deref() != Some(segment)
            || record.last_marker.as_ref() != Some(marker)
        {
            return Ok(None);
        }
        let Some(object) = value.as_object_mut() else {
            return Ok(None);
        };
        object.remove("last_marker");
        write_stream_record(path, &value)?;
        Ok(Some(Self {
            path: path.to_path_buf(),
            value,
        }))
    }

    /// Keep the copy of whichever marker is on disk now.
    pub(crate) fn put(mut self, marker: &StreamAdvance) -> Result<(), SegmentError> {
        self.value["last_marker"] = json!(marker);
        write_stream_record(&self.path, &self.value)
    }
}

/// Point a raw registry object at a marker-derived tail, dropping the exact
/// marker kept for the previous tail. Every other field is left as written.
fn set_tail_fields(value: &mut Value, tail: &MarkerTail<'_>) {
    let object = value.as_object_mut().expect("registry record is an object");
    object.remove("last_marker");
    object.insert("last_day".to_owned(), json!(tail.last_day));
    object.insert("last_segment".to_owned(), json!(tail.last_segment));
    object.insert("seq".to_owned(), json!(tail.max_seq));
}

/// Set a registry tail after prune has already determined that its recorded
/// tail is absent. This preserves the prune path's intentionally best-effort,
/// lock-free behavior.
pub fn set_stream_tail_unconditionally(
    journal: &Path,
    stream: &str,
    last_day: Option<&str>,
    last_segment: Option<&str>,
    max_seq: u64,
) -> StreamRecord {
    let path = stream_record_path(journal, stream);
    let existing =
        read_stream_record_value(&path).ok().flatten().and_then(
            |value| match serde_json::from_value::<StreamRecord>(value.clone()) {
                Ok(record) if value.is_object() => Some((value, record)),
                Err(_) | Ok(_) => None,
            },
        );
    if let Some((mut value, record)) = existing {
        let object = value.as_object_mut().expect("object checked above");
        object.remove("last_marker");
        object.insert("last_day".to_owned(), json!(last_day));
        object.insert("last_segment".to_owned(), json!(last_segment));
        object.insert("seq".to_owned(), json!(record.seq.max(max_seq)));
        let updated: StreamRecord = serde_json::from_value(value.clone())
            .expect("in-place mutation preserves a usable stream record");
        let _ = write_stream_record(&path, &value);
        return updated;
    }

    let state = default_stream_record(stream, last_day, last_segment, max_seq);
    let _ = write_stream_record(&path, &state);
    state
}

/// Touch a chronicle day's stream health marker.
pub fn touch_stream_health_marker(
    journal: &Path,
    day: &str,
) -> Result<(), solstone_core_journal_io::AtomicWriteError> {
    bump_stream_marker(journal, day).map(|_| ())
}

fn read_stream_record_value(path: &Path) -> Result<Option<Value>, SegmentError> {
    match read_json(path, None, MalformedPolicy::Raise) {
        Ok(value) => Ok(value),
        Err(error @ solstone_core_journal_io::ReadError::Malformed(_)) => {
            Err(SegmentError::MalformedStreamRecord {
                path: path.to_path_buf(),
                source: error,
            })
        }
        Err(error) => Err(SegmentError::Read(error)),
    }
}

fn default_stream_record(
    stream: &str,
    last_day: Option<&str>,
    last_segment: Option<&str>,
    max_seq: u64,
) -> StreamRecord {
    StreamRecord {
        name: stream.to_owned(),
        kind: "unknown".to_owned(),
        host: None,
        platform: None,
        created_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0),
        last_day: last_day.map(ToOwned::to_owned),
        last_segment: last_segment.map(ToOwned::to_owned),
        seq: max_seq,
        cid: None,
        source: None,
        allocation: None,
        last_marker: None,
    }
}

// ---------------------------------------------------------------------------
// Stream-tail self-heal.
//
// `streams/<name>.json` is a tail index over the `stream.json` markers in the
// stream's segments. Two states leave every writer of a stream wedged and are
// resolved here from the markers alone: a record whose tail names a segment
// directory that is no longer on disk, and a stream whose record is gone while
// its markers remain. Anything else that does not match is reported and left.
// ---------------------------------------------------------------------------

/// Why the stream-tail self-heal left a stream as it was.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StreamTailHold {
    /// The record is ahead of every marker, but the segment directory its tail
    /// names (or an owner removal of it) is still on disk.
    TailPresent,
    /// The record is ahead and its tail is gone, but no marker of the stream
    /// survives to move the tail back to.
    NoMarker,
    /// More than one segment holds the newest marker sequence, or a marker that
    /// belongs to the stream could not be read.
    Ambiguous,
    /// The newest marker sits outside the directory the stream's writers
    /// resolve its segments in.
    Misplaced,
    /// A connection-memory stream, whose chain only its own writer moves.
    MemoryStream,
    /// The registry record could not be read as a stream record, or its tail
    /// could not be inspected.
    Malformed,
    /// The record's lock could not be acquired.
    Locked,
    /// The newest marker changed between the scan and the lock.
    Changed,
    /// The record could not be written.
    WriteFailed,
}

/// What one stream-tail self-heal changed and what it left alone.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StreamTailHealReport {
    /// Streams whose dangling tail was moved back to the newest marker still
    /// on disk.
    pub rewound: Vec<String>,
    /// Streams whose missing registry record was recreated from its markers.
    pub backfilled: Vec<String>,
    /// Streams that needed one of those repairs but were left as they were.
    pub held: Vec<(String, StreamTailHold)>,
}

impl StreamTailHealReport {
    /// True when the run wrote nothing.
    pub fn unchanged(&self) -> bool {
        self.rewound.is_empty() && self.backfilled.is_empty()
    }
}

/// Repair the two stream-tail states that block every writer of a stream:
///
/// - a registry record whose sequence is ahead of every marker of the stream
///   and whose tail segment directory is absent (not tombstoned, not mid
///   removal) is moved back to the newest marker still on disk;
/// - a stream with markers but no `streams/<name>.json` gets a record whose
///   tail is its newest marker. The record carries no device binding, the same
///   shape a prune-time tail rebuild writes.
///
/// The newest marker must be the only one at its sequence, every marker of
/// the stream must read, and it must sit where the stream's writers resolve
/// its segments; otherwise the stream is reported and left. A rewind holds the
/// record lock every stream writer holds; a backfill also holds the registry
/// lock, in the order binding takes them. Segment content and markers are only
/// read. Running it again on its own result changes nothing.
///
/// `Err` means the chronicle or the registry could not be listed, so no stream
/// was judged.
pub fn self_heal_stream_tails(
    journal: &Path,
    lock_options: LockOptions,
) -> Result<StreamTailHealReport, SegmentError> {
    let mut chains = scan_marker_chains(journal)?;
    let mut report = StreamTailHealReport::default();
    for path in registry_json_paths(journal)? {
        let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let chain = chains.remove(name);
        let ahead = match read_stream_record_value(&path) {
            Ok(Some(value)) => serde_json::from_value::<StreamRecord>(value)
                .is_ok_and(|record| record.seq > chain.as_ref().map_or(0, |c| c.max_seq)),
            Ok(None) | Err(_) => false,
        };
        if !ahead {
            continue;
        }
        match rewind_dangling_tail(journal, name, &path, chain.as_ref(), lock_options) {
            Ok(true) => report.rewound.push(name.to_owned()),
            Ok(false) => {}
            Err(hold) => report.held.push((name.to_owned(), hold)),
        }
    }
    for (name, chain) in &chains {
        let path = stream_record_path(journal, name);
        if !is_safe_stream_component(name) || path_present(&path) {
            continue;
        }
        match backfill_missing_record(journal, name, &path, chain, lock_options) {
            Ok(true) => report.backfilled.push(name.clone()),
            Ok(false) => {}
            Err(hold) => report.held.push((name.clone(), hold)),
        }
    }
    Ok(report)
}

/// The newest markers of one stream, as one scan of the chronicle found them.
#[derive(Debug, Default)]
struct MarkerChain {
    max_seq: u64,
    newest: Vec<NewestMarker>,
    unreadable: bool,
}

#[derive(Debug)]
struct NewestMarker {
    day: String,
    segment: String,
    marker: PathBuf,
    in_place: bool,
}

impl MarkerChain {
    /// The single newest marker the tail can move to, or why there is none.
    fn tail(&self) -> Result<&NewestMarker, StreamTailHold> {
        match self.newest.as_slice() {
            _ if self.unreadable => Err(StreamTailHold::Ambiguous),
            [] => Err(StreamTailHold::NoMarker),
            [newest] if newest.in_place => Ok(newest),
            [_] => Err(StreamTailHold::Misplaced),
            _ => Err(StreamTailHold::Ambiguous),
        }
    }
}

/// Read every segment marker once, without repairing or setting aside any of
/// them. A marker that cannot be read is charged to the stream it names, or
/// failing that to the stream directory it sits in.
fn scan_marker_chains(journal: &Path) -> Result<BTreeMap<String, MarkerChain>, SegmentError> {
    let mut chains: BTreeMap<String, MarkerChain> = BTreeMap::new();
    for (day, _) in list_days(journal)? {
        for segment in crate::list_segments(journal, &day)? {
            let marker = segment.path().join("stream.json");
            let value = match fs::read(&marker) {
                Ok(bytes) => serde_json::from_slice::<Value>(&bytes).ok(),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => None,
            };
            let named = value
                .as_ref()
                .and_then(|value| value.get("stream"))
                .and_then(Value::as_str)
                .filter(|stream| !stream.is_empty());
            let Some(stream) = named.or_else(|| {
                segment
                    .stream()
                    .directory()
                    .and_then(std::ffi::OsStr::to_str)
            }) else {
                continue;
            };
            let chain = chains.entry(stream.to_owned()).or_default();
            let seq = value
                .as_ref()
                .and_then(|value| value.get("seq"))
                .and_then(Value::as_u64)
                .filter(|seq| *seq > 0);
            let (Some(_), Some(seq), Some(name)) = (named, seq, segment.name().to_str()) else {
                chain.unreadable = true;
                continue;
            };
            if seq < chain.max_seq {
                continue;
            }
            if seq > chain.max_seq {
                chain.max_seq = seq;
                chain.newest.clear();
            }
            chain.newest.push(NewestMarker {
                day: day.clone(),
                segment: name.to_owned(),
                marker,
                in_place: segment.stream().matches(stream)
                    && is_safe_stream_component(stream)
                    && is_safe_stream_component(name),
            });
        }
    }
    Ok(chains)
}

fn rewind_dangling_tail(
    journal: &Path,
    name: &str,
    path: &Path,
    chain: Option<&MarkerChain>,
    lock_options: LockOptions,
) -> Result<bool, StreamTailHold> {
    let _lock = hold_lock(path, lock_options).map_err(|_| StreamTailHold::Locked)?;
    let mut value = match read_stream_record_value(path) {
        Ok(Some(value)) if value.is_object() => value,
        Ok(_) | Err(_) => return Err(StreamTailHold::Malformed),
    };
    let record: StreamRecord =
        serde_json::from_value(value.clone()).map_err(|_| StreamTailHold::Malformed)?;
    let max_seq = chain.map_or(0, |chain| chain.max_seq);
    if record.seq <= max_seq {
        return Ok(false);
    }
    if record.name != name {
        return Err(StreamTailHold::Malformed);
    }
    let (Some(day), Some(segment)) = (record.last_day.as_deref(), record.last_segment.as_deref())
    else {
        return Err(StreamTailHold::Malformed);
    };
    let recorded =
        SegmentDir::resolve(journal, day, segment, name).map_err(|_| StreamTailHold::Malformed)?;
    if !tail_directory_absent(recorded.path())? {
        return Err(StreamTailHold::TailPresent);
    }
    if is_memory_stream(name, &record.kind) {
        return Err(StreamTailHold::MemoryStream);
    }
    let chain = chain.ok_or(StreamTailHold::NoMarker)?;
    let tail = confirmed_tail(name, chain)?;
    set_tail_fields(&mut value, &tail);
    write_stream_record(path, &value).map_err(|_| StreamTailHold::WriteFailed)?;
    Ok(true)
}

fn backfill_missing_record(
    journal: &Path,
    name: &str,
    path: &Path,
    chain: &MarkerChain,
    lock_options: LockOptions,
) -> Result<bool, StreamTailHold> {
    if is_memory_stream(name, "") {
        return Err(StreamTailHold::MemoryStream);
    }
    chain.tail()?;
    let registry = journal.join("streams").join(REGISTRY_LOCK_NAME);
    let _registry_lock = hold_lock(registry, lock_options).map_err(|_| StreamTailHold::Locked)?;
    let _record_lock = hold_lock(path, lock_options).map_err(|_| StreamTailHold::Locked)?;
    if path_present(path) {
        return Ok(false);
    }
    let tail = confirmed_tail(name, chain)?;
    let record = default_stream_record(
        name,
        Some(tail.last_day),
        Some(tail.last_segment),
        tail.max_seq,
    );
    write_stream_record(path, &record).map_err(|_| StreamTailHold::WriteFailed)?;
    Ok(true)
}

/// The chain's newest marker, re-read under the caller's lock so a segment
/// moved or rewritten since the scan is not adopted as the tail.
fn confirmed_tail<'a>(
    name: &str,
    chain: &'a MarkerChain,
) -> Result<MarkerTail<'a>, StreamTailHold> {
    let newest = chain.tail()?;
    let current = fs::read(&newest.marker)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let unchanged = current.as_ref().is_some_and(|marker| {
        marker.get("stream").and_then(Value::as_str) == Some(name)
            && marker.get("seq").and_then(Value::as_u64) == Some(chain.max_seq)
    });
    if !unchanged {
        return Err(StreamTailHold::Changed);
    }
    Ok(MarkerTail {
        last_day: &newest.day,
        last_segment: &newest.segment,
        max_seq: chain.max_seq,
    })
}

/// Whether a recorded tail directory is simply gone: not on disk, and not
/// part-way through an owner removal. A path that cannot be inspected is
/// reported rather than taken for gone.
fn tail_directory_absent(path: &Path) -> Result<bool, StreamTailHold> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            match owner_deletion_state(path) {
                Ok(OwnerDeletionState::Live) => Ok(true),
                Ok(_) => Ok(false),
                Err(_) => Err(StreamTailHold::Malformed),
            }
        }
        Err(_) => Err(StreamTailHold::Malformed),
    }
}

fn is_memory_stream(name: &str, kind: &str) -> bool {
    name.starts_with("agent-memory-") || kind == Kind::AgentMemory.compat_label()
}

fn path_present(path: &Path) -> bool {
    !matches!(fs::symlink_metadata(path), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use solstone_core_journal_io::{LockOptions, hold_lock};

    use crate::test_support::TempDir;

    use super::*;

    fn record_path(root: &Path, name: &str) -> PathBuf {
        root.join("streams").join(format!("{name}.json"))
    }

    #[test]
    fn tolerant_list_keeps_valid_records_and_reports_bad_paths() {
        let temporary = TempDir::new();
        let valid = record_path(temporary.path(), "valid");
        fs::create_dir_all(valid.parent().unwrap()).unwrap();
        fs::write(&valid, br#"{"name":"valid","type":"observer"}"#).unwrap();
        let broken = record_path(temporary.path(), "broken");
        fs::write(&broken, b"{not json").unwrap();

        let listed = list_stream_records_tolerant(temporary.path()).unwrap();
        assert_eq!(listed.records.len(), 1);
        assert_eq!(listed.records[0].0, "valid");
        assert_eq!(listed.records[0].1["type"], "observer");
        assert_eq!(
            listed.anomalies,
            vec![(broken, StreamRecordAnomaly::Malformed)]
        );
    }

    #[test]
    fn marker_repair_preserves_legacy_and_unknown_fields() {
        let temporary = TempDir::new();
        let path = record_path(temporary.path(), "workstation");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            br#"{"name":"workstation","type":"observer","host":null,"platform":null,"created_at":1,"last_day":"20260101","last_segment":"090000_300","seq":1,"legacy":"kept"}"#,
        )
        .unwrap();

        assert_eq!(
            repair_stream_tail_from_markers(
                temporary.path(),
                "workstation",
                &MarkerTail {
                    last_day: "20260102",
                    last_segment: "100000_300",
                    max_seq: 2,
                },
                LockOptions::default(),
            ),
            RepairOutcome::Repaired
        );
        let value: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(value["type"], "observer");
        assert_eq!(value["legacy"], "kept");
        assert_eq!(value["last_day"], "20260102");
        assert_eq!(value["seq"], 2);
    }

    #[test]
    fn marker_repair_missing_record_creates_no_directory_or_lock() {
        let temporary = TempDir::new();
        assert_eq!(
            repair_stream_tail_from_markers(
                temporary.path(),
                "missing",
                &MarkerTail {
                    last_day: "20260101",
                    last_segment: "090000_300",
                    max_seq: 1,
                },
                LockOptions::default(),
            ),
            RepairOutcome::NoRecord
        );
        assert!(!temporary.path().join("streams").exists());
    }

    #[test]
    fn unsafe_stream_names_never_escape_the_registry_directory() {
        let temporary = TempDir::new();
        let escaped_name = format!(
            "../../{}-escaped",
            temporary.path().file_name().unwrap().to_str().unwrap()
        );
        let escaped = temporary.path().parent().unwrap().join(format!(
            "{}-escaped.json",
            temporary.path().file_name().unwrap().to_str().unwrap()
        ));
        let outside = TempDir::new();
        let absolute_name = outside.path().join("absolute-record");
        let absolute_record = outside.path().join("absolute-record.json");
        let marker_tail = MarkerTail {
            last_day: "20260101",
            last_segment: "090000_300",
            max_seq: 1,
        };

        for name in [escaped_name.as_str(), absolute_name.to_str().unwrap()] {
            assert_eq!(read_stream_record(temporary.path(), name).unwrap(), None);
            assert_eq!(
                repair_stream_tail_from_markers(
                    temporary.path(),
                    name,
                    &marker_tail,
                    LockOptions::default(),
                ),
                RepairOutcome::NoRecord
            );
        }

        assert!(!temporary.path().join("streams").exists());
        assert!(!escaped.exists());
        assert!(!absolute_record.exists());
    }

    #[test]
    fn marker_repair_does_not_touch_an_already_current_record() {
        let temporary = TempDir::new();
        let path = record_path(temporary.path(), "workstation");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let bytes = br#"{"name":"workstation","type":"observer","host":null,"platform":null,"created_at":1,"last_day":"20260101","last_segment":"090000_300","seq":2}"#;
        fs::write(&path, bytes).unwrap();
        assert_eq!(
            repair_stream_tail_from_markers(
                temporary.path(),
                "workstation",
                &MarkerTail {
                    last_day: "20260101",
                    last_segment: "090000_300",
                    max_seq: 2,
                },
                LockOptions::default(),
            ),
            RepairOutcome::Unchanged(UnchangedReason::AlreadyCurrent)
        );
        assert_eq!(fs::read(path).unwrap(), bytes);
    }

    #[test]
    fn marker_repair_reports_a_held_lock() {
        let temporary = TempDir::new();
        let path = record_path(temporary.path(), "workstation");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, br#"{"name":"workstation","type":"observer","host":null,"platform":null,"created_at":1,"last_day":null,"last_segment":null,"seq":0}"#).unwrap();
        let _held = hold_lock(&path, LockOptions::default()).unwrap();
        assert_eq!(
            repair_stream_tail_from_markers(
                temporary.path(),
                "workstation",
                &MarkerTail {
                    last_day: "20260101",
                    last_segment: "090000_300",
                    max_seq: 1,
                },
                LockOptions {
                    timeout: Duration::from_millis(10),
                    ..LockOptions::default()
                },
            ),
            RepairOutcome::Locked
        );
    }

    #[test]
    fn health_marker_creates_its_parent_and_surfaces_failure() {
        let temporary = TempDir::new();
        touch_stream_health_marker(temporary.path(), "20260101").unwrap();
        assert!(matches!(
            solstone_core_journal_io::read_health_marker(
                temporary.path(),
                "20260101",
                solstone_core_journal_io::HealthMarkerKind::Stream,
            )
            .unwrap(),
            solstone_core_journal_io::HealthMarkerState::Versioned {
                marker: solstone_core_journal_io::HealthMarker { generation: 1, .. },
                ..
            }
        ));

        let blocked = TempDir::new();
        let health = blocked.path().join("chronicle/20260102/health");
        fs::create_dir_all(health.parent().unwrap()).unwrap();
        fs::write(&health, b"not a directory").unwrap();
        assert!(touch_stream_health_marker(blocked.path(), "20260102").is_err());
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tail_heal_tests {
    use std::fs;
    use std::time::Duration;

    use solstone_core_journal_io::{LockOptions, hold_lock};

    use crate::test_support::TempDir;

    use super::*;

    fn record_path(root: &Path, name: &str) -> PathBuf {
        root.join("streams").join(format!("{name}.json"))
    }

    fn place_marker(root: &Path, stream: &str, segment: &str, seq: u64) -> PathBuf {
        let dir = root.join("chronicle/20260101").join(stream).join(segment);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("stream.json"),
            json!({"stream": stream, "prev_day": null, "prev_segment": null, "seq": seq})
                .to_string(),
        )
        .unwrap();
        dir
    }

    fn place_record(root: &Path, stream: &str, last_segment: &str, seq: u64) -> PathBuf {
        let path = record_path(root, stream);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            json!({
                "name": stream,
                "type": "import",
                "host": null,
                "platform": null,
                "created_at": 1,
                "last_day": "20260101",
                "last_segment": last_segment,
                "seq": seq,
                "last_marker": {"prev_day": "20260101", "prev_segment": "100000_300", "seq": seq},
                "legacy": "kept",
            })
            .to_string(),
        )
        .unwrap();
        path
    }

    fn read_value(path: &Path) -> Value {
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }

    fn heal(root: &Path) -> StreamTailHealReport {
        self_heal_stream_tails(root, LockOptions::default()).unwrap()
    }

    #[test]
    fn dangling_tail_rewinds_to_the_newest_surviving_marker_and_writers_resume() {
        let temporary = TempDir::new();
        let root = temporary.path();
        place_marker(root, "import.text", "090000_300", 1);
        place_marker(root, "import.text", "100000_300", 2);
        // The segment the record names as its tail is gone from disk.
        let path = place_record(root, "import.text", "110000_300", 3);

        let report = heal(root);
        assert_eq!(report.rewound, vec!["import.text".to_owned()]);
        assert!(report.backfilled.is_empty() && report.held.is_empty());
        let value = read_value(&path);
        assert_eq!(value["last_day"], "20260101");
        assert_eq!(value["last_segment"], "100000_300");
        assert_eq!(value["seq"], 2);
        assert!(value.get("last_marker").is_none());
        assert_eq!(value["type"], "import");
        assert_eq!(value["legacy"], "kept");

        fs::create_dir_all(root.join("chronicle/20260101/import.text/120000_300")).unwrap();
        let advance = crate::advance_unbound_stream(
            root,
            "import.text",
            "20260101",
            "120000_300",
            crate::StreamHints::default(),
        )
        .unwrap();
        assert_eq!(advance.seq, 3);
        assert_eq!(advance.prev_segment.as_deref(), Some("100000_300"));
    }

    #[test]
    fn record_ahead_with_its_tail_directory_present_is_untouched() {
        let temporary = TempDir::new();
        let root = temporary.path();
        place_marker(root, "import.text", "090000_300", 1);
        fs::create_dir_all(root.join("chronicle/20260101/import.text/110000_300")).unwrap();
        let path = place_record(root, "import.text", "110000_300", 2);
        let before = fs::read(&path).unwrap();

        let report = heal(root);
        assert!(report.unchanged());
        assert_eq!(
            report.held,
            vec![("import.text".to_owned(), StreamTailHold::TailPresent)]
        );
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn tombstoned_tail_is_not_taken_for_gone() {
        let temporary = TempDir::new();
        let root = temporary.path();
        place_marker(root, "import.text", "090000_300", 1);
        let tail = root.join("chronicle/20260101/import.text/110000_300");
        fs::create_dir_all(&tail).unwrap();
        fs::write(tail.join("tombstone.json"), b"{}").unwrap();
        let path = place_record(root, "import.text", "110000_300", 2);
        let before = fs::read(&path).unwrap();

        assert!(heal(root).unchanged());
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn newest_sequence_held_twice_is_left_alone() {
        let temporary = TempDir::new();
        let root = temporary.path();
        place_marker(root, "import.text", "090000_300", 2);
        place_marker(root, "import.text", "100000_300", 2);
        let path = place_record(root, "import.text", "110000_300", 3);
        let before = fs::read(&path).unwrap();

        let report = heal(root);
        assert_eq!(
            report.held,
            vec![("import.text".to_owned(), StreamTailHold::Ambiguous)]
        );
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn missing_record_is_backfilled_from_markers_and_writers_resume() {
        let temporary = TempDir::new();
        let root = temporary.path();
        place_marker(root, "import.text", "090000_300", 1);
        place_marker(root, "import.text", "100000_300", 2);

        let report = heal(root);
        assert_eq!(report.backfilled, vec!["import.text".to_owned()]);
        assert!(report.rewound.is_empty() && report.held.is_empty());
        let value = read_value(&record_path(root, "import.text"));
        assert_eq!(value["name"], "import.text");
        assert_eq!(value["last_day"], "20260101");
        assert_eq!(value["last_segment"], "100000_300");
        assert_eq!(value["seq"], 2);
        assert!(value.get("cid").is_none());

        fs::create_dir_all(root.join("chronicle/20260101/import.text/120000_300")).unwrap();
        let advance = crate::advance_unbound_stream(
            root,
            "import.text",
            "20260101",
            "120000_300",
            crate::StreamHints::default(),
        )
        .unwrap();
        assert_eq!(advance.seq, 3);
        assert_eq!(advance.prev_segment.as_deref(), Some("100000_300"));
    }

    #[test]
    fn segments_without_markers_create_no_record() {
        let temporary = TempDir::new();
        let root = temporary.path();
        fs::create_dir_all(root.join("chronicle/20260101/import.text/090000_300")).unwrap();
        fs::create_dir_all(root.join("chronicle/20260101/090000_300")).unwrap();

        assert_eq!(heal(root), StreamTailHealReport::default());
        assert!(!root.join("streams").exists());
    }

    #[test]
    fn second_heal_is_a_no_op() {
        let temporary = TempDir::new();
        let root = temporary.path();
        place_marker(root, "import.text", "090000_300", 1);
        let dangling = place_record(root, "import.text", "110000_300", 2);
        place_marker(root, "import.audio", "090000_300", 1);

        let first = heal(root);
        assert_eq!(first.rewound, vec!["import.text".to_owned()]);
        assert_eq!(first.backfilled, vec!["import.audio".to_owned()]);
        let healed = fs::read(&dangling).unwrap();
        let backfilled = fs::read(record_path(root, "import.audio")).unwrap();

        assert_eq!(heal(root), StreamTailHealReport::default());
        assert_eq!(fs::read(&dangling).unwrap(), healed);
        assert_eq!(
            fs::read(record_path(root, "import.audio")).unwrap(),
            backfilled
        );
    }

    #[test]
    fn heal_reports_a_held_record_lock() {
        let temporary = TempDir::new();
        let root = temporary.path();
        place_marker(root, "import.text", "090000_300", 1);
        let path = place_record(root, "import.text", "110000_300", 2);
        let before = fs::read(&path).unwrap();
        let _held = hold_lock(&path, LockOptions::default()).unwrap();

        let report = self_heal_stream_tails(
            root,
            LockOptions {
                timeout: Duration::from_millis(10),
                ..LockOptions::default()
            },
        )
        .unwrap();
        assert_eq!(
            report.held,
            vec![("import.text".to_owned(), StreamTailHold::Locked)]
        );
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}
