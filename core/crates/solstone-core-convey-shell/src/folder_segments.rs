// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Chronicle segment scan for watched folders.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsStr;
use std::path::Path;

use serde_json::Value;
use solstone_core_segment::is_activity_only_folder_dir;

fn entry_is_dir(entry: &std::fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(ft) if ft.is_dir() => true,
        Ok(ft) if !ft.is_symlink() => false,
        _ => entry.path().is_dir(),
    }
}

fn is_staged_removal_name(name: &OsStr) -> bool {
    name.as_encoded_bytes()
        .starts_with(solstone_core_format::segment::STAGED_REMOVAL_PREFIX.as_bytes())
}

/// Count live folder segments per `folder_id` and report which folders still
/// have content-bearing past-day segments waiting on Band 4.
pub(crate) fn scan_folder_segments(journal: &Path) -> (BTreeMap<String, u64>, BTreeSet<String>) {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut backfill: BTreeSet<String> = BTreeSet::new();
    let today_key = solstone_core_journal_config::owner_day(journal, jiff::Timestamp::now());
    let days = solstone_core_journal_io::day_dirs(journal).unwrap_or_default();
    // Skip streams already known in `streams/*.json` not to be folder streams,
    // while keeping bound folder streams, unattributed folder-named or
    // self-healed `unknown` records, and unrecorded legacy directories.
    let other_streams: HashSet<String> = match solstone_core_segment::list_stream_records(journal) {
        Ok(records) => records
            .into_iter()
            .filter(|(name, record)| match record.source.as_deref() {
                Some(source) => !solstone_core_format::folder::is_folder_source_name(source),
                None => {
                    record.kind != "unknown"
                        && !solstone_core_format::folder::is_folder_source_name(name)
                        && !solstone_core_format::folder::is_folder_stream_name(name)
                }
            })
            .map(|(name, _)| name)
            .collect(),
        Err(error) => {
            log::warn!(
                "folders_source: failed to list stream records for skip set; scanning all streams: {error}"
            );
            HashSet::new()
        }
    };
    for (day_name, day_path) in days {
        let is_past = day_name.as_str() < today_key.as_str();
        let Ok(entries) = std::fs::read_dir(&day_path) else {
            continue;
        };
        for stream_entry in entries.flatten() {
            let name = stream_entry.file_name();
            if name == OsStr::new("health")
                || is_staged_removal_name(&name)
                || solstone_core_journal_io::segment_key_os(&name).is_some()
                || name.to_str().is_some_and(|s| other_streams.contains(s))
                || !entry_is_dir(&stream_entry)
            {
                continue;
            }
            let stream_path = stream_entry.path();
            let Ok(segs) = std::fs::read_dir(&stream_path) else {
                continue;
            };
            for seg_entry in segs.flatten() {
                let seg_name = seg_entry.file_name();
                if is_staged_removal_name(&seg_name)
                    || solstone_core_journal_io::segment_key_os(&seg_name).is_none()
                    || !entry_is_dir(&seg_entry)
                {
                    continue;
                }
                let seg_path = seg_entry.path();
                let activity_path = seg_path.join("talents/folder_activity.json");
                if !activity_path.is_file() {
                    continue;
                }
                let Ok(raw) = std::fs::read_to_string(&activity_path) else {
                    continue;
                };
                let Ok(value) = serde_json::from_str::<Value>(&raw) else {
                    continue;
                };
                let Some(folder_id) = value.get("folder_id").and_then(Value::as_str) else {
                    continue;
                };
                *counts.entry(folder_id.to_owned()).or_insert(0) += 1;
                if is_past
                    && !is_activity_only_folder_dir(&seg_path)
                    && !seg_path.join("talents/sense.json").is_file()
                    && !seg_path.join("talents/sense.md").is_file()
                {
                    backfill.insert(folder_id.to_owned());
                }
            }
        }
    }
    (counts, backfill)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write_folder_segment(seg_dir: &Path, folder_id: &str, with_sense: bool) {
        let talents = seg_dir.join("talents");
        std::fs::create_dir_all(&talents).unwrap();
        std::fs::write(
            talents.join("folder_activity.json"),
            json!({ "folder_id": folder_id }).to_string(),
        )
        .unwrap();
        // Put a real content file beside folder_activity.json so `is_activity_only_folder_dir`
        // is false, making past-day unsensed segments flip `backfill_active`.
        std::fs::write(seg_dir.join("document_transcript.md"), "note").unwrap();
        if with_sense {
            std::fs::write(talents.join("sense.json"), "{}").unwrap();
        }
    }

    fn write_stream_record(
        root: &Path,
        name: &str,
        kind: &str,
        cid: Option<&str>,
        source: Option<&str>,
    ) {
        let streams = root.join("streams");
        std::fs::create_dir_all(&streams).unwrap();
        let mut obj = serde_json::Map::new();
        obj.insert("name".to_owned(), json!(name));
        obj.insert("kind".to_owned(), json!(kind));
        obj.insert("created_at".to_owned(), json!(1_700_000_000_u64));
        obj.insert("seq".to_owned(), json!(1_u64));
        if let Some(cid) = cid {
            obj.insert("cid".to_owned(), json!(cid));
        }
        if let Some(source) = source {
            obj.insert("source".to_owned(), json!(source));
        }
        std::fs::write(
            streams.join(format!("{name}.json")),
            Value::Object(obj).to_string(),
        )
        .unwrap();
    }

    #[test]
    fn non_folder_decoys_and_legacy_shapes_follow_folder_scan_contract() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let day = "20200110";
        let fid = "0123456789abcdef0123456789abcdef";

        // Five streams that MUST be scanned (initially all sensed -> backfill_active = false):
        // (a) bound folder stream
        write_stream_record(
            root,
            "bound_folder_stream",
            "observer",
            Some("aa11"),
            Some("folder_0123456789ab"),
        );
        write_folder_segment(
            &root.join(format!("chronicle/{day}/bound_folder_stream/100000_300")),
            fid,
            true,
        );
        // (b) unattributed <dev>_folder_<12 hex>
        write_stream_record(root, "laptop_folder_0123456789ab", "observer", None, None);
        write_folder_segment(
            &root.join(format!(
                "chronicle/{day}/laptop_folder_0123456789ab/110000_300"
            )),
            fid,
            true,
        );
        // (c) unattributed bare folder_<12 hex>
        write_stream_record(root, "folder_0123456789ab", "observer", None, None);
        write_folder_segment(
            &root.join(format!("chronicle/{day}/folder_0123456789ab/120000_300")),
            fid,
            true,
        );
        // (d) unattributed self-healed kind = "unknown"
        write_stream_record(root, "self_healed_legacy", "unknown", None, None);
        write_folder_segment(
            &root.join(format!("chronicle/{day}/self_healed_legacy/130000_300")),
            fid,
            true,
        );
        // (e) unrecorded legacy stream dir (no streams/<name>.json)
        write_folder_segment(
            &root.join(format!("chronicle/{day}/laptop_dl/140000_300")),
            fid,
            true,
        );

        // Excluded locations holding past-day unsensed decoys (MUST NOT count or flip backfill):
        // (f) bound non-folder stream
        write_stream_record(
            root,
            "bound_activity",
            "observer",
            Some("aa11"),
            Some("activity"),
        );
        write_folder_segment(
            &root.join(format!("chronicle/{day}/bound_activity/150000_300")),
            fid,
            false,
        );
        // (g) unattributed import and observer stream records
        write_stream_record(root, "import.email.abc", "import", None, None);
        write_folder_segment(
            &root.join(format!("chronicle/{day}/import.email.abc/151000_300")),
            fid,
            false,
        );
        write_stream_record(root, "legacy_mic", "observer", None, None);
        write_folder_segment(
            &root.join(format!("chronicle/{day}/legacy_mic/152000_300")),
            fid,
            false,
        );
        // (h) direct-layout segment directory at day depth (with nested segment-shaped dir too)
        write_folder_segment(
            &root.join(format!("chronicle/{day}/160000_300/160500_300")),
            fid,
            false,
        );
        // (i) staged-removed stream directory at day depth
        write_folder_segment(
            &root.join(format!("chronicle/{day}/.removing_laptop_dl/170000_300")),
            fid,
            false,
        );

        let (counts, backfill) = scan_folder_segments(root);
        assert_eq!(counts.get(fid).copied(), Some(5), "counts={counts:?}");
        assert!(
            !backfill.contains(fid),
            "excluded past-day unsensed decoys must not trigger backfill_active"
        );

        // Removing sense.json from one kept stream flips backfill_active to true.
        std::fs::remove_file(root.join(format!(
            "chronicle/{day}/bound_folder_stream/100000_300/talents/sense.json"
        )))
        .unwrap();
        let (counts_after, backfill_after) = scan_folder_segments(root);
        assert_eq!(counts_after.get(fid).copied(), Some(5));
        assert!(backfill_after.contains(fid));
    }

    #[test]
    fn staged_removals_non_segments_and_entry_is_dir_follow_contract() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let day = "20200110";
        let fid = "fedcba9876543210fedcba9876543210";
        let stream_dir = root.join(format!("chronicle/{day}/laptop_dl"));
        std::fs::create_dir_all(&stream_dir).unwrap();

        // Live segment (counted).
        write_folder_segment(&stream_dir.join("140000_300"), fid, true);
        // Staged-removed segments (both plain and hyphenated prefix — neither counted).
        write_folder_segment(&stream_dir.join(".removing_140000_300"), fid, false);
        write_folder_segment(&stream_dir.join(".removing_abc-150000_300"), fid, false);
        // Non-segment directory (not counted).
        write_folder_segment(&stream_dir.join("notes"), fid, false);
        // Regular files at day and segment level.
        std::fs::write(root.join(format!("chronicle/{day}/daily.updated")), "1").unwrap();
        std::fs::write(stream_dir.join("stream.updated"), "1").unwrap();

        // Direct `entry_is_dir` unit checks on regular file and dir (and symlinks on Unix).
        let probe = tempfile::tempdir().unwrap();
        std::fs::create_dir(probe.path().join("real_dir")).unwrap();
        std::fs::write(probe.path().join("real_file"), "x").unwrap();

        #[cfg(unix)]
        let external = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        let expected_count = {
            use std::os::unix::fs::symlink;
            let linked_stream = external.path().join("linked_stream");
            write_folder_segment(&linked_stream.join("160000_300"), fid, true);
            symlink(
                &linked_stream,
                root.join(format!("chronicle/{day}/linked_dl")),
            )
            .unwrap();
            // Broken symlink and symlink-to-file at day and segment depth must not error or count.
            symlink(
                external.path().join("missing_target"),
                root.join(format!("chronicle/{day}/broken_stream")),
            )
            .unwrap();
            symlink(
                root.join(format!("chronicle/{day}/daily.updated")),
                root.join(format!("chronicle/{day}/file_link_stream")),
            )
            .unwrap();
            symlink(
                external.path().join("missing_seg"),
                stream_dir.join("170000_300"),
            )
            .unwrap();
            symlink(
                stream_dir.join("stream.updated"),
                stream_dir.join("180000_300"),
            )
            .unwrap();

            symlink(probe.path().join("real_dir"), probe.path().join("sym_dir")).unwrap();
            symlink(
                probe.path().join("real_file"),
                probe.path().join("sym_file"),
            )
            .unwrap();
            symlink(
                probe.path().join("does_not_exist"),
                probe.path().join("sym_broken"),
            )
            .unwrap();

            let mut results = BTreeMap::new();
            for entry in std::fs::read_dir(probe.path()).unwrap().flatten() {
                results.insert(
                    entry.file_name().to_string_lossy().into_owned(),
                    entry_is_dir(&entry),
                );
            }
            assert_eq!(results.get("real_dir"), Some(&true));
            assert_eq!(results.get("real_file"), Some(&false));
            assert_eq!(results.get("sym_dir"), Some(&true));
            assert_eq!(results.get("sym_file"), Some(&false));
            assert_eq!(results.get("sym_broken"), Some(&false));
            2_u64
        };
        #[cfg(not(unix))]
        let expected_count = {
            let mut results = BTreeMap::new();
            for entry in std::fs::read_dir(probe.path()).unwrap().flatten() {
                results.insert(
                    entry.file_name().to_string_lossy().into_owned(),
                    entry_is_dir(&entry),
                );
            }
            assert_eq!(results.get("real_dir"), Some(&true));
            assert_eq!(results.get("real_file"), Some(&false));
            1_u64
        };

        let (counts, backfill) = scan_folder_segments(root);
        assert_eq!(counts.get(fid).copied(), Some(expected_count));
        assert!(!backfill.contains(fid));
    }

    #[test]
    fn malformed_stream_registry_logs_warning_and_falls_back_to_full_scan() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let day = "20200110";
        let fid = "11111111111111111111111111111111";

        write_stream_record(
            root,
            "bound_folder_stream",
            "observer",
            Some("aa11"),
            Some("folder_111111111111"),
        );
        std::fs::write(root.join("streams/corrupt.json"), "{not-valid-json").unwrap();
        write_folder_segment(
            &root.join(format!("chronicle/{day}/bound_folder_stream/140000_300")),
            fid,
            true,
        );

        let capture = crate::test_log::capture_warnings();
        let (counts, _) = scan_folder_segments(root);
        let warnings = capture.take();
        assert_eq!(counts.get(fid).copied(), Some(1));
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("failed to list stream records for skip set")),
            "expected warning on malformed stream registry, got: {warnings:?}"
        );
    }
}
