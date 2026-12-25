// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A turn-off past an uploaded file that isn't here, and that the storage
//! doesn't have either. Deleting the backup loses nothing of it, so it holds
//! nothing up. Whatever may still have it does.

use solstone_core_backup::TURN_OFF_PROOF_FILE;

use super::super::super::tests::on_a_phone;
use super::question::{LONGER, TAGS, id, restored, uploaded};
use super::*;

const HELD: &str = "backup_only_held";
/// Where the recording was, from a journal's folder down.
const PLACE: &str = "chronicle/20260101/010000_001/audio.flac";

/// The recording folder is here, and the file offload uploaded isn't. The
/// storage has one backup of the journal, without it, and no upload.
fn gone() -> OwnStorage {
    let journal = OwnStorage::offloaded();
    journal.folder(FIRST);
    journal.record(&[uploaded(&journal, FIRST, "a1", RECORDING, 1)]);
    journal
}

/// A line for one upload of two files, `audio.flac` and `name`.
fn two_files(journal: &OwnStorage, name: &str) -> Vec<u8> {
    let line = uploaded(journal, FIRST, "a1", RECORDING, 1);
    let mut line: serde_json::Value = serde_json::from_slice(&line).unwrap();
    let mut second = line["files"][0].clone();
    second["name"] = json!(name);
    second["witness_id"] = json!("witness-second");
    second["archive_path"] = json!(format!("{STORED_IN}/{name}"));
    line["files"].as_array_mut().unwrap().push(second);
    record_line(line)
}

/// An erase took one of two files out of the upload and gave it a new id. It
/// still names both, and has only `kept`.
fn rewritten(journal: &OwnStorage, upload: &str, kept: &str) {
    journal.holds(upload, TAGS[0], RECORDING);
    journal.row(upload, |row| {
        row["original"] = json!(id("a1"));
        row["paths"] = json!([
            format!("{STORED_IN}/audio.flac"),
            format!("{STORED_IN}/clip.webm"),
        ]);
    });
    let mut trees = journal.storage.trees.lock().unwrap();
    trees.get_mut(&id(upload)).unwrap()["nodes"][0]["name"] = json!(kept);
}

impl OwnStorage {
    /// Refused as today, whatever was answered, and nothing deleted.
    fn refuses(&self, case: &str, reason: &str) {
        let (settings, held) = (
            self.settings(),
            self.storage.snapshots.lock().unwrap().clone(),
        );
        for answer in [None, Some("0123456789abcdef")] {
            let outcome = self.turn_off_with(answer);
            assert_eq!(held_reason(&outcome), Some(reason), "{case}");
            self.assert_kept(&outcome, reason, &settings);
            assert!(outcome.refused_before_effects(), "{case}");
        }
        assert_eq!(*self.storage.snapshots.lock().unwrap(), held, "{case}");
        assert!(!self.path().join(TURN_OFF_PROOF_FILE).exists(), "{case}");
    }

    fn in_a_backup(&self, path: &str) {
        let backup = self.storage.snapshots.lock().unwrap()[0].clone();
        self.storage
            .files
            .lock()
            .unwrap()
            .push((backup, path.into()));
    }

    /// Another snapshot that isn't an upload, of `paths`.
    fn another(&self, paths: &[&str], tags: &[&str]) {
        let row = json!({
            "id":id("f0"), "time":"2026-01-01T00:00:00Z", "paths":paths, "tags":tags,
        });
        self.storage.snapshots.lock().unwrap().push(id("f0"));
        let mut catalog = self.storage.catalog.lock().unwrap();
        catalog.as_array_mut().unwrap().push(row);
    }
}

#[test]
fn a_file_the_storage_does_not_have_either_does_not_keep_a_backup_on() {
    let journal = gone();
    let (storage, saved) = (
        journal.storage.clone(),
        journal.path().join(TURN_OFF_PROOF_FILE),
    );
    journal.storage.step(move |call| {
        // Own storage opens until the end, so there's nothing to save for later.
        assert!(call[0] != "forget" || !saved.exists());
        None
    });
    journal.finishes_unasked();
    assert_eq!(
        storage.asked(),
        [
            "list",
            "cat",
            "snapshots",
            "find", // the look
            "list",
            "unlock",
            "forget",
            "prune",
            "list",
            "list",
        ]
    );
    // An erase took it out of its upload, and the other file is here.
    for copies in [1, 2] {
        let journal = gone();
        journal.record(&[two_files(&journal, "clip.webm")]);
        fs::write(journal.folder(FIRST).join("clip.webm"), RECORDING).unwrap();
        for upload in ["b2", "c3"].into_iter().take(copies) {
            rewritten(&journal, upload, "clip.webm");
        }
        journal.finishes_unasked();
    }
}

