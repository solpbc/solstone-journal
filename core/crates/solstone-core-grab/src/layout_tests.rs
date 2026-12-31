// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A segment sits in a stream folder or directly in its day. These hold every
//! step of a request to the folder the segment is really in.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_journal_io::paths::{PathOrDay, SegmentLayout, read_day_segments};
use solstone_core_removals::{Action, Surface, Unit};
use solstone_core_trash::{Change, Hold, Item, Kind};
use tempfile::{TempDir, tempdir};

use crate::reader::{available_streams, stream_segments};
use crate::{GrabFailure, GrabRequest, RecordingDiagnostics, run};

const DAY: &str = "20250103";
const AT: &str = "090000_300";

struct Journal(TempDir);

impl Journal {
    fn new() -> Self {
        let journal = Self(tempdir().unwrap());
        fs::create_dir_all(journal.day()).unwrap();
        journal
    }

    fn day(&self) -> PathBuf {
        self.0.path().join("chronicle").join(DAY)
    }

    /// A folder under the day with one screen in it, called `screen`.
    fn screen(&self, folder: &str, screen: &str) -> PathBuf {
        let path = self.day().join(folder);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join(format!("{screen}_screen.jsonl")),
            "{\"raw\":\"video.mp4\"}\n{\"frame_id\":1,\"timestamp\":0}\n",
        )
        .unwrap();
        path
    }

    fn grab(&self, tokens: &[&str]) -> Result<Value, GrabFailure> {
        let request = GrabRequest {
            tokens: tokens.iter().map(|&token| token.to_owned()).collect(),
            ..GrabRequest::default()
        };
        run(self.0.path(), request, &mut RecordingDiagnostics::default())
            .map(|output| output.payload)
    }

    /// One column of what a listing shows.
    fn list(&self, tokens: &[&str]) -> Vec<String> {
        let (rows, key) = [
            ("days", "day"),
            ("streams", "stream"),
            ("segments", "segment"),
            ("screens", "screen"),
            ("frames", "frame_id"),
        ][tokens.len()];
        let payload = self.grab(tokens).unwrap();
        (payload["data"][rows].as_array().unwrap().iter())
            .map(|row| match &row[key] {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            })
            .collect()
    }

    /// What a refused request offers instead.
    fn offered(&self, tokens: &[&str]) -> Vec<String> {
        match self.grab(tokens) {
            Err(GrabFailure::Runtime(message)) => (message.lines())
                .filter_map(|line| line.strip_prefix("  ").map(str::to_owned))
                .collect(),
            other => panic!("{tokens:?} should be refused: {other:?}"),
        }
    }
}

#[test]
fn a_stream_folder_named_default_still_answers_from_itself() {
    let journal = Journal::new();
    journal.screen("_default/090000_300", "kept");
    assert_eq!(journal.list(&[]), [DAY]);
    assert_eq!(journal.list(&[DAY]), ["_default"]);
    assert_eq!(journal.list(&[DAY, "_default"]), [AT]);
    assert_eq!(journal.list(&[DAY, "_default", AT]), ["kept"]);
    assert_eq!(journal.list(&[DAY, "_default", AT, "kept"]), ["1"]);
    let screens = journal.grab(&[DAY, "_default", AT]).unwrap();
    assert_eq!(
        screens["data"]["screens"][0]["jsonl"],
        "20250103/_default/090000_300/kept_screen.jsonl"
    );
}

#[test]
fn a_segment_in_both_places_opens_the_one_with_screens_or_neither() {
    let journal = Journal::new();
    let direct = journal.day().join(AT);
    let named = journal.day().join("_default").join(AT);
    fs::create_dir_all(&direct).unwrap();
    fs::create_dir_all(&named).unwrap();
    // Neither has any, so this answers as it did: an empty list.
    assert!(journal.list(&[DAY, "_default", AT]).is_empty());

    journal.screen(AT, "direct");
    assert_eq!(journal.list(&[DAY, "_default", AT]), ["direct"]);
    fs::remove_dir_all(&direct).unwrap();
    fs::create_dir_all(&direct).unwrap();
    journal.screen("_default/090000_300", "named");
    assert_eq!(journal.list(&[DAY, "_default", AT]), ["named"]);

    // Both do. The list shows both under one stream, and neither opens alone.
    journal.screen(AT, "direct");
    journal.screen("100000_300", "next");
    assert_eq!(journal.list(&[DAY]), ["_default"]);
    assert_eq!(journal.list(&[DAY, "_default"]), [AT, AT, "100000_300"]);
    let folders = [&direct, &named].map(|path| path.display().to_string());
    for tokens in [
        &[DAY, "_default", AT][..],
        &[DAY, "_default", AT, "direct"],
        &[DAY, "_default", AT, "named", "1"],
    ] {
        assert_eq!(journal.offered(tokens), folders);
    }
    assert_eq!(journal.list(&[DAY, "_default", "100000_300"]), ["next"]);
}

