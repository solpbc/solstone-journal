// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde_json::json;
use solstone_core_removals::Page;
use solstone_core_trash::State;
use tempfile::TempDir;

use super::*;
use crate::trash_kinds::with_kinds;

const A: &str = "20261103_120000";
const B: &str = "20261104_120000";
const SETTINGS: Surface = Surface::Web {
    page: Page::Settings,
};

fn journal() -> TempDir {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    root
}

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn upload(id: &str) -> String {
    format!("imports/{id}/Made up.zip")
}

fn preview(id: &str) -> String {
    format!("imports/{id}/preview-a1b2c3")
}

/// A journal merge the import page started: its upload, the page's copy, and
/// a record that says it finished with nothing left out, changed by `change`.
fn merge_with(root: &Path, id: &str, change: impl FnOnce(&mut Value)) {
    let mut record = json!({
        "source_type": "journal_archive",
        "source_hint": "journal_archive",
        "original_filename": "Made up.zip",
        // From wherever the journal was then.
        "file_path": format!("/somewhere/before/{}", upload(id)),
        "merge_summary": {
            "segments_copied": 2, "segments_skipped": 1,
            "imports_skipped": 0, "entity_links_skipped": 0,
        },
        "attempt": {
            "schema": "solstone.import.attempt.v1", "attempt_id": format!("{id}-1"),
            "generation": 1, "started_at_ms": 1_000, "finished_at_ms": 2_000,
            "state": "completed",
        },
    });
    change(&mut record);
    write(
        root,
        &format!("imports/{id}/import.json"),
        record.to_string().as_bytes(),
    );
    write(root, &upload(id), format!("the ZIP of {id}").as_bytes());
    write(
        root,
        &format!("{}/Made up.zip", preview(id)),
        format!("the page's copy of {id}").as_bytes(),
    );
}

fn merge(root: &Path, id: &str) {
    merge_with(root, id, |_| {});
}

/// Everything under an import's folder but lock files, by path.
fn folder(root: &Path, id: &str) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![root.join("imports").join(id)];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_none_or(|ext| ext != "lock") {
                let bytes = fs::read(&path).unwrap();
                found.insert(path.strip_prefix(root).unwrap().to_path_buf(), bytes);
            }
        }
    }
    found
}

/// The note as a stop leaves it around the move of an import's ZIP.
fn moving(id: &str) -> String {
    json!({"moved": [], "moving": id, "done": false}).to_string()
}

fn done(root: &Path) -> bool {
    Note::read(root).unwrap().done
}

fn items(root: &Path) -> Vec<Item> {
    solstone_core_trash::holding(root).unwrap()
}

fn recover(root: &Path, id: &str) {
    with_kinds(root, |kinds| {
        solstone_core_trash::attach(root, kinds, id, Action::Recover, SETTINGS)
    })
    .unwrap();
}

