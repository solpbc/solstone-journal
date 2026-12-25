// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Fail-closed decoding and selection for whole-journal restore snapshots.

use jiff::ZonedDateTime;
use serde_json::{Map, Value};
use solstone_core_backup::archive_readback::OFFLOAD_ARCHIVE_TAG;

use crate::ARCHIVE_TAG;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JournalSnapshot {
    pub id: String,
    pub lineage_id: String,
    pub time: ZonedDateTime,
    pub path: String,
    /// Regular files in the snapshot, from the summary restic stores with it.
    /// restic counts only regular files here, never directories or symlinks.
    /// Snapshots written before restic stored summaries carry none.
    pub regular_files: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CatalogError {
    Invalid,
    NotFound,
    Ambiguous,
}

/// Every journal snapshot in a catalog, newest first.
pub(crate) fn journal_snapshots(
    catalog: Option<&Value>,
) -> Result<Vec<JournalSnapshot>, CatalogError> {
    let entries = catalog
        .and_then(Value::as_array)
        .ok_or(CatalogError::Invalid)?;
    let mut found = Vec::new();
    for entry in entries {
        let object = entry.as_object().ok_or(CatalogError::Invalid)?;
        if !is_archive(object)? {
            found.push(journal_snapshot(object)?);
        }
    }
    found.sort_by_key(|snapshot| std::cmp::Reverse(snapshot.time.timestamp()));
    Ok(found)
}

/// What a listed snapshot is.
#[cfg(not(target_os = "ios"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotKind {
    /// A backup of a journal.
    Journal,
    /// Recordings that offload put there.
    Upload,
    /// Neither: a tag or a shape this doesn't know.
    Other,
}

#[cfg(not(target_os = "ios"))]
pub(crate) fn snapshot_kind(entry: &Map<String, Value>) -> SnapshotKind {
    match is_archive(entry) {
        Ok(true) => SnapshotKind::Upload,
        Ok(false) if journal_snapshot(entry).is_ok() => SnapshotKind::Journal,
        _ => SnapshotKind::Other,
    }
}

/// The id of everything a catalog lists.
#[cfg(not(target_os = "ios"))]
pub(crate) fn listed_ids(catalog: Option<&Value>) -> std::collections::BTreeSet<String> {
    let entries = catalog.and_then(Value::as_array).into_iter().flatten();
    entries
        .filter_map(|entry| entry.get("id")?.as_str().map(str::to_owned))
        .collect()
}

pub(crate) fn select_journal_snapshot(
    catalog: Option<&Value>,
) -> Result<JournalSnapshot, CatalogError> {
    let entries = catalog
        .and_then(Value::as_array)
        .ok_or(CatalogError::Invalid)?;
    let mut candidates = Vec::new();
    for entry in entries {
        let object = entry.as_object().ok_or(CatalogError::Invalid)?;
        if is_archive(object)? {
            continue;
        }
        candidates.push(journal_snapshot(object)?);
    }
    let latest = candidates
        .iter()
        .map(|candidate| candidate.time.timestamp())
        .max()
        .ok_or(CatalogError::NotFound)?;
    let mut latest_candidates = candidates
        .into_iter()
        .filter(|candidate| candidate.time.timestamp() == latest);
    let selected = latest_candidates
        .next()
        .expect("a maximum instant has at least one candidate");
    if latest_candidates.next().is_some() {
        Err(CatalogError::Ambiguous)
    } else {
        Ok(selected)
    }
}

fn is_archive(entry: &Map<String, Value>) -> Result<bool, CatalogError> {
    match entry.get("tags") {
        None => Ok(false),
        // A backup kept through an older restore is still a journal to restore.
        Some(Value::Array(tags))
            if tags.len() == 1
                && tags[0].as_str() == Some(crate::engine::KEPT_BEFORE_RESTORE_TAG) =>
        {
            Ok(false)
        }
        // Archives and offloaded media share the repository with journal
        // snapshots; neither is a journal to restore.
        Some(Value::Array(tags))
            if tags.len() == 1
                && matches!(tags[0].as_str(), Some(tag) if tag == ARCHIVE_TAG || tag == OFFLOAD_ARCHIVE_TAG) =>
        {
            Ok(true)
        }
        Some(_) => Err(CatalogError::Invalid),
    }
}

