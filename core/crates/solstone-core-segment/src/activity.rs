// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Recording folders behind activity records.
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Every recording folder an activity record's segments live in, in segment
/// order. A key no folder holds contributes none. `None` when a key, or a
/// folder that would hold it, cannot be read. A body record or a Strava
/// reading has no recording.
pub fn activity_recordings(
    root: &Path,
    day: &str,
    row: &Map<String, Value>,
) -> Option<Vec<PathBuf>> {
    let mut found = Vec::new();
    if reads_no_recording(row) {
        return Some(found);
    }
    // One reading of the day's streams serves every key of the row.
    let mut named = None;
    for key in row
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        match locate(root, day, row, key.as_str()?, &mut named) {
            ActivitySegment::Folders(dirs) => found.extend(dirs),
            ActivitySegment::NoEvidence => {}
            ActivitySegment::Unreadable => return None,
        }
    }
    Some(found)
}

/// Cache the day's named folders for activities with no effective stream.
/// Use one cache per journal read.
#[derive(Default)]
pub struct ActivityRecordings {
    by_day: BTreeMap<String, Option<NamedFolders>>,
}

impl ActivityRecordings {
    /// Only after effective_activity_stream found neither an explicit
    /// stream nor any flat recording (including a removed one).
    pub fn unnamed_live_streams(
        &mut self,
        root: &Path,
        day: &str,
        row: &Map<String, Value>,
        key: &str,
    ) -> Vec<String> {
        if reads_no_recording(row) || !plain(day) || !plain(key) {
            return Vec::new();
        }
        let named = self.by_day.entry(day.to_owned()).or_default();
        let ActivitySegment::Folders(dirs) = named_for_key(root, day, key, named) else {
            return Vec::new();
        };
        dirs.into_iter()
            .filter_map(|dir| {
                let stream = dir.parent()?.file_name()?.to_str()?;
                crate::live_segment_dir(root, day, stream, key).map(|_| stream.to_owned())
            })
            .collect()
    }
}

/// Where one key of an activity record lives. A body record or a Strava
/// reading has no recording.
pub fn activity_segment(
    root: &Path,
    day: &str,
    row: &Map<String, Value>,
    key: &str,
) -> ActivitySegment {
    if reads_no_recording(row) {
        return ActivitySegment::NoEvidence;
    }
    activity_segment_dir(root, day, row, key)
}

fn reads_no_recording(row: &Map<String, Value>) -> bool {
    solstone_core_format::content::is_body_record(row)
        || solstone_core_format::content::is_strava_reading(row)
}

/// Where one segment key of an activity record lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivitySegment {
    /// The recording folders, sorted. One unless a record that names no
    /// stream finds the key in several streams. A folder may hold only a
    /// removal's tombstone.
    Folders(Vec<PathBuf>),
    /// No folder holds the key.
    NoEvidence,
    /// The key, or a folder that would hold it, cannot be read.
    Unreadable,
}

/// Locate one segment key of an activity record. A record that names its
/// stream reads that stream. One that names none reads a folder directly
/// under the day. Failing that it reads every other stream that holds the
/// key, as its story was written from: it cannot say which device heard it.
pub fn activity_segment_dir(
    root: &Path,
    day: &str,
    row: &Map<String, Value>,
    key: &str,
) -> ActivitySegment {
    locate(root, day, row, key, &mut None)
}

/// Every folder in a named stream of `day` that holds `key`, sorted. Read
/// failures count as none.
pub fn named_stream_recordings(root: &Path, day: &str, key: &str) -> Vec<PathBuf> {
    named_stream_folders(root, day)
        .ok()
        .and_then(|mut named| named.remove(key))
        .unwrap_or_default()
}

type NamedFolders = Result<BTreeMap<String, Vec<PathBuf>>, ()>;

fn plain(part: &str) -> bool {
    !part.is_empty() && !part.contains(['/', '\\']) && part != "." && part != ".."
}

fn named_for_key(
    root: &Path,
    day: &str,
    key: &str,
    named: &mut Option<NamedFolders>,
) -> ActivitySegment {
    match named.get_or_insert_with(|| named_stream_folders(root, day)) {
        Ok(named) => named
            .get(key)
            .cloned()
            .map_or(ActivitySegment::NoEvidence, ActivitySegment::Folders),
        Err(()) => ActivitySegment::Unreadable,
    }
}

fn locate(
    root: &Path,
    day: &str,
    row: &Map<String, Value>,
    key: &str,
    named: &mut Option<NamedFolders>,
) -> ActivitySegment {
    use crate::{SegmentDir, segment_live, segment_removed};
    use solstone_core_journal_io::paths::DEFAULT_STREAM;
    let stream = row
        .get("stream")
        .and_then(Value::as_str)
        .filter(|stream| !stream.is_empty());
    if !plain(day) || !plain(key) || !stream.is_none_or(plain) {
        return ActivitySegment::Unreadable;
    }
    let resolved = |stream: &str| {
        SegmentDir::resolve_live(root, day, key, stream)
            .map(|dir| dir.path().to_path_buf())
            .ok()
    };
    let Some(stream) = stream else {
        if segment_live(root, day, DEFAULT_STREAM, key)
            || segment_removed(root, day, DEFAULT_STREAM, key)
        {
            return resolved(DEFAULT_STREAM).map_or(ActivitySegment::Unreadable, |dir| {
                ActivitySegment::Folders(vec![dir])
            });
        }
        return named_for_key(root, day, key, named);
    };
    match resolved(stream) {
        Some(dir) if dir.exists() => ActivitySegment::Folders(vec![dir]),
        // A stream folder that cannot be listed counts as holding the key.
        Some(_)
            if !segment_live(root, day, stream, key)
                && !segment_removed(root, day, stream, key) =>
        {
            ActivitySegment::NoEvidence
        }
        _ => ActivitySegment::Unreadable,
    }
}

/// Every recording folder in a named stream of `day`, by key, leaving out
/// body windows and Strava tiles. A folder that goes while the day is read
/// is skipped; any other read failure fails the whole reading.
fn named_stream_folders(root: &Path, day: &str) -> NamedFolders {
    use solstone_core_format::content::strava_body::STRAVA_STREAM;
    use solstone_core_format::segment::segment_key;
    use std::io::ErrorKind;
    let read = |dir: &Path| -> Result<Vec<std::fs::DirEntry>, ()> {
        match std::fs::read_dir(dir) {
            Ok(entries) => entries.map(|entry| entry.map_err(|_| ())).collect(),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(_) => Err(()),
        }
    };
    let mut found: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for entry in read(&root.join("chronicle").join(day))? {
        let path = entry.path();
        let name = entry.file_name();
        let Some(stream) = name.to_str() else {
            continue;
        };
        if !path.is_dir() || segment_key(stream).is_some() || stream == "health" {
            continue;
        }
        for segment in read(&path)? {
            let dir = segment.path();
            let Some(key) = segment.file_name().to_str().and_then(segment_key) else {
                continue;
            };
            if dir.is_dir() && stream != STRAVA_STREAM && !crate::is_body_only_dir(stream, &dir) {
                found.entry(key).or_default().push(dir);
            }
        }
    }
    for dirs in found.values_mut() {
        dirs.sort();
    }
    Ok(found)
}
