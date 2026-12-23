// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The archive record as releases through 2.0.41 wrote it. Nothing that ships
//! writes it any more, but journals still hold it, so tests make some to check
//! that it reads. `tests/fixtures/offload-ledger-v1.jsonl` is that writer's own
//! output, and pins this one to it.

use std::path::Path;

use solstone_core_journal_io::append_jsonl;
use solstone_core_retention::archive_catalog::OffloadFile;

pub fn append_v1_archive(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    snapshot_id: &str,
    files: &[OffloadFile],
    time: u64,
) -> Result<(), String> {
    let record = serde_json::json!({"event_kind":"offload","time":time,"day":day,"stream":stream,"segment":segment,"snapshot_id":snapshot_id,"files":files});
    append_jsonl(super::ledger_path_for_day(journal, day)?, &record)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use solstone_core_backup::EarlierOffload;

    use super::super::{catalog_day, earlier_offload, summarize_journal};
    use super::*;

    const DAY: &str = "20260101";
    /// Two recordings archived, then the first brought back.
    const SAMPLE: &str = include_str!("../../tests/fixtures/offload-ledger-v1.jsonl");

    fn file(name: &str, bytes: u64, digit: &str) -> OffloadFile {
        OffloadFile {
            name: name.into(),
            bytes,
            sha256: digit.repeat(64),
        }
    }

    #[test]
    fn records_from_older_releases_still_read() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("health/offload")).unwrap();
        let ledger = super::super::ledger_path_for_day(journal.path(), DAY).unwrap();
        fs::write(&ledger, SAMPLE).unwrap();

        let day = catalog_day(journal.path(), DAY).unwrap();
        assert!(!day.degraded());
        assert_eq!(day.segments.len(), 2);
        let segment = |stream: &str| day.segments.iter().find(|s| s.stream == stream).unwrap();
        let back = segment("_default");
        assert!(back.active.is_empty());
        assert_eq!(back.history.len(), 1);
        assert_eq!(back.history[0].files.len(), 2);
        let away = segment("field.audio");
        assert_eq!(away.active.len(), 1);
        assert_eq!(away.active[0].snapshot_id, "0123abcd");
        assert_eq!(away.active[0].file, file("audio.flac", 11, "c"));
        assert!(away.active[0].repository_id.is_none());

        let journal_summary = summarize_journal(journal.path());
        assert_eq!(journal_summary.offloaded_segments, 1);
        assert_eq!(journal_summary.offloaded_file_count, 1);
        assert_eq!(journal_summary.offloaded_bytes, 11);
        assert_eq!(journal_summary.skipped_records, 0);
        assert_eq!(
            earlier_offload(journal.path()),
            Some(EarlierOffload {
                time: 1_767_229_200,
                files: 1,
                bytes: 11,
            })
        );
        assert_eq!(fs::read_to_string(&ledger).unwrap(), SAMPLE);
    }

    #[test]
    fn the_records_tests_make_are_the_ones_older_releases_wrote() {
        let journal = tempfile::tempdir().unwrap();
        append_v1_archive(
            journal.path(),
            DAY,
            "_default",
            "010000_300",
            &"1".repeat(64),
            &[
                file("audio.flac", 7, "a"),
                file("center_DP-3_screen.webm", 4096, "b"),
            ],
            1_767_225_600,
        )
        .unwrap();
        append_v1_archive(
            journal.path(),
            DAY,
            "field.audio",
            "020000_300",
            "0123abcd",
            &[file("audio.flac", 11, "c")],
            1_767_229_200,
        )
        .unwrap();
        let ledger = super::super::ledger_path_for_day(journal.path(), DAY).unwrap();
        let archives = SAMPLE
            .lines()
            .take(2)
            .map(|l| format!("{l}\n"))
            .collect::<String>();
        assert_eq!(fs::read_to_string(ledger).unwrap(), archives);
    }
}