#[test]
fn a_file_the_storage_may_still_have_keeps_a_backup_on() {
    type Change = Box<dyn Fn(&OwnStorage)>;
    let backed_up = |path: &'static str| -> Change {
        Box::new(move |journal| journal.in_a_backup(&format!("/journal/{path}")))
    };
    let said = |command: &'static str, code: i32, stderr: &'static str| -> Change {
        Box::new(move |journal| {
            journal.storage.step(move |call| {
                (call[0] == command).then(|| {
                    let stderr = stderr.into();
                    answer(code, "[]").map(|output| ToolOutput { stderr, ..output })
                })
            });
        })
    };
    let cases: [(&str, Change); 21] = [
        (
            "its upload has it",
            Box::new(|journal| journal.holds("a1", TAGS[1], RECORDING)),
        ),
        (
            "its upload was given a new id and has it",
            Box::new(|journal| rewritten(journal, "b2", "audio.flac")),
        ),
        (
            "the same, known only from this journal's own list",
            Box::new(|journal| {
                journal.holds("b2", TAGS[0], RECORDING);
                let moves = [(id("a1"), id("b2"))];
                crate::ledger::record_archive_moves(journal.path(), &moves).unwrap();
            }),
        ),
        (
            "one of two copies of its upload has it",
            Box::new(|journal| {
                rewritten(journal, "b2", "clip.webm");
                rewritten(journal, "c3", "audio.flac");
            }),
        ),
        (
            "what is in its upload can't be read",
            Box::new(|journal| {
                rewritten(journal, "b2", "clip.webm");
                journal.storage.trees.lock().unwrap().clear();
            }),
        ),
        ("a backup has it", backed_up(PLACE)),
        (
            "a backup has it in another letter case",
            backed_up("chronicle/20260101/010000_001/Audio.FLAC"),
        ),
        (
            "a backup has it in the trash",
            backed_up(".trash/20260102T000000Z-ab/files/chronicle/20260101/010000_001/audio.flac"),
        ),
        (
            "a backup has it set aside there",
            backed_up(
                ".trash/20260102T000000Z-ab/displaced/chronicle/20260101/010000_001/audio.flac",
            ),
        ),
        (
            "a backup from the journal's earlier folder has it",
            Box::new(|journal| {
                journal.another(&["C:\\Users\\made up\\journal"], &[]);
                journal.in_a_backup(&format!("/C/Users/made up/journal/{PLACE}"));
            }),
        ),
        (
            "a snapshot of a kind this doesn't know has it",
            Box::new(|journal| {
                journal.another(&["/theirs"], &["theirs"]);
                journal.in_a_backup(&format!("/theirs/{PLACE}"));
            }),
        ),
        (
            "a snapshot isn't of any one folder",
            Box::new(|journal| journal.another(&["/theirs", "/more"], &["theirs"])),
        ),
        (
            "the search passed over a snapshot",
            said("find", 0, "Ignoring \"0123abcd\": no matching ID found"),
        ),
        (
            "the search passed over a folder",
            said("find", 0, "Unable to load tree 0123abcd"),
        ),
        ("the search failed", said("find", 1, "Fatal: find stopped")),
        ("the search ran out of time", said("find", 124, "")),
        ("the storage's id can't be read", said("cat", 1, "")),
        ("the snapshots can't be listed", said("list", 1, "")),
        ("what they are can't be listed", said("snapshots", 1, "")),
        (
            "one of them isn't described",
            Box::new(|journal| {
                let mut catalog = journal.storage.catalog.lock().unwrap();
                catalog.as_array_mut().unwrap().clear();
            }),
        ),
        (
            "it was uploaded to other storage",
            Box::new(|journal| *journal.storage.id.lock().unwrap() = "c".repeat(64)),
        ),
    ];
    for (case, change) in cases {
        println!("{case}");
        let journal = gone();
        change(&journal);
        journal.refuses(case, HELD);
    }
}

/// A name with something in it that a search reads as a pattern.
#[test]
fn a_file_is_looked_for_by_its_own_name() {
    let name = "clip [1].webm";
    for backed_up in [false, true] {
        let journal = gone();
        journal.has(FIRST, RECORDING);
        journal.record(&[two_files(&journal, name)]);
        rewritten(&journal, "b2", "audio.flac");
        journal.row("b2", |row| {
            row["paths"][1] = json!(format!("{STORED_IN}/{name}"));
        });
        if backed_up {
            let folder = PLACE.rsplit_once('/').unwrap().0;
            journal.in_a_backup(&format!("/journal/{folder}/{name}"));
            journal.refuses("the backup has it", HELD);
        } else {
            journal.finishes_unasked();
        }
    }
}