// Restic records explicit inputs in addition to the journal root. Only the
// regular recordings the Photos backup writer can select are nested inputs.
fn nested_photo_recording(root: &str, candidate: &str) -> bool {
    let sep = if root.as_bytes().get(1) == Some(&b':') || root.starts_with(r"\\") {
        '\\'
    } else {
        '/'
    };
    let Some(relative) = candidate
        .strip_prefix(root.trim_end_matches(sep))
        .and_then(|p| p.strip_prefix(sep))
    else {
        return false;
    };
    let mut parts = relative.split(sep);
    let (Some("chronicle"), Some(day), Some("photos"), Some(segment), Some(file), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return false;
    };
    day.len() == 8
        && day.bytes().all(|b| b.is_ascii_digit())
        && !segment.is_empty()
        && !segment.starts_with('.')
        && !segment.contains(['/', '\\'])
        && !file.contains(['/', '\\'])
        && solstone_core_processing_record::media::independent_recording(std::path::Path::new(file))
}

pub(crate) fn journal_snapshot(
    entry: &Map<String, Value>,
) -> Result<JournalSnapshot, CatalogError> {
    let id = entry
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| is_full_lower_hex_id(id))
        .ok_or(CatalogError::Invalid)?
        .to_owned();
    let time = entry
        .get("time")
        .and_then(Value::as_str)
        .and_then(|time| solstone_core_time::parse_rfc3339(time).ok())
        .ok_or(CatalogError::Invalid)?;
    let paths = entry
        .get("paths")
        .and_then(Value::as_array)
        .filter(|paths| !paths.is_empty())
        .ok_or(CatalogError::Invalid)?;
    let path = paths[0]
        .as_str()
        .filter(|path| !path.is_empty())
        .ok_or(CatalogError::Invalid)?
        .to_owned();
    if !paths[1..].iter().all(|value| {
        value
            .as_str()
            .is_some_and(|file| nested_photo_recording(&path, file))
    }) {
        return Err(CatalogError::Invalid);
    }
    let regular_files = entry
        .get("summary")
        .and_then(|summary| summary.get("total_files_processed"))
        .and_then(Value::as_u64);
    // Restic rewrites a snapshot ID when a retention tag changes.
    let lineage_id = entry
        .get("original")
        .and_then(Value::as_str)
        .filter(|original| is_full_lower_hex_id(original))
        .unwrap_or(&id)
        .to_owned();
    Ok(JournalSnapshot {
        lineage_id,
        id,
        time,
        path,
        regular_files,
    })
}

/// The one non-archive snapshot with this id. A duplicate id fails closed.
pub(crate) fn snapshot_with_id(
    catalog: Option<&Value>,
    snapshot_id: &str,
) -> Result<JournalSnapshot, CatalogError> {
    let entries = catalog
        .and_then(Value::as_array)
        .ok_or(CatalogError::Invalid)?;
    let mut found = None;
    for entry in entries {
        let object = entry.as_object().ok_or(CatalogError::Invalid)?;
        if is_archive(object)? {
            continue;
        }
        let snapshot = journal_snapshot(object)?;
        if snapshot.id != snapshot_id {
            continue;
        }
        if found.is_some() {
            return Err(CatalogError::Invalid);
        }
        found = Some(snapshot);
    }
    found.ok_or(CatalogError::NotFound)
}

