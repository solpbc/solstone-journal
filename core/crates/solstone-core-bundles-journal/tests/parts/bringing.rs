// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;

use serde_json::{Value, json};
use solstone_core_bundles_journal::{Bundles, Import, JournalError};
use solstone_core_import_web::kept_file::{KeptFile, stage_kept_file};

use crate::kit::{Desk, calendar, every_kind, sha256, zip_of};

fn about(desk: &Desk, import: &str) -> Value {
    let about = solstone_core_import::read_import_metadata(desk.journal.path(), import).unwrap();
    serde_json::to_value(about).unwrap()
}

/// Everything a file brings in is the same as after an upload of it, and it's
/// the file.
#[test]
fn it_comes_in_like_an_upload() {
    for (name, contents, importer) in every_kind() {
        let packed = zip_of(&[(&format!("old/{name}"), &contents)]);
        let (desk, id) = Desk::with(&[("all.zip", &packed)]);
        let workspace = desk.workspace();
        let bundles = Bundles::new(desk.journal.path(), &workspace);
        let parts = bundles.parts(&id).unwrap();
        let part = parts.parts.iter().find(|part| part.path.ends_with(name));
        // The outer one has a calendar in it, so that's the one to take.
        let part = part.unwrap_or(&parts.parts[0]);
        let (is, original) = match part.around.is_empty() {
            true => (&packed, "all.zip"),
            false => (&contents, name),
        };
        assert_eq!(part.importer, importer);
        let staged = bundles.import(&id, part.file).unwrap();
        assert!(staged.new);
        desk.assert_nothing_taken();
        let mut ours = about(&desk, &staged.import_id);
        assert_eq!(ours["source_hint"], importer, "{ours}");
        assert_eq!(ours["original_filename"], original);
        assert_eq!(ours["source_hash"], sha256(is));
        assert_eq!(
            ours["context"]["bundle"],
            json!({"id": id, "file": part.file})
        );
        let kept = ours["file_path"].as_str().unwrap().to_owned();
        assert_eq!(fs::read(&kept).unwrap(), *is);
        // The same file, the way it comes in otherwise.
        let other = Desk::new();
        let upload = other.journal.path().join("upload");
        fs::write(&upload, is).unwrap();
        let uploaded = stage_kept_file(
            other.journal.path(),
            KeptFile {
                path: upload,
                name: original.to_owned(),
                sha256: sha256(is),
                item: "an upload".to_owned(),
                context: Default::default(),
            },
        );
        let mut theirs = about(&other, &uploaded.unwrap().import_id);
        for about in [&mut ours, &mut theirs] {
            let about = about.as_object_mut().unwrap();
            about.retain(|key, _| {
                let own = ["context", "client_item_id", "file_path", "import_id"];
                let dates = key.contains("time") || key.ends_with("_at");
                !own.contains(&&**key) && !dates
            });
            // Where it lies, once more.
            let start = about["saved_start"].as_object_mut().unwrap();
            start.retain(|key, _| key != "file_path" && key != "import_id");
        }
        assert_eq!(ours, theirs);
        let imports = bundles.imports().unwrap();
        assert_eq!(
            imports,
            [Import {
                id: staged.import_id,
                from: Some((id, part.file)),
                sha256: Some(sha256(is)),
            }]
        );
    }
}

/// What happens when the journal has it already.
#[test]
fn twice_is_once() {
    let dates = calendar("Lunch");
    let (desk, id) = Desk::with(&[("dates.ics", &dates), ("copy/dates.ics", &dates)]);
    let workspace = desk.workspace();
    let bundles = Bundles::new(desk.journal.path(), &workspace);
    let parts = bundles.parts(&id).unwrap();
    let file = parts.parts[0].file;
    let first = bundles.import(&id, file).unwrap();
    let again = bundles.import(&id, file).unwrap();
    assert!(first.new && !again.new);
    assert_eq!(first.import_id, again.import_id);
    // The other copy is the same upload that wasn't started yet.
    let mut all = Vec::new();
    let see = &mut |content: &solstone_core_bundles::Content| {
        all.push((content.entry.id, content.entry.path.clone()));
    };
    workspace.each(&id, see).unwrap();
    let copy = all
        .iter()
        .find(|(n, path)| *n != file && path.ends_with("dates.ics"));
    let copy = bundles.import(&id, copy.unwrap().0).unwrap();
    assert_eq!((copy.new, &copy.import_id), (false, &first.import_id));
    assert_eq!(bundles.imports().unwrap().len(), 1);
    // Once it was imported, there's nothing to bring in.
    let folder = desk.journal.path().join("imports").join(&first.import_id);
    let done = json!({"entries_written": 1, "processed_timestamp": first.import_id});
    fs::write(folder.join("imported.json"), done.to_string()).unwrap();
    let refused = bundles.import(&id, file);
    match refused {
        // The same import, which is done.
        Ok(staged) => assert_eq!((staged.new, staged.import_id), (false, first.import_id)),
        Err(JournalError::NotStaged { import, .. }) => assert_eq!(import, Some(first.import_id)),
        Err(error) => panic!("{error}"),
    }
    // And after that was removed it can come in again.
    fs::remove_dir_all(folder).unwrap();
    assert!(bundles.import(&id, file).unwrap().new);
}

