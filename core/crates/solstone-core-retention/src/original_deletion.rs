// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Original-media deletion provenance and reader.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_callosum::{CallosumEnvelope, DurableEvent, append_durable_event};
use solstone_core_journal_io::{DirEntryKind, list_dir_entries};

use crate::marks::RemovalClass;

pub(crate) const EVENTS_FILE: &str = "events.jsonl";
pub(crate) const RETENTION_TRACT: &str = "retention";
pub(crate) const ORIGINAL_DELETED_EVENT: &str = "original_deleted";
/// The trash put a released original back: the name reads as present again.
pub const ORIGINAL_RECOVERED_EVENT: &str = "original_recovered";
/// The trash erased an original, and these uploads of it are nobody's now.
/// Readers of deletions pass over it.
pub const ORIGINAL_ERASED_EVENT: &str = "original_erased";
/// An upload of a recording's originals was recorded, and this is the log of
/// the recording it is of. One that comes to its place later has another log.
pub const ORIGINAL_UPLOADED_EVENT: &str = "original_uploaded";
/// An approved offload is about to remove an original: from here on the upload
/// may be the only copy. It stays, whatever becomes of the removal.
pub const ORIGINAL_OFFLOADING_EVENT: &str = "original_offloading";
/// Tract for durable integrity provenance events (strictly distinct from retention deletions).
pub const INTEGRITY_TRACT: &str = "integrity";
/// Owner acknowledged an unrecorded missing original. Clears active integrity alerts
/// without ever converting an unexplained loss into a recorded intentional deletion.
pub const ORIGINAL_MISSING_ACKNOWLEDGED_EVENT: &str = "original_missing_acknowledged";
/// Sentinel stored as `name` when acknowledging a segment-level missing original whose
/// exact original filename was not recorded in a manifest.
pub const SEGMENT_MISSING_WILDCARD: &str = "*";

/// Provenance of a released original media file.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum RawReleaseClass {
    Policy,
    Offload,
    Owner,
    /// Released by transcription after the owner's voice-only filtered words were saved.
    ///
    /// The caller holds the transcript's output claim and the segment commit, has re-verified
    /// the original's size and digest against the transcript's record under them, and holds no
    /// open handle to the original, all immediately before the release. Like every release, the
    /// call runs the door's journal-wide recovery and activity census.
    OwnerVoice,
    /// The import released the segment's audio copy. A kept original lives in `imports/<id>/originals/`.
    Import,
}

impl RawReleaseClass {
    /// Return the wire/storage tag for this release class.
    #[must_use]
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Policy => "policy_raw_release",
            Self::Offload => "offload_raw_release",
            Self::Owner => "owner_raw_release",
            Self::OwnerVoice => "owner_voice_raw_release",
            Self::Import => "import_raw_release",
        }
    }

    /// Parse a wire/storage tag into a raw release class.
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "policy_raw_release" => Some(Self::Policy),
            "offload_raw_release" => Some(Self::Offload),
            "owner_raw_release" => Some(Self::Owner),
            "owner_voice_raw_release" => Some(Self::OwnerVoice),
            "import_raw_release" => Some(Self::Import),
            _ => None,
        }
    }

    /// Convert a general removal class to a raw release class if it applies to raw media.
    #[must_use]
    pub fn from_removal_class(class: RemovalClass) -> Option<Self> {
        match class {
            RemovalClass::PolicyRawRelease => Some(Self::Policy),
            RemovalClass::OffloadRawRelease => Some(Self::Offload),
            RemovalClass::OwnerRawRelease => Some(Self::Owner),
            RemovalClass::OwnerSegmentRemoval => None,
        }
    }

    /// Convert to the matching general removal class, if this release has one.
    ///
    /// An owner-voice release never comes from a removal mark.
    #[must_use]
    pub fn to_removal_class(self) -> Option<RemovalClass> {
        match self {
            Self::Policy => Some(RemovalClass::PolicyRawRelease),
            Self::Offload => Some(RemovalClass::OffloadRawRelease),
            Self::Owner => Some(RemovalClass::OwnerRawRelease),
            Self::OwnerVoice | Self::Import => None,
        }
    }
}