#[test]
fn only_a_segment_opens_directly_from_the_day() {
    let journal = Journal::new();
    journal.screen("work/090000_300", "work");
    fs::create_dir_all(journal.day().join("health")).unwrap();
    // No segment sits directly in the day yet, so there is no such stream.
    assert_eq!(journal.offered(&[DAY, "_default"]), ["work"]);
    assert_eq!(journal.offered(&[DAY, "_default", AT]), ["work"]);

    journal.screen("080000_300", "early");
    let elsewhere = "../20250104/work/090000_300";
    journal.screen(elsewhere, "elsewhere");
    for name in [
        "work",
        "health",
        AT,
        "093000_300_summary",
        ".",
        "",
        elsewhere,
    ] {
        assert_eq!(journal.offered(&[DAY, "_default", name]), ["080000_300"]);
    }
    for name in ["080000_300", "missing"] {
        assert_eq!(journal.offered(&[DAY, name]), ["_default", "work"]);
    }
}

#[test]
fn a_name_no_file_can_have_is_one_that_is_not_there() {
    let journal = Journal::new();
    journal.screen("work/090000_300", "work");
    let long = "x".repeat(5_000);
    assert_eq!(journal.offered(&[&long]), [DAY]);
    assert_eq!(journal.offered(&[DAY, &long]), ["work"]);
    assert_eq!(journal.offered(&[DAY, "work", &long]), [AT]);
}

#[test]
fn grab_finds_the_segments_the_journal_finds() {
    let journal = Journal::new();
    for folder in [
        "080000_300",
        "090000_300",
        "_default/070000_300",
        "_default/090000_300",
        "work/090000_300",
        "work/110000_300",
    ] {
        journal.screen(folder, "seen");
    }
    fs::create_dir_all(journal.day().join("health/120000_300")).unwrap();
    // Names that hold a key without being one, and a time that can't be.
    let not_segments = ["093000_300_summary", "250000_300"];
    for folder in not_segments {
        journal.screen(folder, "skipped");
    }

    let day = journal.day();
    let mut grabbed = Vec::new();
    for stream in available_streams(&day).unwrap() {
        for (_, place) in stream_segments(&day, &stream).unwrap() {
            grabbed.push((place.path, place.layout == SegmentLayout::Direct));
        }
    }
    grabbed.sort();
    let read = read_day_segments(journal.0.path(), PathOrDay::Day(DAY), |_| true).unwrap();
    assert!(read.unread.is_empty());
    let mut expected: Vec<_> = (read.segments.iter())
        .map(|segment| segment.path().to_path_buf())
        .filter(|path| !not_segments.iter().any(|name| path.ends_with(name)))
        .map(|path| {
            let direct = path.parent() == Some(day.as_path());
            (path, direct)
        })
        .collect();
    expected.sort();
    assert_eq!(grabbed.len(), 6);
    assert_eq!(grabbed, expected);
}

#[test]
fn a_name_that_only_holds_a_key_is_no_stream_and_makes_no_default() {
    let journal = Journal::new();
    journal.screen("093000_300_summary", "skipped");
    journal.screen("250000_300", "skipped");
    assert!(journal.list(&[]).is_empty());
    assert!(journal.list(&[DAY]).is_empty());
    assert!(journal.offered(&[DAY, "_default"]).is_empty());
}

#[test]
fn a_segment_opens_only_from_a_day() {
    let journal = Journal::new();
    let outside = journal.0.path().join("work").join(AT);
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("screen.jsonl"), "{\"frame_id\":1}\n").unwrap();
    for stream in ["work", "work/../work"] {
        let refused = journal.grab(&["..", stream, AT]).unwrap_err();
        assert!(refused.to_string().contains("YYYYMMDD"), "{refused}");
    }
}

/// Before each monitor had its own video, one file covered them all and gave a
/// frame's number once for each.
#[test]
fn a_frame_number_repeated_for_each_monitor_is_listed_each_time_and_opens() {
    let journal = Journal::new();
    let path = journal.day().join(AT);
    fs::create_dir_all(&path).unwrap();
    let row = |id: i64, monitor: &str| json!({"frame_id": id, "timestamp": id, "monitor": monitor});
    let rows = [
        json!({"raw": "screen.webm"}),
        row(1, "0"),
        row(1, "1"),
        row(2, "1"),
    ];
    let rows: String = rows.iter().map(|row| format!("{row}\n")).collect();
    fs::write(path.join("screen.jsonl"), rows).unwrap();
    let screen = [DAY, "_default", AT, "screen"];
    assert_eq!(journal.list(&screen), ["1", "1", "2"]);
    let [day, stream, segment, name] = screen;
    let frame = journal.grab(&[day, stream, segment, name, "1"]).unwrap();
    assert_eq!(frame["data"]["frame"]["frame_id"], 1);
}

