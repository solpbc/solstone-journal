// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use std::io::Write;
use tempfile::TempDir;
fn export(tmp: &Path, entries: Value) -> PathBuf {
    let path = tmp.join("any-name.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    zip.start_file(
        "Exports/Field notes.json",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(
        json!({"metadata":{"version":"1.0"},"entries":entries})
            .to_string()
            .as_bytes(),
    )
    .unwrap();
    zip.finish().unwrap();
    path
}
fn entry(id: u8, t: &str, body: &str) -> Value {
    json!({"uuid":format!("{id:032x}"),"creationDate":t,"modifiedDate":"2025-12-01T22:30:00Z",
        "isPinned":false,"author":{"name":format!("Author {id}")},"text":body,"tags":["river"]})
}
fn inspect(root: &Path, zip: &Path, selected: &BulkSelection) -> Plan {
    plan(
        root,
        zip,
        &TimeZone::UTC,
        "2026-12-01".parse().unwrap(),
        selected,
    )
    .unwrap()
}
fn install(root: &Path, plan: &Plan) {
    for f in &plan.notes.files {
        let path = note_path(root, &f.day, &f.segment);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &f.contents).unwrap();
    }
    commit(root, &plan.updates).unwrap();
}

#[test]
fn repeated_archive_can_bring_in_a_second_range_and_preserves_distinct_authors() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("journal");
    let zip = export(
        tmp.path(),
        json!([
            entry(1, "2025-01-01T14:00:00Z", "same words"),
            entry(2, "2025-01-01T14:01:00Z", "same words"),
            entry(3, "2025-02-01T14:01:00Z", "February")
        ]),
    );
    assert!(claims_path(&zip));
    let jan = inspect(
        &root,
        &zip,
        &BulkSelection::from([("through".into(), "2025-01-31".into())]),
    );
    assert_eq!(jan.projection["days"], 1);
    assert_eq!(jan.projection["entries"], 2);
    assert_eq!(jan.projection["estimated_thoughts"], 1);
    assert_eq!(jan.notes.files.len(), 1);
    let body = &jan.notes.files[0].contents;
    assert_eq!(body.matches("same words").count(), 2);
    assert!(body.contains("Author 1") && body.contains("Author 2"));
    install(&root, &jan);
    let feb = inspect(&root, &zip, &BulkSelection::new());
    assert_eq!(feb.projection["entries"], 1);
    assert_eq!(feb.projection["days"], 1);
    install(&root, &feb);
    let same = inspect(&root, &zip, &BulkSelection::new());
    assert_eq!(same.projection["entries"], 0);
    assert_eq!(same.projection["estimated_thoughts"], 0);
}
#[test]
fn conflicting_duplicate_and_ambiguous_clock_never_guess() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("journal");
    let mut fold = entry(4, "2025-11-02T01:15:00", "fold");
    fold["timeZone"] = json!("America/Denver");
    let zip = export(
        tmp.path(),
        json!([
            entry(1, "2025-01-01T14:00:00Z", "a"),
            entry(1, "2025-01-01T14:00:00Z", "b"),
            fold
        ]),
    );
    let p = inspect(&root, &zip, &BulkSelection::new());
    assert_eq!(p.projection["entries"], 0);
    assert_eq!(p.projection["skipped"], 2);
    assert!(!root.exists());
}

#[test]
fn revised_entry_moves_without_removing_its_neighbor_and_owner_changes_are_held() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("journal");
    let first = entry(1, "2025-01-01T14:00:00Z", "one");
    let neighbor = entry(2, "2025-01-01T14:01:00Z", "neighbor");
    let file = export(tmp.path(), json!([first, neighbor]));
    let initial = inspect(&root, &file, &Default::default());
    install(&root, &initial);
    let mut revised = first.clone();
    revised["creationDate"] = json!("2025-02-01T14:00:00Z");
    revised["modifiedDate"] = json!("2025-12-02T00:00:00Z");
    revised["text"] = json!("updated words");
    let file = export(tmp.path(), json!([revised, neighbor]));
    let moved = inspect(&root, &file, &Default::default());
    assert_eq!(moved.projection["days"], 2);
    assert!(
        moved
            .gaps
            .iter()
            .any(|line| line.contains("20250101") && line.contains("20250201"))
    );
    // The transcript move finished but the records still point to the old day.
    for file in &moved.notes.files {
        let dest = note_path(&root, &file.day, &file.segment);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(dest, &file.contents).unwrap();
    }
    let retry = inspect(&root, &file, &Default::default());
    assert_eq!(retry.projection["entries"], 1);
    let r = &retry.updates[0];
    assert_eq!(r.block, moved.updates[0].block);
    install(&root, &retry);
    let old = &initial.updates[0];
    let prior = fs::read_to_string(note_path(&root, &old.day, &old.segment)).unwrap();
    assert!(prior.contains("neighbor") && !prior.contains(&old.block));
    let stale = export(tmp.path(), json!([first, neighbor]));
    assert_eq!(
        inspect(&root, &stale, &Default::default()).projection["entries"],
        0
    );
    let r = &moved.updates[0];
    fs::write(note_path(&root, &r.day, &r.segment), "owner writing").unwrap();
    revised["text"] = json!("another revision");
    revised["modifiedDate"] = json!("2025-12-03T00:00:00Z");
    let file = export(tmp.path(), json!([revised]));
    let held = inspect(&root, &file, &Default::default());
    assert_eq!(held.projection["entries"], 0);
    assert_eq!(
        fs::read_to_string(note_path(&root, &r.day, &r.segment)).unwrap(),
        "owner writing"
    );
}

