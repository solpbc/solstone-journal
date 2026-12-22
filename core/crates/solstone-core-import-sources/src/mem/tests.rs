// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::Write;
use std::path::Path;

use jiff::{civil::date, tz::TimeZone};
use serde_json::{Value, json};
use tempfile::{NamedTempFile, TempDir};

use super::{claims_path, markdown, plan};
use crate::takeout::plan::ProductPlan;
use crate::zip_names::fixtures::{ascii, build_zip};

fn zip(files: &[(&str, &[u8])]) -> NamedTempFile {
    let mut file = tempfile::Builder::new().suffix(".zip").tempfile().unwrap();
    let members: Vec<_> = files.iter().map(|(name, data)| ascii(name, data)).collect();
    file.write_all(&build_zip(&members)).unwrap();
    file
}

fn manifest(notes: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({"status": "Complete", "notes": notes, "issues": [],
        "captured_at": "2026-12-20T18:03:03.729577+00:00", "attachments": []}))
    .unwrap()
}

fn note(path: &str, title: &str, created: Value, modified: Value) -> Value {
    json!({"path": path, "title": title, "collections": [], "created_at": created,
        "modified_at": modified})
}

fn planned(file: &Path, journal: &Path) -> ProductPlan {
    let zone = TimeZone::get("America/Denver").unwrap();
    let (mut plans, _) = plan(file, journal, &zone, date(2026, 12, 22)).unwrap();
    plans.remove(0)
}

fn read(files: &[(&str, &[u8])]) -> ProductPlan {
    let journal = TempDir::new().unwrap();
    planned(zip(files).path(), journal.path())
}

fn days(plan: &ProductPlan) -> Vec<(&str, &str)> {
    plan.items
        .iter()
        .map(|item| {
            assert_eq!(item["date"], item["segments"][0]["day"]);
            (
                item["title"].as_str().unwrap(),
                item["date"].as_str().unwrap(),
            )
        })
        .collect()
}

#[test]
fn each_note_goes_on_the_owners_day_it_was_made() {
    let rows = json!([
        note(
            "notes/Late.md",
            "Late",
            json!("2026-03-02T04:30:00.813000+00:00"),
            json!("2026-11-29T17:52:08+00:00")
        ),
        note(
            "notes/Edited.md",
            "Edited",
            Value::Null,
            json!("2025-07-04T18:00:00+00:00")
        ),
        note(
            "notes/Clock.md",
            "Clock",
            json!("2031-01-01T00:00:00+00:00"),
            json!("2024-05-06T18:00:00+00:00")
        ),
        note(
            "notes/None.md",
            "None",
            json!("last week"),
            json!("2026-01-01T09:00:00")
        ),
        note(
            "notes/Gone.md",
            "Gone",
            json!("2026-01-01T09:00:00Z"),
            Value::Null
        ),
    ]);
    let plan = read(&[
        ("manifest.json", &manifest(&rows)),
        ("notes/Late.md", b"Late\n\nfirst\n\n\n"),
        ("notes/Edited.md", b"Edited\n\nsecond\n"),
        ("notes/Clock.md", b"Clock\n\nthird\n"),
        ("notes/None.md", b"None\n\nfourth\n"),
        ("notes/Extra.md", b"not in the manifest"),
    ]);
    assert_eq!(
        days(&plan),
        [
            ("Clock", "20240506"),
            ("Edited", "20250704"),
            ("Late", "20260301")
        ]
    );
    // "None" has no date anyone could trust; "Gone" and "Extra" can't be read as notes.
    assert_eq!(plan.metadata["undated"], 1);
    assert_eq!(plan.metadata["unread"], 2);
    assert!(
        plan.files
            .iter()
            .all(|file| !file.contents.contains("fourth"))
    );
}

#[test]
fn only_a_dated_mem_manifest_is_claimed() {
    let dated = json!([note(
        "notes/A.md",
        "A",
        json!("2026-01-01T09:00:00Z"),
        Value::Null
    )]);
    let undated = json!([note("notes/A.md", "A", Value::Null, Value::Null)]);
    let good = manifest(&dated);
    for files in [
        vec![("manifest.json", good.as_slice()), ("notes/A.md", b"A")],
        // Another source would take the calendar on its own.
        vec![
            ("manifest.json", good.as_slice()),
            ("notes/A.md", b"A"),
            ("attachments/invite.ics", b"BEGIN:VCALENDAR\nEND:VCALENDAR"),
        ],
        // Unpacked and packed again on a Mac.
        vec![
            ("Mem export/manifest.json", good.as_slice()),
            ("Mem export/notes/A.md", b"A"),
            ("__MACOSX/Mem export/._manifest.json", b"\0"),
        ],
    ] {
        assert!(claims_path(zip(&files).path()));
    }
    let journal = TempDir::new().unwrap();
    for files in [
        vec![("notes/A.md", b"A".as_slice())],
        vec![
            ("manifest.json", b"{\"name\":\"extension\"}"),
            ("notes/A.md", b"A"),
        ],
        vec![
            ("manifest.json", manifest(&undated).leak()),
            ("notes/A.md", b"A"),
        ],
        vec![("manifest.json", good.as_slice()), ("notes/B.md", b"B")],
    ] {
        let file = zip(&files);
        assert!(!claims_path(file.path()));
        assert!(
            plan(
                file.path(),
                journal.path(),
                &TimeZone::UTC,
                date(2026, 12, 22)
            )
            .is_err()
        );
    }
}

