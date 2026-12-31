// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, HashMap};
#[cfg(unix)]
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
#[cfg(unix)]
use solstone_core_journal_io::atomic::{BoundAtomicOutcome, atomic_replace_bound};
#[cfg(windows)]
use solstone_core_journal_io::atomic::{DetailedAtomicOutcome, atomic_replace_detailed};
use solstone_core_journal_io::atomic::{
    ExclusivePublication, FinalNameConfirmation, MetadataDurability, StageCleanup,
    write_bytes_exclusive_detailed,
};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, DEFAULT_STREAM, FileLock, JsonWriteOptions, LockOptions,
    MalformedPolicy, PathOrDay, ReadError, day_dirs, hold_lock, iter_segments, path_lexists,
    read_json, write_bytes_exclusive, write_json,
};
#[cfg(unix)]
use solstone_core_journal_io::{FlatDirectory, JournalRoot};

use caseless::default_case_fold_str;
use sha2::{Digest, Sha256};

use solstone_core_format::segment::{is_date_key, segment_parse};

use crate::continuity::{ContinuationBinding, continuation_binding};
use crate::device::validate_cid;
use crate::projection::{name_with_ordinal, paired_name_with_suffix, project_paired_stream_base};
use crate::{
    Kind, SegmentDir, SegmentError, is_safe_stream_component, owner_deleted, project_stream_name,
};

mod returned;
pub use returned::{ReturnedTail, place_returned_tail};

pub(crate) const REGISTRY_LOCK_NAME: &str = ".registry";

/// Audit-only record of the pairing-derived inputs consumed at first-binding
/// allocation time. Never consulted by lookup_stream, bind retry, or reopen —
/// `name` is the sole registry key and `(cid, source)` is the sole binding
/// identity; this field cannot reinterpret or rename an existing binding.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StreamAllocation {
    pub base: StreamAllocationBase,
    pub base_input: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collision: Option<StreamAllocationCollision>,
}

/// Which pairing-identity input supplied the readable stream base.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamAllocationBase {
    ClientLabel,
    Platform,
    Device,
}

/// Discriminator applied after the bare projected name was occupied.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StreamAllocationCollision {
    pub scheme: StreamCollisionScheme,
    pub suffix: String,
}

/// Whether the collision suffix was derived from the CID or the source string.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamCollisionScheme {
    Cid,
    Source,
}

/// Pairing-resolved base passed to `bind_paired_stream`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PairedStreamBase<'a> {
    pub origin: StreamAllocationBase,
    pub input: &'a str,
}

/// A persistent stream state record, accepting Python's legacy `type` field.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StreamRecord {
    pub name: String,
    #[serde(alias = "type")]
    pub kind: String,
    pub host: Option<String>,
    pub platform: Option<String>,
    pub created_at: u64,
    pub last_day: Option<String>,
    pub last_segment: Option<String>,
    pub seq: u64,
    #[serde(
        rename = "cid",
        alias = "did",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub cid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocation: Option<StreamAllocation>,
    /// Exact marker for the recorded tail, retained until the next advance so
    /// a failed marker write can be completed without changing chain order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_marker: Option<StreamAdvance>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StreamHints {
    pub kind: Option<Kind>,
    pub host: Option<String>,
    pub platform: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StreamAdvance {
    pub prev_day: Option<String>,
    pub prev_segment: Option<String>,
    pub seq: u64,
}

/// Failure while advancing a stream that has no device binding.
#[derive(Debug)]
pub enum UnboundStreamAdvanceError {
    /// Reading, validating, locking, or writing the stream state failed.
    Advance(SegmentError),
    /// The stream state was written but the segment marker could not be written.
    MarkerWrite {
        path: PathBuf,
        source: AtomicWriteError,
    },
}

impl std::fmt::Display for UnboundStreamAdvanceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Advance(error) => error.fmt(formatter),
            Self::MarkerWrite { path, source } => write!(
                formatter,
                "stream marker write {}: {source}",
                path.display()
            ),
        }
    }
}

impl std::error::Error for UnboundStreamAdvanceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Advance(error) => Some(error),
            Self::MarkerWrite { source, .. } => Some(source),
        }
    }
}

/// A selected stream and its segment advancement result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedStream {
    pub stream: String,
    pub segment: SegmentDir,
    pub advance: StreamAdvance,
}

/// A (cid, source)-bound stream identity, not yet advanced.
///
/// Produced by `bind_stream`, `bind_named_stream`, or `bind_paired_stream`,
/// which resolve identity but perform no chain mutation. This lets a caller
/// search several segment-key candidates against the same bound identity —
/// e.g. retrying past a content collision — without minting a chain link for
/// every candidate it tries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundStream {
    pub stream: String,
    pub segment: SegmentDir,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct StreamMarker {
    stream: String,
    prev_day: Option<String>,
    prev_segment: Option<String>,
    seq: u64,
}

#[derive(Clone, Copy)]
struct StreamBinding<'a> {
    cid: &'a str,
    source: &'a str,
}

/// Resolve a device-owned stream by authenticated identity, without advancing
/// its chain. Callers that want both steps in one call should use
/// `resolve_stream` instead.
pub fn bind_stream(
    journal: &Path,
    day: &str,
    segment: &str,
    label: &str,
    cid: &str,
    source: &str,
    hints: &StreamHints,
) -> Result<BoundStream, SegmentError> {
    bind_allocated_stream(
        journal,
        day,
        segment,
        cid,
        source,
        hints,
        |lock, binding| allocate(lock, journal, label, binding, hints),
    )
}

/// Resolve a device-owned stream from a pairing-derived base, without advancing
/// its chain. Collision names are a bounded CID- or source-hash suffix, not
/// ordinals.
pub fn bind_paired_stream(
    journal: &Path,
    day: &str,
    segment: &str,
    base: &PairedStreamBase<'_>,
    cid: &str,
    source: &str,
    hints: &StreamHints,
) -> Result<BoundStream, SegmentError> {
    bind_allocated_stream(
        journal,
        day,
        segment,
        cid,
        source,
        hints,
        |lock, binding| allocate_paired(lock, journal, base, binding, hints),
    )
}

fn bind_allocated_stream(
    journal: &Path,
    day: &str,
    segment: &str,
    cid: &str,
    source: &str,
    _hints: &StreamHints,
    mut allocate: impl FnMut(&FileLock, StreamBinding<'_>) -> Result<String, SegmentError>,
) -> Result<BoundStream, SegmentError> {
    validate_cid(cid)?;
    let _ = SegmentDir::resolve(journal, day, segment, DEFAULT_STREAM)?;
    let binding = StreamBinding { cid, source };
    loop {
        let name = {
            let registry_target = journal.join("streams").join(REGISTRY_LOCK_NAME);
            let registry_lock = hold_lock(registry_target, LockOptions::default())?;
            match continuation_binding(journal, cid, source)? {
                ContinuationBinding::Tail(name) => name,
                ContinuationBinding::Ancestor(name) => {
                    return Err(SegmentError::StreamBindingConflict { name });
                }
                ContinuationBinding::None => allocate(&registry_lock, binding)?,
            }
        };
        let segment_dir = SegmentDir::resolve(journal, day, segment, &name)?;
        let state_path = stream_record_path(journal, &name);
        let _lock = hold_lock(&state_path, LockOptions::default())?;
        match read_typed_stream_record(&state_path)? {
            Some(record) if !binding_matches_or_tail(journal, &name, &record, binding)? => {
                // A non-native writer may have replaced a reservation after the
                // registry lock was released. Re-enter allocation rather than
                // adopting its record.
                continue;
            }
            _ => {
                return Ok(BoundStream {
                    stream: name,
                    segment: segment_dir,
                });
            }
        }
    }
}

/// Bind a device-owned stream at a caller-supplied name, without advancing
/// its chain. Unlike `bind_stream`, this does not project a label or walk
/// ordinals: it attributes an existing unattributed record, reuses a matching
/// binding, creates exactly `name` when absent, or refuses a foreign binding.
pub fn bind_named_stream(
    journal: &Path,
    day: &str,
    segment: &str,
    name: &str,
    cid: &str,
    source: &str,
    hints: &StreamHints,
) -> Result<BoundStream, SegmentError> {
    validate_cid(cid)?;
    if !is_safe_stream_component(name) {
        return Err(SegmentError::StreamInput(
            "stream must be a plain path component",
        ));
    }
    let binding = StreamBinding { cid, source };
    let registry_target = journal.join("streams").join(REGISTRY_LOCK_NAME);
    let _registry_lock = hold_lock(registry_target, LockOptions::default())?;
    let tail = match continuation_binding(journal, cid, source)? {
        ContinuationBinding::Tail(name) => Some(name),
        ContinuationBinding::Ancestor(name) => {
            return Err(SegmentError::StreamBindingConflict { name });
        }
        ContinuationBinding::None => None,
    };
    let name = tail.as_deref().unwrap_or(name);
    let state_path = stream_record_path(journal, name);
    let _record_lock = hold_lock(&state_path, LockOptions::default())?;
    for (found, record) in read_registry_records_fresh(journal)? {
        let matches_requested_tail =
            found == name && binding_matches_or_tail(journal, &found, &record, binding)?;
        let matches_own_binding = tail.is_none() && binding_matches(&record, binding);
        if matches_requested_tail || matches_own_binding {
            return Ok(BoundStream {
                stream: found.clone(),
                segment: SegmentDir::resolve(journal, day, segment, &found)?,
            });
        }
    }
    match read_typed_stream_record(&state_path)? {
        Some(record) if is_unattributed(&record) => {
            let mut attributed = record;
            attributed.cid = Some(binding.cid.to_owned());
            attributed.source = Some(binding.source.to_owned());
            write_stream_record(&state_path, &attributed)?;
        }
        Some(_) => {
            return Err(SegmentError::StreamBindingConflict {
                name: name.to_owned(),
            });
        }
        None => {
            let record = reservation_record(name.to_owned(), binding, hints, None)?;
            let bytes =
                serde_json::to_vec(&record).map_err(|source| SegmentError::Serialization {
                    path: state_path.clone(),
                    source,
                })?;
            let exclusive_result =
                write_bytes_exclusive(&state_path, &bytes, AtomicWriteOptions::default());
            evict_cached_stream_record(&state_path);
            match exclusive_result {
                Ok(()) => {}
                Err(AtomicWriteError::Io { source, .. })
                    if source.kind() == std::io::ErrorKind::AlreadyExists =>
                {
                    match read_typed_stream_record(&state_path)? {
                        Some(record)
                            if binding_matches_or_tail(journal, name, &record, binding)? => {}
                        Some(record) if is_unattributed(&record) => {
                            let mut attributed = record;
                            attributed.cid = Some(binding.cid.to_owned());
                            attributed.source = Some(binding.source.to_owned());
                            write_stream_record(&state_path, &attributed)?;
                        }
                        Some(_) => {
                            return Err(SegmentError::StreamBindingConflict {
                                name: name.to_owned(),
                            });
                        }
                        None => {
                            return Err(SegmentError::Io {
                                path: state_path,
                                source: std::io::Error::new(
                                    std::io::ErrorKind::InvalidData,
                                    "empty stream record",
                                ),
                            });
                        }
                    }
                }
                Err(error) => return Err(error.into()),
            }
        }
    }
    Ok(BoundStream {
        stream: name.to_owned(),
        segment: SegmentDir::resolve(journal, day, segment, name)?,
    })
}

/// Bind the deterministic memory stream without adopting unattributed rows.
/// The registry lock serializes the `(cid, source)` uniqueness check; the
/// record lock protects an existing name or its exclusive reservation.
pub fn bind_agent_memory_stream(
    journal: &Path,
    day: &str,
    segment: &str,
    name: &str,
    cid: &str,
    source: &str,
) -> Result<BoundStream, SegmentError> {
    validate_cid(cid)?;
    if !is_safe_stream_component(name)
        || source.len() != 64
        || !source
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
        || cid.strip_prefix("sha256:") != Some(source)
        || name != format!("agent-memory-{source}")
    {
        return Err(SegmentError::StreamInput(
            "memory stream must be a safe agent-memory component",
        ));
    }
    let segment_dir = SegmentDir::resolve(journal, day, segment, name)?;
    let binding = StreamBinding { cid, source };
    let registry_target = journal.join("streams").join(REGISTRY_LOCK_NAME);
    let _registry_lock = hold_lock(registry_target, LockOptions::default())?;
    let state_path = stream_record_path(journal, name);
    let _record_lock = hold_lock(&state_path, LockOptions::default())?;

    if read_registry_records_fresh(journal)?
        .iter()
        .any(|(other_name, record)| other_name != name && binding_matches(record, binding))
    {
        return Err(SegmentError::StreamBindingConflict {
            name: name.to_owned(),
        });
    }

    if let Some(record) =
        read_memory_json::<StreamRecord>(journal, Path::new(&format!("streams/{name}.json")))?
    {
        if record.name == name
            && record.kind == Kind::AgentMemory.compat_label()
            && binding_matches(&record, binding)
        {
            return Ok(BoundStream {
                stream: name.to_owned(),
                segment: segment_dir,
            });
        }
        return Err(SegmentError::StreamBindingConflict {
            name: name.to_owned(),
        });
    }

    let hints = StreamHints {
        kind: Some(Kind::AgentMemory),
        ..StreamHints::default()
    };
    let record = reservation_record(name.to_owned(), binding, &hints, None)?;
    let bytes = serde_json::to_vec(&record).map_err(|source| SegmentError::Serialization {
        path: state_path.clone(),
        source,
    })?;
    let exclusive_result =
        write_bytes_exclusive_detailed(&state_path, &bytes, AtomicWriteOptions::default());
    evict_cached_stream_record(&state_path);
    match exclusive_result {
        Ok(publication) if exclusive_publication_confirmed(&publication) => {}
        Ok(_) => {
            return Err(SegmentError::StreamInput(
                "memory binding was not confirmed",
            ));
        }
        Err(error) if error.source.kind() == std::io::ErrorKind::AlreadyExists => {
            let Some(record) = read_memory_json::<StreamRecord>(
                journal,
                Path::new(&format!("streams/{name}.json")),
            )?
            else {
                return Err(SegmentError::StreamInput("memory stream record is missing"));
            };
            if record.name != name
                || record.kind != Kind::AgentMemory.compat_label()
                || !binding_matches(&record, binding)
            {
                return Err(SegmentError::StreamBindingConflict {
                    name: name.to_owned(),
                });
            }
        }
        Err(error) => return Err(detailed_atomic_segment_error(error)),
    }
    Ok(BoundStream {
        stream: name.to_owned(),
        segment: segment_dir,
    })
}

/// Advance only a bound `agent_memory` stream while the caller holds the exact
/// current live-name lock. The function snapshots the head, coordinates that
/// predecessor's live name, then takes the stream record lock and revalidates
/// the snapshot before publication. It never reacquires the caller's lock.
pub fn advance_agent_memory_stream(
    stream: &str,
    day: &str,
    segment: &str,
    segment_dir: &SegmentDir,
    cid: &str,
    source: &str,
    current_live_lock: &FileLock,
) -> Result<StreamAdvance, SegmentError> {
    validate_cid(cid)?;
    if !is_safe_stream_component(stream)
        || source.len() != 64
        || !source
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
        || cid.strip_prefix("sha256:") != Some(source)
        || stream != format!("agent-memory-{source}")
        || day != segment_dir.day
        || segment != segment_dir.segment
        || stream != segment_dir.stream
    {
        return Err(SegmentError::StreamInput(
            "memory advance does not match its segment directory",
        ));
    }
    if current_live_lock.path() != segment_dir.path() {
        return Err(SegmentError::StreamInput(
            "memory advance does not hold its current live-name lock",
        ));
    }
    let journal = &segment_dir.journal;
    let state_path = stream_record_path(journal, stream);
    let snapshot =
        read_memory_json::<StreamRecord>(journal, Path::new(&format!("streams/{stream}.json")))?
            .ok_or(SegmentError::StreamBindingConflict {
                name: stream.to_owned(),
            })?;
    if snapshot.name != stream
        || snapshot.kind != Kind::AgentMemory.compat_label()
        || !binding_matches(&snapshot, StreamBinding { cid, source })
    {
        return Err(SegmentError::StreamBindingConflict {
            name: stream.to_owned(),
        });
    }

    let _predecessor_lock = match (&snapshot.last_day, &snapshot.last_segment) {
        (Some(previous_day), Some(previous_segment)) => {
            let previous = SegmentDir::resolve(journal, previous_day, previous_segment, stream)?;
            if previous.path() == segment_dir.path() {
                None
            } else if previous.path().parent().is_some_and(Path::is_dir) {
                Some(hold_lock(previous.path(), LockOptions::default())?)
            } else {
                // A removed predecessor's ancestry is not recreated for a lock.
                None
            }
        }
        (None, None) => None,
        _ => {
            return Err(SegmentError::StreamInput(
                "memory stream head is incomplete",
            ));
        }
    };
    let _record_lock = hold_lock(&state_path, LockOptions::default())?;
    let mut record =
        read_memory_json::<StreamRecord>(journal, Path::new(&format!("streams/{stream}.json")))?
            .ok_or(SegmentError::StreamBindingConflict {
                name: stream.to_owned(),
            })?;
    if record.name != stream
        || record.kind != Kind::AgentMemory.compat_label()
        || !binding_matches(&record, StreamBinding { cid, source })
        || record.last_day != snapshot.last_day
        || record.last_segment != snapshot.last_segment
        || record.seq != snapshot.seq
        || record.last_marker != snapshot.last_marker
    {
        return Err(SegmentError::StreamInput(
            "memory stream head changed while coordinating live names",
        ));
    }

    // A readable head may come from a published-but-unconfirmed replacement.
    // Confirm this mutable record before returning or recovering its marker.
    let head_bytes = serde_json::to_vec(&record).map_err(|source| SegmentError::Serialization {
        path: state_path.clone(),
        source,
    })?;
    let head_replace = replace_bound(journal, "streams", &format!("{stream}.json"), &head_bytes);
    evict_cached_stream_record(&state_path);
    head_replace?;

    let marker_path = segment_dir.path.join("stream.json");
    if let Some(marker) = read_memory_marker(segment_dir)? {
        if marker.stream != stream || marker.seq == 0 || marker.seq > record.seq {
            return Err(SegmentError::StreamInput(
                "memory segment marker conflicts with stream state",
            ));
        }
        let advance = StreamAdvance {
            prev_day: marker.prev_day,
            prev_segment: marker.prev_segment,
            seq: marker.seq,
        };
        let is_head = record.last_day.as_deref() == Some(day)
            && record.last_segment.as_deref() == Some(segment);
        if (advance.seq == record.seq || is_head)
            && (!is_head || record.last_marker.as_ref() != Some(&advance))
        {
            return Err(SegmentError::StreamInput(
                "memory segment marker conflicts with its recorded head",
            ));
        }
        return Ok(advance);
    }

    finish_agent_memory_tail(journal, &record)?;
    if record.last_day.as_deref() == Some(day) && record.last_segment.as_deref() == Some(segment) {
        let advance = record.last_marker.clone().ok_or(SegmentError::StreamInput(
            "memory stream tail has no recorded marker",
        ))?;
        match read_memory_marker(segment_dir)? {
            Some(marker) if stream_marker_matches(&marker, stream, &advance) => {
                return Ok(advance);
            }
            Some(_) => {
                return Err(SegmentError::StreamInput(
                    "memory segment marker conflicts with stream state",
                ));
            }
            None => {
                let bytes = stream_marker_bytes(stream, &advance, &marker_path)?;
                replace_bound(
                    journal,
                    &segment_relative(day, stream, segment),
                    "stream.json",
                    &bytes,
                )?;
                return Ok(advance);
            }
        }
    }

    let predecessor = StreamAdvance {
        prev_day: record.last_day.clone(),
        prev_segment: record.last_segment.clone(),
        seq: record
            .seq
            .checked_add(1)
            .ok_or(SegmentError::StreamInput("stream sequence overflow"))?,
    };
    record.last_day = Some(day.to_owned());
    record.last_segment = Some(segment.to_owned());
    record.seq = predecessor.seq;
    record.last_marker = Some(predecessor.clone());
    let bytes = serde_json::to_vec(&record).map_err(|source| SegmentError::Serialization {
        path: state_path.clone(),
        source,
    })?;
    let tail_replace = replace_bound(journal, "streams", &format!("{stream}.json"), &bytes);
    evict_cached_stream_record(&state_path);
    tail_replace?;

    let marker_bytes = stream_marker_bytes(stream, &predecessor, &marker_path)?;
    replace_bound(
        journal,
        &segment_relative(day, stream, segment),
        "stream.json",
        &marker_bytes,
    )?;
    Ok(predecessor)
}

/// Read one memory original's marker without creating or repairing anything.
pub fn read_agent_memory_chain(
    segment_dir: &SegmentDir,
) -> Result<Option<StreamAdvance>, SegmentError> {
    let Some(marker) = read_memory_marker(segment_dir)? else {
        return Ok(None);
    };
    validate_memory_marker(marker, &segment_dir.stream).map(Some)
}

/// Parse marker JSON read through the caller's retained directory.
pub fn parse_agent_memory_chain(json: &str, stream: &str) -> Result<StreamAdvance, SegmentError> {
    let marker = serde_json::from_str(json)
        .map_err(|_| SegmentError::StreamInput("malformed memory segment marker"))?;
    validate_memory_marker(marker, stream)
}

fn validate_memory_marker(
    marker: StreamMarker,
    stream: &str,
) -> Result<StreamAdvance, SegmentError> {
    if marker.stream != stream
        || marker.seq == 0
        || marker.prev_day.is_some() != marker.prev_segment.is_some()
    {
        return Err(SegmentError::StreamInput(
            "memory segment marker conflicts with its coordinate",
        ));
    }
    Ok(StreamAdvance {
        prev_day: marker.prev_day,
        prev_segment: marker.prev_segment,
        seq: marker.seq,
    })
}

fn finish_agent_memory_tail(journal: &Path, record: &StreamRecord) -> Result<(), SegmentError> {
    let (Some(day), Some(segment)) = (&record.last_day, &record.last_segment) else {
        if record.seq == 0 && record.last_marker.is_none() {
            return Ok(());
        }
        return Err(SegmentError::StreamInput(
            "memory stream tail is incomplete",
        ));
    };
    let Some(advance) = record.last_marker.as_ref() else {
        return Err(SegmentError::StreamInput(
            "memory stream tail marker is missing",
        ));
    };
    if advance.seq != record.seq {
        return Err(SegmentError::StreamInput(
            "memory stream tail sequence conflicts",
        ));
    }
    let tail = SegmentDir::resolve(journal, day, segment, &record.name)?;
    let parent = tail.path.parent().unwrap_or(journal);
    let staged = parent.join(format!(".removing_{segment}"));
    let staged_exists = fs::symlink_metadata(&staged).is_ok();
    let live_exists =
        fs::symlink_metadata(&tail.path).is_ok_and(|metadata| metadata.file_type().is_dir());
    if !live_exists || staged_exists || path_lexists(&tail.path.join("tombstone.json"))? {
        return Ok(());
    }
    let marker_path = tail.path.join("stream.json");
    match read_memory_marker(&tail)? {
        Some(marker) if stream_marker_matches(&marker, &record.name, advance) => Ok(()),
        Some(_) => Err(SegmentError::StreamInput(
            "memory predecessor marker conflicts with stream state",
        )),
        None => {
            let bytes = stream_marker_bytes(&record.name, advance, &marker_path)?;
            replace_bound(
                journal,
                &segment_relative(day, &record.name, segment),
                "stream.json",
                &bytes,
            )
        }
    }
}

fn read_memory_json<T: serde::de::DeserializeOwned>(
    journal: &Path,
    relative: &Path,
) -> Result<Option<T>, SegmentError> {
    let root =
        solstone_core_journal_io::journal_root::JournalRoot::open(journal).map_err(|error| {
            SegmentError::Io {
                path: journal.to_path_buf(),
                source: std::io::Error::other(error.to_string()),
            }
        })?;
    let observed = solstone_core_journal_io::read_relative_file_bounded(&root, relative, 16 * 1024)
        .map_err(|error| SegmentError::Io {
            path: journal.join(relative),
            source: std::io::Error::other(error.to_string()),
        })?;
    observed
        .map(|observed| {
            serde_json::from_slice(&observed.bytes).map_err(|source| {
                SegmentError::Read(ReadError::Malformed(
                    solstone_core_journal_io::MalformedDataError {
                        path: journal.join(relative),
                        line: None,
                        source,
                    },
                ))
            })
        })
        .transpose()
}

fn read_memory_marker(segment: &SegmentDir) -> Result<Option<StreamMarker>, SegmentError> {
    read_memory_json(
        &segment.journal,
        &Path::new(&segment_relative(
            &segment.day,
            &segment.stream,
            &segment.segment,
        ))
        .join("stream.json"),
    )
}

fn stream_marker_matches(marker: &StreamMarker, stream: &str, advance: &StreamAdvance) -> bool {
    marker.stream == stream
        && marker.prev_day == advance.prev_day
        && marker.prev_segment == advance.prev_segment
        && marker.seq == advance.seq
}

fn stream_marker_bytes(
    stream: &str,
    advance: &StreamAdvance,
    path: &Path,
) -> Result<Vec<u8>, SegmentError> {
    serde_json::to_vec(&StreamMarker {
        stream: stream.to_owned(),
        prev_day: advance.prev_day.clone(),
        prev_segment: advance.prev_segment.clone(),
        seq: advance.seq,
    })
    .map_err(|source| SegmentError::Serialization {
        path: path.to_path_buf(),
        source,
    })
}

fn segment_relative(day: &str, stream: &str, segment: &str) -> String {
    format!("chronicle/{day}/{stream}/{segment}")
}

fn exclusive_publication_confirmed(publication: &ExclusivePublication) -> bool {
    let final_name = matches!(
        publication.final_name,
        FinalNameConfirmation::Confirmed { .. }
    );
    let cleanup = matches!(publication.cleanup, StageCleanup::Removed);
    #[cfg(unix)]
    let durability = matches!(publication.durability, MetadataDurability::Confirmed);
    #[cfg(windows)]
    let durability = matches!(
        publication.durability,
        MetadataDurability::Unproven { source: None }
    );
    final_name && cleanup && durability
}

fn detailed_atomic_segment_error(
    error: solstone_core_journal_io::atomic::DetailedAtomicError,
) -> SegmentError {
    SegmentError::Io {
        path: error.path,
        source: error.source,
    }
}

fn replace_bound(
    journal: &Path,
    relative_parent: &str,
    name: &str,
    bytes: &[u8],
) -> Result<(), SegmentError> {
    let destination = journal.join(relative_parent).join(name);
    #[cfg(unix)]
    {
        let root = JournalRoot::open(journal).map_err(|error| SegmentError::Io {
            path: journal.to_path_buf(),
            source: std::io::Error::other(error.to_string()),
        })?;
        let directory =
            FlatDirectory::open(&root, Path::new(relative_parent)).map_err(|error| {
                SegmentError::Io {
                    path: destination.clone(),
                    source: std::io::Error::other(error.to_string()),
                }
            })?;
        match atomic_replace_bound(&directory, OsStr::new(name), bytes, 0o600) {
            Ok(BoundAtomicOutcome::Published { .. }) => Ok(()),
            Ok(_) => Err(SegmentError::StreamInput(
                "memory stream publication was not confirmed",
            )),
            Err(error) => Err(detailed_atomic_segment_error(error)),
        }
    }
    #[cfg(windows)]
    {
        match atomic_replace_detailed(&destination, bytes, 0o600) {
            Ok(DetailedAtomicOutcome::Published) => Ok(()),
            Ok(_) => Err(SegmentError::StreamInput(
                "memory stream publication was not confirmed",
            )),
            Err(error) => Err(detailed_atomic_segment_error(error)),
        }
    }
}

/// Advance a stream previously bound by `bind_stream`, for the segment
/// directory that actually received the write — which may differ from the one
/// `bind_stream` returned if the caller retried past a content collision under
/// a different segment key. Re-resolve `SegmentDir` for the landed key with
/// the SAME bound `stream` name before calling this; never invent a name.
///
/// This re-verifies the (cid, source) binding under a freshly acquired lock,
/// as close to the mutation as possible, so a hijack in the window between
/// `bind_stream` and this call is still caught rather than silently adopted.
pub fn advance_bound_stream(
    stream: &str,
    day: &str,
    segment: &str,
    segment_dir: &SegmentDir,
    hints: StreamHints,
    cid: &str,
    source: &str,
) -> Result<StreamAdvance, SegmentError> {
    validate_cid(cid)?;
    advance_stream(
        stream,
        day,
        segment,
        segment_dir,
        hints,
        StreamBinding { cid, source },
        false,
    )
}

/// Complete an existing segment's bound advance without guessing its sequence.
/// An unmarked initial reservation can advance; an unmarked older segment is
/// ambiguous and requires repair rather than being appended to the chain again.
pub fn retry_bound_stream(
    stream: &str,
    day: &str,
    segment: &str,
    segment_dir: &SegmentDir,
    hints: StreamHints,
    cid: &str,
    source: &str,
) -> Result<StreamAdvance, SegmentError> {
    validate_cid(cid)?;
    advance_stream(
        stream,
        day,
        segment,
        segment_dir,
        hints,
        StreamBinding { cid, source },
        true,
    )
}

/// Advance a stream that has no `(cid, source)` binding, then write its marker.
///
/// Import-created streams predate device identity and deliberately retain that
/// unbound record shape. The state write and marker write share one record lock;
/// a marker failure is reported separately because the durable state advance has
/// already succeeded at that point.
pub fn advance_unbound_stream(
    journal: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    hints: StreamHints,
) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
    advance_unbound_stream_checked(journal, stream, day, segment, hints, &|| Ok(()))
}