/// A recorded deletion of one original.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OriginalDeletion {
    pub class: RawReleaseClass,
    /// Unix milliseconds, when the row says.
    pub at_ms: Option<i64>,
}

/// The classes in [`original_deletions`].
#[must_use]
pub fn recorded_original_deletions(segment_dir: &Path) -> BTreeMap<String, RawReleaseClass> {
    original_deletions(segment_dir)
        .into_iter()
        .map(|(name, deletion)| (name, deletion.class))
        .collect()
}

/// Read and return all recorded original-media deletions from a segment's event log.
///
/// The latest row per name decides: an [`ORIGINAL_RECOVERED_EVENT`] after a
/// deletion means the trash put the file back, so the name is not returned.
///
/// Refuses symlinked leaves and directory collisions without following links.
#[must_use]
pub fn original_deletions(segment_dir: &Path) -> BTreeMap<String, OriginalDeletion> {
    read_original_deletions(segment_dir).0
}

/// The same, or `None` when anything in the log can't be read: for a caller to
/// whom a deletion it wasn't told about matters more than one it was.
#[must_use]
pub fn whole_original_deletions(segment_dir: &Path) -> Option<BTreeMap<String, OriginalDeletion>> {
    let (map, whole) = read_original_deletions(segment_dir);
    whole.then_some(map)
}

/// The deletions, and whether every row was understood.
fn read_original_deletions(segment_dir: &Path) -> (BTreeMap<String, OriginalDeletion>, bool) {
    let mut map = BTreeMap::new();
    let Ok(entries) = list_dir_entries(segment_dir) else {
        return (map, false);
    };
    let Some(events) = entries
        .iter()
        .find(|entry| entry.name.as_os_str() == std::ffi::OsStr::new(EVENTS_FILE))
    else {
        return (map, true);
    };
    if events.kind != DirEntryKind::File {
        return (map, false);
    }
    let Ok(bytes) = fs::read(segment_dir.join(EVENTS_FILE)) else {
        return (map, false);
    };
    let mut whole = true;
    for row in bytes.split(|&byte| byte == b'\n') {
        whole &= read_row(row, &mut map).is_some();
    }
    (map, whole)
}

/// Take one row into account. `None` when it can't be read, or is about a
/// deletion and doesn't say which.
fn read_row(row: &[u8], map: &mut BTreeMap<String, OriginalDeletion>) -> Option<()> {
    let row = std::str::from_utf8(row).ok()?.trim();
    if row.is_empty() {
        return Some(());
    }
    let parsed: Value = serde_json::from_str(row).ok()?;
    let row = parsed.as_object()?;
    let field = |name| row.get(name).and_then(Value::as_str);
    if field("tract") != Some(RETENTION_TRACT) {
        return Some(());
    }
    match field("event") {
        Some(ORIGINAL_RECOVERED_EVENT) => {
            map.remove(field("name")?);
        }
        Some(ORIGINAL_DELETED_EVENT) => {
            let class = RawReleaseClass::from_tag(field("class")?)?;
            let at_ms = row.get("ts").and_then(Value::as_i64);
            map.insert(field("name")?.to_owned(), OriginalDeletion { class, at_ms });
        }
        _ => {}
    }
    Some(())
}