/// Only a file that isn't here is looked for. Anything else that holds a
/// turn-off up still does, and then the storage isn't asked.
#[test]
fn a_gone_file_is_passed_only_when_nothing_else_is_in_the_way() {
    type Change = fn(&OwnStorage) -> Vec<u8>;
    let cases: [(&str, Change, &str); 5] = [
        (
            "another file is here at another size",
            |journal| {
                journal.has(SECOND, LONGER);
                uploaded(journal, SECOND, "b2", RECORDING, 1)
            },
            HELD,
        ),
        (
            "another recording isn't here",
            |journal| uploaded(journal, SECOND, "b2", RECORDING, 1),
            "backup_only_unplaced",
        ),
        (
            "an older line doesn't say where",
            |journal| {
                journal.folder(SECOND);
                record_line(json!({
                    "event_kind":"offload", "time":1, "snapshot_id":id("b2")[..8],
                    "day":"20260101", "stream":"_default", "segment":SECOND,
                    "files":[{"name":"audio.flac", "bytes":1, "sha256":"0".repeat(64)}],
                }))
            },
            HELD,
        ),
        (
            "a line was cut from the record",
            |journal| uploaded(journal, SECOND, "b2", RECORDING, 1)[..40].to_vec(),
            HELD,
        ),
        (
            "a line of the record can't be read",
            |journal| {
                let line = uploaded(journal, SECOND, "b2", RECORDING, 1);
                [&line[..40], b"\n", &line[..40]].concat()
            },
            "offload_record_unavailable",
        ),
    ];
    for (case, more, reason) in cases {
        println!("{case}");
        let journal = gone();
        let more = more(&journal);
        journal.record(&[uploaded(&journal, FIRST, "a1", RECORDING, 1), more]);
        journal.refuses(case, reason);
        assert!(journal.storage.asked().is_empty(), "{case}");
    }
}

/// What the storage still has comes back first, and then nothing is in the way.
#[test]
fn one_file_the_storage_still_has_is_brought_back_first() {
    let journal = gone();
    journal.record(&[two_files(&journal, "clip.webm")]);
    rewritten(&journal, "b2", "clip.webm");
    journal.refuses("the other file is only there", HELD);
    fs::write(journal.folder(FIRST).join("clip.webm"), RECORDING).unwrap();
    journal.finishes_unasked();
}

/// A yes to a backup that couldn't be looked into says nothing about a file that
/// is gone since.
#[test]
fn no_answer_stands_in_for_looking() {
    let journal = gone();
    journal.has(FIRST, RECORDING);
    journal.storage.fail("snapshots", 1);
    let code = journal.asks(None).code;
    journal.lost(FIRST);
    let settings = journal.settings();
    let outcome = journal.turn_off_with(Some(&code));
    journal.assert_kept(&outcome, HELD, &settings);
    drop(outcome);
    // Nor is what the record doesn't name passed over beside one.
    let journal = gone();
    journal.holds("c3", TAGS[0], LONGER);
    let question = journal.asks_then_finishes();
    assert_eq!(question.copies.count, 1);
    assert_eq!(question.copies.bytes, Some(LONGER.len() as u64));
}

/// The gone upload's line has the same file as an older one's. The storage has
/// that older upload, and it may be the only copy.
#[test]
fn a_gone_upload_does_not_answer_for_an_older_one() {
    let journal = gone();
    journal.holds("a1", TAGS[0], RECORDING);
    let lines = [
        uploaded(&journal, FIRST, "a1", RECORDING, 1),
        restored(FIRST, "a1", 2),
        uploaded(&journal, FIRST, "b2", RECORDING, 5),
    ];
    journal.record(&lines);
    let question = journal.asks_then_finishes();
    assert_eq!(question.copies.count, 1);
}