fn stage(desk: &Desk, contents: &[u8], name: &str) -> String {
    let path = desk.journal.path().join("upload");
    fs::write(&path, contents).unwrap();
    let file = KeptFile {
        path,
        name: name.to_owned(),
        sha256: sha256(contents),
        item: "an upload".to_owned(),
        context: Default::default(),
    };
    stage_kept_file(desk.journal.path(), file)
        .unwrap()
        .import_id
}

/// An export that its owner uploaded, before it was found in a bundle.
#[test]
fn what_came_in_another_way() {
    for (name, contents, importer) in every_kind() {
        let (desk, id) = Desk::with(&[(name, &contents)]);
        let workspace = desk.workspace();
        let bundles = Bundles::new(desk.journal.path(), &workspace);
        let file = bundles.parts(&id).unwrap().parts[0].file;
        let uploaded = stage(&desk, &contents, name);
        // Not started, it's the same import, which says nothing of a bundle.
        let staged = bundles.import(&id, file).unwrap();
        assert_eq!((staged.new, &staged.import_id), (false, &uploaded));
        let imports = bundles.imports().unwrap();
        assert_eq!((imports.len(), &imports[0].from), (1, &None), "{name}");
        assert_eq!(imports[0].sha256, Some(sha256(&contents)));
        // Once it's imported, most kinds have nothing more to bring in.
        let journal = desk.journal.path();
        solstone_core_import::saved_start::consume_saved_start(journal, &uploaded, true).unwrap();
        let folder = journal.join("imports").join(&uploaded);
        let done = [
            ("imported.json", json!({"processed": true})),
            (
                "manifest.json",
                json!({"source_type": importer, "source_hash": sha256(&contents), "entry_count": 1}),
            ),
        ];
        for (file, says) in done {
            fs::write(folder.join(file), says.to_string()).unwrap();
        }
        let looks_again = solstone_core_import::size::is_bulk_review_source(Some(importer))
            || ["strava", "apple_health"].contains(&importer);
        match bundles.import(&id, file) {
            Ok(staged) => {
                assert!(looks_again, "{name}");
                assert!(staged.new && staged.import_id != uploaded, "{name}");
                assert_eq!(bundles.imports().unwrap().len(), 2);
            }
            Err(JournalError::NotStaged { code, import }) => {
                assert!(!looks_again, "{name}: {code}");
                assert_eq!((&*code, import), ("already_imported", Some(uploaded)));
                desk.assert_nothing_taken();
                // Once that's removed, it can come in.
                fs::remove_dir_all(folder).unwrap();
                assert!(bundles.import(&id, file).unwrap().new, "{name}");
            }
            Err(error) => panic!("{name}: {error}"),
        }
    }
}

/// A crash can leave the folder that one was put together in.
#[test]
fn half_an_import_isnt_one() {
    let (desk, id) = Desk::with(&[("dates.ics", &calendar("Lunch"))]);
    let workspace = desk.workspace();
    let bundles = Bundles::new(desk.journal.path(), &workspace);
    let file = bundles.parts(&id).unwrap().parts[0].file;
    let staged = bundles.import(&id, file).unwrap();
    let imports = desk.journal.path().join("imports");
    let half = imports.join(".stage_1_2.tmp");
    fs::rename(imports.join(staged.import_id), half).unwrap();
    assert_eq!(bundles.imports().unwrap(), []);
    assert!(bundles.import(&id, file).unwrap().new);
    assert_eq!(bundles.imports().unwrap().len(), 1);
}

/// Nothing comes in that isn't what was listed.
#[test]
fn what_cant_come_in() {
    let (desk, id) = Desk::with(&[("dates.ics", &calendar("Lunch")), ("b.txt", b"b")]);
    let workspace = desk.workspace();
    let bundles = Bundles::new(desk.journal.path(), &workspace);
    let file = bundles.parts(&id).unwrap().parts[0].file;
    let ask = |file| bundles.import(&id, file).unwrap_err().to_string();
    assert_eq!(ask(99), "no_such_file");
    let imports = || bundles.imports().unwrap().len();
    desk.put("dates.ics", calendar("Lurch"));
    assert_eq!(ask(file), "file_changed");
    desk.put("dates.ics", calendar("Lunch"));
    // Someone else is at it.
    {
        let _taken = workspace.taken().unwrap();
        assert_eq!(ask(file), "busy");
    }
    // What a crash left there goes.
    let taken = desk.journal.path().join("bundles/.workspace/taken");
    fs::create_dir_all(&taken).unwrap();
    fs::write(taken.join("import"), "half").unwrap();
    assert_eq!(imports(), 0);
    desk.save(&id);
    desk.assert_nothing_taken();
    let away = desk.drive.path().with_extension("away");
    fs::rename(desk.drive.path(), &away).unwrap();
    assert_eq!(ask(file), "place_gone");
    assert_eq!(imports(), 0);
    desk.assert_nothing_taken();
    fs::rename(&away, desk.drive.path()).unwrap();
    assert!(bundles.import(&id, file).unwrap().new);
    assert_eq!(imports(), 1);
}