/// Put an item back to where a stop part way left it: `back` of its paths not
/// yet moved, and its record still saying it is on its way in.
fn stopped(root: &Path, item: &Item, back: &[&str]) {
    let folder = root.join(".trash").join(&item.id);
    for path in back {
        fs::rename(folder.join("files").join(path), root.join(path)).unwrap();
    }
    let mut record = item.clone();
    record.state = State::Detaching;
    record.settled_at = None;
    fs::write(
        folder.join("item.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
}

#[test]
fn a_finished_merges_zip_and_the_pages_copy_go_as_one_item() {
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    let before = folder(root, A);
    let passed = trash_finished(root).unwrap();
    assert_eq!((passed.moved, passed.waiting.len()), (1, 0));
    let items = items(root);
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.state, State::Trashed);
    assert_eq!(item.paths, [upload(A), preview(A)]);
    assert_eq!(item.label.as_deref(), Some("Made up.zip"));
    let sizes: usize = before
        .iter()
        .filter(|(path, _)| !path.ends_with("import.json"))
        .map(|(_, bytes)| bytes.len())
        .sum();
    assert_eq!(item.bytes, sizes as u64);
    // Only the record is left, as it was.
    let record = PathBuf::from(format!("imports/{A}/import.json"));
    assert_eq!(
        folder(root, A),
        BTreeMap::from([(record.clone(), before[&record].clone())])
    );
    assert!(done(root));
}

#[test]
fn a_recovered_zip_is_the_owners_to_keep() {
    // The second merge holds the pass open the first time round.
    for other_is_running in [false, true] {
        let temp = journal();
        let root = temp.path();
        merge(root, A);
        let before = folder(root, A);
        if other_is_running {
            crate::metadata::admit_running_attempt(root, B, 1_000, Some("journal_archive"))
                .unwrap();
        }
        trash_finished(root).unwrap();
        assert_eq!(done(root), !other_is_running);
        recover(root, &items(root)[0].id);
        assert_eq!(folder(root, A), before);
        for _ in 0..2 {
            assert_eq!(trash_finished(root).unwrap().moved, 0);
        }
        assert_eq!(folder(root, A), before);
        assert!(items(root).is_empty());
    }
}

#[test]
fn erasing_one_leaves_its_import_and_tells_the_backups_both_paths() {
    let temp = journal();
    let root = temp.path();
    write(
        root,
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000},"backup":{"enabled":true}}"#,
    );
    merge(root, A);
    trash_finished(root).unwrap();
    let id = items(root)[0].id.clone();
    with_kinds(root, |kinds| {
        solstone_core_trash::erase_with(root, kinds, &id, Action::Erase, SETTINGS, None, true)
    })
    .unwrap();
    assert!(items(root).is_empty());
    assert!(!root.join(".trash").join(&id).exists());
    assert!(root.join(format!("imports/{A}/import.json")).is_file());
    let (owed, _) = solstone_core_trash::backup_erase::pending(root);
    assert_eq!(owed.len(), 1);
    assert_eq!(owed[0].paths, [upload(A), preview(A)]);
}

#[test]
fn the_timer_erases_one_like_anything_else() {
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    trash_finished(root).unwrap();
    let due = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 31);
    let swept = crate::trash_kinds::sweep(root, due);
    assert_eq!((swept.erased, swept.failed.len()), (1, 0), "{swept:?}");
    assert!(root.join(format!("imports/{A}/import.json")).is_file());
}

#[test]
fn a_merge_that_didnt_finish_whole_or_doesnt_say_so_keeps_its_zip() {
    let summary = |key: &'static str, value: Value| {
        move |record: &mut Value| record["merge_summary"][key] = value
    };
    let missing = |key: &'static str| {
        move |record: &mut Value| {
            record["merge_summary"].as_object_mut().unwrap().remove(key);
        }
    };
    type Change = Box<dyn FnOnce(&mut Value)>;
    let kept: Vec<(&str, Change)> = vec![
        (
            "failed",
            Box::new(|record| {
                record["attempt"]["state"] = json!("unconfirmed");
                record["attempt"]["failure_reason"] = json!(crate::IMPORT_FAILED_REASON);
            }),
        ),
        (
            "unconfirmed",
            Box::new(|record| record["attempt"]["state"] = json!("unconfirmed")),
        ),
        (
            "never started",
            Box::new(|record| {
                let record = record.as_object_mut().unwrap();
                record.remove("attempt");
                record.remove("merge_summary");
            }),
        ),
        (
            "left an import out",
            Box::new(summary("imports_skipped", json!(1))),
        ),
        (
            "left a link out",
            Box::new(summary("entity_links_skipped", json!(1))),
        ),
        (
            "doesn't say about imports",
            Box::new(missing("imports_skipped")),
        ),
        (
            "doesn't say about links",
            Box::new(missing("entity_links_skipped")),
        ),
        (
            "from before summaries were kept",
            Box::new(|record| {
                record.as_object_mut().unwrap().remove("merge_summary");
            }),
        ),
        (
            "another source",
            Box::new(|record| record["source_type"] = json!("ics")),
        ),
    ];
    let mut kept: Vec<(&str, Option<Change>)> = kept
        .into_iter()
        .map(|(name, change)| (name, Some(change)))
        .collect();
    kept.push(("unreadable", None));
    for (name, change) in kept {
        let temp = journal();
        let root = temp.path();
        merge(root, A);
        match change {
            Some(change) => merge_with(root, B, change),
            None => {
                merge(root, B);
                write(root, &format!("imports/{B}/import.json"), b"{\"source_ty");
            }
        }
        let before = folder(root, B);
        assert_eq!(trash_finished(root).unwrap().moved, 1, "{name}");
        assert_eq!(folder(root, B), before, "{name}");
        assert_eq!(items(root)[0].paths, [upload(A), preview(A)], "{name}");
        assert!(done(root), "{name}");
    }
}

