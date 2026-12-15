// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_journal_io::readers::read_health_log_with_report;

use crate::{FoldRead, HealthError, HealthLogSource, RunLogRecord};

pub(crate) fn read_day_records<S: HealthLogSource>(
    source: &S,
    day: &str,
) -> Result<FoldRead<Vec<RunLogRecord>>, HealthError> {
    let mut paths = source.health_log_paths(day)?;
    paths.sort();
    let mut records: Vec<RunLogRecord> = Vec::new();
    let mut malformed_line_count = 0;
    for path in paths {
        let report = read_health_log_with_report::<RunLogRecord>(&path)?;
        malformed_line_count += report.malformed_line_count;
        records.extend(report.records.into_iter().map(|record| record.value));
    }
    records.sort_by_key(|record| record.ts);
    Ok(FoldRead {
        value: records,
        malformed_line_count,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use solstone_core_journal_io::{
        JournalRoot,
        operational_log::{OplogFormat, create_oplog_at},
    };

    use crate::{FilesystemHealthLogSource, read_pending_facet_routing};

    #[test]
    fn torn_oplog_preserves_pending_work_and_complete_events() {
        let root = tempfile::tempdir().unwrap();
        let source = FilesystemHealthLogSource::new(root.path());
        let opened = jiff::civil::date(2025, 1, 1)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap();
        let mut log = create_oplog_at(
            JournalRoot::open(root.path()).unwrap(),
            "think",
            "segment",
            OplogFormat::Jsonl,
            &opened,
        )
        .unwrap();
        let dir = root.path().join("chronicle/20250101/health");
        let path = dir.join(log.leaf_name());
        log.write_all(b"{\"ts\":1,\"event\":\"facet.routing_pending\",\"segment\":\"a\"}\n")
            .unwrap();
        drop(log);
        let prefix = fs::read(&path).unwrap();
        let resolved = br#"{"ts":2,"event":"facet.routing_resolved","segment":"a"}"#;
        let entries = || {
            fs::read_dir(&dir)
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect::<std::collections::BTreeSet<_>>()
        };
        let original = entries();
        for (tail, pending, malformed) in [
            (&b"\0\0"[..], 1, 0),
            (b"{\"ts\":2,\"event\":", 1, 0),
            (b"{\"ts\":2,\"event\":\"facet.routing_resolved\",\"segment\":\"a\",\"detail\":\"\xe2\x82\0", 1, 0),
            (resolved, 0, 0),
            (&[&resolved[..], b"\0\0"].concat(), 0, 0),
            (b"{\"ts\":2}", 1, 1),
            (b"{bad", 1, 1),
            (b"[", 1, 1),
            (b"{\"event\":\"\xff", 1, 1),
            (br#"{"event":"\uX"}"#, 1, 1),
            (br#"{"event":"\u0"#, 1, 0),
            (br#"{"event":"\\uX"#, 1, 0),
            (b"{\"ts\":\n\0\0", 1, 1),
            (b"\0\n", 1, 1),
        ] {
            let bytes = [&prefix[..], tail].concat();
            fs::write(&path, &bytes).unwrap();
            for _ in 0..2 {
                let result = read_pending_facet_routing(&source, "20250101").unwrap();
                assert_eq!(result.malformed_line_count, malformed, "{tail:?}");
                assert_eq!(result.value.len(), pending, "{tail:?}");
            }
            assert_eq!(fs::read(&path).unwrap(), bytes);
            assert_eq!(entries(), original);
        }

        let other = create_oplog_at(
            JournalRoot::open(root.path()).unwrap(),
            "think",
            "daily",
            OplogFormat::Jsonl,
            &opened,
        )
        .unwrap();
        let other_path = dir.join(other.leaf_name());
        drop(other);
        let mut mismatched = fs::read(&other_path).unwrap();
        mismatched.extend_from_slice(b"\0\0");
        fs::write(&path, mismatched).unwrap();
        fs::write(dir.join("other.jsonl"), b"{\"ts\":").unwrap();
        let result = read_pending_facet_routing(&source, "20250101").unwrap();
        assert_eq!(result.malformed_line_count, 3);
    }
}
