// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal may still write where a segment was removed.
//!
//! It keeps a log in each segment of how far it got with it, and hears of that
//! after the fact. So a line can come in just after the owner removed the
//! segment, beside the tombstone. It says nothing the segment that arrives
//! there next could be read by. Every other row of such a log can: what arrived
//! and from which device, how it was filed, which originals were deleted.

use std::path::Path;

use serde_json::{Map, Value};

use crate::body_only::EVENTS_FILE;

/// A log of late lines is a few rows long.
const LARGEST: usize = 1 << 20;

/// The rows no reader takes anything from, and all they can say.
const PROGRESS: [(&str, &[&str], &[&str]); 2] = [
    (
        "observe",
        &["observed"],
        &["batch", "duration", "error", "errors", "note"],
    ),
    (
        "think",
        &["started", "status", "talent_started", "completed"],
        &[
            "agents_completed",
            "agents_total",
            "count",
            "current_agents",
            "density",
            "duration_ms",
            "failed",
            "failed_names",
            "groups",
            "mode",
            "name",
            "nonblocking_failed",
            "nonblocking_failed_names",
            "success",
            "use_id",
        ],
    ),
];

/// Whether the log in `segment_dir` holds nothing but late lines about this
/// segment. Anything else is not: a link, a line cut short, a row or a field
/// that isn't known here.
pub(crate) fn only_late_lines(segment_dir: &Path) -> bool {
    let Some(contents) = read(segment_dir) else {
        return false;
    };
    let Some(lines) = contents.strip_suffix(b"\n") else {
        return false;
    };
    lines.split(|byte| *byte == b'\n').all(|line| {
        serde_json::from_slice::<Map<String, Value>>(line)
            .is_ok_and(|row| is_progress(&row) && is_about(&row, segment_dir))
    })
}

fn read(segment_dir: &Path) -> Option<Vec<u8>> {
    let parent = std::path::absolute(segment_dir.parent()?).ok()?;
    let root = solstone_core_journal_io::JournalRoot::open(&parent).ok()?;
    let log = Path::new(segment_dir.file_name()?).join(EVENTS_FILE);
    let read = solstone_core_journal_io::read_relative_file_bounded(&root, &log, LARGEST);
    Some(read.ok()??.bytes)
}

fn is_progress(row: &Map<String, Value>) -> bool {
    let text = |name| row.get(name).and_then(Value::as_str);
    PROGRESS.iter().any(|(tract, events, fields)| {
        text("tract") == Some(tract)
            && text("event").is_some_and(|event| events.contains(&event))
            && row.keys().all(|name| {
                matches!(
                    name.as_str(),
                    "tract" | "event" | "ts" | "day" | "stream" | "segment"
                ) || fields.contains(&name.as_str())
            })
    })
}