#[test]
fn a_file_outside_the_imports_own_folder_is_never_touched() {
    let temp = journal();
    let root = temp.path();
    let elsewhere = TempDir::new().unwrap();
    let outside = elsewhere.path().join("Made up.zip");
    fs::write(&outside, b"the owner's own copy").unwrap();
    // One named in another folder of this journal is no more this import's.
    write(root, "imports/Made up.zip", b"another file");
    for (id, named) in [
        (A, outside.clone()),
        (B, root.join("imports/Made up.zip")),
        (
            "20261105_120000",
            root.join(format!("imports/20261105_120000/../{A}/Made up.zip")),
        ),
    ] {
        merge_with(root, id, |record| record["file_path"] = json!(named));
        fs::remove_file(root.join(upload(id))).unwrap();
    }
    write(root, &upload(A), b"a file nothing names");
    assert_eq!(trash_finished(root).unwrap().moved, 3);
    for item in items(root) {
        let Unit::Import { id, .. } = &item.unit else {
            panic!("{item:?}");
        };
        assert_eq!(item.paths, [preview(id)]);
    }
    assert_eq!(fs::read(&outside).unwrap(), b"the owner's own copy");
    assert_eq!(
        fs::read(root.join("imports/Made up.zip")).unwrap(),
        b"another file"
    );
    assert!(root.join(upload(A)).is_file());
}

#[cfg(unix)]
#[test]
fn a_link_in_the_imports_folder_is_not_taken() {
    let temp = journal();
    let root = temp.path();
    let elsewhere = TempDir::new().unwrap();
    let file = elsewhere.path().join("Made up.zip");
    fs::write(&file, b"the owner's own copy").unwrap();
    merge(root, A);
    fs::remove_file(root.join(upload(A))).unwrap();
    fs::remove_dir_all(root.join(preview(A))).unwrap();
    std::os::unix::fs::symlink(&file, root.join(upload(A))).unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), root.join(preview(A))).unwrap();
    assert_eq!(trash_finished(root).unwrap().moved, 0);
    assert!(root.join(upload(A)).is_symlink());
    assert!(root.join(preview(A)).is_symlink());
    assert!(items(root).is_empty());
}

#[test]
fn a_merge_still_going_is_settled_once_it_ends() {
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    let before = folder(root, A);
    let facts =
        crate::metadata::admit_running_attempt(root, A, 3_000, Some("journal_archive")).unwrap();
    let passed = trash_finished(root).unwrap();
    assert_eq!(passed.moved, 0);
    assert_eq!(passed.waiting, [(A.to_owned(), STILL_IMPORTING.to_owned())]);
    assert!(!done(root));
    assert_eq!(folder(root, A).len(), before.len());
    crate::metadata::record_completed_attempt(root, A, facts.generation, 4_000, None, None)
        .unwrap();
    assert_eq!(trash_finished(root).unwrap().moved, 1);
    assert!(done(root));
}

#[test]
fn a_merge_waiting_to_be_tried_again_is_settled_later() {
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    let now = jiff::Timestamp::now().as_millisecond().to_string();
    crate::record_queued_task(root, A, &now).unwrap();
    let passed = trash_finished(root).unwrap();
    assert_eq!((passed.moved, passed.waiting.len()), (0, 1), "{passed:?}");
    assert!(!done(root) && root.join(upload(A)).is_file());
}