#[test]
fn a_note_keeps_its_collections_transcript_and_picture_and_the_rest_is_counted() {
    let png = {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(2, 2)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    };
    let mut row = note(
        "notes/Weekly sync.md",
        "Weekly_sync",
        json!("2026-02-03T17:00:00Z"),
        Value::Null,
    );
    row["collections"] = json!(["Work", {"title": "People"}]);
    let other = note(
        "notes/Plan.md",
        "Plan",
        json!("2026-02-04T17:00:00Z"),
        Value::Null,
    );
    let body = "# Weekly\\_sync\n\nSee ![board](../attachments/My%20board.png), \
        [the transcript](<../attachments/call transcript.txt>), [the plan](Plan.md), \
        [recording](../attachments/call.wav), [slides](../attachments/slides.pdf), \
        [lost](../attachments/lost.png), ![broken\n        shot](../attachments/broken.png), [old](mem://notes/1) and [web](https://example.com/a).\n\n\
        `[code](../attachments/call.wav)`\n";
    let mut listing: Value = serde_json::from_slice(&manifest(&json!([row, other]))).unwrap();
    listing["issues"] = json!([{"kind": "unavailable"}]);
    let plan = read(&[
        ("manifest.json", &serde_json::to_vec(&listing).unwrap()),
        ("notes/Weekly sync.md", body.as_bytes()),
        ("notes/Plan.md", b"Planning notes start here\n"),
        (
            "collections/Q1.md",
            b"# Q1 goals\n\n- [Weekly](../notes/Weekly%20sync.md)\n",
        ),
        (
            "collections/Work.md",
            b"# Work\n\n- [Weekly](../notes/Weekly%20sync.md)\n",
        ),
        ("attachments/My board.png", &png),
        (
            "attachments/call transcript.txt",
            b"Sam: we ship on Friday\n",
        ),
        ("attachments/call.wav", b"RIFF"),
        ("attachments/slides.pdf", b"%PDF"),
        ("attachments/loose.png", &png),
        ("attachments/stray.vtt", b"WEBVTT\n"),
        ("collections/cover.png", &png),
        ("attachments/bad\\name.bin", b"x"),
        ("attachments/broken.png", &png[..png.len() / 2]),
        ("export-report.md", b"# Export report\n"),
    ]);
    let item = &plan.items[0];
    assert_eq!(item["collections"], json!(["Work", "People", "Q1 goals"]));
    let text = item["body"].as_str().unwrap();
    assert!(text.starts_with(
        "See board, the transcript, the plan, recording, slides, lost, broken shot, old"
    ));
    assert!(text.contains("[web](https://example.com/a)"));
    assert!(text.contains("`[code](../attachments/call.wav)`"));
    assert!(text.contains("call transcript.txt"));
    assert!(text.contains("Sam: we ship on Friday"));
    // A first line that isn't the title stays.
    assert_eq!(plan.items[1]["body"], "Planning notes start here");
    assert_eq!(plan.assets.len(), 1);
    assert_eq!(plan.assets[0].file_name, "My board.png");
    assert_eq!(plan.assets[0].at.to_string(), "2026-02-03T17:00:00Z");
    assert_eq!(plan.metadata["incomplete"], true);
    assert_eq!(plan.metadata["recordings"], json!(["attachments/call.wav"]));
    assert_eq!(
        plan.metadata["files"],
        json!([
            "attachments/bad\\name.bin",
            "attachments/broken.png",
            "attachments/loose.png",
            "attachments/slides.pdf",
            "collections/cover.png"
        ])
    );
    assert_eq!(plan.metadata["texts"], 1);
    assert_eq!(plan.metadata["absent"], json!(["attachments/lost.png"]));
    assert!(plan.ready);
}

#[test]
fn the_same_note_twice_is_one_note_and_a_crowded_moment_is_split() {
    let at = json!("2026-02-03T17:00:00Z");
    let same = note("notes/A.md", "A", at.clone(), Value::Null);
    let copy = note("notes/A (1).md", "A", at.clone(), Value::Null);
    let long = note("notes/B.md", "B", at.clone(), Value::Null);
    let longer = note("notes/C.md", "C", at, Value::Null);
    let filler = "word ".repeat(8 * 1024);
    let plan = read(&[
        (
            "manifest.json",
            &manifest(&json!([same, copy, long, longer])),
        ),
        ("notes/A.md", b"A\n\nsame"),
        ("notes/A (1).md", b"A\n\nsame"),
        ("notes/B.md", filler.as_bytes()),
        ("notes/C.md", filler.as_bytes()),
    ]);
    assert_eq!(plan.entries, 3);
    let segments: Vec<_> = plan
        .files
        .iter()
        .map(|file| file.segment.as_str())
        .collect();
    assert_eq!(segments, ["100000_300", "100000_301"]);
}

#[test]
fn a_speaker_in_brackets_keeps_what_they_said() {
    let said = "[Sam]: Yes.\n\n[Speaker 1]:\nOkay\n\n[Sam] agreed";
    let rows = json!([note(
        "notes/Call.md",
        "Call",
        json!("2026-02-03T17:00:00Z"),
        Value::Null
    )]);
    let plan = read(&[
        ("manifest.json", &manifest(&rows)),
        ("notes/Call.md", format!("Call\n\n{said}\n").as_bytes()),
    ]);
    assert_eq!(plan.items[0]["body"], said);
    assert_eq!(plan.metadata["absent"], json!([]));
}

#[test]
fn a_title_line_goes_only_when_it_is_the_whole_title() {
    for (text, title, left) in [
        ("token\\_hash\n\nbody", "token_hash", "\nbody"),
        ("## Notes \nbody", "Notes", "body"),
        ("Notes on tea\nbody", "Notes", "Notes on tea\nbody"),
        ("body", "", "body"),
        ("Alone", "Alone", ""),
    ] {
        assert_eq!(markdown::without_title(text, title), left);
    }
}