pub(crate) fn is_full_lower_hex_id(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FIRST_ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SECOND_ID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const THIRD_ID: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    fn snapshot(id: &str, time: &str) -> Value {
        json!({"id": id, "time": time, "paths": ["/journal"]})
    }

    /// An upload an erase wrote again has a new id, and may no longer hold the
    /// file, so its old one isn't listed.
    #[test]
    fn a_rewritten_upload_is_listed_by_its_new_id_only() {
        let mut rewritten = snapshot(SECOND_ID, "2026-02-01T00:00:00Z");
        rewritten["original"] = json!(THIRD_ID);
        let catalog = json!([snapshot(FIRST_ID, "2026-01-01T00:00:00Z"), rewritten]);
        let listed = listed_ids(Some(&catalog));
        assert_eq!(
            listed.into_iter().collect::<Vec<_>>(),
            [FIRST_ID, SECOND_ID]
        );
        assert!(listed_ids(None).is_empty());
    }

    #[test]
    fn catalog_accepts_untagged_and_skips_archive() {
        let selected = select_journal_snapshot(Some(&json!([
            {"tags":[ARCHIVE_TAG]},
            snapshot(FIRST_ID, "2026-01-01T00:00:00.000000001+00:00"),
        ])))
        .unwrap();
        assert_eq!(selected.id, FIRST_ID);
        assert_eq!(selected.path, "/journal");
    }

    #[test]
    fn catalog_skips_offloaded_media_snapshots() {
        let selected = select_journal_snapshot(Some(&json!([
            snapshot(FIRST_ID, "2026-01-01T00:00:00Z"),
            {"id": SECOND_ID, "time": "2026-02-01T00:00:00Z", "paths": ["/journal/chronicle"], "tags": [OFFLOAD_ARCHIVE_TAG]},
        ])))
        .unwrap();
        assert_eq!(selected.id, FIRST_ID);
    }

    #[test]
    fn a_backup_kept_through_an_older_restore_can_be_restored() {
        let mut kept = snapshot(SECOND_ID, "2026-02-01T00:00:00Z");
        kept["tags"] = json!([crate::engine::KEPT_BEFORE_RESTORE_TAG]);
        let catalog = json!([snapshot(FIRST_ID, "2026-01-01T00:00:00Z"), kept]);
        assert_eq!(
            select_journal_snapshot(Some(&catalog)).unwrap().id,
            SECOND_ID
        );
        assert_eq!(journal_snapshots(Some(&catalog)).unwrap().len(), 2);
    }

    #[test]
    fn catalog_rejects_all_other_tag_shapes() {
        for tags in [
            Value::Null,
            json!([]),
            json!([ARCHIVE_TAG, ARCHIVE_TAG]),
            json!(["different"]),
            json!([ARCHIVE_TAG, "different"]),
            json!([ARCHIVE_TAG, OFFLOAD_ARCHIVE_TAG]),
            json!([crate::engine::KEPT_BEFORE_RESTORE_TAG, ARCHIVE_TAG]),
            json!(ARCHIVE_TAG),
        ] {
            let mut entry = snapshot(FIRST_ID, "2026-01-01T00:00:00Z");
            entry["tags"] = tags;
            assert_eq!(
                select_journal_snapshot(Some(&json!([entry]))),
                Err(CatalogError::Invalid)
            );
        }
    }

    #[test]
    fn catalog_rejects_invalid_candidates() {
        for entry in [
            json!({"id":"short", "time":"2026-01-01T00:00:00Z", "paths":["/journal"]}),
            json!({"id":FIRST_ID.to_uppercase(), "time":"2026-01-01T00:00:00Z", "paths":["/journal"]}),
            json!({"id":FIRST_ID, "time":"not-a-time", "paths":["/journal"]}),
            json!({"id":FIRST_ID, "time":"2026-01-01T00:00:00Z", "paths":[]}),
            json!({"id":FIRST_ID, "time":"2026-01-01T00:00:00Z", "paths":["/a", "/b"]}),
            json!({"id":FIRST_ID, "time":"2026-01-01T00:00:00Z", "paths":["/a", "/a/chronicle/20261201/photos/../audio.webm"]}),
            json!({"id":FIRST_ID, "time":"2026-01-01T00:00:00Z", "paths":["/a", "/a/chronicle/20261201/photos/120000_0/original.jpg"]}),
            json!({"id":FIRST_ID, "time":"2026-01-01T00:00:00Z", "paths":[""]}),
        ] {
            assert_eq!(
                select_journal_snapshot(Some(&json!([entry]))),
                Err(CatalogError::Invalid)
            );
        }
        assert_eq!(
            select_journal_snapshot(Some(&json!({}))),
            Err(CatalogError::Invalid)
        );
    }

    #[test]
    fn catalog_ignores_nonmaximum_ties_regardless_of_input_order() {
        for entries in [
            vec![
                snapshot(FIRST_ID, "2026-01-01T00:00:00Z"),
                snapshot(SECOND_ID, "2026-01-01T00:00:00Z"),
                snapshot(THIRD_ID, "2026-01-01T00:30:00Z"),
            ],
            vec![
                snapshot(THIRD_ID, "2026-01-01T00:30:00Z"),
                snapshot(FIRST_ID, "2026-01-01T00:00:00Z"),
                snapshot(SECOND_ID, "2026-01-01T00:00:00Z"),
            ],
        ] {
            let selected = select_journal_snapshot(Some(&Value::Array(entries))).unwrap();
            assert_eq!(selected.id, THIRD_ID);
        }
    }

    #[test]
    fn catalog_selects_unique_latest_in_the_middle() {
        let selected = select_journal_snapshot(Some(&json!([
            snapshot(FIRST_ID, "2026-01-01T01:00:00+01:00"),
            snapshot(SECOND_ID, "2026-01-01T00:30:00+00:00"),
            snapshot(THIRD_ID, "2026-01-01T00:00:00+00:00"),
        ])))
        .unwrap();
        assert_eq!(selected.id, SECOND_ID);
    }

    #[test]
    fn catalog_rejects_equal_latest_instants_and_empty_candidate_sets() {
        assert_eq!(
            select_journal_snapshot(Some(&json!([
                snapshot(FIRST_ID, "2026-01-01T12:00:00+00:00"),
                snapshot(SECOND_ID, "2026-01-01T13:00:00+01:00"),
                snapshot(THIRD_ID, "2026-01-01T11:00:00+00:00"),
            ]))),
            Err(CatalogError::Ambiguous)
        );
        assert_eq!(
            select_journal_snapshot(Some(&json!([{"tags":[ARCHIVE_TAG]}]))),
            Err(CatalogError::NotFound)
        );
    }
}