#[test]
fn a_journal_still_being_restored_is_settled_once_it_is_back() {
    use solstone_core_journal_io::whole_journal_restore as restore;
    let temp = journal();
    let root = temp.path();
    // Its record is back and its files aren't yet.
    merge(root, A);
    fs::remove_file(root.join(upload(A))).unwrap();
    fs::remove_dir_all(root.join(preview(A))).unwrap();
    let source = restore::WholeJournalRestoreSource::Byo {
        repository: "made-up".to_owned(),
        backend: "s3".to_owned(),
    };
    let pending =
        restore::publish_whole_journal_restore(root, &source, &"a".repeat(64), "/made-up").unwrap();
    trash_finished(root).unwrap_err();
    assert!(!root.join(NOTE).exists());
    merge(root, A);
    restore::clear_whole_journal_restore(root, &pending).unwrap();
    assert_eq!(trash_finished(root).unwrap().moved, 1);
    assert!(done(root));
}

#[test]
fn a_zip_isnt_moved_from_under_a_merge_that_started_since() {
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    crate::metadata::admit_running_attempt(root, A, 3_000, Some("journal_archive")).unwrap();
    // Chosen before the merge started.
    let refused = MergedZips::trash(root, A, vec![upload(A)]).unwrap_err();
    assert!(matches!(refused, TrashError::Held(_)), "{refused:?}");
    assert!(root.join(upload(A)).is_file());
    // Chosen before it ended with something left out.
    let temp = journal();
    let root = temp.path();
    merge_with(root, A, |record| {
        record["merge_summary"]["imports_skipped"] = json!(1);
    });
    let refused = MergedZips::trash(root, A, vec![upload(A)]).unwrap_err();
    assert!(matches!(refused, TrashError::Missing(_)), "{refused:?}");
    assert!(root.join(upload(A)).is_file());
    assert!(items(root).is_empty());
}

#[test]
fn a_move_stopped_part_way_ends_as_one_whole_item() {
    let (zip, copy) = (upload(A), preview(A));
    // Stopped before the first move, and between the two; the note as the
    // stop left it, or gone.
    for back in [vec![zip.as_str(), copy.as_str()], vec![copy.as_str()]] {
        for noted in [false, true] {
            let temp = journal();
            let root = temp.path();
            merge(root, A);
            let before = folder(root, A);
            trash_finished(root).unwrap();
            let whole = items(root).remove(0);
            stopped(root, &whole, &back);
            if noted {
                write(root, NOTE, moving(A).as_bytes());
            } else {
                fs::remove_file(root.join(NOTE)).unwrap();
            }
            // Each file is in one place, never neither and never both.
            for path in &whole.paths {
                let held = root.join(".trash").join(&whole.id).join("files").join(path);
                assert!(root.join(path).exists() ^ held.exists(), "{path}");
            }
            // The pass comes first after a start, then the trash's own sweep.
            trash_finished(root).unwrap();
            assert_eq!(items(root).len(), 1, "{back:?} {noted}");
            let swept = crate::trash_kinds::sweep(root, jiff::Timestamp::now());
            assert_eq!((swept.resumed, swept.failed.len()), (1, 0), "{swept:?}");
            let settled = items(root);
            assert_eq!(settled.len(), 1);
            assert_eq!(settled[0].state, State::Trashed);
            assert_eq!(settled[0].paths, whole.paths);
            assert!(whole.paths.iter().all(|path| !root.join(path).exists()));
            recover(root, &whole.id);
            assert_eq!(folder(root, A), before);
            trash_finished(root).unwrap();
            assert_eq!(folder(root, A), before);
        }
    }
}

#[test]
fn a_stop_on_either_side_of_the_move_settles_on_the_next_pass() {
    // Before it: nothing had moved, so it does now.
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    let before = folder(root, A);
    write(root, NOTE, moving(A).as_bytes());
    assert_eq!(trash_finished(root).unwrap().moved, 1);
    assert!(done(root));
    // After it, and the owner took it back before the pass came again.
    recover(root, &items(root)[0].id);
    write(root, NOTE, moving(A).as_bytes());
    assert_eq!(trash_finished(root).unwrap().moved, 0);
    assert_eq!(folder(root, A), before);
    assert!(done(root));
    // A history that can't all be read could be hiding that: it stays.
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    write(root, "config/removals/damaged.json", b"{\"sch");
    write(root, NOTE, moving(A).as_bytes());
    assert_eq!(trash_finished(root).unwrap().moved, 0);
    assert!(root.join(upload(A)).is_file());
}