pub fn advance_unbound_stream_checked(
    journal: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    hints: StreamHints,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
    let check = || {
        checkpoint().map_err(|detail| {
            UnboundStreamAdvanceError::Advance(SegmentError::Io {
                path: journal.to_path_buf(),
                source: std::io::Error::new(std::io::ErrorKind::Interrupted, detail),
            })
        })
    };
    check()?;
    if stream.is_empty() || stream.contains('/') || stream.contains('\\') {
        return Err(UnboundStreamAdvanceError::Advance(
            SegmentError::StreamInput("stream name must be a plain path component"),
        ));
    }
    let segment_dir = SegmentDir::resolve(journal, day, segment, stream)
        .map_err(UnboundStreamAdvanceError::Advance)?;
    let state_path = stream_record_path(journal, stream);
    let _lock = hold_lock(&state_path, LockOptions::default())
        .map_err(|error| UnboundStreamAdvanceError::Advance(error.into()))?;
    check()?;
    let record =
        read_typed_stream_record(&state_path).map_err(UnboundStreamAdvanceError::Advance)?;
    match owner_deleted(&segment_dir.path) {
        Ok(true) => {
            return Err(UnboundStreamAdvanceError::Advance(
                SegmentError::Tombstoned {
                    path: segment_dir.path.clone(),
                },
            ));
        }
        Ok(false) => {}
        Err(error) => return Err(UnboundStreamAdvanceError::Advance(error)),
    }
    let marker_path = segment_dir.path.join("stream.json");
    if let Some((advance, marker_missing)) =
        replayable_unbound_advance(journal, stream, day, segment, record.as_ref(), &marker_path)
            .map_err(UnboundStreamAdvanceError::Advance)?
    {
        if marker_missing {
            check()?;
            write_stream_marker(&marker_path, stream, &advance)?;
        }
        return Ok(advance);
    }
    // Not the head. A marker already naming this stream at a lower sequence is
    // this segment's earlier advance: return it unchanged. Advancing again would
    // give the segment a second position and put a cycle in the chain.
    if let Some(record) = record.as_ref().filter(|record| record.seq > 0)
        && marker_path.is_file()
        && let Ok(Some(marker)) = read_stream_marker(&marker_path)
    {
        if marker.stream == stream && marker.seq > 0 && marker.seq < record.seq {
            return Ok(StreamAdvance {
                prev_day: marker.prev_day,
                prev_segment: marker.prev_segment,
                seq: marker.seq,
            });
        }
        return Err(UnboundStreamAdvanceError::Advance(
            SegmentError::StreamInput("segment already carries a conflicting stream marker"),
        ));
    }
    if let Some(record) = record.as_ref() {
        check()?;
        ensure_unbound_head_marker(journal, stream, record)?;
    }
    let (mut record, advance) = update_unbound_record(record, stream, day, segment, hints)
        .map_err(UnboundStreamAdvanceError::Advance)?;
    record.last_marker = Some(advance.clone());
    check()?;
    write_stream_record(&state_path, &record).map_err(UnboundStreamAdvanceError::Advance)?;
    check()?;
    write_stream_marker(&marker_path, stream, &advance)?;
    Ok(advance)
}

fn write_stream_marker(
    marker_path: &Path,
    stream: &str,
    advance: &StreamAdvance,
) -> Result<(), UnboundStreamAdvanceError> {
    let marker = StreamMarker {
        stream: stream.to_owned(),
        prev_day: advance.prev_day.clone(),
        prev_segment: advance.prev_segment.clone(),
        seq: advance.seq,
    };
    write_json(marker_path, &marker, JsonWriteOptions::default()).map_err(|source| {
        UnboundStreamAdvanceError::MarkerWrite {
            path: marker_path.to_path_buf(),
            source,
        }
    })
}

/// Prove that the durable record head has its matching marker before moving the
/// head to a different segment. This closes the state-first partial-publication
/// window without changing the sequence or accepting a broken predecessor.
fn ensure_unbound_head_marker(
    journal: &Path,
    stream: &str,
    record: &StreamRecord,
) -> Result<(), UnboundStreamAdvanceError> {
    let (head_day, head_segment) = match (
        record.seq,
        record.last_day.as_deref(),
        record.last_segment.as_deref(),
    ) {
        (0, None, None) => return Ok(()),
        (0, _, _) | (_, None, _) | (_, _, None) => {
            return Err(UnboundStreamAdvanceError::Advance(
                SegmentError::StreamInput("stream record head is incomplete"),
            ));
        }
        (_, Some(day), Some(segment)) => (day, segment),
    };
    let head = SegmentDir::resolve(journal, head_day, head_segment, stream)
        .map_err(UnboundStreamAdvanceError::Advance)?;
    if owner_deleted(head.path()).map_err(UnboundStreamAdvanceError::Advance)? {
        return Ok(());
    }
    let marker_path = head.path().join("stream.json");
    let Some((advance, marker_missing)) = replayable_unbound_advance(
        journal,
        stream,
        head_day,
        head_segment,
        Some(record),
        &marker_path,
    )
    .map_err(UnboundStreamAdvanceError::Advance)?
    else {
        return Err(UnboundStreamAdvanceError::Advance(
            SegmentError::StreamInput("stream record head could not be verified"),
        ));
    };
    if marker_missing {
        write_stream_marker(&marker_path, stream, &advance)?;
    }
    Ok(())
}

/// Return the already-published advance, or reconstruct the marker half of a
/// state-first partial publication. The stream-record lock held by the caller
/// makes this check and any following marker write one serialized operation.
fn replayable_unbound_advance(
    journal: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    record: Option<&StreamRecord>,
    marker_path: &Path,
) -> Result<Option<(StreamAdvance, bool)>, SegmentError> {
    let Some(record) = record.filter(|record| {
        record.last_day.as_deref() == Some(day) && record.last_segment.as_deref() == Some(segment)
    }) else {
        return Ok(None);
    };
    if let Some(marker) = read_stream_marker(marker_path)? {
        if marker.stream != stream || marker.seq != record.seq {
            return Err(SegmentError::StreamInput(
                "stream marker does not match the stream record head",
            ));
        }
        return Ok(Some((
            StreamAdvance {
                prev_day: marker.prev_day,
                prev_segment: marker.prev_segment,
                seq: marker.seq,
            },
            false,
        )));
    }

    let (prev_day, prev_segment) = if record.seq == 1 {
        (None, None)
    } else if let Some(last_marker) = record.last_marker.as_ref().filter(|m| m.seq == record.seq) {
        (
            last_marker.prev_day.clone(),
            last_marker.prev_segment.clone(),
        )
    } else {
        let (day, segment) = find_unbound_predecessor(journal, stream, record.seq - 1)?;
        (Some(day), Some(segment))
    };
    Ok(Some((
        StreamAdvance {
            prev_day,
            prev_segment,
            seq: record.seq,
        },
        true,
    )))
}

fn read_stream_marker(path: &Path) -> Result<Option<StreamMarker>, SegmentError> {
    match solstone_core_journal_io::durability::read_json_durable(
        solstone_core_journal_io::durability::ArtifactId::SegmentStream,
        path,
    )
    .map_err(|e| {
        SegmentError::Read(solstone_core_journal_io::ReadError::Io {
            path: path.to_path_buf(),
            source: e,
        })
    })? {
        solstone_core_journal_io::durability::DurableRead::Present(marker) => Ok(Some(marker)),
        solstone_core_journal_io::durability::DurableRead::Absent
        | solstone_core_journal_io::durability::DurableRead::SetAside(_) => Ok(None),
        solstone_core_journal_io::durability::DurableRead::Unreadable { path, error } => Err(
            SegmentError::Read(solstone_core_journal_io::ReadError::Io {
                path,
                source: std::io::Error::other(error),
            }),
        ),
    }
}