#[test]
fn rich_only_entry_retains_media_position_and_headings() {
    let text = body(
        &json!({"richText":{"contents":[{"text":"before","attributes":{"line":{"header":2}}},
        {"embeddedObjects":[{"identifier":"photo1"}]},{"text":"after"}]}}),
    );
    assert_eq!(text, "## before\n![](dayone-moment://photo1)\nafter\n");
}

#[test]
fn retry_adopts_a_written_note_after_interrupted_publication() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("journal");
    let zip = export(tmp.path(), json!([entry(1, "2025-01-01T14:00:00Z", "one")]));
    let first = inspect(&root, &zip, &Default::default());
    let file = &first.notes.files[0];
    let path = note_path(&root, &file.day, &file.segment);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &file.contents).unwrap();
    let retry = inspect(&root, &zip, &Default::default());
    assert_eq!(retry.notes.files[0].contents, file.contents);
    assert_eq!(retry.projection["entries"], 1);
    install(&root, &retry);
    assert_eq!(
        inspect(&root, &zip, &Default::default()).projection["entries"],
        0
    );
}

#[test]
fn a_missing_revision_cannot_be_ordered_against_two_dated_revisions() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("journal");
    let a = entry(1, "2025-01-01T14:00:00Z", "first");
    let mut undated = a.clone();
    undated["modifiedDate"] = Value::Null;
    undated["text"] = json!("unknown revision");
    let mut newer = a.clone();
    newer["modifiedDate"] = json!("2025-12-03T00:00:00Z");
    for entries in [json!([a, undated, newer]), json!([undated, a, newer])] {
        let zip = export(tmp.path(), entries);
        let review = inspect(&root, &zip, &Default::default());
        assert_eq!(review.projection["entries"], 0);
        assert_eq!(review.projection["skipped"], 1);
    }
}

