// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

use super::*;

const STREAM: &str = "laptop_folder_0123456789ab";
const RECOGNIZED: &str = "text recognized from your screens.\n\n## 00:07 · code\n- let x \\= 1\n";

struct Journal(tempfile::TempDir);

impl Journal {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("journal root");
        fs::create_dir_all(root.path().join("streams")).expect("streams");
        for (name, source) in [(STREAM, "folder_0123456789ab"), ("laptop", "screen")] {
            let record = serde_json::json!({
                "name": name, "type": "observer", "source": source,
                "created_at": 1, "last_day": "20260301", "last_segment": "090000_300", "seq": 1,
            });
            fs::write(
                root.path().join(format!("streams/{name}.json")),
                record.to_string(),
            )
            .expect("stream record");
        }
        Self(root)
    }

    fn talents(&self, stream: &str, segment: &str) -> PathBuf {
        // Joined one name at a time: Windows locks a segment only by a path with no "/" in it.
        let mut dir = self.0.path().to_path_buf();
        dir.extend(["chronicle", "20260301", stream, segment, "talents"]);
        fs::create_dir_all(&dir).expect("talents");
        dir
    }

    /// A segment as an earlier version stored it: one line per event.
    fn old_segment(&self, stream: &str, segment: &str, tail: &str) -> PathBuf {
        let talents = self.talents(stream, segment);
        let events: Vec<_> = (0..12)
            .map(|n| {
                serde_json::json!({
                    "key": n.to_string(), "event": "added", "path": format!("set/{n}.svg"),
                    "at": "2026-03-01T09:00:01Z", "at_ms": 1_772_355_601_000_i64,
                    "offset_ms": 1_000, "size": 1_000, "modified_at_ms": 1_772_355_601_000_i64,
                })
            })
            .collect();
        self.record(&talents, &events);
        let lines: String = (0..12)
            .map(|n| format!("- Added set\\/{n}\\.svg \\(1 KB\\)\n"))
            .collect();
        let folder = format!("## 00:01 · Folder: Documents\n{lines}");
        let text = if tail.is_empty() {
            folder
        } else {
            format!("{folder}\n{tail}")
        };
        fs::write(talents.join("screen_text.md"), text).expect("old text");
        talents
    }

    fn record(&self, talents: &Path, events: &[serde_json::Value]) {
        let record = serde_json::json!({
            "v": 1, "folder_id": "docs", "folder_name": "Documents", "events": events,
        });
        fs::write(talents.join(FOLDER_ACTIVITY_FILE), record.to_string()).expect("record");
    }

    fn refresh(&self) -> FolderTextReport {
        refresh_folder_text(self.0.path(), &|| Ok(())).expect("refresh")
    }
}

fn text(talents: &Path) -> String {
    fs::read_to_string(talents.join("screen_text.md")).expect("text")
}

#[test]
fn old_lines_are_rendered_again_once_and_recognized_text_stays() {
    let journal = Journal::new();
    let mixed = journal.old_segment(STREAM, "090000_300", RECOGNIZED);
    let alone = journal.old_segment(STREAM, "091000_300", "");
    let other = journal.old_segment("laptop", "090000_300", "");
    let record = fs::read(mixed.join(FOLDER_ACTIVITY_FILE)).unwrap();
    let untouched = text(&other);

    let report = journal.refresh();
    assert_eq!((report.rewritten, report.busy, report.failed), (2, 0, 0));
    for talents in [&mixed, &alone] {
        assert_eq!(text(talents).matches("- last changed 12 files").count(), 1);
        assert!(!text(talents).contains("Added"));
    }
    assert!(text(&mixed).ends_with(&format!("\n{RECOGNIZED}")));
    assert_eq!(fs::read(mixed.join(FOLDER_ACTIVITY_FILE)).unwrap(), record);
    assert_eq!(text(&other), untouched);

    let queue = solstone_core_indexer_todo::root(journal.0.path());
    let mut queued: Vec<String> = solstone_core_indexer_todo::entry_paths(&queue)
        .expect("index queue")
        .iter()
        .map(|path| {
            let entry = solstone_core_indexer_todo::read_entry(path, false).expect("entry");
            entry.expect("a current entry").key
        })
        .collect();
    queued.sort();
    assert_eq!(
        queued,
        ["090000_300", "091000_300"]
            .map(|segment| format!("20260301/{STREAM}/{segment}/talents/screen_text.md"))
    );
    // Nothing tells the day it has new content.
    assert!(!journal.0.path().join("chronicle/20260301/health").exists());

    assert_eq!(journal.refresh(), FolderTextReport::default());
}