fn find_unbound_predecessor(
    journal: &Path,
    stream: &str,
    sequence: u64,
) -> Result<(String, String), SegmentError> {
    let mut found = None;
    for (day, _) in day_dirs(journal)? {
        for segment in iter_segments(journal, PathOrDay::Day(&day))? {
            if !segment.stream().matches(stream) {
                continue;
            }
            let marker_path = segment.path().join("stream.json");
            let Some(marker) = read_stream_marker(&marker_path)? else {
                continue;
            };
            if marker.stream != stream || marker.seq != sequence {
                continue;
            }
            let segment = segment
                .name()
                .to_str()
                .ok_or(SegmentError::StreamInput(
                    "stream predecessor segment name is not UTF-8",
                ))?
                .to_owned();
            if found.replace((day.clone(), segment)).is_some() {
                return Err(SegmentError::StreamInput(
                    "stream predecessor sequence is ambiguous",
                ));
            }
        }
    }
    found.ok_or(SegmentError::StreamInput(
        "stream predecessor marker is missing",
    ))
}

/// Look up the stream currently bound to `(cid, source)`, if any content has
/// ever been written for it. Read-only: never allocates, reserves, or writes.
pub fn lookup_stream(
    journal: &Path,
    cid: &str,
    source: &str,
) -> Result<Option<String>, SegmentError> {
    Ok(lookup_stream_state(journal, cid, source)?.map(|state| state.name))
}

/// Bound stream name plus the durable chain sequence, if any record matches.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamBindingState {
    pub name: String,
    pub seq: u64,
}

/// Look up the `(cid, source)` binding and the matched record's `seq`.
///
/// `seq == 0` is a reservation that has not yet been chain-advanced.
pub fn lookup_stream_state(
    journal: &Path,
    cid: &str,
    source: &str,
) -> Result<Option<StreamBindingState>, SegmentError> {
    validate_cid(cid)?;
    let records = read_registry_records_cached(journal)?;
    let binding = StreamBinding { cid, source };
    Ok(records
        .iter()
        .find(|(_, record)| binding_matches(record, binding))
        .map(|(name, record)| StreamBindingState {
            name: name.clone(),
            seq: record.seq,
        }))
}

/// One stream record that carries a complete `(cid, source)` binding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamBindingRecord {
    pub name: String,
    pub cid: String,
    pub source: String,
    /// `0` is a reservation that has not yet been chain-advanced.
    pub seq: u64,
}

/// Every stream record bound to a `(cid, source)`. Read-only: never allocates,
/// reserves, or writes. Unattributed records are not bindings and are skipped.
pub fn list_stream_bindings(journal: &Path) -> Result<Vec<StreamBindingRecord>, SegmentError> {
    Ok(bindings_from_records(read_registry_records_cached(
        journal,
    )?))
}

/// Uncached binding listing for lock-held mutators and takeover snapshots.
pub(crate) fn list_stream_bindings_fresh(
    journal: &Path,
) -> Result<Vec<StreamBindingRecord>, SegmentError> {
    Ok(bindings_from_records(read_registry_records_fresh(journal)?))
}

fn bindings_from_records(records: BTreeMap<String, StreamRecord>) -> Vec<StreamBindingRecord> {
    records
        .into_iter()
        .filter_map(|(name, record)| {
            Some(StreamBindingRecord {
                name,
                cid: record.cid?,
                source: record.source?,
                seq: record.seq,
            })
        })
        .collect()
}

pub fn list_stream_records(journal: &Path) -> Result<BTreeMap<String, StreamRecord>, SegmentError> {
    read_registry_records_cached(journal)
}

/// Uncached full stream record listing for lock-held integrity checks.
pub(crate) fn list_stream_records_fresh(
    journal: &Path,
) -> Result<BTreeMap<String, StreamRecord>, SegmentError> {
    read_registry_records_fresh(journal)
}

/// Whether any stream record is missing a complete `(cid, source)` binding.
pub fn has_unattributed_stream_record(journal: &Path) -> Result<bool, SegmentError> {
    Ok(read_registry_records_cached(journal)?
        .values()
        .any(is_unattributed))
}

/// Resolve a device-owned stream by authenticated identity, then advance it.
pub fn resolve_stream(
    journal: &Path,
    day: &str,
    segment: &str,
    label: &str,
    cid: &str,
    source: &str,
    hints: StreamHints,
) -> Result<ResolvedStream, SegmentError> {
    loop {
        let bound = bind_stream(journal, day, segment, label, cid, source, &hints)?;
        match advance_bound_stream(
            &bound.stream,
            day,
            segment,
            &bound.segment,
            hints.clone(),
            cid,
            source,
        ) {
            Ok(advance) => {
                return Ok(ResolvedStream {
                    stream: bound.stream,
                    segment: bound.segment,
                    advance,
                });
            }
            Err(SegmentError::StreamBindingConflict { .. }) => {
                // A non-native writer may have replaced a reservation after
                // bind_stream's own check. Re-enter allocation rather than
                // adopting its record.
            }
            Err(error) => return Err(error),
        }
    }
}

/// Allocate under the caller-held registry guard. Registration is infrequent,
/// so one small flat-directory scan is preferable to a second index or cache.
fn allocate(
    _registry_lock: &FileLock,
    journal: &Path,
    label: &str,
    binding: StreamBinding<'_>,
    hints: &StreamHints,
) -> Result<String, SegmentError> {
    let records = read_registry_records_fresh(journal)?;
    if let Some((name, _)) = records
        .iter()
        .find(|(_, record)| binding_matches(record, binding))
    {
        return Ok(name.clone());
    }

    let base = project_stream_name(label, binding.source);
    for ordinal in 1.. {
        let name = name_with_ordinal(&base, ordinal);
        if records.contains_key(&name) {
            continue;
        }
        let path = stream_record_path(journal, &name);
        let record = reservation_record(name.clone(), binding, hints, None)?;
        let bytes = serde_json::to_vec(&record).map_err(|source| SegmentError::Serialization {
            path: path.clone(),
            source,
        })?;
        let exclusive_result = write_bytes_exclusive(&path, &bytes, AtomicWriteOptions::default());
        evict_cached_stream_record(&path);
        match exclusive_result {
            Ok(()) => return Ok(name),
            Err(AtomicWriteError::Io { source, .. })
                if source.kind() == std::io::ErrorKind::AlreadyExists =>
            {
                continue;
            }
            Err(error) => return Err(error.into()),
        }
    }
    unreachable!("u64 ordinal iterator is inexhaustible")
}

const PAIRED_SUFFIX_WIDTHS: [usize; 3] = [8, 12, 16];

/// Allocate under the caller-held registry guard using a pairing-derived base
/// and a bounded CID- or source-hash suffix on collision.
fn allocate_paired(
    _registry_lock: &FileLock,
    journal: &Path,
    base: &PairedStreamBase<'_>,
    binding: StreamBinding<'_>,
    hints: &StreamHints,
) -> Result<String, SegmentError> {
    let records = read_registry_records_fresh(journal)?;
    if let Some((name, _)) = records
        .iter()
        .find(|(_, record)| binding_matches(record, binding))
    {
        return Ok(name.clone());
    }

    let projected = project_paired_stream_base(base.input, binding.source);
    let occupancy = folded_occupancy(&records);
    let provenance = |collision: Option<StreamAllocationCollision>| StreamAllocation {
        base: base.origin,
        base_input: base.input.to_owned(),
        source: binding.source.to_owned(),
        collision,
    };

    if try_reserve_paired(
        journal,
        &projected,
        binding,
        hints,
        provenance(None),
        &occupancy,
    )? {
        return Ok(projected);
    }

    let scheme = collision_scheme(&records, &projected, binding.cid);
    // Hash the full raw binding string as stored, including the `sha256:` CID
    // prefix (not the hex tail alone) and the submitted source (not the
    // projected fragment), so `watch` and `watch_` stay distinct.
    let digest = sha256_hex(match scheme {
        StreamCollisionScheme::Cid => binding.cid,
        StreamCollisionScheme::Source => binding.source,
    });
    for width in PAIRED_SUFFIX_WIDTHS {
        let hex = &digest[..width];
        let candidate = paired_name_with_suffix(base.input, binding.source, hex);
        if try_reserve_paired(
            journal,
            &candidate,
            binding,
            hints,
            provenance(Some(StreamAllocationCollision {
                scheme,
                suffix: hex.to_owned(),
            })),
            &occupancy,
        )? {
            return Ok(candidate);
        }
    }
    Err(SegmentError::StreamAllocationExhausted { base: projected })
}

fn folded_occupancy(records: &BTreeMap<String, StreamRecord>) -> BTreeMap<String, String> {
    records
        .keys()
        .map(|name| (default_case_fold_str(name), name.clone()))
        .collect()
}

fn occupancy_contains(occupancy: &BTreeMap<String, String>, name: &str) -> bool {
    occupancy.contains_key(&default_case_fold_str(name))
}

fn collision_scheme(
    records: &BTreeMap<String, StreamRecord>,
    projected: &str,
    cid: &str,
) -> StreamCollisionScheme {
    let folded = default_case_fold_str(projected);
    let same_cid = records.iter().any(|(name, record)| {
        default_case_fold_str(name) == folded && record.cid.as_deref() == Some(cid)
    });
    if same_cid {
        StreamCollisionScheme::Source
    } else {
        StreamCollisionScheme::Cid
    }
}

fn try_reserve_paired(
    journal: &Path,
    name: &str,
    binding: StreamBinding<'_>,
    hints: &StreamHints,
    allocation: StreamAllocation,
    occupancy: &BTreeMap<String, String>,
) -> Result<bool, SegmentError> {
    if occupancy_contains(occupancy, name) || !is_safe_stream_component(name) {
        return Ok(false);
    }
    let path = stream_record_path(journal, name);
    let record = reservation_record(name.to_owned(), binding, hints, Some(allocation))?;
    let bytes = serde_json::to_vec(&record).map_err(|source| SegmentError::Serialization {
        path: path.clone(),
        source,
    })?;
    let exclusive_result = write_bytes_exclusive(&path, &bytes, AtomicWriteOptions::default());
    evict_cached_stream_record(&path);
    match exclusive_result {
        Ok(()) => Ok(true),
        Err(AtomicWriteError::Io { source, .. })
            if source.kind() == std::io::ErrorKind::AlreadyExists =>
        {
            Ok(false)
        }
        Err(error) => Err(error.into()),
    }
}

fn sha256_hex(input: &str) -> String {
    format!("{:x}", Sha256::digest(input.as_bytes()))
}

/// Advance one reserved stream, retaining the exact marker in its registry row.
/// Every advance first completes the prior tail marker. A retry of an already
/// marked segment never moves the tail, including after a newer segment.
fn advance_stream(
    name: &str,
    day: &str,
    segment: &str,
    segment_dir: &SegmentDir,
    hints: StreamHints,
    binding: StreamBinding<'_>,
    retry: bool,
) -> Result<StreamAdvance, SegmentError> {
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return Err(SegmentError::StreamInput(
            "stream name must be a plain path component",
        ));
    }
    if day != segment_dir.day || segment != segment_dir.segment || name != segment_dir.stream {
        return Err(SegmentError::StreamInput(
            "stream advance does not match segment directory",
        ));
    }
    let state_path = stream_record_path(&segment_dir.journal, name);
    let _lock = hold_lock(&state_path, LockOptions::default())?;
    let record = read_typed_stream_record(&state_path)?;
    if let Some(record) = record.as_ref()
        && (record.name != name
            || !binding_matches_or_tail(&segment_dir.journal, name, record, binding)?)
    {
        return Err(SegmentError::StreamBindingConflict {
            name: name.to_owned(),
        });
    }
    match owner_deleted(&segment_dir.path) {
        Ok(true) => {
            return Err(SegmentError::Tombstoned {
                path: segment_dir.path.clone(),
            });
        }
        Ok(false) => {}
        Err(error) => return Err(error),
    }
    if let Some(record) = record.as_ref() {
        finish_tail_marker(&segment_dir.journal, record)?;
        if record.seq > 0
            && let Some(marker) = read_stream_marker(&segment_dir.path.join("stream.json"))?
        {
            if marker.stream != name
                || marker.seq == 0
                || marker.seq > record.seq
                || (marker.seq == record.seq
                    && (record.last_day.as_deref() != Some(day)
                        || record.last_segment.as_deref() != Some(segment)))
            {
                return Err(SegmentError::StreamInput(
                    "segment marker conflicts with stream state",
                ));
            }
            return Ok(StreamAdvance {
                prev_day: marker.prev_day,
                prev_segment: marker.prev_segment,
                seq: marker.seq,
            });
        }
        if retry && record.seq > 0 {
            return Err(SegmentError::StreamInput(
                "existing segment has no marker proving its stream sequence",
            ));
        }
    }
    let (mut record, advance) = update_record(record, name, day, segment, hints, binding)?;
    record.last_marker = Some(advance.clone());
    write_stream_record(&state_path, &record)?;
    let marker = StreamMarker {
        stream: name.to_owned(),
        prev_day: advance.prev_day.clone(),
        prev_segment: advance.prev_segment.clone(),
        seq: advance.seq,
    };
    write_json(
        segment_dir.path.join("stream.json"),
        &marker,
        JsonWriteOptions::default(),
    )?;
    Ok(advance)
}

fn finish_tail_marker(journal: &Path, record: &StreamRecord) -> Result<(), SegmentError> {
    if record.last_marker.is_none() && record.last_day.is_none() && record.last_segment.is_none() {
        return Ok(());
    }
    let (Some(day), Some(segment)) = (&record.last_day, &record.last_segment) else {
        return Err(SegmentError::StreamInput("stream tail identity is missing"));
    };
    let tail = SegmentDir::resolve(journal, day, segment, &record.name)?;
    if owner_deleted(&tail.path)? {
        return Ok(());
    }
    let path = tail.path.join("stream.json");
    let existing = read_stream_marker(&path)?;
    let expected = record.last_marker.as_ref().map(|advance| StreamMarker {
        stream: record.name.clone(),
        prev_day: advance.prev_day.clone(),
        prev_segment: advance.prev_segment.clone(),
        seq: advance.seq,
    });
    if expected
        .as_ref()
        .is_some_and(|marker| marker.seq != record.seq)
    {
        return Err(SegmentError::StreamInput(
            "recorded tail marker sequence conflicts with stream state",
        ));
    }
    if let Some(marker) = existing {
        if marker.stream != record.name
            || marker.seq == 0
            || marker.seq > record.seq
            || expected
                .as_ref()
                .is_some_and(|expected| expected != &marker)
        {
            return Err(SegmentError::StreamInput(
                "tail marker conflicts with stream state",
            ));
        }
        return Ok(());
    }
    let marker = expected.ok_or(SegmentError::StreamInput(
        "stream tail marker is missing and its predecessor is not recorded",
    ))?;
    if !tail.path.is_dir() {
        return Err(SegmentError::StreamInput(
            "stream tail directory is missing",
        ));
    }
    write_json(path, &marker, JsonWriteOptions::default())?;
    Ok(())
}

/// Some sources give each record a stream of its own (`import.bluesky.<hash>`),
/// so one long history is tens of thousands of streams. Above the cap, what
/// fits stays kept and only the rest is read again.
const STREAM_RECORD_CACHE_CAP: usize = 131_072;
const STREAM_RECORD_CACHE_RACY_WINDOW: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, Eq, PartialEq)]
struct FileStamp {
    len: u64,
    modified: SystemTime,
    #[cfg(unix)]
    ctime: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
}

#[derive(Clone, Debug)]
struct CachedStreamRecord {
    restore_gen: u64,
    stamp: FileStamp,
    record: StreamRecord,
}

static STREAM_RECORD_CACHE: OnceLock<Mutex<HashMap<PathBuf, CachedStreamRecord>>> = OnceLock::new();

fn stream_record_cache() -> &'static Mutex<HashMap<PathBuf, CachedStreamRecord>> {
    STREAM_RECORD_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static REGISTRY_CACHE_SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REGISTRY_CACHE_DISK_PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Reset the calling thread's stream-registry cache instrumentation counters.
#[cfg(any(test, feature = "test-hooks"))]
pub fn reset_registry_cache_test_counters() {
    REGISTRY_CACHE_SCANS.with(|count| count.set(0));
    REGISTRY_CACHE_DISK_PARSES.with(|count| count.set(0));
}

/// Return `(registry_scans, disk_parses)` recorded on the calling thread since
/// the last reset.
#[cfg(any(test, feature = "test-hooks"))]
pub fn registry_cache_test_counters() -> (usize, usize) {
    (
        REGISTRY_CACHE_SCANS.with(std::cell::Cell::get),
        REGISTRY_CACHE_DISK_PARSES.with(std::cell::Cell::get),
    )
}

fn file_stamp_no_follow(path: &Path) -> Option<FileStamp> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() {
        return None;
    }
    let modified = meta.modified().ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some(FileStamp {
            len: meta.len(),
            modified,
            ctime: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
            dev: meta.dev(),
            ino: meta.ino(),
        })
    }
    #[cfg(not(unix))]
    {
        Some(FileStamp {
            len: meta.len(),
            modified,
        })
    }
}

fn normalized_streams_dir(journal: &Path) -> PathBuf {
    let dir = journal.join("streams");
    fs::canonicalize(&dir).unwrap_or(dir)
}

fn normalized_record_path(path: &Path) -> PathBuf {
    if let (Some(parent), Some(file_name)) = (path.parent(), path.file_name()) {
        fs::canonicalize(parent)
            .unwrap_or_else(|_| parent.to_path_buf())
            .join(file_name)
    } else {
        path.to_path_buf()
    }
}

fn evict_cached_stream_record(path: &Path) {
    let normalized = normalized_record_path(path);
    let mut cache = stream_record_cache()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    cache.remove(&normalized);
    if normalized != path {
        cache.remove(path);
    }
}

fn empty_stream_record_error(path: &Path) -> SegmentError {
    SegmentError::MalformedStreamRecord {
        path: path.to_path_buf(),
        source: ReadError::Malformed(solstone_core_journal_io::MalformedDataError {
            path: path.to_path_buf(),
            line: None,
            source: serde_json::Error::io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "empty stream record",
            )),
        }),
    }
}

fn read_registry_records_fresh(
    journal: &Path,
) -> Result<BTreeMap<String, StreamRecord>, SegmentError> {
    let paths = registry_json_paths(journal)?;
    let mut records = BTreeMap::new();
    for path in paths {
        let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let record =
            read_typed_stream_record(&path)?.ok_or_else(|| empty_stream_record_error(&path))?;
        records.insert(name.to_owned(), record);
    }
    Ok(records)
}

