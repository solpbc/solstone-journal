// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use jiff::civil::date;
use jiff::tz::TimeZone;
use serde_json::json;
use solstone_core_format::obsidian::NOTE_TRANSCRIPT_FILE;
use tempfile::TempDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::*;

const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08, 0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xdd, 0x8d, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let file = File::create(path).expect("create zip");
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (name, bytes) in entries {
        zip.start_file(*name, opts).expect("start entry");
        zip.write_all(bytes).expect("write entry");
    }
    zip.finish().expect("finish zip");
}

fn write_segments(journal: &Path, plan: &Plan) {
    for file in &plan.files {
        let dir = journal
            .join("chronicle")
            .join(&file.day)
            .join(STREAM)
            .join(&file.segment);
        fs::create_dir_all(&dir).expect("segment dir");
        fs::write(dir.join(NOTE_TRANSCRIPT_FILE), &file.contents).expect("write transcript");
    }
}

#[test]
fn claims_path_accepts_v1_archive_and_rejects_others() {
    let tmp = TempDir::new().unwrap();
    let valid = tmp.path().join("valid.zip");
    let manifest = json!({
        "schema": SCHEMA_V1,
        "exported_at": "2026-12-01T12:00:00Z",
        "notes": []
    })
    .to_string();
    write_zip(&valid, &[(MANIFEST_ENTRY, manifest.as_bytes())]);
    assert!(claims_path(&valid));

    let wrong_schema = tmp.path().join("wrong.zip");
    write_zip(
        &wrong_schema,
        &[(MANIFEST_ENTRY, br#"{"schema":"other.v1"}"#)],
    );
    assert!(!claims_path(&wrong_schema));

    let plain_zip = tmp.path().join("plain.zip");
    write_zip(&plain_zip, &[("hello.txt", b"hi")]);
    assert!(!claims_path(&plain_zip));

    let plain_file = tmp.path().join("note.md");
    fs::write(&plain_file, b"# hello").unwrap();
    assert!(!claims_path(&plain_file));
}

#[test]
fn plans_dedups_edits_images_and_cross_mac_reimports() {
    let journal = TempDir::new().unwrap();
    let tmp = TempDir::new().unwrap();
    let zone = TimeZone::UTC;
    let today = date(2026, 12, 1);
    // Preview uses the real clock; planning below uses the fixed test day.
    let future_day = jiff::Timestamp::now()
        .to_zoned_datetime(zone.clone())
        .date()
        .max(today)
        .checked_add(jiff::Span::new().days(7))
        .unwrap();
    let future_time = format!("{future_day}T10:00:00Z");

    let archive_v1 = tmp.path().join("notes-v1.zip");
    let manifest_v1 = json!({
        "schema": SCHEMA_V1,
        "exported_at": "2026-12-01T10:00:00Z",
        "locked_skipped": 1,
        "notes": [
            {
                "id": "x-coredata://MAC1/ICNote/p10",
                "account": "iCloud",
                "folder": ["Work", "Sub / Child"],
                "title": "Project Kickoff",
                "created_at": "2026-11-20T09:00:00Z",
                "modified_at": "2026-11-20T09:02:00Z",
                "body_path": "notes/p10.md",
                "images": [
                    { "file_name": "diagram.png", "path": "assets/p10-1.png", "mime_type": "image/png" },
                    { "file_name": "diagram-dup.png", "path": "assets/p10-2.png", "mime_type": "image/png" }
                ]
            },
            {
                "id": "x-coredata://MAC1/ICNote/p11",
                "account": "iCloud",
                "folder": ["Notes"],
                "title": "Future Note",
                "created_at": future_time,
                "modified_at": future_time,
                "body_path": "notes/p11.md",
                "images": []
            }
        ]
    })
    .to_string();
    write_zip(
        &archive_v1,
        &[
            (MANIFEST_ENTRY, manifest_v1.as_bytes()),
            ("notes/p10.md", b"# Project Kickoff\n\nInitial draft.\n"),
            ("notes/p11.md", b"# Future Note\n\nToo early.\n"),
            ("assets/p10-1.png", TINY_PNG),
            ("assets/p10-2.png", TINY_PNG),
        ],
    );

    // Preview does not write anything.
    let size = preview_size(&archive_v1, journal.path(), &zone).unwrap();
    assert_eq!(size.recordings.len(), 1);
    assert_eq!(size.skipped, 1);

    // First import brings in p10 + 1 deduplicated PNG, skips future p11.
    let p1 = plan(journal.path(), &archive_v1, &zone, today).unwrap();
    assert!(p1.refusal.is_none());
    assert_eq!(p1.entries, 1);
    assert_eq!(p1.files.len(), 1);
    assert_eq!(p1.images.len(), 1);
    assert!(
        p1.files[0]
            .contents
            .contains("Work/Sub Child/Project Kickoff.md")
    );
    assert!(p1.files[0].contents.contains("Initial draft."));
    write_segments(journal.path(), &p1);
    commit(journal.path(), &p1.updates).unwrap();

    // Repeat run with identical archive skips p10 cleanly.
    let p_repeat = plan(journal.path(), &archive_v1, &zone, today).unwrap();
    assert_eq!(p_repeat.entries, 0);
    assert!(p_repeat.files.is_empty());
    assert!(p_repeat.summary.contains("already in your journal"));

    // Cross-Mac re-import with a different x-coredata store UUID matches by timestamp+content.
    let archive_mac2 = tmp.path().join("notes-mac2.zip");
    let manifest_mac2 = json!({
        "schema": SCHEMA_V1,
        "exported_at": "2026-12-01T10:05:00Z",
        "notes": [
            {
                "id": "x-coredata://MAC2/ICNote/p999",
                "account": "iCloud",
                "folder": ["Work", "Sub / Child"],
                "title": "Project Kickoff",
                "created_at": "2026-11-20T09:00:00Z",
                "modified_at": "2026-11-20T09:02:00Z",
                "body_path": "notes/p999.md",
                "images": []
            }
        ]
    })
    .to_string();
    write_zip(
        &archive_mac2,
        &[
            (MANIFEST_ENTRY, manifest_mac2.as_bytes()),
            ("notes/p999.md", b"# Project Kickoff\n\nInitial draft.\n"),
        ],
    );
    let p_mac2 = plan(journal.path(), &archive_mac2, &zone, today).unwrap();
    assert_eq!(p_mac2.entries, 0);
    assert!(p_mac2.files.is_empty());

    // Editing the note on a later day emits a NoteEdited entry cleanly and does not duplicate
    // already-imported inline images.
    let archive_v2 = tmp.path().join("notes-v2.zip");
    let manifest_v2 = json!({
        "schema": SCHEMA_V1,
        "exported_at": "2026-12-01T11:00:00Z",
        "notes": [
            {
                "id": "x-coredata://MAC1/ICNote/p10",
                "account": "iCloud",
                "folder": ["Work", "Sub / Child"],
                "title": "Project Kickoff",
                "created_at": "2026-11-20T09:00:00Z",
                "modified_at": "2026-11-25T14:15:00Z",
                "body_path": "notes/p10.md",
                "images": [
                    {
                        "file_name": "diagram.png",
                        "path": "assets/diagram.png",
                        "mime_type": "image/png"
                    }
                ]
            }
        ]
    })
    .to_string();
    write_zip(
        &archive_v2,
        &[
            (MANIFEST_ENTRY, manifest_v2.as_bytes()),
            (
                "notes/p10.md",
                b"# Project Kickoff\n\nInitial draft.\n\nAdded follow-up line.\n",
            ),
            ("assets/diagram.png", TINY_PNG),
        ],
    );
    let p_edit = plan(journal.path(), &archive_v2, &zone, today).unwrap();
    assert_eq!(p_edit.entries, 1);
    assert_eq!(p_edit.files.len(), 1);
    assert_eq!(p_edit.images.len(), 0);
    assert_eq!(p_edit.files[0].day, "20261125");
    assert!(p_edit.files[0].contents.contains("Added follow-up line."));

    // No-op re-import preview carries `other_units` so `/start` completes cleanly instead of failing.
    let noop_size = preview_size(&archive_v1, journal.path(), &zone).unwrap();
    assert!(noop_size.recordings.is_empty());
    assert_eq!(noop_size.other_units, Some(("notes".to_owned(), 1)));

    // Two distinct notes created in the same second on the same Mac do NOT collide.
    let same_sec = tmp.path().join("same-sec.zip");
    let manifest_same_sec = json!({
        "schema": SCHEMA_V1,
        "exported_at": "2026-12-01T11:30:00Z",
        "notes": [
            {
                "id": "x-coredata://MAC1/ICNote/p11",
                "account": "iCloud",
                "folder": ["Work", "Sub / Child"],
                "title": "Project Kickoff",
                "created_at": "2026-11-20T09:00:00Z",
                "modified_at": "2026-11-20T10:30:00Z",
                "body_path": "notes/p11.md",
                "images": []
            }
        ]
    })
    .to_string();
    write_zip(
        &same_sec,
        &[
            (MANIFEST_ENTRY, manifest_same_sec.as_bytes()),
            (
                "notes/p11.md",
                b"# Project Kickoff\n\nSecond note created same second.\n",
            ),
        ],
    );
    let p_same_sec = plan(journal.path(), &same_sec, &zone, today).unwrap();
    assert_eq!(p_same_sec.entries, 1);
    assert_eq!(p_same_sec.matched, 0);
}

#[test]
fn an_edit_in_the_same_minutes_goes_after_what_the_recording_holds() {
    let journal = TempDir::new().unwrap();
    let tmp = TempDir::new().unwrap();
    let archive = tmp.path().join("notes.zip");
    let plan_note = |modified_at: &str, body: &str| {
        let manifest = json!({
            "schema": SCHEMA_V1,
            "exported_at": "2026-12-01T10:00:00Z",
            "notes": [{
                "id": "x-coredata://MAC1/ICNote/p10",
                "account": "iCloud",
                "folder": ["Work"],
                "title": "Kickoff",
                "created_at": "2026-11-20T09:00:00Z",
                "modified_at": modified_at,
                "body_path": "notes/p10.md",
                "images": []
            }]
        })
        .to_string();
        write_zip(
            &archive,
            &[
                (MANIFEST_ENTRY, manifest.as_bytes()),
                ("notes/p10.md", body.as_bytes()),
            ],
        );
        plan(journal.path(), &archive, &TimeZone::UTC, date(2026, 12, 1)).unwrap()
    };
    let first = plan_note("2026-11-20T09:02:00Z", "Initial draft.\n");
    write_segments(journal.path(), &first);
    commit(journal.path(), &first.updates).unwrap();

    let second = plan_note(
        "2026-11-20T09:04:00Z",
        "Initial draft.\n\nFollow-up line.\n",
    );
    assert_eq!(second.files.len(), 1);
    assert_eq!(second.files[0].segment, first.files[0].segment);
    assert!(
        second.files[0]
            .contents
            .starts_with(&first.files[0].contents)
    );
    assert!(second.files[0].contents.contains("Follow-up line."));
}

#[test]
fn rejects_path_traversal_entries_fail_closed() {
    let journal = TempDir::new().unwrap();
    let tmp = TempDir::new().unwrap();
    let bad = tmp.path().join("bad.zip");
    let manifest = json!({
        "schema": SCHEMA_V1,
        "notes": [
            {
                "id": "id-1",
                "title": "Bad",
                "created_at": "2026-11-20T09:00:00Z",
                "modified_at": "2026-11-20T09:00:00Z",
                "body_path": "../escape.md"
            }
        ]
    })
    .to_string();
    write_zip(
        &bad,
        &[
            (MANIFEST_ENTRY, manifest.as_bytes()),
            ("../escape.md", b"nope"),
        ],
    );
    let err = plan(journal.path(), &bad, &TimeZone::UTC, date(2026, 12, 1)).unwrap_err();
    assert!(err.contains("invalid note path"));

    // Unsafe image path also fails closed instead of silently continuing.
    let bad_img = tmp.path().join("bad-img.zip");
    let manifest_bad_img = json!({
        "schema": SCHEMA_V1,
        "notes": [
            {
                "id": "id-2",
                "title": "BadImg",
                "created_at": "2026-11-20T09:00:00Z",
                "modified_at": "2026-11-20T09:00:00Z",
                "body_path": "notes/ok.md",
                "images": [
                    {
                        "file_name": "pic.png",
                        "path": "../secret.png",
                        "mime_type": "image/png"
                    }
                ]
            }
        ]
    })
    .to_string();
    write_zip(
        &bad_img,
        &[
            (MANIFEST_ENTRY, manifest_bad_img.as_bytes()),
            ("notes/ok.md", b"ok\n"),
        ],
    );
    let err_img = plan(journal.path(), &bad_img, &TimeZone::UTC, date(2026, 12, 1)).unwrap_err();
    assert!(err_img.contains("invalid image path"));
}