#[test]
fn a_segment_being_written_waits_for_the_next_run() {
    let journal = Journal::new();
    let talents = journal.old_segment(STREAM, "090000_300", "");
    let before = text(&talents);
    let held = SegmentMutation::acquire(talents.parent().unwrap(), LockOptions::default()).unwrap();
    assert_eq!(journal.refresh().busy, 1);
    assert_eq!(text(&talents), before);
    drop(held);
    assert_eq!(journal.refresh().rewritten, 1);
}

#[test]
fn an_empty_or_damaged_record_never_costs_the_lines_that_are_there() {
    let journal = Journal::new();
    let empty = journal.old_segment(STREAM, "090000_300", "");
    journal.record(&empty, &[]);
    let damaged = journal.old_segment(STREAM, "091000_300", "");
    fs::write(damaged.join(FOLDER_ACTIVITY_FILE), "{").unwrap();
    let before = (text(&empty), text(&damaged));
    let report = journal.refresh();
    assert_eq!((report.rewritten, report.failed), (0, 1));
    assert_eq!((text(&empty), text(&damaged)), before);
}

#[test]
fn it_stops_between_segments_when_asked() {
    let journal = Journal::new();
    for segment in ["090000_300", "091000_300", "092000_300"] {
        journal.old_segment(STREAM, segment, "");
    }
    let asked = Cell::new(0);
    let report = refresh_folder_text(journal.0.path(), &|| {
        asked.set(asked.get() + 1);
        if asked.get() > 1 {
            Err("stop".to_owned())
        } else {
            Ok(())
        }
    })
    .unwrap();
    assert_eq!(report.rewritten, 1);
}

#[test]
fn a_finished_segment_stays_finished_and_an_unfinished_one_stays_owed() {
    let journal = Journal::new();
    let root = journal.0.path();
    let finished = journal.old_segment(STREAM, "090000_300", RECOGNIZED);
    let owed = journal.old_segment(STREAM, "091000_300", "");
    let segment = |talents: &Path| talents.parent().unwrap().to_path_buf();
    for talents in [&finished, &owed] {
        segment_publication::publish(root, &segment(talents), Some(7), |_, _| Ok(())).unwrap();
    }
    fs::write(owed.join("work.md"), "written since").unwrap();
    let current =
        |talents: &Path| segment_publication::is_current(root, &segment(talents), Some(7)).unwrap();
    assert!(current(&finished));
    assert!(!current(&owed));
    assert_eq!(journal.refresh().rewritten, 2);
    assert!(current(&finished));
    assert!(!current(&owed));
}

#[test]
fn text_the_index_was_not_told_about_leaves_the_segment_owed() {
    let journal = Journal::new();
    let root = journal.0.path();
    let talents = journal.old_segment(STREAM, "090000_300", "");
    let segment = talents.parent().unwrap();
    segment_publication::publish(root, segment, Some(7), |_, _| Ok(())).unwrap();
    fs::create_dir_all(root.join("indexer")).unwrap();
    fs::write(root.join("indexer/todo"), "blocked").unwrap();
    assert_eq!(journal.refresh().rewritten, 1);
    assert!(!segment_publication::is_current(root, segment, Some(7)).unwrap());
}

#[test]
fn daily_housekeeping_runs_it() {
    let journal = Journal::new();
    let talents = journal.old_segment(STREAM, "090000_300", "");
    crate::bodies::self_heal::run_self_heal_checked(journal.0.path(), "20260302", 0, &|| Ok(()));
    assert!(text(&talents).contains("- last changed 12 files"));
}

#[cfg(unix)]
#[test]
fn what_cannot_be_read_does_not_stop_the_days_after_it() {
    use std::os::unix::fs::PermissionsExt;
    let journal = Journal::new();
    let talents = journal.old_segment(STREAM, "090000_300", "");
    let shut = journal
        .0
        .path()
        .join(format!("chronicle/20260228/{STREAM}"));
    fs::create_dir_all(&shut).unwrap();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    let report = journal.refresh();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!((report.rewritten, report.failed), (1, 1));
    assert!(report.first_failure.unwrap().contains(STREAM));
    assert!(text(&talents).contains("- last changed 12 files"));
}