/// Read-only stat-validated registry scan.
///
/// Validates each cached entry by non-optional `FileStamp` (via no-follow
/// `symlink_metadata`) and `whole_journal_restore_generation`, never holds the
/// cache mutex across disk reads, requires matching pre/post stamps and an
/// mtime older than the 2 s racy-stat window before inserting, and bypasses
/// the cache on non-regular files or errors.
///
/// Bound: `whole_journal_restore_generation` is process-local; on Unix a
/// cross-process restore still invalidates via `ino`/`ctime`, and on Windows
/// cross-process restores run under supervisor-coordinated restarts.
fn read_registry_records_cached(
    journal: &Path,
) -> Result<BTreeMap<String, StreamRecord>, SegmentError> {
    #[cfg(any(test, feature = "test-hooks"))]
    REGISTRY_CACHE_SCANS.with(|count| count.set(count.get() + 1));

    let paths = registry_json_paths(journal)?;
    if paths.is_empty() {
        return Ok(BTreeMap::new());
    }
    let norm_dir = normalized_streams_dir(journal);
    let restore_gen =
        solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation(journal);
    let scan_started = SystemTime::now();

    let mut entries = Vec::with_capacity(paths.len());
    for path in paths {
        let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let key = path
            .file_name()
            .map_or_else(|| path.clone(), |file_name| norm_dir.join(file_name));
        let pre_stamp = file_stamp_no_follow(&path);
        entries.push((name.to_owned(), path, key, pre_stamp));
    }

    let mut records = BTreeMap::new();
    let mut misses = Vec::new();
    {
        let cache = stream_record_cache()
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        for (name, path, key, pre_stamp) in entries {
            if let Some(ref stamp) = pre_stamp
                && let Some(cached) = cache.get(&key)
                && cached.restore_gen == restore_gen
                && cached.stamp == *stamp
            {
                records.insert(name, cached.record.clone());
                continue;
            }
            misses.push((name, path, key, pre_stamp));
        }
    }

    if misses.is_empty() {
        return Ok(records);
    }

    let mut to_insert = Vec::new();
    for (name, path, key, pre_stamp) in misses {
        #[cfg(any(test, feature = "test-hooks"))]
        REGISTRY_CACHE_DISK_PARSES.with(|count| count.set(count.get() + 1));

        let record =
            read_typed_stream_record(&path)?.ok_or_else(|| empty_stream_record_error(&path))?;
        if let Some(pre) = pre_stamp
            && scan_started
                .duration_since(pre.modified)
                .is_ok_and(|age| age > STREAM_RECORD_CACHE_RACY_WINDOW)
            && file_stamp_no_follow(&path).is_some_and(|post| post == pre)
        {
            to_insert.push((key, pre, record.clone()));
        }
        records.insert(name, record);
    }

    if !to_insert.is_empty()
        && solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation(
            journal,
        ) == restore_gen
    {
        let mut cache = stream_record_cache()
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let read = to_insert.into_iter().map(|(key, stamp, record)| {
            let kept = CachedStreamRecord {
                restore_gen,
                stamp,
                record,
            };
            (key, kept)
        });
        keep_stream_records(
            &mut cache,
            STREAM_RECORD_CACHE_CAP,
            &norm_dir,
            &records,
            read,
        );
    }

    Ok(records)
}

/// Keeps what was just read of the registry in `dir`, whose records are all in
/// `present`. Without room for it, entries of other journals and of files that
/// are gone make way; this registry's own never do, or a registry over `cap`
/// would lose what it kept on every read.
fn keep_stream_records(
    cache: &mut HashMap<PathBuf, CachedStreamRecord>,
    cap: usize,
    dir: &Path,
    present: &BTreeMap<String, StreamRecord>,
    read: impl ExactSizeIterator<Item = (PathBuf, CachedStreamRecord)>,
) {
    if cache.len().saturating_add(read.len()) > cap {
        cache.retain(|path, _| {
            path.parent() == Some(dir)
                && path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|name| present.contains_key(name))
        });
    }
    for (key, record) in read {
        if cache.len() < cap || cache.contains_key(&key) {
            cache.insert(key, record);
        }
    }
}

/// Return the sorted regular `*.json` registry entries without creating the
/// registry directory. Strict and tolerant registry readers share this filter.
pub(crate) fn registry_json_paths(journal: &Path) -> Result<Vec<PathBuf>, SegmentError> {
    let directory = journal.join("streams");
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(SegmentError::Io {
                path: directory,
                source,
            });
        }
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| SegmentError::Io {
            path: directory.clone(),
            source,
        })?;
        let path = entry.path();
        if entry
            .file_type()
            .map_err(|source| SegmentError::Io {
                path: path.clone(),
                source,
            })?
            .is_file()
            && path
                .file_name()
                .is_none_or(|name| name != "continuity.json")
            && path
                .extension()
                .is_some_and(|extension| extension == "json")
        {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

pub(crate) fn stream_record_path(journal: &Path, name: &str) -> PathBuf {
    journal.join("streams").join(format!("{name}.json"))
}

/// A missing or unbound stream has no source. An unreadable record is an error.
pub fn bound_stream_source(journal: &Path, name: &str) -> Result<Option<String>, SegmentError> {
    if !is_safe_stream_component(name) {
        return Err(SegmentError::StreamInput(
            "stream must be a plain path component",
        ));
    }
    Ok(read_typed_stream_record(&stream_record_path(journal, name))?.and_then(|r| r.source))
}

pub(crate) fn read_typed_stream_record(path: &Path) -> Result<Option<StreamRecord>, SegmentError> {
    match read_json(path, None, MalformedPolicy::Raise) {
        Ok(record) => Ok(record),
        Err(error @ ReadError::Malformed(_)) => Err(SegmentError::MalformedStreamRecord {
            path: path.to_path_buf(),
            source: error,
        }),
        Err(error) => Err(SegmentError::Read(error)),
    }
}

pub(crate) fn write_stream_record<T: Serialize>(
    path: &Path,
    record: &T,
) -> Result<(), SegmentError> {
    let result = write_json(path, record, JsonWriteOptions::default());
    evict_cached_stream_record(path);
    result?;
    Ok(())
}

fn reservation_record(
    name: String,
    binding: StreamBinding<'_>,
    hints: &StreamHints,
    allocation: Option<StreamAllocation>,
) -> Result<StreamRecord, SegmentError> {
    Ok(StreamRecord {
        name,
        kind: hints
            .kind
            .as_ref()
            .map(Kind::compat_label)
            .unwrap_or("unknown")
            .to_owned(),
        host: hints.host.clone(),
        platform: hints.platform.clone(),
        created_at: now_unix_seconds()?,
        last_day: None,
        last_segment: None,
        seq: 0,
        cid: Some(binding.cid.to_owned()),
        source: Some(binding.source.to_owned()),
        allocation,
        last_marker: None,
    })
}

fn unbound_reservation_record(
    name: String,
    hints: &StreamHints,
) -> Result<StreamRecord, SegmentError> {
    Ok(StreamRecord {
        name,
        kind: hints
            .kind
            .as_ref()
            .map(Kind::compat_label)
            .unwrap_or("unknown")
            .to_owned(),
        host: hints.host.clone(),
        platform: hints.platform.clone(),
        created_at: now_unix_seconds()?,
        last_day: None,
        last_segment: None,
        seq: 0,
        cid: None,
        source: None,
        allocation: None,
        last_marker: None,
    })
}

fn capture_key<'a>(day: &'a str, segment: &str) -> Option<(&'a str, u8, u8, u8)> {
    if !is_date_key(day) {
        return None;
    }
    let times = segment_parse(segment)?;
    Some((day, times.hour, times.minute, times.second))
}

fn predecessor_link(
    prior_day: Option<&str>,
    prior_segment: Option<&str>,
    day: &str,
    segment: &str,
) -> (Option<String>, Option<String>) {
    let (Some(prior_day), Some(prior_segment)) = (prior_day, prior_segment) else {
        return (None, None);
    };
    let (Some(prior_key), Some(next_key)) = (
        capture_key(prior_day, prior_segment),
        capture_key(day, segment),
    ) else {
        return (None, None);
    };
    if next_key >= prior_key {
        (Some(prior_day.to_owned()), Some(prior_segment.to_owned()))
    } else {
        (None, None)
    }
}

fn update_record(
    record: Option<StreamRecord>,
    name: &str,
    day: &str,
    segment: &str,
    hints: StreamHints,
    binding: StreamBinding<'_>,
) -> Result<(StreamRecord, StreamAdvance), SegmentError> {
    match record {
        None => {
            let mut record = reservation_record(name.to_owned(), binding, &hints, None)?;
            record.last_day = Some(day.to_owned());
            record.last_segment = Some(segment.to_owned());
            record.seq = 1;
            Ok((
                record,
                StreamAdvance {
                    prev_day: None,
                    prev_segment: None,
                    seq: 1,
                },
            ))
        }
        Some(mut record) => {
            let (prev_day, prev_segment) = predecessor_link(
                record.last_day.as_deref(),
                record.last_segment.as_deref(),
                day,
                segment,
            );
            let seq = record
                .seq
                .checked_add(1)
                .ok_or(SegmentError::StreamInput("stream sequence overflow"))?;
            record.last_day = Some(day.to_owned());
            record.last_segment = Some(segment.to_owned());
            record.seq = seq;
            if let Some(kind) = hints.kind {
                record.kind = kind.compat_label().to_owned();
            }
            if let Some(host) = hints.host {
                record.host = Some(host);
            }
            if let Some(platform) = hints.platform {
                record.platform = Some(platform);
            }
            Ok((
                record,
                StreamAdvance {
                    prev_day,
                    prev_segment,
                    seq,
                },
            ))
        }
    }
}

fn update_unbound_record(
    record: Option<StreamRecord>,
    name: &str,
    day: &str,
    segment: &str,
    hints: StreamHints,
) -> Result<(StreamRecord, StreamAdvance), SegmentError> {
    match record {
        None => {
            let mut record = unbound_reservation_record(name.to_owned(), &hints)?;
            record.last_day = Some(day.to_owned());
            record.last_segment = Some(segment.to_owned());
            record.seq = 1;
            Ok((
                record,
                StreamAdvance {
                    prev_day: None,
                    prev_segment: None,
                    seq: 1,
                },
            ))
        }
        Some(mut record) => {
            let prev_day = record.last_day.clone();
            let prev_segment = record.last_segment.clone();
            let seq = record
                .seq
                .checked_add(1)
                .ok_or(SegmentError::StreamInput("stream sequence overflow"))?;
            record.last_day = Some(day.to_owned());
            record.last_segment = Some(segment.to_owned());
            record.seq = seq;
            if let Some(kind) = hints.kind {
                record.kind = kind.compat_label().to_owned();
            }
            if let Some(host) = hints.host {
                record.host = Some(host);
            }
            if let Some(platform) = hints.platform {
                record.platform = Some(platform);
            }
            Ok((
                record,
                StreamAdvance {
                    prev_day,
                    prev_segment,
                    seq,
                },
            ))
        }
    }
}

fn binding_matches(record: &StreamRecord, binding: StreamBinding<'_>) -> bool {
    record.cid.as_deref() == Some(binding.cid) && record.source.as_deref() == Some(binding.source)
}

fn binding_matches_or_tail(
    journal: &Path,
    stream: &str,
    record: &StreamRecord,
    binding: StreamBinding<'_>,
) -> Result<bool, SegmentError> {
    if record.source.as_deref() != Some(binding.source) {
        return Ok(false);
    }
    match continuation_binding(journal, binding.cid, binding.source)? {
        ContinuationBinding::Tail(name) => Ok(name == stream),
        ContinuationBinding::Ancestor(_) => Ok(false),
        ContinuationBinding::None => Ok(binding_matches(record, binding)),
    }
}

fn is_unattributed(record: &StreamRecord) -> bool {
    record.cid.is_none() || record.source.is_none()
}

/// Name an unbound stream that publication created with no source.
///
/// The record is left alone when it is missing, already named, or bound to a
/// device. A later call does not replace a source that was set.
pub fn record_unbound_source(
    journal: &Path,
    stream: &str,
    source: &str,
) -> Result<(), SegmentError> {
    let path = stream_record_path(journal, stream);
    let _lock = hold_lock(&path, LockOptions::default())?;
    let Some(mut record) = read_typed_stream_record(&path)? else {
        return Ok(());
    };
    if record.cid.is_some() || record.source.is_some() {
        return Ok(());
    }
    record.source = Some(source.to_owned());
    write_stream_record(&path, &record)?;
    Ok(())
}