fn is_about(row: &Map<String, Value>, segment_dir: &Path) -> bool {
    let text = |name| row.get(name).and_then(Value::as_str);
    let (Some(day), Some(segment)) = (text("day"), text("segment")) else {
        return false;
    };
    let day = Path::new("chronicle").join(day);
    let place = match row.get("stream") {
        None => day.join(segment),
        Some(Value::String(stream)) => day.join(stream).join(segment),
        Some(_) => return false,
    };
    segment_dir.ends_with(place)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;
    use crate::segment_dir::{Arrival, reclaim_beside_late_log, reclaim_for_arrival, reclaimable};
    use crate::test_support::TempDir;

    const PLACE: &str = "chronicle/20260407/import.daylio/091500_300";

    fn observed() -> Value {
        json!({"tract": "observe", "event": "observed", "ts": 1, "segment": "091500_300",
               "day": "20260407", "stream": "import.daylio", "batch": true})
    }

    fn with(row: Value, field: &str, value: Value) -> Value {
        let mut row = row;
        row[field] = value;
        row
    }

    /// A removed segment with `log` beside its tombstone.
    fn removed(place: &str, log: &str) -> (TempDir, PathBuf) {
        let root = TempDir::new();
        let dir = root.path().join(place);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("tombstone.json"), "{}").unwrap();
        fs::write(dir.join(EVENTS_FILE), log).unwrap();
        (root, dir)
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Refused both ways, with nothing touched.
    fn stays(dir: &Path, case: &str) {
        let before = names(dir);
        assert!(!reclaimable(dir).unwrap(), "{case}");
        assert_eq!(
            reclaim_beside_late_log(dir).unwrap(),
            Arrival::Removing,
            "{case}"
        );
        assert_eq!(names(dir), before, "{case}");
    }

    #[test]
    fn a_place_with_only_late_lines_is_free_again_and_keeps_its_log() {
        let started = json!({"tract": "think", "event": "started", "ts": 2, "mode": "segment",
            "segment": "091500_300", "day": "20260407", "stream": "import.daylio",
            "count": 1, "groups": 1});
        for log in [
            format!("{}\n", observed()),
            format!("{}\n{started}\n", observed()),
        ] {
            let (_root, dir) = removed(PLACE, &log);
            assert!(reclaimable(&dir).unwrap(), "{log}");
            assert_eq!(names(&dir), [EVENTS_FILE, "tombstone.json"], "{log}");
            assert_eq!(
                reclaim_beside_late_log(&dir).unwrap(),
                Arrival::Reclaimed,
                "{log}"
            );
            assert_eq!(names(&dir), [EVENTS_FILE]);
            assert_eq!(fs::read_to_string(dir.join(EVENTS_FILE)).unwrap(), log);
        }
    }

    #[test]
    fn a_place_without_a_stream_is_matched_by_its_day() {
        let mut row = observed();
        row.as_object_mut().unwrap().remove("stream");
        let (_root, dir) = removed("chronicle/20260407/091500_300", &format!("{row}\n"));
        assert!(reclaimable(&dir).unwrap());
        let (_root, dir) = removed(PLACE, &format!("{row}\n"));
        stays(&dir, "a line about a place without a stream");
    }

    /// Who needs the folder empty is told so before the tombstone goes.
    #[test]
    fn an_arrival_that_needs_the_folder_empty_is_still_refused() {
        let (_root, dir) = removed(PLACE, &format!("{}\n", observed()));
        assert_eq!(reclaim_for_arrival(&dir).unwrap(), Arrival::Removing);
        assert_eq!(names(&dir), [EVENTS_FILE, "tombstone.json"]);
    }

    /// A window of body records with a log beside them counts as older content.
    #[test]
    fn a_body_window_stays_removed_beside_a_late_line() {
        for stream in ["import.apple_health", "import.strava"] {
            let row = with(observed(), "stream", json!(stream));
            let place = PLACE.replace("import.daylio", stream);
            let (_root, dir) = removed(&place, &format!("{row}\n"));
            stays(&dir, stream);
            fs::remove_file(dir.join(EVENTS_FILE)).unwrap();
            assert!(reclaimable(&dir).unwrap(), "{stream}");
        }
    }

    #[test]
    fn a_log_that_says_anything_else_stays_with_its_tombstone() {
        let late = observed();
        let row = |tract: &str, event: &str| {
            with(
                with(observed(), "tract", json!(tract)),
                "event",
                json!(event),
            )
        };
        let line = |row: Value| format!("{row}\n");
        let after = |row: Value| format!("{late}\n{row}\n");
        let device = json!({"record_type": "device_ingest", "record_version": 1,
            "outcome": "accepted", "protocol_version": 3, "cid": "sha256:a", "source": "",
            "stream": "import.daylio", "day": "20260407", "segment": "091500_300",
            "files": [], "meta": {}});
        for (case, log) in [
            ("nothing", String::new()),
            ("an empty line", "\n".to_owned()),
            ("a line cut short", late.to_string()),
            ("no row", "[]\n".to_owned()),
            ("damage after a late line", format!("{late}\n{{\"tract\"\n")),
            ("how it was filed", line(row("observe", "observing"))),
            ("what was heard", line(row("observe", "transcribed"))),
            (
                "a deleted original",
                after(row("retention", "original_deleted")),
            ),
            ("an upload", after(row("retention", "original_uploaded"))),
            ("what a device sent", after(device)),
            (
                "another part of the journal",
                line(row("importer", "observed")),
            ),
            ("an event of another tract", line(row("think", "observed"))),
            ("an event nobody knows", line(row("think", "imagined"))),
            (
                "a field nobody knows",
                line(with(observed(), "meta", json!({}))),
            ),
            (
                "a field of another tract",
                line(with(observed(), "use_id", json!("1"))),
            ),
            (
                "another day",
                line(with(observed(), "day", json!("20260408"))),
            ),
            (
                "another stream",
                line(with(observed(), "stream", json!("import.oura"))),
            ),
            (
                "no stream it can name",
                line(with(observed(), "stream", json!(null))),
            ),
            (
                "another segment",
                line(with(observed(), "segment", json!("091600_300"))),
            ),
            ("no segment", line(with(observed(), "segment", json!(null)))),
        ] {
            let (_root, dir) = removed(PLACE, &log);
            stays(&dir, case);
        }
        let (_root, dir) = removed(PLACE, &line(late.clone()).repeat(LARGEST / 100));
        stays(&dir, "more than late lines come to");
    }

    #[test]
    fn a_late_log_beside_anything_else_stays_with_its_tombstone() {
        let log = format!("{}\n", observed());
        let (_root, dir) = removed(PLACE, &log);
        fs::write(dir.join("note_transcript.md"), "a note").unwrap();
        stays(&dir, "a note");

        // A removal under way keeps its place, with a log or without one.
        for log in [Some(&log), None] {
            let (_root, dir) = removed(PLACE, "");
            match log {
                Some(log) => fs::write(dir.join(EVENTS_FILE), log).unwrap(),
                None => fs::remove_file(dir.join(EVENTS_FILE)).unwrap(),
            }
            fs::create_dir(dir.with_file_name(".removing_091500_300")).unwrap();
            stays(&dir, "a removal under way");
            assert_eq!(reclaim_for_arrival(&dir).unwrap(), Arrival::Removing);
        }

        let (_root, dir) = removed(PLACE, "");
        fs::remove_file(dir.join(EVENTS_FILE)).unwrap();
        fs::create_dir(dir.join(EVENTS_FILE)).unwrap();
        stays(&dir, "a folder by that name");

        #[cfg(unix)]
        {
            let (root, dir) = removed(PLACE, "");
            let elsewhere = root.path().join("elsewhere.jsonl");
            fs::write(&elsewhere, &log).unwrap();
            fs::remove_file(dir.join(EVENTS_FILE)).unwrap();
            std::os::unix::fs::symlink(&elsewhere, dir.join(EVENTS_FILE)).unwrap();
            stays(&dir, "a link");
        }
    }
}