/// The first recording at this place was approved for offload and moved away, so
/// its upload may be the only copy. Another came to its place and was uploaded,
/// and its owner deleted the original instead. That says nothing of the first.
#[test]
fn an_upload_that_was_let_go_of_does_not_answer_for_an_older_one() {
    use solstone_core_journal_io::media::MediaDirectory;
    use solstone_core_retention::let_go::NOTED;
    use solstone_core_retention::original_trash::{Originals, trash_originals};
    for first in [None, Some(RECORDING), Some(LONGER)] {
        for erased in [false, true] {
            let journal = OwnStorage::offloaded();
            journal.has(FIRST, RECORDING);
            let line = uploaded(&journal, FIRST, "b2", RECORDING, 5);
            let mut line: serde_json::Value = serde_json::from_slice(&line).unwrap();
            line["manifest_id"] = json!(format!("{NOTED}b2"));
            journal.holds("b2", TAGS[1], RECORDING);
            let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
            let here = Path::new("chronicle/20260101").join(FIRST);
            let here = MediaDirectory::open(root, &here).unwrap();
            let said = json!({
                "tract":"retention", "event":"original_uploaded", "ts":5000,
                "manifest_id":line["manifest_id"], "journal_id":line["journal_id"],
                "folder":here.identity(),
                "files":[{"name":"audio.flac", "witness_id":"witness-b2"}],
            });
            fs::write(
                journal.folder(FIRST).join("events.jsonl"),
                format!("{said}\n"),
            )
            .unwrap();
            let mut lines = Vec::new();
            if let Some(bytes) = first {
                journal.holds("a1", TAGS[1], bytes);
                lines.push(uploaded(&journal, FIRST, "a1", bytes, 1));
            }
            lines.push(record_line(line));
            journal.record(&lines);
            let target = solstone_core_retention::receipt::Target {
                day: "20260101".into(),
                stream: "_default".into(),
                dir: FIRST.into(),
            };
            let item = trash_originals(
                journal.path(),
                &target,
                vec!["audio.flac".into()],
                solstone_core_removals::Action::OriginalsRelease,
                Surface::Cli,
                &|| Ok(()),
            )
            .unwrap();
            if erased {
                solstone_core_trash::erase_with(
                    journal.path(),
                    &[&Originals],
                    &item.id,
                    solstone_core_removals::Action::Erase,
                    Surface::Cli,
                    None,
                    false,
                )
                .unwrap();
            }
            let Some(bytes) = first else {
                journal.finishes_unasked();
                continue;
            };
            let question = journal.asks_then_finishes();
            assert_eq!(question.copies.count, 1);
            assert_eq!(question.copies.bytes, Some(bytes.len() as u64));
        }
    }
}

/// Neither does one the storage doesn't have, when the log here says that an
/// original of that name was deleted: it can be the later recording's.
#[test]
fn a_deletion_beside_a_gone_upload_does_not_answer_for_an_older_one() {
    let journal = gone();
    journal.holds("a1", TAGS[1], LONGER);
    let deleted = json!({
        "tract":"retention", "event":"original_deleted", "ts":NOW * 1000,
        "name":"audio.flac", "class":"owner_raw_release",
    });
    fs::write(
        journal.folder(FIRST).join("events.jsonl"),
        format!("{deleted}\n"),
    )
    .unwrap();
    journal.record(&[
        uploaded(&journal, FIRST, "a1", LONGER, 1),
        uploaded(&journal, FIRST, "b2", RECORDING, 5),
    ]);
    let question = journal.asks_then_finishes();
    assert_eq!(question.copies.count, 1);
}

/// Neither does one that came back and was deleted here, whatever is in them. An
/// upload that came back itself is answered for as before.
#[test]
fn a_deletion_answers_only_for_an_upload_that_came_back() {
    for first in [RECORDING, LONGER] {
        for (a1_came_back, asked) in [(false, true), (true, false)] {
            let journal = OwnStorage::offloaded();
            journal.holds("a1", TAGS[1], first);
            journal.holds("b2", TAGS[1], RECORDING);
            let deleted = json!({
                "tract":"retention", "event":"original_deleted", "ts":7000,
                "name":"audio.flac", "class":"owner_raw_release",
            });
            let log = journal.folder(FIRST).join("events.jsonl");
            fs::write(log, format!("{deleted}\n")).unwrap();
            let mut lines = vec![uploaded(&journal, FIRST, "a1", first, 1)];
            if a1_came_back {
                lines.push(restored(FIRST, "a1", 2));
            }
            lines.push(uploaded(&journal, FIRST, "b2", RECORDING, 5));
            lines.push(restored(FIRST, "b2", 6));
            journal.record(&lines);
            if asked {
                let question = journal.asks_then_finishes();
                assert_eq!(question.copies.count, 1);
                assert_eq!(question.copies.bytes, Some(first.len() as u64));
            } else {
                journal.finishes_unasked();
            }
        }
    }
}

#[test]
fn nothing_is_deleted_when_another_file_is_gone_since_the_look() {
    let journal = gone();
    let first = uploaded(&journal, FIRST, "a1", RECORDING, 1);
    journal.folder(SECOND);
    let second = uploaded(&journal, SECOND, "b2", RECORDING, 1);
    let ledger = crate::ledger::ledger_path_for_day(journal.path(), "20260101").unwrap();
    journal.storage.step(move |call| {
        if call[0] == "unlock" {
            fs::write(&ledger, [&first[..], &second].concat()).unwrap();
        }
        None
    });
    let settings = journal.settings();
    let outcome = journal.turn_off();
    journal.assert_kept(&outcome, "backup_changed", &settings);
    assert_eq!(outcome.remote().unwrap().delete_attempts(), 0);
    assert!(!journal.storage.asked().iter().any(|call| call == "forget"));
}

/// Neither a restore nor a turn-off passes over anything there.
#[test]
fn a_phone_passes_over_nothing() {
    let journal = gone();
    on_a_phone(|| journal.refuses("a phone", HELD));
    assert!(journal.storage.asked().is_empty());
    journal.finishes_unasked();
}
