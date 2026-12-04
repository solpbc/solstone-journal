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