fn now_unix_seconds() -> Result<u64, SegmentError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|error| SegmentError::Io {
            path: PathBuf::from("stream created_at"),
            source: std::io::Error::other(error),
        })
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::thread;

    use serde_json::{Value, json};
    use solstone_core_journal_io::{hold_lock, write_json};

    use crate::test_support::TempDir;
    use crate::{MarkerTail, RepairOutcome, repair_stream_tail_from_markers};

    use super::*;

    const CID_A: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const CID_B: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const CID_C: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    const CID_D: &str = "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
    const CID_E: &str = "sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

    fn hints() -> StreamHints {
        StreamHints {
            kind: Some(Kind::Observed),
            host: None,
            platform: None,
        }
    }

    fn record(
        name: &str,
        cid: Option<&str>,
        source: Option<&str>,
        seq: u64,
        created_at: u64,
    ) -> StreamRecord {
        StreamRecord {
            name: name.to_owned(),
            kind: "observer".to_owned(),
            host: None,
            platform: None,
            created_at,
            last_day: None,
            last_segment: None,
            seq,
            cid: cid.map(str::to_owned),
            source: source.map(str::to_owned),
            allocation: None,
            last_marker: None,
        }
    }

    fn write_record(root: &Path, record: &StreamRecord) {
        write_json(
            stream_record_path(root, &record.name),
            record,
            JsonWriteOptions::default(),
        )
        .unwrap();
    }

    #[test]
    fn bound_marker_failure_blocks_newer_advance_and_recovers_exact_predecessor() {
        let temporary = TempDir::new();
        let root = temporary.path();
        let advance = |key: &str| {
            let bound = bind_stream(root, "20260804", key, "phone", CID_A, "", &hints()).unwrap();
            advance_bound_stream(
                &bound.stream,
                "20260804",
                key,
                &bound.segment,
                hints(),
                CID_A,
                "",
            )
        };
        assert_eq!(advance("120000_60").unwrap().seq, 1);
        let second = SegmentDir::resolve(root, "20260804", "120100_60", "phone").unwrap();
        assert_eq!(advance("120100_60").unwrap().seq, 2);
        // Remove the marker half of a real domain advance to model interrupted publication.
        fs::remove_file(second.path().join("stream.json")).unwrap();
        assert_eq!(load_record(root, "phone").seq, 2);
        assert_eq!(advance("120200_60").unwrap().seq, 3);
        let repaired = read_stream_marker(&second.path().join("stream.json"))
            .unwrap()
            .unwrap();
        assert_eq!(repaired.seq, 2);
        assert_eq!(repaired.prev_day.as_deref(), Some("20260804"));
        assert_eq!(repaired.prev_segment.as_deref(), Some("120000_60"));
        assert_eq!(advance("120100_60").unwrap().seq, 2);
        assert_eq!(load_record(root, "phone").seq, 3);
        assert_eq!(
            load_record(root, "phone").last_segment.as_deref(),
            Some("120200_60")
        );
    }

    #[test]
    fn bound_legacy_orphan_refuses_without_inventing_a_predecessor() {
        let temporary = TempDir::new();
        let root = temporary.path();
        let bound =
            bind_stream(root, "20260804", "120000_60", "phone", CID_A, "", &hints()).unwrap();
        advance_bound_stream(
            "phone",
            "20260804",
            "120000_60",
            &bound.segment,
            hints(),
            CID_A,
            "",
        )
        .unwrap();
        let mut record = load_record(root, "phone");
        record.last_marker = None;
        write_record(root, &record);
        fs::remove_file(bound.segment.path().join("stream.json")).unwrap();
        let before = fs::read(stream_record_path(root, "phone")).unwrap();
        assert!(
            advance_bound_stream(
                "phone",
                "20260804",
                "120000_60",
                &bound.segment,
                hints(),
                CID_A,
                ""
            )
            .is_err()
        );
        assert_eq!(fs::read(stream_record_path(root, "phone")).unwrap(), before);
        assert!(!bound.segment.path().join("stream.json").exists());
    }

    #[test]
    fn bound_retry_refuses_a_marker_from_another_stream() {
        let temporary = TempDir::new();
        let root = temporary.path();
        let first =
            bind_stream(root, "20260804", "120000_60", "phone", CID_A, "", &hints()).unwrap();
        advance_bound_stream(
            "phone",
            "20260804",
            "120000_60",
            &first.segment,
            hints(),
            CID_A,
            "",
        )
        .unwrap();
        let second =
            bind_stream(root, "20260804", "120100_60", "phone", CID_A, "", &hints()).unwrap();
        advance_bound_stream(
            "phone",
            "20260804",
            "120100_60",
            &second.segment,
            hints(),
            CID_A,
            "",
        )
        .unwrap();
        let path = first.segment.path().join("stream.json");
        let mut marker = read_stream_marker(&path).unwrap().unwrap();
        marker.stream = "another".to_owned();
        write_json(&path, &marker, JsonWriteOptions::default()).unwrap();
        assert!(
            advance_bound_stream(
                "phone",
                "20260804",
                "120000_60",
                &first.segment,
                hints(),
                CID_A,
                ""
            )
            .is_err()
        );
        assert_eq!(load_record(root, "phone").seq, 2);
        assert_eq!(read_stream_marker(&path).unwrap().unwrap(), marker);
    }

    #[test]
    fn malformed_state_refuses_without_changing_bytes() {
        let temporary = TempDir::new();
        let state = temporary.path().join("streams/workstation.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::write(&state, b"{not json\n").unwrap();
        let before = fs::read(&state).unwrap();
        let segment =
            SegmentDir::resolve(temporary.path(), "20260804", "120000_60", "workstation").unwrap();

        let result = advance_stream(
            "workstation",
            "20260804",
            "120000_60",
            &segment,
            hints(),
            StreamBinding {
                cid: CID_A,
                source: "",
            },
            false,
        );
        assert!(matches!(
            result,
            Err(SegmentError::MalformedStreamRecord { .. })
        ));
        assert_eq!(fs::read(state).unwrap(), before);
    }

    #[test]
    fn unbound_stream_advances_state_and_markers_as_one_chain() {
        let temporary = TempDir::new();
        let segments = ["120000_60", "120100_60", "120200_60"];
        for (index, segment) in segments.iter().enumerate() {
            let advance = advance_unbound_stream(
                temporary.path(),
                "import.apple",
                "20260804",
                segment,
                StreamHints::default(),
            )
            .unwrap();
            assert_eq!(advance.seq, u64::try_from(index + 1).unwrap());
            assert_eq!(
                advance.prev_segment.as_deref(),
                segments.get(index.wrapping_sub(1)).copied()
            );
            let marker: Value = serde_json::from_slice(
                &fs::read(
                    temporary
                        .path()
                        .join("chronicle/20260804/import.apple")
                        .join(segment)
                        .join("stream.json"),
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(marker["seq"], advance.seq);
            assert_eq!(marker["prev_day"], serde_json::json!(advance.prev_day));
            assert_eq!(
                marker["prev_segment"],
                serde_json::json!(advance.prev_segment)
            );
        }

        let state: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "import.apple")).unwrap(),
        )
        .unwrap();
        assert_eq!(state.seq, 3);
        assert_eq!(state.last_day.as_deref(), Some("20260804"));
        assert_eq!(state.last_segment.as_deref(), Some("120200_60"));
        assert!(state.cid.is_none());
        assert!(state.source.is_none());
    }

    #[test]
    fn unbound_retry_finishes_a_state_first_partial_without_advancing_again() {
        let temporary = TempDir::new();
        let first = advance_unbound_stream(
            temporary.path(),
            "import.apple",
            "20260804",
            "120000_60",
            StreamHints::default(),
        )
        .unwrap();
        assert_eq!(first.seq, 1);

        let second_marker = temporary
            .path()
            .join("chronicle/20260804/import.apple/120100_60/stream.json");
        fs::create_dir_all(&second_marker).unwrap();
        assert!(matches!(
            advance_unbound_stream(
                temporary.path(),
                "import.apple",
                "20260804",
                "120100_60",
                StreamHints::default(),
            ),
            Err(UnboundStreamAdvanceError::MarkerWrite { .. })
        ));
        let partial: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "import.apple")).unwrap(),
        )
        .unwrap();
        assert_eq!(partial.seq, 2);
        assert_eq!(partial.last_segment.as_deref(), Some("120100_60"));

        fs::remove_dir(&second_marker).unwrap();
        let recovered = advance_unbound_stream(
            temporary.path(),
            "import.apple",
            "20260804",
            "120100_60",
            StreamHints::default(),
        )
        .unwrap();
        assert_eq!(recovered.seq, 2);
        assert_eq!(recovered.prev_day.as_deref(), Some("20260804"));
        assert_eq!(recovered.prev_segment.as_deref(), Some("120000_60"));
        let final_state: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "import.apple")).unwrap(),
        )
        .unwrap();
        assert_eq!(final_state.seq, 2, "recovery must not advance the head");
        let marker: StreamMarker =
            serde_json::from_slice(&fs::read(second_marker).unwrap()).unwrap();
        assert_eq!(marker.seq, 2);
        assert_eq!(marker.prev_day.as_deref(), Some("20260804"));
        assert_eq!(marker.prev_segment.as_deref(), Some("120000_60"));

        let repeated = advance_unbound_stream(
            temporary.path(),
            "import.apple",
            "20260804",
            "120100_60",
            StreamHints::default(),
        )
        .unwrap();
        assert_eq!(repeated, recovered);
        let repeated_state: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "import.apple")).unwrap(),
        )
        .unwrap();
        assert_eq!(repeated_state.seq, 2);
    }

    #[test]
    fn unbound_different_target_repairs_the_partial_head_before_advancing() {
        let temporary = TempDir::new();
        let first = advance_unbound_stream(
            temporary.path(),
            "import.apple",
            "20260804",
            "120000_60",
            StreamHints::default(),
        )
        .unwrap();
        assert_eq!(first.seq, 1);

        let partial_marker = temporary
            .path()
            .join("chronicle/20260804/import.apple/120100_60/stream.json");
        fs::create_dir_all(&partial_marker).unwrap();
        assert!(matches!(
            advance_unbound_stream(
                temporary.path(),
                "import.apple",
                "20260804",
                "120100_60",
                StreamHints::default(),
            ),
            Err(UnboundStreamAdvanceError::MarkerWrite { .. })
        ));

        let next_marker = temporary
            .path()
            .join("chronicle/20260804/import.apple/120200_60/stream.json");
        let advanced = advance_unbound_stream(
            temporary.path(),
            "import.apple",
            "20260804",
            "120200_60",
            StreamHints::default(),
        )
        .unwrap();
        assert_eq!(advanced.seq, 3);
        assert_eq!(advanced.prev_day.as_deref(), Some("20260804"));
        assert_eq!(advanced.prev_segment.as_deref(), Some("120100_60"));

        let repaired: StreamMarker =
            serde_json::from_slice(&fs::read(partial_marker).unwrap()).unwrap();
        assert_eq!(repaired.seq, 2);
        assert_eq!(repaired.prev_segment.as_deref(), Some("120000_60"));
        let next: StreamMarker = serde_json::from_slice(&fs::read(next_marker).unwrap()).unwrap();
        assert_eq!(next.seq, 3);
        assert_eq!(next.prev_segment.as_deref(), Some("120100_60"));
    }

    #[test]
    fn unbound_stream_advances_python_import_fixture_without_rebinding() {
        let temporary = TempDir::new();
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../fixtures/stream-record-readcompat.json"
        ))
        .unwrap();
        let state_path = stream_record_path(temporary.path(), "import.apple");
        fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        fs::write(
            &state_path,
            serde_json::to_vec(&fixture["records"]["import.apple.json"]).unwrap(),
        )
        .unwrap();

        let advance = advance_unbound_stream(
            temporary.path(),
            "import.apple",
            "20260804",
            "120100_60",
            StreamHints::default(),
        )
        .unwrap();
        assert_eq!(advance.prev_day.as_deref(), Some("20260801"));
        assert_eq!(advance.prev_segment.as_deref(), Some("120000_60"));
        assert_eq!(advance.seq, 2);

        let state: StreamRecord = serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(state.created_at, 1_785_891_124);
        assert_eq!(state.seq, 2);
        assert_eq!(state.last_day.as_deref(), Some("20260804"));
        assert_eq!(state.last_segment.as_deref(), Some("120100_60"));
        assert_eq!(
            fs::read_dir(temporary.path().join("streams"))
                .unwrap()
                .filter_map(Result::ok)
                .filter(|entry| entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "json"))
                .count(),
            1
        );
        let marker: Value = serde_json::from_slice(
            &fs::read(
                temporary
                    .path()
                    .join("chronicle/20260804/import.apple/120100_60/stream.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(marker["prev_day"], "20260801");
        assert_eq!(marker["prev_segment"], "120000_60");
        assert_eq!(marker["seq"], 2);
    }

    #[test]
    fn unbound_malformed_state_refuses_without_changing_bytes() {
        let temporary = TempDir::new();
        let state = stream_record_path(temporary.path(), "import.apple");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::write(&state, b"{not json\n").unwrap();
        let before = fs::read(&state).unwrap();

        assert!(matches!(
            advance_unbound_stream(
                temporary.path(),
                "import.apple",
                "20260804",
                "120000_60",
                StreamHints::default(),
            ),
            Err(UnboundStreamAdvanceError::Advance(
                SegmentError::MalformedStreamRecord { .. }
            ))
        ));
        assert_eq!(fs::read(state).unwrap(), before);
    }

    #[test]
    fn bool_sequence_is_rejected() {
        let temporary = TempDir::new();
        let state = temporary.path().join("streams/workstation.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::write(&state, br#"{"name":"workstation","type":"observer","host":null,"platform":null,"created_at":1,"last_day":null,"last_segment":null,"seq":true}"#).unwrap();
        let segment =
            SegmentDir::resolve(temporary.path(), "20260804", "120000_60", "workstation").unwrap();
        assert!(matches!(
            advance_stream(
                "workstation",
                "20260804",
                "120000_60",
                &segment,
                hints(),
                StreamBinding {
                    cid: CID_A,
                    source: ""
                },
                false,
            ),
            Err(SegmentError::MalformedStreamRecord { .. })
        ));
    }

    #[test]
    fn stream_advance_failure_propagates() {
        let temporary = TempDir::new();
        fs::write(temporary.path().join("streams"), b"not a directory").unwrap();
        assert!(
            resolve_stream(
                temporary.path(),
                "20260804",
                "120000_60",
                "workstation",
                CID_A,
                "",
                hints(),
            )
            .is_err()
        );
    }

    #[test]
    fn marker_write_failure_is_returned_after_state_advance() {
        let temporary = TempDir::new();
        let segment =
            SegmentDir::resolve(temporary.path(), "20260804", "120000_60", "workstation").unwrap();
        let marker_parent = temporary
            .path()
            .join("chronicle/20260804/workstation/120000_60");
        fs::create_dir_all(&marker_parent).unwrap();
        fs::create_dir_all(marker_parent.join("stream.json")).unwrap();

        assert!(
            advance_stream(
                "workstation",
                "20260804",
                "120000_60",
                &segment,
                hints(),
                StreamBinding {
                    cid: CID_A,
                    source: ""
                },
                false,
            )
            .is_err()
        );

        let state = temporary.path().join("streams/workstation.json");
        let record: StreamRecord = serde_json::from_slice(&fs::read(state).unwrap()).unwrap();
        assert_eq!(record.seq, 1);
    }

    #[test]
    fn bound_records_still_serialize_binding_fields() {
        let bytes =
            serde_json::to_vec(&record("workstation", Some(CID_A), Some("camera"), 1, 7)).unwrap();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["cid"], CID_A);
        assert_eq!(value["source"], "camera");
    }

    #[test]
    fn records_from_other_or_legacy_producers_are_not_adopted() {
        let temporary = TempDir::new();
        write_record(temporary.path(), &record("iphone", None, None, 41, 7));
        let resolved = resolve_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "iPhone",
            CID_A,
            "",
            hints(),
        )
        .unwrap();
        assert_eq!(resolved.stream, "iphone_2");
        let created: StreamRecord = serde_json::from_slice(
            &fs::read(temporary.path().join("streams/iphone_2.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(created.seq, 1);
        assert_ne!(created.created_at, 7);

        write_record(
            temporary.path(),
            &record("my_phone", Some(CID_A), Some(""), 1, 9),
        );
        let other = resolve_stream(
            temporary.path(),
            "20260804",
            "120100_60",
            "my.phone",
            CID_B,
            "",
            hints(),
        )
        .unwrap();
        assert_eq!(other.stream, "my_phone_2");
        let other_record: StreamRecord = serde_json::from_slice(
            &fs::read(temporary.path().join("streams/my_phone_2.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(other_record.seq, 1);
        assert_ne!(other_record.created_at, 9);
    }

    #[test]
    fn identical_projections_allocate_distinct_directories() {
        let temporary = TempDir::new();
        let first = resolve_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "my.phone",
            CID_A,
            "",
            hints(),
        )
        .unwrap();
        let second = resolve_stream(
            temporary.path(),
            "20260804",
            "120100_60",
            "my_phone",
            CID_B,
            "",
            hints(),
        )
        .unwrap();
        assert_eq!(
            (first.stream.as_str(), second.stream.as_str()),
            ("my_phone", "my_phone_2")
        );

        let phone_one = resolve_stream(
            temporary.path(),
            "20260804",
            "120200_60",
            "iPhone",
            CID_C,
            "",
            hints(),
        )
        .unwrap();
        let phone_two = resolve_stream(
            temporary.path(),
            "20260804",
            "120300_60",
            "iPhone",
            CID_D,
            "",
            hints(),
        )
        .unwrap();
        let parenthesized = resolve_stream(
            temporary.path(),
            "20260804",
            "120400_60",
            "iPhone (2)",
            CID_E,
            "",
            hints(),
        )
        .unwrap();
        assert_eq!(phone_one.stream, "iphone");
        assert_eq!(phone_two.stream, "iphone_2");
        assert_eq!(parenthesized.stream, "iphone_2_2");
    }

    #[test]
    fn advance_reallocates_past_a_legacy_record_that_arrives_after_reservation() {
        let temporary = TempDir::new();
        let state = stream_record_path(temporary.path(), "iphone");
        let start = std::sync::Arc::new(std::sync::Barrier::new(2));
        let committed = std::sync::Arc::new(std::sync::Barrier::new(2));
        let worker_start = start.clone();
        let worker_committed = committed.clone();
        let root = temporary.path().to_path_buf();
        let worker = thread::spawn(move || {
            let bound = bind_stream(
                &root,
                "20260804",
                "120000_60",
                "iPhone",
                CID_A,
                "",
                &hints(),
            )
            .unwrap();
            worker_start.wait();
            worker_committed.wait();
            match advance_bound_stream(
                &bound.stream,
                "20260804",
                "120000_60",
                &bound.segment,
                hints(),
                CID_A,
                "",
            ) {
                Err(crate::SegmentError::StreamBindingConflict { .. }) => {}
                other => panic!("expected binding conflict, got {other:?}"),
            }
            let rebound = bind_stream(
                &root,
                "20260804",
                "120000_60",
                "iPhone",
                CID_A,
                "",
                &hints(),
            )
            .unwrap();
            advance_bound_stream(
                &rebound.stream,
                "20260804",
                "120000_60",
                &rebound.segment,
                hints(),
                CID_A,
                "",
            )
            .unwrap();
            rebound.stream
        });
        start.wait();
        let held = hold_lock(&state, LockOptions::default()).unwrap();
        write_json(
            &state,
            &record("iphone", None, None, 9, 11),
            JsonWriteOptions::default(),
        )
        .unwrap();
        drop(held);
        committed.wait();
        assert_eq!(worker.join().unwrap(), "iphone_2");

        let control = TempDir::new();
        let unhijacked = resolve_stream(
            control.path(),
            "20260804",
            "120000_60",
            "iPhone",
            CID_A,
            "",
            hints(),
        )
        .unwrap();
        assert_eq!(unhijacked.stream, "iphone");
    }

    #[test]
    fn bind_stream_resolves_identity_without_advancing() {
        let temporary = TempDir::new();
        let bound = bind_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "iPhone",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();
        assert_eq!(bound.stream, "iphone");
        let record: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "iphone")).unwrap(),
        )
        .unwrap();
        assert_eq!(record.seq, 0);
        assert_eq!(record.last_day, None);
        assert_eq!(record.last_segment, None);

        // A second bind for the same (cid, source) is idempotent and still
        // does not advance.
        let rebound = bind_stream(
            temporary.path(),
            "20260804",
            "120100_60",
            "iPhone",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();
        assert_eq!(rebound.stream, "iphone");
        let record: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "iphone")).unwrap(),
        )
        .unwrap();
        assert_eq!(record.seq, 0);
    }

    #[test]
    fn advance_bound_stream_advances_for_the_landed_segment_not_the_bound_one() {
        let temporary = TempDir::new();
        let bound = bind_stream(
            temporary.path(),
            "20260804",
            "120000_1",
            "iPhone",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();

        // The content collision-retry search landed the write under a
        // different segment key than the one `bind_stream` was given.
        let landed =
            SegmentDir::resolve(temporary.path(), "20260804", "120000_2", &bound.stream).unwrap();
        let advance = advance_bound_stream(
            &bound.stream,
            "20260804",
            "120000_2",
            &landed,
            hints(),
            CID_A,
            "",
        )
        .unwrap();
        assert_eq!(advance.seq, 1);
        assert_eq!(advance.prev_day, None);
        assert_eq!(advance.prev_segment, None);

        let record: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), &bound.stream)).unwrap(),
        )
        .unwrap();
        assert_eq!(record.seq, 1);
        assert_eq!(record.last_day.as_deref(), Some("20260804"));
        assert_eq!(record.last_segment.as_deref(), Some("120000_2"));
        let marker: Value =
            serde_json::from_slice(&fs::read(landed.path.join("stream.json")).unwrap()).unwrap();
        assert_eq!(marker["seq"], 1);

        // The originally-bound (but never written) segment never gets a
        // marker of its own.
        let unwritten =
            SegmentDir::resolve(temporary.path(), "20260804", "120000_1", &bound.stream).unwrap();
        assert!(!unwritten.path.join("stream.json").exists());
    }

    #[test]
    fn lookup_stream_is_read_only_and_finds_nothing_before_a_bind() {
        let temporary = TempDir::new();
        assert_eq!(
            lookup_stream(temporary.path(), CID_A, "").unwrap(),
            None,
            "lookup must not allocate"
        );
        assert!(!temporary.path().join("streams").exists());

        let bound = bind_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "iPhone",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();
        assert_eq!(
            lookup_stream(temporary.path(), CID_A, "").unwrap(),
            Some(bound.stream)
        );
        assert_eq!(
            lookup_stream(temporary.path(), CID_A, "watch").unwrap(),
            None
        );
        assert_eq!(lookup_stream(temporary.path(), CID_B, "").unwrap(), None);
    }

    #[test]
    fn registration_and_resolution_agree_and_seq_zero_advances_to_one() {
        let temporary = TempDir::new();
        let registry = hold_lock(
            temporary.path().join("streams").join(REGISTRY_LOCK_NAME),
            LockOptions::default(),
        )
        .unwrap();
        let binding = StreamBinding {
            cid: CID_A,
            source: "",
        };
        let registered =
            allocate(&registry, temporary.path(), "iPhone", binding, &hints()).unwrap();
        assert_eq!(registered, "iphone");
        drop(registry);
        let resolved = resolve_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "iPhone",
            CID_A,
            "",
            hints(),
        )
        .unwrap();
        assert_eq!(resolved.stream, registered);
        assert_eq!(resolved.advance.seq, 1);
    }

    #[test]
    fn allocator_skips_a_foreign_reservation_collision() {
        let temporary = TempDir::new();
        let registry = hold_lock(
            temporary.path().join("streams").join(REGISTRY_LOCK_NAME),
            LockOptions::default(),
        )
        .unwrap();
        write_record(
            temporary.path(),
            &record("iphone", Some(CID_B), Some(""), 1, 1),
        );

        let allocated = allocate(
            &registry,
            temporary.path(),
            "iPhone",
            StreamBinding {
                cid: CID_A,
                source: "",
            },
            &hints(),
        )
        .unwrap();

        assert_eq!(allocated, "iphone_2");
    }

    #[test]
    fn colliding_sources_and_repeat_bindings_remain_distinct_and_idempotent() {
        let temporary = TempDir::new();
        let first = resolve_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "iPhone",
            CID_A,
            "WATCH",
            hints(),
        )
        .unwrap();
        let second = resolve_stream(
            temporary.path(),
            "20260804",
            "120100_60",
            "iPhone",
            CID_A,
            "watch",
            hints(),
        )
        .unwrap();
        let repeated = resolve_stream(
            temporary.path(),
            "20260804",
            "120200_60",
            "iPhone",
            CID_A,
            "WATCH",
            hints(),
        )
        .unwrap();
        let primary = resolve_stream(
            temporary.path(),
            "20260804",
            "120300_60",
            "iPhone",
            CID_A,
            "",
            hints(),
        )
        .unwrap();
        assert_eq!(first.stream, "iphone_watch");
        assert_eq!(second.stream, "iphone_watch_2");
        assert_eq!(repeated.stream, first.stream);
        assert_ne!(primary.stream, first.stream);
        assert_ne!(primary.stream, second.stream);
        let first_record: StreamRecord = serde_json::from_slice(
            &fs::read(temporary.path().join("streams/iphone_watch.json")).unwrap(),
        )
        .unwrap();
        let second_record: StreamRecord = serde_json::from_slice(
            &fs::read(temporary.path().join("streams/iphone_watch_2.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(first_record.source.as_deref(), Some("WATCH"));
        assert_eq!(second_record.source.as_deref(), Some("watch"));
        let names: BTreeSet<String> = fs::read_dir(temporary.path().join("streams"))
            .unwrap()
            .map(Result::unwrap)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
            .collect();
        assert_eq!(
            names,
            BTreeSet::from([
                "iphone".to_owned(),
                "iphone_watch".to_owned(),
                "iphone_watch_2".to_owned(),
            ])
        );
    }

    #[test]
    fn legacy_fixture_names_remain_accepted_and_invalid_components_are_refused() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../fixtures/stream-name-projection-vectors.json"
        ))
        .unwrap();
        let temporary = TempDir::new();
        for vector in fixture["legacy"].as_array().unwrap() {
            let name = vector["expect"].as_str().unwrap();
            assert!(SegmentDir::resolve(temporary.path(), "20260804", "120000_60", name).is_ok());
        }
        for invalid in [
            "nested/name",
            "nested\\name",
            "..",
            ".registry",
            "Uppercase",
            "",
        ] {
            assert!(
                SegmentDir::resolve(temporary.path(), "20260804", "120000_60", invalid).is_err()
            );
        }
    }

    #[test]
    fn bind_named_stream_creates_exactly_the_caller_name() {
        let temporary = TempDir::new();
        let bound = bind_named_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "desk",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();
        assert_eq!(bound.stream, "desk");
        let created: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "desk")).unwrap(),
        )
        .unwrap();
        assert_eq!(created.seq, 0);
        assert_eq!(created.cid.as_deref(), Some(CID_A));
        assert_eq!(created.source.as_deref(), Some(""));
        assert!(!stream_record_path(temporary.path(), "desk_2").exists());
        assert!(!stream_record_path(temporary.path(), "device").exists());
    }

    #[test]
    fn bind_named_stream_adopts_unattributed_without_resetting_chain() {
        let temporary = TempDir::new();
        let mut seeded = record("desk", None, None, 4, 77);
        seeded.last_day = Some("20260801".to_owned());
        seeded.last_segment = Some("090000_1".to_owned());
        write_record(temporary.path(), &seeded);

        let bound = bind_named_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "desk",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();
        assert_eq!(bound.stream, "desk");
        let adopted: StreamRecord = serde_json::from_slice(
            &fs::read(stream_record_path(temporary.path(), "desk")).unwrap(),
        )
        .unwrap();
        assert_eq!(adopted.created_at, 77);
        assert_eq!(adopted.seq, 4);
        assert_eq!(adopted.last_day.as_deref(), Some("20260801"));
        assert_eq!(adopted.last_segment.as_deref(), Some("090000_1"));
        assert_eq!(adopted.kind, "observer");
        assert_eq!(adopted.cid.as_deref(), Some(CID_A));
        assert_eq!(adopted.source.as_deref(), Some(""));
        assert!(!stream_record_path(temporary.path(), "desk_2").exists());
    }

    #[test]
    fn bind_named_stream_reuses_matching_binding_without_writing() {
        let temporary = TempDir::new();
        write_record(
            temporary.path(),
            &record("desk", Some(CID_A), Some(""), 3, 9),
        );
        let before = fs::read(stream_record_path(temporary.path(), "desk")).unwrap();
        let bound = bind_named_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "desk",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();
        assert_eq!(bound.stream, "desk");
        assert_eq!(
            fs::read(stream_record_path(temporary.path(), "desk")).unwrap(),
            before
        );
    }

    #[test]
    fn bind_named_stream_refuses_foreign_without_writing() {
        let temporary = TempDir::new();
        write_record(
            temporary.path(),
            &record("desk", Some(CID_B), Some(""), 3, 9),
        );
        let before = fs::read(stream_record_path(temporary.path(), "desk")).unwrap();
        let error = bind_named_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "desk",
            CID_A,
            "",
            &hints(),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            SegmentError::StreamBindingConflict { name } if name == "desk"
        ));
        assert_eq!(
            fs::read(stream_record_path(temporary.path(), "desk")).unwrap(),
            before
        );
        assert!(!stream_record_path(temporary.path(), "desk_2").exists());
    }

    #[test]
    fn bind_named_stream_refuses_foreign_legacy_did_key_without_writing() {
        let temporary = TempDir::new();
        let path = stream_record_path(temporary.path(), "desk");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            serde_json::to_vec(&json!({
                "name": "desk",
                "kind": "observer",
                "host": null,
                "platform": null,
                "created_at": 9,
                "last_day": null,
                "last_segment": null,
                "seq": 3,
                "did": CID_B,
                "source": "",
            }))
            .unwrap(),
        )
        .unwrap();
        let before = fs::read(&path).unwrap();
        let error = bind_named_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "desk",
            CID_A,
            "",
            &hints(),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            SegmentError::StreamBindingConflict { name } if name == "desk"
        ));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(!stream_record_path(temporary.path(), "desk_2").exists());
    }

    #[test]
    fn bind_named_stream_returns_existing_binding_at_another_name() {
        let temporary = TempDir::new();
        write_record(
            temporary.path(),
            &record("device", Some(CID_A), Some(""), 1, 5),
        );
        let bound = bind_named_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "desk",
            CID_A,
            "",
            &hints(),
        )
        .unwrap();
        assert_eq!(bound.stream, "device");
        assert!(!stream_record_path(temporary.path(), "desk").exists());
    }

    #[test]
    fn bind_named_stream_refuses_an_unsafe_name() {
        let temporary = TempDir::new();
        let error = bind_named_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            "Uppercase",
            CID_A,
            "",
            &hints(),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            SegmentError::StreamInput("stream must be a plain path component")
        ));
        assert!(!temporary.path().join("streams").exists());
    }

    #[test]
    fn has_unattributed_stream_record_detects_incomplete_bindings() {
        let temporary = TempDir::new();
        assert!(!has_unattributed_stream_record(temporary.path()).unwrap());
        write_record(
            temporary.path(),
            &record("device", Some(CID_A), Some(""), 1, 1),
        );
        assert!(!has_unattributed_stream_record(temporary.path()).unwrap());
        write_record(temporary.path(), &record("desk", None, None, 2, 2));
        assert!(has_unattributed_stream_record(temporary.path()).unwrap());
    }

    fn paired_label(input: &str) -> PairedStreamBase<'_> {
        PairedStreamBase {
            origin: StreamAllocationBase::ClientLabel,
            input,
        }
    }

    fn bind_paired(
        root: &Path,
        base: &PairedStreamBase<'_>,
        cid: &str,
        source: &str,
    ) -> BoundStream {
        bind_paired_stream(root, "20260804", "120000_60", base, cid, source, &hints()).unwrap()
    }

    fn load_record(root: &Path, name: &str) -> StreamRecord {
        serde_json::from_slice(&fs::read(stream_record_path(root, name)).unwrap()).unwrap()
    }

    fn json_stems(root: &Path) -> BTreeSet<String> {
        let directory = root.join("streams");
        fs::read_dir(&directory)
            .map(|entries| {
                entries
                    .map(Result::unwrap)
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.extension()
                            .is_some_and(|extension| extension == "json")
                    })
                    .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn cid_suffix(cid: &str, width: usize) -> String {
        let digest = sha256_hex(cid);
        digest[..width].to_owned()
    }

    fn source_suffix(source: &str, width: usize) -> String {
        let digest = sha256_hex(source);
        digest[..width].to_owned()
    }

    #[test]
    fn bind_paired_stream_mints_a_bare_name_with_provenance() {
        let temporary = TempDir::new();
        let base = paired_label("Desk.01");
        let empty = bind_paired(temporary.path(), &base, CID_A, "");
        assert_eq!(empty.stream, "desk_01");
        let empty_record = load_record(temporary.path(), "desk_01");
        assert_eq!(
            empty_record.allocation,
            Some(StreamAllocation {
                base: StreamAllocationBase::ClientLabel,
                base_input: "Desk.01".to_owned(),
                source: String::new(),
                collision: None,
            })
        );
        assert_eq!(empty_record.seq, 0);
        assert_eq!(
            lookup_stream_state(temporary.path(), CID_A, "")
                .unwrap()
                .unwrap(),
            StreamBindingState {
                name: "desk_01".to_owned(),
                seq: 0,
            }
        );

        let tmux = bind_paired(temporary.path(), &base, CID_A, "tmux");
        assert_eq!(tmux.stream, "desk_01_tmux");
        assert_eq!(
            load_record(temporary.path(), "desk_01_tmux").allocation,
            Some(StreamAllocation {
                base: StreamAllocationBase::ClientLabel,
                base_input: "Desk.01".to_owned(),
                source: "tmux".to_owned(),
                collision: None,
            })
        );
    }

    #[test]
    fn bind_paired_stream_uses_a_cid_suffix_when_bases_collide() {
        let temporary = TempDir::new();
        let base = paired_label("Desk.01");
        let first = bind_paired(temporary.path(), &base, CID_A, "");
        assert_eq!(first.stream, "desk_01");
        let first_path = stream_record_path(temporary.path(), "desk_01");
        let first_bytes = fs::read(&first_path).unwrap();

        let second = bind_paired(temporary.path(), &base, CID_B, "");
        let suffix = cid_suffix(CID_B, 8);
        assert_eq!(second.stream, format!("desk_01_{suffix}"));
        assert_eq!(
            load_record(temporary.path(), &second.stream)
                .allocation
                .unwrap()
                .collision,
            Some(StreamAllocationCollision {
                scheme: StreamCollisionScheme::Cid,
                suffix,
            })
        );
        assert_eq!(fs::read(&first_path).unwrap(), first_bytes);
        assert_eq!(
            lookup_stream(temporary.path(), CID_A, "")
                .unwrap()
                .as_deref(),
            Some("desk_01")
        );
        assert_eq!(
            lookup_stream(temporary.path(), CID_B, "")
                .unwrap()
                .as_deref(),
            Some(second.stream.as_str())
        );
    }

    #[test]
    fn bind_paired_stream_uses_a_source_suffix_when_same_cid_sources_collide() {
        let temporary = TempDir::new();
        let base = paired_label("iPhone");
        let first = bind_paired(temporary.path(), &base, CID_A, "watch");
        assert_eq!(first.stream, "iphone_watch");
        let second = bind_paired(temporary.path(), &base, CID_A, "watch_");
        let suffix = source_suffix("watch_", 8);
        assert_eq!(second.stream, format!("iphone_watch_{suffix}"));
        assert_eq!(
            load_record(temporary.path(), &second.stream)
                .allocation
                .unwrap()
                .collision,
            Some(StreamAllocationCollision {
                scheme: StreamCollisionScheme::Source,
                suffix,
            })
        );
        assert_ne!(first.stream, second.stream);
        assert_eq!(
            lookup_stream(temporary.path(), CID_A, "watch")
                .unwrap()
                .as_deref(),
            Some("iphone_watch")
        );
        assert_eq!(
            lookup_stream(temporary.path(), CID_A, "watch_")
                .unwrap()
                .as_deref(),
            Some(second.stream.as_str())
        );
    }

    #[test]
    fn bind_paired_stream_leaves_a_legacy_occupant_untouched() {
        let temporary = TempDir::new();
        write_record(temporary.path(), &record("desk_01", None, None, 4, 11));
        let path = stream_record_path(temporary.path(), "desk_01");
        let before = fs::read(&path).unwrap();
        let bound = bind_paired(temporary.path(), &paired_label("Desk.01"), CID_A, "");
        let suffix = cid_suffix(CID_A, 8);
        assert_eq!(bound.stream, format!("desk_01_{suffix}"));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(
            lookup_stream(temporary.path(), CID_A, "").unwrap().unwrap(),
            bound.stream
        );
    }

    #[test]
    fn bind_paired_stream_case_folds_occupancy_against_legacy_uppercase_names() {
        let temporary = TempDir::new();
        write_record(
            temporary.path(),
            &record("DEVICE_TMUX", None, Some("tmux"), 1, 1),
        );
        let path = stream_record_path(temporary.path(), "DEVICE_TMUX");
        let before = fs::read(&path).unwrap();
        let bound = bind_paired(
            temporary.path(),
            &PairedStreamBase {
                origin: StreamAllocationBase::Device,
                input: "device",
            },
            CID_A,
            "tmux",
        );
        assert_ne!(bound.stream, "device_tmux");
        assert_ne!(bound.stream, "DEVICE_TMUX");
        let suffix = cid_suffix(CID_A, 8);
        assert_eq!(bound.stream, format!("device_tmux_{suffix}"));
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn bind_paired_stream_widens_the_cid_suffix_when_shorter_candidates_are_taken() {
        let temporary = TempDir::new();
        write_record(
            temporary.path(),
            &record("device", Some(CID_B), Some(""), 1, 1),
        );
        write_record(
            temporary.path(),
            &record(
                &format!("device_{}", cid_suffix(CID_A, 8)),
                Some(CID_C),
                Some(""),
                1,
                1,
            ),
        );
        let twelve = bind_paired(
            temporary.path(),
            &PairedStreamBase {
                origin: StreamAllocationBase::Device,
                input: "device",
            },
            CID_A,
            "",
        );
        assert_eq!(twelve.stream, format!("device_{}", cid_suffix(CID_A, 12)));
        assert_eq!(
            load_record(temporary.path(), &twelve.stream)
                .allocation
                .unwrap()
                .collision
                .unwrap()
                .suffix,
            cid_suffix(CID_A, 12)
        );

        write_record(
            temporary.path(),
            &record(
                &format!("device_{}", cid_suffix(CID_D, 8)),
                Some(CID_B),
                Some("other"),
                1,
                1,
            ),
        );
        write_record(
            temporary.path(),
            &record(
                &format!("device_{}", cid_suffix(CID_D, 12)),
                Some(CID_C),
                Some("other"),
                1,
                1,
            ),
        );
        let sixteen = bind_paired(
            temporary.path(),
            &PairedStreamBase {
                origin: StreamAllocationBase::Device,
                input: "device",
            },
            CID_D,
            "",
        );
        assert_eq!(sixteen.stream, format!("device_{}", cid_suffix(CID_D, 16)));
    }

    #[test]
    fn bind_paired_stream_exhausts_without_creating_a_file() {
        let temporary = TempDir::new();
        let base = PairedStreamBase {
            origin: StreamAllocationBase::Device,
            input: "device",
        };
        write_record(
            temporary.path(),
            &record("device", Some(CID_B), Some(""), 1, 1),
        );
        for width in [8, 12, 16] {
            write_record(
                temporary.path(),
                &record(
                    &format!("device_{}", cid_suffix(CID_A, width)),
                    Some(CID_C),
                    Some(""),
                    1,
                    1,
                ),
            );
        }
        let before = json_stems(temporary.path());
        let error = bind_paired_stream(
            temporary.path(),
            "20260804",
            "120000_60",
            &base,
            CID_A,
            "",
            &hints(),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            SegmentError::StreamAllocationExhausted { base } if base == "device"
        ));
        assert_eq!(json_stems(temporary.path()), before);
    }

    #[test]
    fn bind_paired_stream_converges_concurrent_same_tuple_binds() {
        let temporary = TempDir::new();
        let root = temporary.path().to_path_buf();
        let start = std::sync::Arc::new(std::sync::Barrier::new(2));
        let mut workers = Vec::new();
        for _ in 0..2 {
            let root = root.clone();
            let start = start.clone();
            workers.push(thread::spawn(move || {
                let base = paired_label("Desk.01");
                start.wait();
                bind_paired(&root, &base, CID_A, "")
            }));
        }
        let names: BTreeSet<String> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap().stream)
            .collect();
        assert_eq!(names, BTreeSet::from(["desk_01".to_owned()]));
        assert_eq!(json_stems(temporary.path()), names);
        assert_eq!(
            load_record(temporary.path(), "desk_01")
                .allocation
                .unwrap()
                .collision,
            None
        );
    }

    #[test]
    fn bind_paired_stream_keeps_concurrent_different_cids_distinct() {
        let temporary = TempDir::new();
        let root = temporary.path().to_path_buf();
        let start = std::sync::Arc::new(std::sync::Barrier::new(2));
        let mut workers = Vec::new();
        for cid in [CID_A, CID_B] {
            let root = root.clone();
            let start = start.clone();
            workers.push(thread::spawn(move || {
                let base = paired_label("Desk.01");
                start.wait();
                (cid, bind_paired(&root, &base, cid, ""))
            }));
        }
        let mut by_cid = BTreeMap::new();
        for worker in workers {
            let (cid, bound) = worker.join().unwrap();
            by_cid.insert(cid, bound.stream);
        }
        assert_ne!(by_cid[CID_A], by_cid[CID_B]);
        for (cid, name) in &by_cid {
            let record = load_record(temporary.path(), name);
            assert_eq!(record.cid.as_deref(), Some(*cid));
            assert_eq!(record.source.as_deref(), Some(""));
            assert_eq!(
                lookup_stream(temporary.path(), cid, "").unwrap().as_deref(),
                Some(name.as_str())
            );
        }
        assert_eq!(
            json_stems(temporary.path()),
            by_cid.values().cloned().collect()
        );
    }

    #[test]
    fn stream_record_deserializes_without_allocation() {
        let record: StreamRecord = serde_json::from_value(json!({
            "name": "desk",
            "kind": "observer",
            "host": null,
            "platform": null,
            "created_at": 9,
            "last_day": null,
            "last_segment": null,
            "seq": 1,
            "cid": CID_A,
            "source": "",
        }))
        .unwrap();
        assert_eq!(record.allocation, None);
        let with_allocation = StreamRecord {
            allocation: Some(StreamAllocation {
                base: StreamAllocationBase::ClientLabel,
                base_input: "Desk.01".to_owned(),
                source: String::new(),
                collision: None,
            }),
            ..record
        };
        let round_trip: StreamRecord =
            serde_json::from_slice(&serde_json::to_vec(&with_allocation).unwrap()).unwrap();
        assert_eq!(round_trip, with_allocation);
    }

    fn advance_import(
        journal: &Path,
        segment: &str,
    ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
        advance_unbound_stream(
            journal,
            "import.apple",
            "20260804",
            segment,
            StreamHints::default(),
        )
    }

    #[test]
    fn unbound_advance_of_an_already_marked_earlier_segment_writes_nothing() {
        let temporary = TempDir::new();
        let first = advance_import(temporary.path(), "120000_60").unwrap();
        let second = advance_import(temporary.path(), "120100_60").unwrap();
        assert_eq!((first.seq, second.seq), (1, 2));
        let first_marker = temporary
            .path()
            .join("chronicle/20260804/import.apple/120000_60/stream.json");
        let marker_bytes = fs::read(&first_marker).unwrap();
        let record_path = stream_record_path(temporary.path(), "import.apple");
        let record_bytes = fs::read(&record_path).unwrap();

        assert_eq!(
            advance_import(temporary.path(), "120000_60").unwrap(),
            first
        );
        assert_eq!(fs::read(&first_marker).unwrap(), marker_bytes);
        assert_eq!(fs::read(&record_path).unwrap(), record_bytes);
    }

    #[test]
    fn unbound_advance_refuses_a_conflicting_marker_and_writes_nothing() {
        let temporary = TempDir::new();
        advance_import(temporary.path(), "120000_60").unwrap();
        advance_import(temporary.path(), "120100_60").unwrap();
        let first_marker = temporary
            .path()
            .join("chronicle/20260804/import.apple/120000_60/stream.json");
        let record_path = stream_record_path(temporary.path(), "import.apple");
        let record_bytes = fs::read(&record_path).unwrap();

        let mut other_stream: StreamMarker =
            serde_json::from_slice(&fs::read(&first_marker).unwrap()).unwrap();
        other_stream.stream = "other.stream".to_owned();
        let mut same_seq_as_head: StreamMarker =
            serde_json::from_slice(&fs::read(&first_marker).unwrap()).unwrap();
        same_seq_as_head.seq = 2;
        for marker in [other_stream, same_seq_as_head] {
            write_json(&first_marker, &marker, JsonWriteOptions::default()).unwrap();
            let written = fs::read(&first_marker).unwrap();
            assert!(matches!(
                advance_import(temporary.path(), "120000_60"),
                Err(UnboundStreamAdvanceError::Advance(
                    SegmentError::StreamInput(_)
                ))
            ));
            assert_eq!(fs::read(&first_marker).unwrap(), written);
            assert_eq!(fs::read(&record_path).unwrap(), record_bytes);
        }
    }

    fn dir_listing(dir: &Path) -> Vec<String> {
        if !dir.exists() {
            return vec![];
        }
        let mut entries: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        entries.sort();
        entries
    }

    #[test]
    fn unbound_stream_deleted_head_cases() {
        for stream in ["import.ics", "import.strava"] {
            // Row 1: last_marker present, tombstone S3, advance S4 -> Ok, seq 4, prev S3, S3 listing unchanged
            {
                let temporary = TempDir::new();
                let root = temporary.path();
                for key in ["120000_60", "120100_60", "120200_60"] {
                    advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
                }
                let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
                fs::write(s3_dir.join("tombstone.json"), b"{}").unwrap();
                let s3_listing = dir_listing(&s3_dir);

                let adv =
                    advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).unwrap();
                assert_eq!(adv.seq, 4);
                assert_eq!(adv.prev_day.as_deref(), Some("20260804"));
                assert_eq!(adv.prev_segment.as_deref(), Some("120200_60"));
                assert_eq!(dir_listing(&s3_dir), s3_listing);
                let s4_marker = read_stream_marker(
                    &root.join(format!("chronicle/20260804/{stream}/120300_60/stream.json")),
                )
                .unwrap()
                .unwrap();
                assert_eq!(s4_marker.seq, 4);
                assert_eq!(load_record(root, stream).seq, 4);
            }

            // Row 2: Same after removing last_marker from record
            {
                let temporary = TempDir::new();
                let root = temporary.path();
                for key in ["120000_60", "120100_60", "120200_60"] {
                    advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
                }
                let mut rec = load_record(root, stream);
                rec.last_marker = None;
                write_record(root, &rec);
                let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
                fs::write(s3_dir.join("tombstone.json"), b"{}").unwrap();
                let s3_listing = dir_listing(&s3_dir);

                let adv =
                    advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).unwrap();
                assert_eq!(adv.seq, 4);
                assert_eq!(adv.prev_day.as_deref(), Some("20260804"));
                assert_eq!(adv.prev_segment.as_deref(), Some("120200_60"));
                assert_eq!(dir_listing(&s3_dir), s3_listing);
            }

            // Row 3: Tombstone S2 and S3, last_marker present, S4 -> Ok, seq 4, prev S3, neither gains stream.json
            {
                let temporary = TempDir::new();
                let root = temporary.path();
                for key in ["120000_60", "120100_60", "120200_60"] {
                    advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
                }
                let s2_dir = root.join(format!("chronicle/20260804/{stream}/120100_60"));
                let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
                fs::remove_file(s2_dir.join("stream.json")).unwrap();
                fs::write(s2_dir.join("tombstone.json"), b"{}").unwrap();
                fs::remove_file(s3_dir.join("stream.json")).unwrap();
                fs::write(s3_dir.join("tombstone.json"), b"{}").unwrap();

                let adv =
                    advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).unwrap();
                assert_eq!(adv.seq, 4);
                assert_eq!(adv.prev_day.as_deref(), Some("20260804"));
                assert_eq!(adv.prev_segment.as_deref(), Some("120200_60"));
                assert!(!s2_dir.join("stream.json").exists());
                assert!(!s3_dir.join("stream.json").exists());
            }

            // Row 4: Explicit old-record row: last_marker removed, S2 and S3 tombstoned, S4 bound at seq 4 with prev S3
            {
                let temporary = TempDir::new();
                let root = temporary.path();
                for key in ["120000_60", "120100_60", "120200_60"] {
                    advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
                }
                let mut rec = load_record(root, stream);
                rec.last_marker = None;
                write_record(root, &rec);
                let s2_dir = root.join(format!("chronicle/20260804/{stream}/120100_60"));
                let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
                fs::remove_file(s2_dir.join("stream.json")).unwrap();
                fs::write(s2_dir.join("tombstone.json"), b"{}").unwrap();
                fs::remove_file(s3_dir.join("stream.json")).unwrap();
                fs::write(s3_dir.join("tombstone.json"), b"{}").unwrap();

                let adv =
                    advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).unwrap();
                assert_eq!(adv.seq, 4);
                assert_eq!(adv.prev_day.as_deref(), Some("20260804"));
                assert_eq!(adv.prev_segment.as_deref(), Some("120200_60"));
                assert!(!s2_dir.join("stream.json").exists());
                assert!(!s3_dir.join("stream.json").exists());
            }
        }
    }

    #[test]
    fn unbound_stream_mid_removal_head() {
        for stream in ["import.ics", "import.strava"] {
            let temporary = TempDir::new();
            let root = temporary.path();
            for key in ["120000_60", "120100_60", "120200_60"] {
                advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
            }
            let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
            let removing_s3 = root.join(format!("chronicle/20260804/{stream}/.removing_120200_60"));
            fs::rename(&s3_dir, &removing_s3).unwrap();
            let removing_listing = dir_listing(&removing_s3);

            let adv =
                advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).unwrap();
            assert_eq!(adv.seq, 4);
            assert_eq!(adv.prev_day.as_deref(), Some("20260804"));
            assert_eq!(adv.prev_segment.as_deref(), Some("120200_60"));
            assert!(!s3_dir.exists());
            assert_eq!(dir_listing(&removing_s3), removing_listing);
        }
    }

    #[test]
    fn unbound_stream_replay_and_recovery() {
        for stream in ["import.ics", "import.strava"] {
            // New record: advance S1 S2 S3, delete only S3 stream.json, tombstone S2, advance S4
            {
                let temporary = TempDir::new();
                let root = temporary.path();
                for key in ["120000_60", "120100_60", "120200_60"] {
                    advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
                }
                let s2_dir = root.join(format!("chronicle/20260804/{stream}/120100_60"));
                let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
                fs::remove_file(s3_dir.join("stream.json")).unwrap();
                fs::remove_file(s2_dir.join("stream.json")).unwrap();
                fs::write(s2_dir.join("tombstone.json"), b"{}").unwrap();

                let adv =
                    advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).unwrap();
                assert_eq!(adv.seq, 4);
                assert_eq!(adv.prev_segment.as_deref(), Some("120200_60"));
                let s3_marker = read_stream_marker(&s3_dir.join("stream.json"))
                    .unwrap()
                    .unwrap();
                assert_eq!(s3_marker.seq, 3);
                assert_eq!(s3_marker.prev_segment.as_deref(), Some("120100_60"));
            }

            // Legacy record without last_marker: fails with predecessor missing
            {
                let temporary = TempDir::new();
                let root = temporary.path();
                for key in ["120000_60", "120100_60", "120200_60"] {
                    advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
                }
                let mut rec = load_record(root, stream);
                rec.last_marker = None;
                write_record(root, &rec);
                let rec_bytes = fs::read(stream_record_path(root, stream)).unwrap();

                let s2_dir = root.join(format!("chronicle/20260804/{stream}/120100_60"));
                let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
                fs::remove_file(s3_dir.join("stream.json")).unwrap();
                fs::remove_file(s2_dir.join("stream.json")).unwrap();
                fs::write(s2_dir.join("tombstone.json"), b"{}").unwrap();
                let s4_dir = root.join(format!("chronicle/20260804/{stream}/120300_60"));

                assert!(
                    advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).is_err()
                );
                assert_eq!(
                    fs::read(stream_record_path(root, stream)).unwrap(),
                    rec_bytes
                );
                assert!(!s3_dir.join("stream.json").exists());
                assert!(!s4_dir.join("stream.json").exists());
            }

            // Control: legacy record with S2 live -> scan succeeds
            {
                let temporary = TempDir::new();
                let root = temporary.path();
                for key in ["120000_60", "120100_60", "120200_60"] {
                    advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
                }
                let mut rec = load_record(root, stream);
                rec.last_marker = None;
                write_record(root, &rec);
                let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
                fs::remove_file(s3_dir.join("stream.json")).unwrap();

                let adv =
                    advance_unbound_stream(root, stream, "20260804", "120300_60", hints()).unwrap();
                assert_eq!(adv.seq, 4);
                let s3_marker = read_stream_marker(&s3_dir.join("stream.json"))
                    .unwrap()
                    .unwrap();
                assert_eq!(s3_marker.seq, 3);
                assert_eq!(s3_marker.prev_segment.as_deref(), Some("120100_60"));
            }
        }
    }

    #[test]
    fn unbound_stream_deleted_target() {
        for stream in ["import.ics", "import.strava"] {
            let temporary = TempDir::new();
            let root = temporary.path();
            for key in ["120000_60", "120100_60", "120200_60"] {
                advance_unbound_stream(root, stream, "20260804", key, hints()).unwrap();
            }
            let s4_dir = root.join(format!("chronicle/20260804/{stream}/120300_60"));
            fs::create_dir_all(&s4_dir).unwrap();
            fs::write(s4_dir.join("tombstone.json"), b"{}").unwrap();
            let s4_listing = dir_listing(&s4_dir);
            let rec_bytes = fs::read(stream_record_path(root, stream)).unwrap();

            assert!(matches!(
                advance_unbound_stream(root, stream, "20260804", "120300_60", hints()),
                Err(UnboundStreamAdvanceError::Advance(
                    SegmentError::Tombstoned { .. }
                ))
            ));
            assert_eq!(
                fs::read(stream_record_path(root, stream)).unwrap(),
                rec_bytes
            );
            assert_eq!(dir_listing(&s4_dir), s4_listing);

            // Head S3 tombstoned, advance S3 again -> Tombstoned, record unchanged, no stream.json in S3
            let s3_dir = root.join(format!("chronicle/20260804/{stream}/120200_60"));
            fs::remove_file(s3_dir.join("stream.json")).unwrap();
            fs::write(s3_dir.join("tombstone.json"), b"{}").unwrap();
            assert!(matches!(
                advance_unbound_stream(root, stream, "20260804", "120200_60", hints()),
                Err(UnboundStreamAdvanceError::Advance(
                    SegmentError::Tombstoned { .. }
                ))
            ));
            assert_eq!(
                fs::read(stream_record_path(root, stream)).unwrap(),
                rec_bytes
            );
            assert!(!s3_dir.join("stream.json").exists());
        }
    }

    #[test]
    fn bound_stream_tail_tombstone_cases() {
        let temporary = TempDir::new();
        let root = temporary.path();
        let advance = |key: &str| {
            let bound = bind_stream(root, "20260804", key, "phone", CID_A, "", &hints()).unwrap();
            advance_bound_stream(
                &bound.stream,
                "20260804",
                key,
                &bound.segment,
                hints(),
                CID_A,
                "",
            )
        };

        // 1. Tombstone tail T -> next segment succeeds with seq + 1, prev T, T listing unchanged
        let _ = advance("120000_60").unwrap();
        let t_dir = root.join("chronicle/20260804/phone/120000_60");
        fs::write(t_dir.join("tombstone.json"), b"{}").unwrap();
        let t_listing = dir_listing(&t_dir);

        let adv2 = advance("120100_60").unwrap();
        assert_eq!(adv2.seq, 2);
        assert_eq!(adv2.prev_segment.as_deref(), Some("120000_60"));
        assert_eq!(dir_listing(&t_dir), t_listing);

        // 2. Mid-removal (.removing_T, T absent) -> next advance succeeds, T/ does not exist afterwards
        let t2_dir = root.join("chronicle/20260804/phone/120100_60");
        let removing_t2 = root.join("chronicle/20260804/phone/.removing_120100_60");
        fs::rename(&t2_dir, &removing_t2).unwrap();
        let adv3 = advance("120200_60").unwrap();
        assert_eq!(adv3.seq, 3);
        assert_eq!(adv3.prev_segment.as_deref(), Some("120100_60"));
        assert!(!t2_dir.exists());

        // 3. Record with last_marker removed and T tombstoned -> next advance succeeds with prev T and T gains no stream.json
        let mut rec = load_record(root, "phone");
        rec.last_marker = None;
        write_record(root, &rec);
        let t3_dir = root.join("chronicle/20260804/phone/120200_60");
        fs::remove_file(t3_dir.join("stream.json")).unwrap();
        fs::write(t3_dir.join("tombstone.json"), b"{}").unwrap();

        let adv4 = advance("120300_60").unwrap();
        assert_eq!(adv4.seq, 4);
        assert_eq!(adv4.prev_segment.as_deref(), Some("120200_60"));
        assert!(!t3_dir.join("stream.json").exists());

        // 4. Recreated tail: T is mid-removal and T/ exists again beside .removing_T. advance_bound_stream of T returns Tombstoned
        let removing_t4 = root.join("chronicle/20260804/phone/.removing_120300_60");
        fs::create_dir_all(&removing_t4).unwrap();
        let rec_bytes = fs::read(stream_record_path(root, "phone")).unwrap();

        let bound =
            bind_stream(root, "20260804", "120300_60", "phone", CID_A, "", &hints()).unwrap();
        assert!(matches!(
            advance_bound_stream(
                &bound.stream,
                "20260804",
                "120300_60",
                &bound.segment,
                hints(),
                CID_A,
                "",
            ),
            Err(SegmentError::Tombstoned { .. })
        ));
        assert_eq!(
            fs::read(stream_record_path(root, "phone")).unwrap(),
            rec_bytes
        );

        // Same expectation for retry_bound_stream
        assert!(matches!(
            retry_bound_stream(
                &bound.stream,
                "20260804",
                "120300_60",
                &bound.segment,
                hints(),
                CID_A,
                "",
            ),
            Err(SegmentError::Tombstoned { .. })
        ));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn agent_memory_binding_refuses_unattributed_foreign_and_wrong_kind_rows() {
        let source = "f".repeat(64);
        let cid = format!("sha256:{source}");
        let stream = format!("agent-memory-{source}");
        for existing in [
            record(&stream, None, None, 0, 1),
            record(&stream, Some(&cid), Some(&source), 0, 1),
        ] {
            let temporary = TempDir::new();
            solstone_core_journal_io::create_segment_strict(
                temporary.path(),
                "20260804",
                &stream,
                "120000_1",
            )
            .unwrap();
            fs::create_dir_all(temporary.path().join("streams")).unwrap();
            write_json(
                stream_record_path(temporary.path(), &stream),
                &existing,
                JsonWriteOptions::default(),
            )
            .unwrap();
            assert!(
                bind_agent_memory_stream(
                    temporary.path(),
                    "20260804",
                    "120000_1",
                    &stream,
                    &cid,
                    &source,
                )
                .is_err()
            );
        }

        let temporary = TempDir::new();
        solstone_core_journal_io::create_segment_strict(
            temporary.path(),
            "20260804",
            &stream,
            "120000_1",
        )
        .unwrap();
        fs::create_dir_all(temporary.path().join("streams")).unwrap();
        write_json(
            stream_record_path(temporary.path(), "other"),
            &record("other", Some(&cid), Some(&source), 0, 1),
            JsonWriteOptions::default(),
        )
        .unwrap();
        assert!(
            bind_agent_memory_stream(
                temporary.path(),
                "20260804",
                "120000_1",
                &stream,
                &cid,
                &source,
            )
            .is_err()
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn agent_memory_binding_creates_and_reuses_only_its_kind() {
        let temporary = TempDir::new();
        let source = "f".repeat(64);
        let cid = format!("sha256:{source}");
        let stream = format!("agent-memory-{source}");
        solstone_core_journal_io::create_segment_strict(
            temporary.path(),
            "20260804",
            &stream,
            "120000_1",
        )
        .unwrap();

        let first = bind_agent_memory_stream(
            temporary.path(),
            "20260804",
            "120000_1",
            &stream,
            &cid,
            &source,
        )
        .unwrap();
        let record_path = stream_record_path(temporary.path(), &stream);
        let before = fs::read(&record_path).unwrap();
        let stored: StreamRecord = serde_json::from_slice(&before).unwrap();
        assert_eq!(stored.kind, Kind::AgentMemory.compat_label());

        let second = bind_agent_memory_stream(
            temporary.path(),
            "20260804",
            "120000_1",
            &stream,
            &cid,
            &source,
        )
        .unwrap();
        assert_eq!(first.stream, second.stream);
        assert_eq!(first.segment, second.segment);
        assert_eq!(fs::read(record_path).unwrap(), before);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn agent_memory_advance_skips_deleted_tail_and_recovers_live_missing_marker() {
        let temporary = TempDir::new();
        let source = "f".repeat(64);
        let cid = format!("sha256:{source}");
        let stream = format!("agent-memory-{source}");
        for segment in ["120000_1", "120100_1", "120200_1"] {
            solstone_core_journal_io::create_segment_strict(
                temporary.path(),
                "20260804",
                &stream,
                segment,
            )
            .unwrap();
        }
        let first = bind_agent_memory_stream(
            temporary.path(),
            "20260804",
            "120000_1",
            &stream,
            &cid,
            &source,
        )
        .unwrap();
        let first_live_lock = hold_lock(first.segment.path(), LockOptions::default()).unwrap();
        let first_advance = advance_agent_memory_stream(
            &stream,
            "20260804",
            "120000_1",
            &first.segment,
            &cid,
            &source,
            &first_live_lock,
        )
        .unwrap();
        assert_eq!(first_advance.seq, 1);
        drop(first_live_lock);

        let first_marker = first.segment.path().join("stream.json");
        fs::remove_file(&first_marker).unwrap();
        fs::write(first.segment.path().join("tombstone.json"), b"{}").unwrap();
        fs::remove_dir_all(first.segment.path()).unwrap();

        let second_dir =
            SegmentDir::resolve(temporary.path(), "20260804", "120100_1", &stream).unwrap();
        let second_live_lock = hold_lock(second_dir.path(), LockOptions::default()).unwrap();
        let second = advance_agent_memory_stream(
            &stream,
            "20260804",
            "120100_1",
            &second_dir,
            &cid,
            &source,
            &second_live_lock,
        )
        .unwrap();
        assert_eq!(second.seq, 2);
        drop(second_live_lock);
        assert!(!first.segment.path().exists());
        assert!(!first_marker.exists());

        let second_marker = second_dir.path().join("stream.json");
        fs::remove_file(&second_marker).unwrap();
        let third_dir =
            SegmentDir::resolve(temporary.path(), "20260804", "120200_1", &stream).unwrap();
        let third_live_lock = hold_lock(third_dir.path(), LockOptions::default()).unwrap();
        let third = advance_agent_memory_stream(
            &stream,
            "20260804",
            "120200_1",
            &third_dir,
            &cid,
            &source,
            &third_live_lock,
        )
        .unwrap();
        assert_eq!(third.seq, 3);
        assert!(second_marker.is_file());
    }

    fn cache_contains_normalized(path: &Path) -> bool {
        let normalized = normalized_record_path(path);
        let cache = stream_record_cache()
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        cache.contains_key(&normalized) || cache.contains_key(path)
    }

    fn age_file_seconds(path: &Path, seconds_ago: u64) {
        let older = SystemTime::now() - Duration::from_secs(seconds_ago);
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .expect("open stream record for mtime aging")
            .set_modified(older)
            .expect("set_modified on stream record");
    }

    static CACHE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn stream_record_cache_hits_aged_bypasses_fresh_evicts_on_writes_and_respects_restore() {
        let _guard = CACHE_TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let temporary = TempDir::new();
        let journal = temporary.path();

        // (a) Aged (> 3 s) record hits cache on 2nd lookup/list with 0 disk parses.
        let bound = bind_named_stream(
            journal,
            "20261220",
            "090000_60",
            "phone_audio",
            CID_A,
            "audio",
            &StreamHints::default(),
        )
        .unwrap();
        assert_eq!(bound.stream, "phone_audio");
        let record_path = stream_record_path(journal, "phone_audio");
        age_file_seconds(&record_path, 10);

        reset_registry_cache_test_counters();
        let first = list_stream_bindings(journal).unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!(registry_cache_test_counters(), (1, 1));
        assert!(cache_contains_normalized(&record_path));

        reset_registry_cache_test_counters();
        let second = list_stream_bindings(journal).unwrap();
        assert_eq!(second, first);
        assert_eq!(
            lookup_stream(journal, CID_A, "audio").unwrap().as_deref(),
            Some("phone_audio")
        );
        assert_eq!(registry_cache_test_counters(), (2, 0));

        // (b) Fresh (< 2 s) record bypasses cache insertion and observes immediate overwrites.
        let fresh_path = stream_record_path(journal, "fresh_stream");
        let fresh_rec = StreamRecord {
            name: "fresh_stream".to_owned(),
            kind: "observer".to_owned(),
            host: None,
            platform: None,
            created_at: 1,
            last_day: None,
            last_segment: None,
            seq: 1,
            last_marker: None,
            cid: Some(CID_A.to_owned()),
            source: Some("screen".to_owned()),
            allocation: None,
        };
        write_json(&fresh_path, &fresh_rec, JsonWriteOptions::default()).unwrap();
        let bindings = list_stream_bindings(journal).unwrap();
        assert!(
            bindings
                .iter()
                .any(|b| b.name == "fresh_stream" && b.seq == 1)
        );
        assert!(
            !cache_contains_normalized(&fresh_path),
            "fresh record within racy window must not be cached"
        );
        let mut updated_fresh = fresh_rec.clone();
        updated_fresh.seq = 2;
        write_json(&fresh_path, &updated_fresh, JsonWriteOptions::default()).unwrap();
        let bindings = list_stream_bindings(journal).unwrap();
        assert!(
            bindings
                .iter()
                .any(|b| b.name == "fresh_stream" && b.seq == 2)
        );

        // (c) Direct writer evictions: write_stream_record, record_unbound_source,
        // repair_stream_tail_from_markers, advance_agent_memory_stream, exclusive-create writers.
        age_file_seconds(&fresh_path, 10);
        let _ = list_stream_bindings(journal).unwrap();
        assert!(cache_contains_normalized(&fresh_path));
        updated_fresh.seq = 3;
        write_stream_record(&fresh_path, &updated_fresh).unwrap();
        assert!(!cache_contains_normalized(&fresh_path));
        assert_eq!(
            lookup_stream_state(journal, CID_A, "screen")
                .unwrap()
                .unwrap()
                .seq,
            3
        );

        // record_unbound_source evicts aged unattributed record.
        let unbound_path = stream_record_path(journal, "unbound_a");
        let unbound_rec = StreamRecord {
            name: "unbound_a".to_owned(),
            kind: "import".to_owned(),
            host: None,
            platform: None,
            created_at: 1,
            last_day: None,
            last_segment: None,
            seq: 1,
            last_marker: None,
            cid: None,
            source: None,
            allocation: None,
        };
        write_json(&unbound_path, &unbound_rec, JsonWriteOptions::default()).unwrap();
        age_file_seconds(&unbound_path, 10);
        let _ = list_stream_records(journal).unwrap();
        assert!(cache_contains_normalized(&unbound_path));
        record_unbound_source(journal, "unbound_a", "email").unwrap();
        assert!(!cache_contains_normalized(&unbound_path));
        assert_eq!(
            list_stream_records(journal).unwrap()["unbound_a"]
                .source
                .as_deref(),
            Some("email")
        );

        // repair_stream_tail_from_markers evicts aged cached record.
        age_file_seconds(&unbound_path, 10);
        let _ = list_stream_records(journal).unwrap();
        assert!(cache_contains_normalized(&unbound_path));
        assert_eq!(
            repair_stream_tail_from_markers(
                journal,
                "unbound_a",
                &MarkerTail {
                    last_day: "20261220",
                    last_segment: "093000_60",
                    max_seq: 2,
                },
                LockOptions::default(),
            ),
            RepairOutcome::Repaired
        );
        assert!(
            !cache_contains_normalized(&unbound_path),
            "marker repair must evict the record it rewrote"
        );
        assert_eq!(list_stream_records(journal).unwrap()["unbound_a"].seq, 2);

        // A cached record whose file is gone is not listed.
        age_file_seconds(&unbound_path, 10);
        let _ = list_stream_records(journal).unwrap();
        assert!(cache_contains_normalized(&unbound_path));
        fs::remove_file(&unbound_path).unwrap();
        assert!(cache_contains_normalized(&unbound_path));
        assert!(
            !list_stream_records(journal)
                .unwrap()
                .contains_key("unbound_a")
        );

        // advance_agent_memory_stream evicts aged cached agent-memory record.
        let mem_source = "b".repeat(64);
        let mem_cid = format!("sha256:{mem_source}");
        let mem_stream = format!("agent-memory-{mem_source}");
        let mem_bound = bind_agent_memory_stream(
            journal,
            "20261220",
            "100000_1",
            &mem_stream,
            &mem_cid,
            &mem_source,
        )
        .unwrap();
        fs::create_dir_all(mem_bound.segment.path()).unwrap();
        let mem_path = stream_record_path(journal, &mem_stream);
        age_file_seconds(&mem_path, 10);
        let _ = list_stream_records(journal).unwrap();
        assert!(cache_contains_normalized(&mem_path));
        let live_lock = hold_lock(mem_bound.segment.path(), LockOptions::default()).unwrap();
        let adv = advance_agent_memory_stream(
            &mem_stream,
            "20261220",
            "100000_1",
            &mem_bound.segment,
            &mem_cid,
            &mem_source,
            &live_lock,
        )
        .unwrap();
        drop(live_lock);
        assert_eq!(adv.seq, 1);
        assert!(!cache_contains_normalized(&mem_path));
        assert_eq!(list_stream_records(journal).unwrap()[&mem_stream].seq, 1);

        // Exclusive-create writers (`try_reserve_paired` & `bind_named_stream` adoption)
        // unconditionally evict cached paths even on AlreadyExists / adoption writes.
        let adopted_path = stream_record_path(journal, "unattributed_adopt");
        let adopted_rec = StreamRecord {
            name: "unattributed_adopt".to_owned(),
            kind: "observer".to_owned(),
            host: None,
            platform: None,
            created_at: 1,
            last_day: None,
            last_segment: None,
            seq: 1,
            last_marker: None,
            cid: None,
            source: None,
            allocation: None,
        };
        write_json(&adopted_path, &adopted_rec, JsonWriteOptions::default()).unwrap();
        age_file_seconds(&adopted_path, 10);
        let _ = list_stream_records(journal).unwrap();
        assert!(cache_contains_normalized(&adopted_path));
        let cid_adopt = "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
        let _ = bind_named_stream(
            journal,
            "20261220",
            "101500_60",
            "unattributed_adopt",
            cid_adopt,
            "notes",
            &StreamHints::default(),
        )
        .unwrap();
        assert!(!cache_contains_normalized(&adopted_path));
        assert_eq!(
            lookup_stream(journal, cid_adopt, "notes")
                .unwrap()
                .as_deref(),
            Some("unattributed_adopt")
        );

        age_file_seconds(&adopted_path, 10);
        let _ = list_stream_records(journal).unwrap();
        assert!(cache_contains_normalized(&adopted_path));
        let reserved = try_reserve_paired(
            journal,
            "unattributed_adopt",
            StreamBinding {
                cid: cid_adopt,
                source: "other",
            },
            &StreamHints::default(),
            StreamAllocation {
                base: StreamAllocationBase::ClientLabel,
                base_input: "adopt".to_owned(),
                source: "other".to_owned(),
                collision: None,
            },
            &BTreeMap::new(),
        )
        .unwrap();
        assert!(!reserved);
        assert!(
            !cache_contains_normalized(&adopted_path),
            "exclusive-create writer must evict even on AlreadyExists"
        );

        // (h) publish_whole_journal_restore invalidates cached entries (forces re-parse).
        age_file_seconds(&record_path, 10);
        age_file_seconds(&fresh_path, 10);
        age_file_seconds(&mem_path, 10);
        let _ = list_stream_bindings(journal).unwrap();
        reset_registry_cache_test_counters();
        let _ = list_stream_bindings(journal).unwrap();
        assert_eq!(registry_cache_test_counters(), (1, 0));

        solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore(
            journal,
            &solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Byo {
                repository: "test-repo".to_owned(),
                backend: "local".to_owned(),
            },
            &"a".repeat(64),
            "/journal",
        )
        .unwrap();
        reset_registry_cache_test_counters();
        let _ = list_stream_bindings(journal).unwrap();
        let (scans, parses) = registry_cache_test_counters();
        assert_eq!(scans, 1);
        assert!(
            parses >= 3,
            "restore generation bump must invalidate cached records"
        );
    }

    fn imported_record(name: &str) -> StreamRecord {
        StreamRecord {
            name: name.to_owned(),
            kind: "import".to_owned(),
            host: None,
            platform: None,
            created_at: 1,
            last_day: Some("20261220".to_owned()),
            last_segment: Some("090000_1".to_owned()),
            seq: 1,
            last_marker: None,
            cid: None,
            source: None,
            allocation: None,
        }
    }

    /// A long like history: one stream for each record, more than the 8,192
    /// the cache once held at most.
    #[test]
    fn a_registry_of_many_single_record_streams_is_read_from_disk_once() {
        let _guard = CACHE_TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let temporary = TempDir::new();
        let journal = temporary.path();
        fs::create_dir_all(journal.join("streams")).unwrap();
        let count = 8_200;
        for i in 0..count {
            let name = format!("import.bluesky.{i:064x}");
            let path = stream_record_path(journal, &name);
            fs::write(&path, serde_json::to_vec(&imported_record(&name)).unwrap()).unwrap();
            age_file_seconds(&path, 10);
        }
        reset_registry_cache_test_counters();
        assert_eq!(list_stream_records(journal).unwrap().len(), count);
        assert_eq!(registry_cache_test_counters(), (1, count));
        reset_registry_cache_test_counters();
        assert_eq!(list_stream_records(journal).unwrap().len(), count);
        assert_eq!(registry_cache_test_counters(), (1, 0));
    }

    #[test]
    fn a_registry_over_the_cap_keeps_what_fits_on_every_read() {
        let dir = Path::new("/journal/streams");
        let temporary = TempDir::new();
        let any_file = temporary.path().join("any.json");
        fs::write(&any_file, b"{}").unwrap();
        let stamp = file_stamp_no_follow(&any_file).unwrap();
        let entry = |dir: &Path, name: &str| {
            let kept = CachedStreamRecord {
                restore_gen: 0,
                stamp: stamp.clone(),
                record: imported_record(name),
            };
            (dir.join(format!("{name}.json")), kept)
        };
        let names = ["a", "b", "c", "d", "e"];
        let present: BTreeMap<_, _> = names
            .iter()
            .map(|name| ((*name).to_owned(), imported_record(name)))
            .collect();
        let mut cache = HashMap::from([
            entry(Path::new("/other/streams"), "a"),
            entry(dir, "deleted"),
        ]);
        let keep = |cache: &mut HashMap<_, _>, read: &[&str]| {
            let read: Vec<_> = read.iter().map(|name| entry(dir, name)).collect();
            keep_stream_records(cache, 3, dir, &present, read.into_iter());
        };
        let kept = |cache: &HashMap<PathBuf, CachedStreamRecord>| {
            let mut kept: Vec<_> = cache.keys().cloned().collect();
            kept.sort();
            kept
        };
        let first_three: Vec<_> = names[..3]
            .iter()
            .map(|name| dir.join(format!("{name}.json")))
            .collect();
        keep(&mut cache, &names);
        assert_eq!(kept(&cache), first_three);
        // The next read finds those three and reads the other two again.
        keep(&mut cache, &names[3..]);
        assert_eq!(kept(&cache), first_three);
    }

    #[test]
    fn stream_record_cache_rejects_empty_malformed_symlinks_and_handles_cap_overflow() {
        let _guard = CACHE_TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        // (d) 0-byte file returns MalformedStreamRecord without caching.
        let empty_dir = TempDir::new();
        let empty_path = stream_record_path(empty_dir.path(), "zero");
        fs::create_dir_all(empty_path.parent().unwrap()).unwrap();
        fs::write(&empty_path, b"").unwrap();
        age_file_seconds(&empty_path, 10);
        assert!(matches!(
            list_stream_bindings(empty_dir.path()),
            Err(SegmentError::MalformedStreamRecord { .. })
        ));
        assert!(!cache_contains_normalized(&empty_path));

        // (e) Malformed JSON returns Err without caching.
        let bad_dir = TempDir::new();
        let bad_path = stream_record_path(bad_dir.path(), "broken");
        fs::create_dir_all(bad_path.parent().unwrap()).unwrap();
        fs::write(&bad_path, b"{not-json").unwrap();
        age_file_seconds(&bad_path, 10);
        assert!(matches!(
            list_stream_bindings(bad_dir.path()),
            Err(SegmentError::MalformedStreamRecord { .. })
        ));
        assert!(!cache_contains_normalized(&bad_path));

        // (f) Symlink rejected by file_stamp_no_follow and skipped by list_stream_bindings.
        #[cfg(unix)]
        {
            let sym_dir = TempDir::new();
            let target = sym_dir.path().join("outside.json");
            fs::write(
                &target,
                r#"{"name":"linked","kind":"observer","host":null,"platform":null,"created_at":1,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"audio"}"#,
            )
            .unwrap();
            let link_path = stream_record_path(sym_dir.path(), "linked");
            fs::create_dir_all(link_path.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(&target, &link_path).unwrap();
            assert!(file_stamp_no_follow(&link_path).is_none());
            assert!(list_stream_bindings(sym_dir.path()).unwrap().is_empty());
            assert!(!cache_contains_normalized(&link_path));
        }

        // (g) Capacity-cap overflow clears cleanly without error.
        let cap_dir = TempDir::new();
        let cap_path = stream_record_path(cap_dir.path(), "cap_stream");
        let rec = StreamRecord {
            name: "cap_stream".to_owned(),
            kind: "observer".to_owned(),
            host: None,
            platform: None,
            created_at: 1,
            last_day: None,
            last_segment: None,
            seq: 1,
            last_marker: None,
            cid: Some(CID_A.to_owned()),
            source: Some("audio".to_owned()),
            allocation: None,
        };
        write_json(&cap_path, &rec, JsonWriteOptions::default()).unwrap();
        age_file_seconds(&cap_path, 10);
        struct SyntheticCapGuard;
        impl Drop for SyntheticCapGuard {
            fn drop(&mut self) {
                let mut cache = stream_record_cache()
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner());
                cache.retain(|path, _| !path.starts_with("/nonexistent/synthetic-cap-"));
            }
        }
        let _cap_cleanup = SyntheticCapGuard;
        {
            let mut cache = stream_record_cache()
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let stamp = file_stamp_no_follow(&cap_path).unwrap();
            for i in 0..STREAM_RECORD_CACHE_CAP {
                cache.insert(
                    PathBuf::from(format!("/nonexistent/synthetic-cap-{i}.json")),
                    CachedStreamRecord {
                        restore_gen: 0,
                        stamp: stamp.clone(),
                        record: rec.clone(),
                    },
                );
            }
        }
        let listed = list_stream_bindings(cap_dir.path()).unwrap();
        assert_eq!(listed.len(), 1);
        assert!(cache_contains_normalized(&cap_path));
        {
            let cache = stream_record_cache()
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            assert!(cache.len() <= STREAM_RECORD_CACHE_CAP);
            assert!(
                !cache.contains_key(&PathBuf::from("/nonexistent/synthetic-cap-0.json")),
                "cap overflow must have cleared synthetic entries"
            );
        }

        // (i) Standalone receipt_cids_for_stream on a continuity stream with an
        // unrelated malformed streams/broken.json returns Ok(writers) with 0 registry scans.
        let cont_dir = TempDir::new();
        let streams = cont_dir.path().join("streams");
        fs::create_dir_all(&streams).unwrap();
        fs::write(streams.join("broken.json"), b"{bad").unwrap();
        let cid_b = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        fs::write(
            streams.join("continuity.json"),
            serde_json::json!({
                "version": 1,
                "streams": {
                    "phone_a": {
                        "source": "audio",
                        "writers": [CID_A, cid_b]
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        reset_registry_cache_test_counters();
        let writers =
            crate::receipt_cids_for_stream(cont_dir.path(), "phone_a", cid_b, "audio").unwrap();
        assert_eq!(
            writers,
            BTreeSet::from([CID_A.to_owned(), cid_b.to_owned()])
        );
        assert_eq!(registry_cache_test_counters().0, 0);
    }
}