/// Read all owner-acknowledged missing-original names from a segment's event log.
///
/// Strictly separate from [`recorded_original_deletions`]: acknowledging a missing
/// original silences the active integrity alarm without ever labeling the segment
/// as intentionally deleted/purged.
#[must_use]
pub fn acknowledged_missing_originals(segment_dir: &Path) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let entries = match list_dir_entries(segment_dir) {
        Ok(entries) => entries,
        Err(_) => return set,
    };

    let has_regular_events_file = entries.iter().any(|entry| {
        entry.name.as_os_str() == std::ffi::OsStr::new(EVENTS_FILE)
            && entry.kind == DirEntryKind::File
    });
    if !has_regular_events_file {
        return set;
    }

    let path = segment_dir.join(EVENTS_FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(_) => return set,
    };

    for raw_line in bytes.split(|&b| b == b'\n') {
        let trimmed = match std::str::from_utf8(raw_line) {
            Ok(s) => s.trim(),
            Err(_) => continue,
        };
        if trimmed.is_empty() {
            continue;
        }
        let parsed: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let Some(obj) = parsed.as_object() else {
            continue;
        };
        let Some(tract) = obj.get("tract").and_then(Value::as_str) else {
            continue;
        };
        let Some(event) = obj.get("event").and_then(Value::as_str) else {
            continue;
        };
        let Some(name) = obj.get("name").and_then(Value::as_str) else {
            continue;
        };
        if tract == INTEGRITY_TRACT && event == ORIGINAL_MISSING_ACKNOWLEDGED_EVENT {
            set.insert(name.to_owned());
        } else if tract == RETENTION_TRACT && event == ORIGINAL_RECOVERED_EVENT {
            set.remove(name);
            set.remove(SEGMENT_MISSING_WILDCARD);
        }
    }

    set
}

/// Append a durable `original_missing_acknowledged` event to a segment's `events.jsonl`.
///
/// Pass `Some(filename)` for a specific expected original or `None` to acknowledge
/// a segment-level missing original (`"*"`).
pub fn record_original_missing_acknowledged(
    segment_dir: &Path,
    name: Option<&str>,
    at_ms: i64,
) -> Result<(), String> {
    let target_name = match name {
        Some(file) => {
            let valid = crate::ContentName::new(file)
                .ok_or_else(|| "invalid original filename".to_owned())?;
            valid.into_string()
        }
        None => SEGMENT_MISSING_WILDCARD.to_owned(),
    };
    let mut extra = Map::new();
    extra.insert("name".to_owned(), Value::String(target_name));
    let envelope = CallosumEnvelope {
        tract: INTEGRITY_TRACT.to_owned(),
        event: ORIGINAL_MISSING_ACKNOWLEDGED_EVENT.to_owned(),
        ts: Some(at_ms),
        extra,
    };
    append_durable_event(segment_dir, &DurableEvent::Callosum(envelope))
        .map_err(|error| format!("segment events could not be written: {error}"))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test code; the crate-level denials exist to constrain the verbs"
)]
mod tests {
    use super::*;

    #[test]
    fn non_utf8_line_between_valid_rows_is_skipped_and_both_names_survive() {
        let temp = tempfile::tempdir().unwrap();
        let segment_dir = temp.path();
        let events_path = segment_dir.join(EVENTS_FILE);
        let mut data = Vec::new();
        data.extend_from_slice(
            br#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"raw.flac","class":"policy_raw_release"}"#,
        );
        data.push(b'\n');
        data.extend_from_slice(b"\xff\xfe\xfd\x80\n");
        data.extend_from_slice(
            br#"{"tract":"retention","event":"original_deleted","ts":2000,"name":"screen.webm","class":"offload_raw_release"}"#,
        );
        data.push(b'\n');
        fs::write(&events_path, data).unwrap();

        let records = recorded_original_deletions(segment_dir);
        assert_eq!(records.len(), 2);
        assert_eq!(records.get("raw.flac"), Some(&RawReleaseClass::Policy));
        assert_eq!(records.get("screen.webm"), Some(&RawReleaseClass::Offload));
    }

    #[test]
    fn later_row_for_a_name_replaces_earlier() {
        let temp = tempfile::tempdir().unwrap();
        let segment_dir = temp.path();
        let events_path = segment_dir.join(EVENTS_FILE);
        let content = concat!(
            r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"raw.flac","class":"policy_raw_release"}"#,
            "\n",
            r#"{"tract":"retention","event":"original_deleted","ts":2000,"name":"raw.flac","class":"owner_raw_release"}"#,
            "\n"
        );
        fs::write(&events_path, content).unwrap();