#[test]
fn what_cant_be_read_is_never_nothing_to_do() {
    type Damage = fn(&Path);
    let breaks: [(&str, Damage); 3] = [
        ("the note", |root| write(root, NOTE, b"{\"moved\": [")),
        ("the trash", |root| {
            write(
                root,
                ".trash/20261104T120000Z-0a1b2c3d/item.json",
                b"{\"sch",
            );
        }),
        ("imports", |root| {
            fs::rename(root.join("imports"), root.join("elsewhere")).unwrap();
            fs::write(root.join("imports"), b"not a folder").unwrap();
        }),
    ];
    for (name, damage) in breaks {
        let temp = journal();
        let root = temp.path();
        merge(root, A);
        damage(root);
        trash_finished(root).expect_err(name);
        let zip = if name == "imports" {
            root.join(upload(A).replacen("imports", "elsewhere", 1))
        } else {
            root.join(upload(A))
        };
        assert!(zip.is_file(), "{name}");
        assert!(name == "the note" || !root.join(NOTE).exists(), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn nothing_moves_before_it_is_written_down() {
    use std::os::unix::fs::PermissionsExt;
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    let before = folder(root, A);
    let config = root.join("config");
    fs::set_permissions(&config, fs::Permissions::from_mode(0o500)).unwrap();
    // The owner could take it back before a later pass could learn it had gone.
    let refused = trash_finished(root);
    fs::set_permissions(&config, fs::Permissions::from_mode(0o700)).unwrap();
    refused.unwrap_err();
    assert_eq!(folder(root, A), before);
    assert!(items(root).is_empty());
    assert_eq!(trash_finished(root).unwrap().moved, 1);
}

#[cfg(unix)]
#[test]
fn a_record_that_cant_be_read_just_now_is_tried_again() {
    use std::os::unix::fs::PermissionsExt;
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    let record = root.join(format!("imports/{A}/import.json"));
    fs::set_permissions(&record, fs::Permissions::from_mode(0o000)).unwrap();
    let passed = trash_finished(root).unwrap();
    assert_eq!((passed.moved, passed.waiting.len()), (0, 1), "{passed:?}");
    assert!(!done(root));
    fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(trash_finished(root).unwrap().moved, 1);
    assert!(done(root));
}

#[test]
fn a_second_pass_leaves_it_to_the_one_running() {
    let temp = journal();
    let root = temp.path();
    merge(root, A);
    let running = hold_lock(root.join(LOCK), LockOptions::default()).unwrap();
    assert_eq!(trash_finished(root), Ok(Passed::default()));
    assert!(root.join(upload(A)).is_file() && !root.join(NOTE).exists());
    drop(running);
    assert_eq!(trash_finished(root).unwrap().moved, 1);
}

#[test]
fn a_journal_that_never_imported_anything_gets_no_note() {
    let temp = journal();
    assert_eq!(trash_finished(temp.path()), Ok(Passed::default()));
    assert!(!temp.path().join(NOTE).exists());
    assert!(!temp.path().join("health").exists());
}

#[test]
fn only_this_kind_takes_a_merged_zip() {
    let temp = journal();
    let zip = Unit::Import {
        source: MERGED_ZIP.to_owned(),
        id: A.to_owned(),
    };
    let import = Unit::Import {
        source: "ics".to_owned(),
        id: A.to_owned(),
    };
    // The kind that takes a whole import would take this one's with it.
    let takers = |unit: &Unit| {
        with_kinds(temp.path(), |kinds| {
            kinds.iter().filter(|kind| kind.handles(unit)).count()
        })
    };
    assert_eq!((takers(&zip), takers(&import)), (1, 1));
    assert!(MergedZips.handles(&zip) && !MergedZips.handles(&import));
}