/// Moves files to the trash without asking anything about them.
struct AnyOriginal;

impl Hold for AnyOriginal {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

impl Kind for AnyOriginal {
    fn handles(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Originals { .. })
    }

    fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
        Ok(Box::new(Self))
    }

    fn present(&self, journal: &Path, path: &str) -> bool {
        journal.join("chronicle").join(path).exists() || journal.join(path).exists()
    }

    fn references(&self, _: &Path, _: &Item, _: Change, _: &[String]) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn a_video_in_the_trash_is_found_by_the_folder_it_left() {
    for (kept, trashed) in [(AT, "_default/090000_300"), ("_default/090000_300", AT)] {
        let journal = Journal::new();
        // Only one folder has screens each time, so each can be opened.
        for (folder, in_trash) in [(kept, false), (trashed, true)] {
            let path = journal.screen(folder, "main");
            fs::write(path.join("video.mp4"), b"video").unwrap();
            let deleted = json!({"tract": "retention", "event": "original_deleted", "ts": 1,
                "name": "video.mp4", "class": "owner_raw_release"});
            fs::write(path.join("events.jsonl"), format!("{deleted}\n")).unwrap();
            if in_trash {
                let unit = Unit::Originals {
                    day: DAY.into(),
                    stream: "_default".into(),
                    segment: AT.into(),
                    files: vec!["video.mp4".into()],
                };
                solstone_core_trash::detach(
                    journal.0.path(),
                    &AnyOriginal,
                    unit,
                    Action::OriginalsRelease,
                    Surface::Cli,
                    vec![format!("chronicle/{DAY}/{folder}/video.mp4")],
                )
                .unwrap();
            }
            let _ = fs::remove_file(path.join("video.mp4"));
        }
        let status = |screens_in: &str, without: &str| {
            let hidden = journal.day().join(without).join("main_screen.jsonl");
            let rows = fs::read(&hidden).unwrap();
            fs::remove_file(&hidden).unwrap();
            let payload = journal.grab(&[DAY, "_default", AT]).unwrap();
            fs::write(&hidden, rows).unwrap();
            let screen = payload["data"]["screens"][0].clone();
            assert!(
                (screen["jsonl"].as_str().unwrap()).starts_with(&format!("{DAY}/{screens_in}/"))
            );
            screen["status"].as_str().unwrap().to_owned()
        };
        assert_eq!(
            status(trashed, kept),
            "analyzed; the original video is in the trash"
        );
        assert_eq!(
            status(kept, trashed),
            "analyzed; you deleted the original video"
        );
    }
}

#[cfg(unix)]
mod links_and_permissions {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;