        let records = recorded_original_deletions(segment_dir);
        assert_eq!(records.get("raw.flac"), Some(&RawReleaseClass::Owner));
    }

    #[test]
    fn a_deletion_keeps_its_time_when_the_row_says() {
        let temp = tempfile::tempdir().unwrap();
        let row = |name: &str, ts: &str| {
            format!(
                r#"{{"tract":"retention","event":"original_deleted",{ts}"name":"{name}","class":"owner_raw_release"}}"#
            ) + "\n"
        };
        let rows = [
            row("timed.flac", r#""ts":2000,"#),
            row("untimed.flac", ""),
            row("odd.flac", r#""ts":"2000","#),
        ];
        fs::write(temp.path().join(EVENTS_FILE), rows.concat()).unwrap();
        let read = original_deletions(temp.path());
        for (name, at_ms) in [
            ("timed.flac", Some(2000)),
            ("untimed.flac", None),
            ("odd.flac", None),
        ] {
            let class = RawReleaseClass::Owner;
            assert_eq!(read[name], OriginalDeletion { class, at_ms }, "{name}");
        }
    }

    #[test]
    fn unparseable_and_foreign_tract_and_invalid_classes_are_ignored() {
        let temp = tempfile::tempdir().unwrap();
        let segment_dir = temp.path();
        let events_path = segment_dir.join(EVENTS_FILE);
        let content = concat!(
            r#"{"tract":"observe","event":"capture_started","ts":500}"#,
            "\n",
            "not a json line\n",
            r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"screen.webm","class":"owner_segment_removal"}"#,
            "\n",
            r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"screen.webm","class":"unknown_class"}"#,
            "\n",
            r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":123,"class":"policy_raw_release"}"#,
            "\n",
            r#"{"tract":"retention","event":"other_event","ts":1000,"name":"screen.webm","class":"policy_raw_release"}"#,
            "\n",
            r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"raw.flac","class":"policy_raw_release"}"#,
            "\n",
            r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"screen.webm","class":"offload_raw_release"}"#,
            "\n"
        );
        fs::write(&events_path, content).unwrap();

        let records = recorded_original_deletions(segment_dir);
        assert_eq!(records.len(), 2);
        assert_eq!(records.get("raw.flac"), Some(&RawReleaseClass::Policy));
        assert_eq!(records.get("screen.webm"), Some(&RawReleaseClass::Offload));
    }

    #[test]
    fn a_recovered_original_reads_as_present_until_it_is_released_again() {
        let temp = tempfile::tempdir().unwrap();
        let segment_dir = temp.path();
        let events_path = segment_dir.join(EVENTS_FILE);
        let deleted = r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"raw.flac","class":"policy_raw_release"}"#;
        let recovered = r#"{"tract":"retention","event":"original_recovered","ts":2000,"name":"raw.flac","item":"x"}"#;
        fs::write(&events_path, format!("{deleted}\n{recovered}\n")).unwrap();
        assert!(recorded_original_deletions(segment_dir).is_empty());

        fs::write(
            &events_path,
            format!(
                "{deleted}\n{recovered}\n{}\n",
                deleted.replace("1000", "3000")
            ),
        )
        .unwrap();
        assert_eq!(
            recorded_original_deletions(segment_dir).get("raw.flac"),
            Some(&RawReleaseClass::Policy)
        );
    }

    #[test]
    fn missing_events_file_returns_empty_map() {
        let temp = tempfile::tempdir().unwrap();
        let records = recorded_original_deletions(temp.path());
        assert!(records.is_empty());
    }

    #[test]
    fn events_file_as_directory_returns_empty_map_without_panic() {
        let temp = tempfile::tempdir().unwrap();
        let segment_dir = temp.path();
        let events_dir = segment_dir.join(EVENTS_FILE);
        fs::create_dir(&events_dir).unwrap();

        let records = recorded_original_deletions(segment_dir);
        assert!(records.is_empty());
    }
}