fn export_with_media(tmp: &Path, name: &str, entries: Value, media: &[(&str, &[u8])]) -> PathBuf {
    let path = tmp.join(name);
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let opts = zip::write::SimpleFileOptions::default();
    zip.start_file("Journal.json", opts).unwrap();
    zip.write_all(
        json!({"metadata":{"version":"1.0"},"entries":entries})
            .to_string()
            .as_bytes(),
    )
    .unwrap();
    for (member, bytes) in media {
        zip.start_file(*member, opts).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
    path
}

#[test]
fn photo_slot_numbering_stays_stable_across_missing_and_unsupported_runs() {
    const PNG_A: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8,
        0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92, 0xef, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    const MD5_A: &str = "ee76702403cd15dbc71587365494cbe5";
    const PNG_B: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60,
        0xf8, 0xcf, 0x00, 0x00, 0x02, 0x02, 0x01, 0x00, 0x7b, 0x09, 0x81, 0x78, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    const MD5_B: &str = "de8889485b29bf5b442f171df8fcbf4b";

    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("journal");

    // 1. Titled entry + textless entry, each with 2 declared photos where photo 2 is missing on run 1.
    // 2. Entry where text holds only a moment marker while richText holds prose.
    // 3. Entry listing the same photo MD5 twice must stay unnumbered.
    let entries = json!([
        {
            "uuid": "00000000000000000000000000000010",
            "creationDate": "2025-01-10T12:00:00Z",
            "isPinned": false,
            "title": "Lake Loop",
            "text": "![](dayone-moment://a1)\n![](dayone-moment://a2)",
            "photos": [
                {"identifier": "a1", "md5": MD5_A, "date": "2025-01-10T12:00:00Z"},
                {"identifier": "a2", "md5": MD5_B, "date": "2025-01-10T12:01:00Z"}
            ]
        },
        {
            "uuid": "00000000000000000000000000000011",
            "creationDate": "2025-01-11T12:00:00Z",
            "isPinned": false,
            "text": "![](dayone-moment://u1)\n![](dayone-moment://u2)",
            "photos": [
                {"identifier": "u1", "md5": MD5_A, "date": "2025-01-11T12:00:00Z"},
                {"identifier": "u2", "md5": MD5_B, "date": "2025-01-11T12:01:00Z"}
            ]
        },
        {
            "uuid": "00000000000000000000000000000012",
            "creationDate": "2025-01-12T12:00:00Z",
            "isPinned": false,
            "text": "![](dayone-moment://r1)",
            "richText": {"contents": [{"text": "Pine Ridge"}, {"embeddedObjects": [{"identifier": "r1"}]}]},
            "photos": [
                {"identifier": "r1", "md5": MD5_A, "date": "2025-01-12T12:00:00Z"}
            ]
        },
        {
            "uuid": "00000000000000000000000000000013",
            "creationDate": "2025-01-13T12:00:00Z",
            "isPinned": false,
            "title": "Echo",
            "text": "![](dayone-moment://d1)\n![](dayone-moment://d2)",
            "photos": [
                {"identifier": "d1", "md5": MD5_A, "date": "2025-01-13T12:00:00Z"},
                {"identifier": "d2", "md5": MD5_A, "date": "2025-01-13T12:00:00Z"}
            ]
        }
    ]);

    let p_a = format!("photos/{MD5_A}.png");
    let p_b_heic = format!("photos/{MD5_B}.heic");
    let p_b_png = format!("photos/{MD5_B}.png");

    // Run 1: photo B is unsupported (.heic) on run 1 -> slot 1 still gets "(photo 1)".
    let zip1 = export_with_media(
        tmp.path(),
        "run1.zip",
        entries.clone(),
        &[(&p_a, PNG_A), (&p_b_heic, b"not-supported")],
    );
    let plan1 = inspect(&root, &zip1, &Default::default());
    let title_for = |plan: &Plan, uuid: &str, id: &str| -> String {
        plan.updates
            .iter()
            .find(|r| r.uuid == uuid)
            .unwrap()
            .assets
            .iter()
            .find(|a| a.id == id)
            .unwrap()
            .title
            .clone()
            .unwrap()
    };
    assert_eq!(
        title_for(&plan1, "00000000000000000000000000000010", "a1"),
        "Lake Loop (photo 1)"
    );
    assert_eq!(
        title_for(&plan1, "00000000000000000000000000000011", "u1"),
        "Day One · 2025-01-11 (photo 1)"
    );
    assert_eq!(
        title_for(&plan1, "00000000000000000000000000000012", "r1"),
        "Pine Ridge"
    );
    assert_eq!(
        title_for(&plan1, "00000000000000000000000000000013", "d1"),
        "Echo"
    );
    assert_eq!(
        title_for(&plan1, "00000000000000000000000000000013", "d2"),
        "Echo"
    );
    install(&root, &plan1);

    // Run 2: photo B arrives as PNG -> photo 1 stays skipped, photo 2 gets "(photo 2)".
    let zip2 = export_with_media(
        tmp.path(),
        "run2.zip",
        entries,
        &[(&p_a, PNG_A), (&p_b_png, PNG_B)],
    );
    let plan2 = inspect(&root, &zip2, &Default::default());
    assert_eq!(
        title_for(&plan2, "00000000000000000000000000000010", "a2"),
        "Lake Loop (photo 2)"
    );
    assert_eq!(
        title_for(&plan2, "00000000000000000000000000000011", "u2"),
        "Day One · 2025-01-11 (photo 2)"
    );

    // Legacy Asset without `title` must never leak MD5 in link_recordings.
    let mut legacy = plan1.updates[1].clone();
    legacy.assets[0].title = None;
    legacy.assets[0].placements = vec![solstone_core_import::size::Recording {
        day: "20250111".into(),
        stream: "import.image".into(),
        segment: "120000_0".into(),
    }];
    let mut planned_files = vec![PlannedFile {
        day: legacy.day.clone(),
        segment: legacy.segment.clone(),
        contents: legacy.block.clone(),
        units: 1,
        display_receipt: None,
    }];
    link_recordings(std::slice::from_mut(&mut legacy), &mut planned_files);
    assert!(
        legacy
            .block
            .contains("[Day One · 2025-01-11](/app/transcripts/"),
        "{}",
        legacy.block
    );
    assert!(!legacy.block.contains(MD5_A), "{}", legacy.block);
}