    fn mode(path: &Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    fn failed_at(result: Result<Value, GrabFailure>) -> PathBuf {
        match result {
            Err(GrabFailure::Io { path, .. }) => path,
            other => panic!("should name what it couldn't look at: {other:?}"),
        }
    }

    #[test]
    fn what_cannot_be_looked_at_is_never_called_missing() {
        let journal = Journal::new();
        let day = journal.day();
        let work = day.join("work");
        journal.screen("work/090000_300", "work");
        journal.screen("080000_300", "early");
        // Links into a folder that can't be opened: a day, a stream, a segment.
        let shut = journal.0.path().join("shut");
        fs::create_dir_all(shut.join("090000_300")).unwrap();
        let linked_day = journal.0.path().join("chronicle/20250104");
        let linked = [
            linked_day.clone(),
            day.join("watch"),
            work.join("100000_300"),
            day.join("100000_300"),
        ];
        for link in &linked {
            symlink(shut.join("090000_300"), link).unwrap();
        }
        mode(&shut, 0o000);
        // One whose names can be listed and nothing in it looked at.
        mode(&work, 0o600);
        assert!(fs::metadata(work.join(AT)).is_err(), "run without root");
        let failed = [
            failed_at(journal.grab(&["20250104"])),
            failed_at(journal.grab(&[DAY, "watch"])),
            failed_at(journal.grab(&[DAY, "work", "100000_300"])),
            failed_at(journal.grab(&[DAY, "_default", "100000_300"])),
        ];
        let segment = failed_at(journal.grab(&[DAY, "work", AT, "work", "1"]));
        mode(&work, 0o700);
        mode(&shut, 0o700);
        assert_eq!(failed, linked);
        assert_eq!(segment, work.join(AT));
        for tokens in [
            &["20250104"][..],
            &[DAY, "watch"],
            &[DAY, "work", "100000_300"],
            &[DAY, "_default", "100000_300"],
            &[DAY, "work", AT, "work", "1"],
        ] {
            assert!(journal.grab(tokens).is_ok(), "{tokens:?}");
        }
    }

    #[test]
    fn a_segment_whose_files_cannot_be_opened_is_an_access_error() {
        let journal = Journal::new();
        for folder in ["080000_300", "work/080000_300"] {
            let segment = journal.screen(folder, "early");
            let stream = if folder.contains('/') {
                "work"
            } else {
                "_default"
            };
            // Its names can be listed, and nothing in it opened.
            mode(&segment, 0o600);
            let file = segment.join("early_screen.jsonl");
            assert!(fs::metadata(&file).is_err(), "run without root");
            for tokens in [
                &[][..],
                &[DAY],
                &[DAY, stream],
                &[DAY, stream, "080000_300"],
                &[DAY, stream, "080000_300", "early"],
                &[DAY, stream, "080000_300", "early", "1"],
            ] {
                assert_eq!(failed_at(journal.grab(tokens)), file, "{tokens:?}");
            }
            mode(&segment, 0o700);
            assert_eq!(journal.list(&[DAY, stream, "080000_300"]), ["early"]);
        }
    }

    #[test]
    fn a_twin_that_cannot_be_read_is_an_error_and_not_a_reason_to_open_the_other() {
        let journal = Journal::new();
        let places = [AT, "_default/090000_300"].map(|folder| journal.screen(folder, "seen"));
        for path in &places {
            mode(path, 0o000);
            assert!(fs::read_dir(path).is_err(), "run without root");
            let refused = journal.grab(&[DAY, "_default", AT]);
            mode(path, 0o700);
            let message = refused.unwrap_err().to_string();
            assert!(message.contains(&path.display().to_string()), "{message}");
            assert!(message.contains("Permission denied"), "{message}");
        }
    }

    #[test]
    fn linked_streams_and_segments_open_by_name_and_are_not_listed() {
        let journal = Journal::new();
        let day = journal.day();
        journal.screen("080000_300", "early");
        journal.screen("work/080000_300", "work");
        let elsewhere = journal.0.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        let target = journal.screen("moved/090000_300", "linked");
        fs::rename(target.parent().unwrap(), elsewhere.join("moved")).unwrap();
        let target = elsewhere.join("moved");
        symlink(&target, day.join("tablet")).unwrap();
        symlink(target.join(AT), day.join("work").join(AT)).unwrap();
        symlink(target.join(AT), day.join(AT)).unwrap();
        symlink(day.join("no-such"), day.join("a-broken-link")).unwrap();
        symlink(day.join("no-such"), day.join("070000_300")).unwrap();

        assert_eq!(journal.list(&[DAY]), ["_default", "work"]);
        assert_eq!(journal.list(&[DAY, "_default"]), ["080000_300"]);
        assert_eq!(journal.list(&[DAY, "work"]), ["080000_300"]);
        for stream in ["_default", "work", "tablet"] {
            assert_eq!(journal.list(&[DAY, stream, AT]), ["linked"]);
        }
        assert_eq!(
            journal.offered(&[DAY, "_default", "070000_300"]),
            ["080000_300"]
        );

        // A day that is a link is listed, with everything in it.
        fs::rename(&day, elsewhere.join("day")).unwrap();
        symlink(elsewhere.join("day"), &day).unwrap();
        assert_eq!(journal.list(&[]), [DAY]);
        assert_eq!(journal.list(&[DAY]), ["_default", "work"]);
        assert_eq!(journal.list(&[DAY, "_default", "080000_300"]), ["early"]);
    }
}

#[test]
fn screenshot_in_trash_is_unavailable() {
    let journal = Journal::new();
    let dir = journal.screen(AT, "screenshot");
    let name = "screenshot_screen.png";
    fs::write(
        dir.join("screenshot_screen.jsonl"),
        format!("{{\"raw\":\"{name}\"}}\n{{\"frame_id\":1,\"timestamp\":0}}\n"),
    )
    .unwrap();
    fs::write(dir.join(name), b"image").unwrap();
    solstone_core_trash::detach(
        journal.0.path(),
        &AnyOriginal,
        Unit::Originals {
            day: DAY.into(),
            stream: "_default".into(),
            segment: AT.into(),
            files: vec![name.into()],
        },
        Action::OriginalsRelease,
        Surface::Cli,
        vec![format!("chronicle/{DAY}/{AT}/{name}")],
    )
    .unwrap();
    let listed = journal.grab(&[DAY, "_default", AT]).unwrap();
    let screen = &listed["data"]["screens"][0];
    assert!(screen["video"].is_null());
    assert_eq!(
        screen["status"],
        crate::reader::ScreenStatus::AnalyzedMissingVideo(
            crate::reader::MissingVideoCause::InTrash
        )
        .json_label()
    );
}
