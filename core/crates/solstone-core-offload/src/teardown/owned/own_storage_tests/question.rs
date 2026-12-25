// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a turn-off asks before it deletes something that may be only in the
//! backup, and what it doesn't ask about.

use sha2::{Digest, Sha256};

use super::super::super::{Amount, TeardownQuestion};
use super::*;

/// Up to 2.0.41 an upload had the first of these.
pub(super) const TAGS: [&str; 2] = ["solstone-archive", "spb-offload-archive"];
const OTHER: &[u8] = b"synthetic RECORDING";
pub(super) const LONGER: &[u8] = b"synthetic recording, and more of it";
/// 2026-01-01T00:00:00Z, when every upload here was made.
const UPLOADED: i64 = 1_767_225_600;

pub(super) fn id(upload: &str) -> String {
    upload.repeat(32)
}

fn file(recording: &[u8]) -> serde_json::Value {
    json!({
        "name":"audio.flac", "bytes":recording.len(),
        "sha256":format!("{:x}", Sha256::digest(recording)),
    })
}

/// A record line saying `upload` holds `segment`'s recording, from second `at`.
pub(super) fn uploaded(
    journal: &OwnStorage,
    segment: &str,
    upload: &str,
    recording: &[u8],
    at: u64,
) -> Vec<u8> {
    let root = JournalRoot::open(journal.path()).unwrap();
    let mut file = file(recording);
    file["witness_id"] = json!(format!("witness-{upload}"));
    file["archive_path"] = json!(format!("{STORED_IN}/audio.flac"));
    file["processing"] = json!({"record":null, "has_analysis_row":true});
    record_line(json!({
        "event_kind":"offload_archive_v2", "schema_version":2, "time":at, "day":"20260101",
        "stream":"_default", "segment":segment, "segment_dir":segment, "layout":"direct",
        "journal_id":root.identity().observation_id(), "manifest_id":format!("manifest-{upload}"),
        "repository_id":"a".repeat(64), "snapshot_id":id(upload), "files":[file],
    }))
}

/// A record line saying that what `upload` holds was brought back.
pub(super) fn restored(segment: &str, upload: &str, at: u64) -> Vec<u8> {
    record_line(json!({
        "event_kind":"offload_restore_v2", "schema_version":2, "time":at, "day":"20260101",
        "stream":"_default", "segment":segment, "operation_id":format!("restore-{upload}"),
        "files":[{
            "witness_id":format!("witness-{upload}"), "name":"audio.flac",
            "disposition":"published",
        }],
    }))
}

impl OwnStorage {
    /// Offload has been on, and the backup holds one backup of the journal.
    pub(super) fn offloaded() -> Self {
        let journal = Self::new(Storage::holding(1));
        let on = json!({"enabled":true, "budget_bytes":1, "floor_bytes":null});
        solstone_core_backup::set_offload(journal.path(), on.as_object().unwrap()).unwrap();
        journal
    }

    pub(super) fn record(&self, lines: &[Vec<u8>]) {
        let ledger = crate::ledger::ledger_path_for_day(self.path(), "20260101").unwrap();
        fs::create_dir_all(ledger.parent().unwrap()).unwrap();
        fs::write(ledger, lines.concat()).unwrap();
    }

    /// Put an upload of `recording` in the backup.
    pub(super) fn holds(&self, upload: &str, tag: &str, recording: &[u8]) {
        let piece = format!("{:x}", Sha256::digest(recording));
        self.storage.snapshots.lock().unwrap().push(id(upload));
        let mut catalog = self.storage.catalog.lock().unwrap();
        catalog.as_array_mut().unwrap().push(json!({
            "id":id(upload), "time":"2026-01-01T00:00:00Z", "tags":[tag],
            "paths":[format!("{STORED_IN}/audio.flac")],
            "summary":{"total_files_processed":1, "total_bytes_processed":recording.len()},
        }));
        let node = json!({
            "name":"audio.flac", "type":"file", "size":recording.len(), "content":[piece],
            "mtime":format!("2026-01-01T00:00:00Z, {upload}"),
        });
        let tree = json!({"nodes":[node]});
        self.storage.trees.lock().unwrap().insert(id(upload), tree);
    }

    pub(super) fn row(&self, upload: &str, change: impl FnOnce(&mut serde_json::Value)) {
        let mut catalog = self.storage.catalog.lock().unwrap();
        let mut rows = catalog.as_array_mut().unwrap().iter_mut();
        change(rows.find(|row| row["id"] == json!(id(upload))).unwrap());
    }

    pub(super) fn folder(&self, segment: &str) -> std::path::PathBuf {
        let folder = self.path().join("chronicle/20260101").join(segment);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    pub(super) fn has(&self, segment: &str, recording: &[u8]) {
        fs::write(self.folder(segment).join("audio.flac"), recording).unwrap();
    }

    pub(super) fn lost(&self, segment: &str) {
        fs::remove_file(self.folder(segment).join("audio.flac")).unwrap();
    }

    /// The question a turn-off ends in, with everything as it was.
    pub(super) fn asks(&self, answer: Option<&str>) -> TeardownQuestion {
        let (settings, held) = (
            self.settings(),
            self.storage.snapshots.lock().unwrap().clone(),
        );
        self.storage.calls.lock().unwrap().clear();
        let outcome = self.turn_off_with(answer);
        self.assert_kept(&outcome, "backup_unaccounted", &settings);
        assert!(outcome.refused_before_effects());
        assert_eq!(*self.storage.snapshots.lock().unwrap(), held);
        let only_looked =
            |asked: &String| ["list", "snapshots", "cat", "find"].contains(&asked.as_str());
        assert!(self.storage.asked().iter().all(only_looked));
        let Some(TeardownRunRefusal::Question(question)) = outcome.refusal() else {
            panic!("a question")
        };
        assert_eq!(question.changed, answer.is_some());
        TeardownQuestion::clone(question)
    }

    /// It asks, a yes to something else asks the same again, and its own yes
    /// finishes.
    pub(super) fn asks_then_finishes(self) -> TeardownQuestion {
        let question = self.asks(None);
        let again = self.asks(Some("0123456789abcdef"));
        assert_eq!(again.code, question.code);
        self.assert_off(self.turn_off_with(Some(&question.code)));
        question
    }

    pub(super) fn finishes_unasked(self) {
        self.assert_off(self.turn_off());
    }

    /// Stopped with nothing deleted, because what it looked at has changed: the
    /// side the owner is told about, and the counts.
    fn stops(&self, answer: Option<&str>) -> (String, Vec<usize>) {
        let settings = self.settings();
        let outcome = self.turn_off_with(answer);
        self.assert_kept(&outcome, "backup_changed", &settings);
        assert_eq!(outcome.remote().unwrap().delete_attempts(), 0);
        assert!(!self.storage.asked().iter().any(|call| call == "forget"));
        assert!(*self.storage.data.lock().unwrap());
        let detail = cause(&outcome).unwrap().said.unwrap();
        let (side, counts) = detail.split_once(':').unwrap();
        let counts = counts.split(|c: char| !c.is_ascii_digit());
        (
            side.to_owned(),
            counts.filter_map(|count| count.parse().ok()).collect(),
        )
    }
}

fn copies(count: u64, bytes: usize) -> Amount {
    Amount {
        count,
        bytes: Some(bytes as u64),
        uploaded: Some((UPLOADED, UPLOADED)),
    }
}

/// A recording that offload uploaded, whose recording is here.
fn one_upload(tag: &str) -> OwnStorage {
    let journal = OwnStorage::offloaded();
    journal.has(FIRST, RECORDING);
    journal.holds("a1", tag, RECORDING);
    journal.record(&[uploaded(&journal, FIRST, "a1", RECORDING, 1)]);
    journal
}

#[test]
fn an_upload_the_record_does_not_name_is_asked_about() {
    for tag in TAGS {
        // The line that named it is gone, or the day's whole file.
        let journal = one_upload(tag);
        journal.holds("b2", tag, LONGER);
        let question = journal.asks_then_finishes();
        assert!(question.unread.is_none());
        assert_eq!(question.copies, copies(1, LONGER.len()));
        assert_eq!(question.others, Amount::default());
    }
}

#[test]
fn an_ordinary_turn_off_looks_once_more_and_asks_nothing() {
    let never = OwnStorage::new(Storage::holding(1));
    for journal in [never, one_upload(TAGS[0]), one_upload(TAGS[1])] {
        let storage = journal.storage.clone();
        journal.finishes_unasked();
        assert_eq!(
            storage.asked(),
            [
                "list",
                "snapshots", // the look
                "list",
                "unlock",
                "forget",
                "prune",
                "list",
                "list",
            ]
        );
    }
}

/// `after` is what happened to the recording since second 2, when it came back.
fn brought_back_and(after: impl FnOnce(&OwnStorage), older_line: bool, tag: &str) -> OwnStorage {
    let journal = one_upload(tag);
    if older_line {
        let line = |mut line: serde_json::Value| {
            for (key, value) in [
                ("day", "20260101"),
                ("stream", "_default"),
                ("segment", FIRST),
            ] {
                line[key] = json!(value);
            }
            record_line(line)
        };
        journal.record(&[
            line(json!({
                "event_kind":"offload", "time":1, "snapshot_id":id("a1")[..8],
                "files":[file(RECORDING)],
            })),
            line(json!({"event_kind":"restore", "time":2})),
        ]);
    } else {
        journal.record(&[
            uploaded(&journal, FIRST, "a1", RECORDING, 1),
            restored(FIRST, "a1", 2),
        ]);
    }
    after(&journal);
    journal
}

fn note(event: &str, class: &str, ts: Option<i64>) -> String {
    let mut note = json!({"tract":"retention", "event":event, "name":"audio.flac", "class":class});
    if let Some(ts) = ts {
        note["ts"] = json!(ts);
    }
    format!("{note}\n")
}

#[test]
fn a_copy_that_was_brought_back_is_asked_about_once_its_recording_is_not_here() {
    let removed = |notes: String| {
        move |journal: &OwnStorage| {
            journal.lost(FIRST);
            fs::write(journal.folder(FIRST).join("events.jsonl"), notes).unwrap();
        }
    };
    let deleted = |class, ts| note("original_deleted", class, ts);
    for (older_line, tag) in [(false, TAGS[0]), (true, TAGS[1])] {
        let unanswered = [
            (
                "offload removed it",
                deleted("offload_raw_release", Some(3000)),
            ),
            (
                "the note is older",
                deleted("owner_raw_release", Some(1999)),
            ),
            (
                "in the same second",
                deleted("owner_raw_release", Some(2999)),
            ),
            ("the note has no time", deleted("owner_raw_release", None)),
            (
                "taken out of the trash",
                deleted("owner_raw_release", Some(3000))
                    + &note("original_recovered", "", Some(4000)),
            ),
            ("no note", String::new()),
        ];
        for (case, notes) in unanswered {
            println!("{case}");
            let journal = brought_back_and(removed(notes), older_line, tag);
            let question = journal.asks_then_finishes();
            assert_eq!(
                (question.copies.count, question.copies.bytes),
                (1, Some(19))
            );
            assert_eq!(question.copies.uploaded, Some((1, 1)));
        }
        brought_back_and(|journal| journal.has(FIRST, b"short"), older_line, tag)
            .asks_then_finishes();
        for class in [
            "owner_raw_release",
            "owner_voice_raw_release",
            "policy_raw_release",
            "import_raw_release",
        ] {
            println!("{class}");
            brought_back_and(removed(deleted(class, Some(3000))), older_line, tag)
                .finishes_unasked();
        }
        let whole = |journal: &OwnStorage| {
            journal.lost(FIRST);
            fs::write(journal.folder(FIRST).join("tombstone.json"), "{}").unwrap();
        };
        brought_back_and(whole, older_line, tag).finishes_unasked();
        brought_back_and(|_| (), older_line, tag).finishes_unasked();
        // Nothing is lost with a backup that doesn't hold it either.
        let journal = brought_back_and(|journal| journal.lost(FIRST), older_line, tag);
        journal.storage.snapshots.lock().unwrap().pop();
        journal
            .storage
            .catalog
            .lock()
            .unwrap()
            .as_array_mut()
            .unwrap()
            .pop();
        journal.finishes_unasked();
    }
}

/// A restore can list a copy again, and it can come back again.
#[test]
fn a_copy_listed_twice_is_asked_about_once() {
    let journal = one_upload(TAGS[0]);
    let line = |upload: &str, at| {
        let line = uploaded(&journal, FIRST, upload, RECORDING, at);
        let mut line: serde_json::Value = serde_json::from_slice(&line).unwrap();
        line["snapshot_id"] = json!(id("a1"));
        record_line(line)
    };
    journal.record(&[
        line("a1", 1),
        restored(FIRST, "a1", 2),
        line("a2", 1),
        restored(FIRST, "a2", 3),
    ]);
    journal.lost(FIRST);
    let question = journal.asks_then_finishes();
    assert_eq!(
        (question.copies.count, question.copies.bytes),
        (1, Some(RECORDING.len() as u64))
    );
}

/// An older line doesn't say which folder it means, and two could be meant.
#[test]
fn an_older_copy_with_no_one_place_is_asked_about() {
    let two_folders = |journal: &OwnStorage| journal.has("010000_001_again", RECORDING);
    brought_back_and(two_folders, true, TAGS[1]).asks_then_finishes();
}

#[test]
fn a_copy_that_a_later_upload_replaced_is_asked_about_unless_it_is_the_same() {
    for tag in TAGS {
        for (now, asked) in [(LONGER, true), (OTHER, true), (RECORDING, false)] {
            let journal = one_upload(tag);
            journal.has(FIRST, now);
            journal.holds("b2", tag, now);
            journal.record(&[
                uploaded(&journal, FIRST, "a1", RECORDING, 1),
                uploaded(&journal, FIRST, "b2", now, 5),
            ]);
            if asked {
                let question = journal.asks_then_finishes();
                assert_eq!(question.copies.bytes, Some(RECORDING.len() as u64));
            } else {
                journal.finishes_unasked();
            }
        }
    }
}

#[test]
fn a_second_upload_whose_line_was_lost_is_asked_about() {
    for tag in TAGS {
        let journal = brought_back_and(|journal| journal.lost(FIRST), false, tag);
        journal.holds("b2", tag, RECORDING);
        let question = journal.asks_then_finishes();
        assert_eq!(question.copies.count, 2);
    }
}

#[test]
fn an_upload_that_holds_just_what_a_named_one_holds_is_not_asked_about() {
    for tag in TAGS {
        let journal = one_upload(tag);
        journal.holds("b2", tag, RECORDING);
        journal.finishes_unasked();
        // The same size, and something else in it. Either can be the one that is
        // here, so both are asked about, and any other copy of the named one.
        let replaced = || {
            let journal = one_upload(tag);
            journal.holds("b2", tag, OTHER);
            journal
        };
        assert_eq!(replaced().asks_then_finishes().copies.count, 2);
        let journal = replaced();
        journal.holds("c3", tag, RECORDING);
        assert_eq!(journal.asks_then_finishes().copies.count, 3);
        // The recording was brought back, and is gone again.
        let journal = brought_back_and(|journal| journal.lost(FIRST), false, tag);
        journal.holds("b2", tag, RECORDING);
        journal.asks_then_finishes();
        // The owner removed it since, so only the copy no line names is left to ask about.
        let removed = |journal: &OwnStorage| {
            let gone = note("original_deleted", "owner_raw_release", Some(3000));
            journal.lost(FIRST);
            fs::write(journal.folder(FIRST).join("events.jsonl"), gone).unwrap();
        };
        let journal = brought_back_and(removed, false, tag);
        journal.holds("b2", tag, RECORDING);
        assert_eq!(journal.asks_then_finishes().copies.count, 1);
        // One that can't be read, and then no comparison counts.
        let journal = one_upload(tag);
        journal.holds("b2", tag, RECORDING);
        journal.holds("c3", tag, RECORDING);
        journal.storage.trees.lock().unwrap().remove(&id("c3"));
        assert_eq!(journal.asks_then_finishes().copies.count, 3);
    }
}

/// An upload of several files, and another version of one of them that no line
/// names. That one can't be matched to a file, but it's never deleted unasked.
#[test]
fn another_version_of_one_file_of_several_is_still_asked_about() {
    for tag in TAGS {
        let build = || {
            let journal = one_upload(tag);
            let line = uploaded(&journal, FIRST, "a1", RECORDING, 1);
            let mut line: serde_json::Value = serde_json::from_slice(&line).unwrap();
            let mut clip = line["files"][0].clone();
            for (key, value) in [
                ("name", json!("clip.webm")),
                ("bytes", json!(LONGER.len())),
                ("sha256", json!(format!("{:x}", Sha256::digest(LONGER)))),
                ("witness_id", json!("witness-clip")),
                ("archive_path", json!(format!("{STORED_IN}/clip.webm"))),
            ] {
                clip[key] = value;
            }
            line["files"].as_array_mut().unwrap().push(clip);
            journal.record(&[record_line(line)]);
            fs::write(journal.folder(FIRST).join("clip.webm"), LONGER).unwrap();
            journal.row("a1", |row| {
                row["paths"] = json!([
                    format!("{STORED_IN}/audio.flac"),
                    format!("{STORED_IN}/clip.webm"),
                ]);
                row["summary"] = json!({
                    "total_files_processed":2,
                    "total_bytes_processed":RECORDING.len() + LONGER.len(),
                });
            });
            journal
        };
        build().finishes_unasked();
        let journal = build();
        journal.holds("b2", tag, OTHER);
        assert_eq!(journal.asks_then_finishes().copies.count, 1);
    }
}

/// How far a comparison got, or whether restic could say what is there, doesn't
/// decide whether an owner who said yes is asked again.
#[test]
fn a_yes_to_more_is_a_yes_to_less() {
    let build = || {
        let journal = one_upload(TAGS[0]);
        journal.holds("b2", TAGS[0], RECORDING);
        journal.holds("c3", TAGS[0], LONGER);
        journal
    };
    let journal = build();
    let trees = std::mem::take(&mut *journal.storage.trees.lock().unwrap());
    let widest = journal.asks(None);
    assert_eq!(widest.copies.count, 3);
    *journal.storage.trees.lock().unwrap() = trees;
    assert_eq!(journal.asks(None).copies.count, 1);
    journal.assert_off(journal.turn_off_with(Some(&widest.code)));

    let journal = build();
    let narrow = journal.asks(None);
    journal.storage.fail("snapshots", 1);
    let blind = journal.asks(Some(&narrow.code));
    assert!(narrow.unread.is_none() && blind.unread.is_some());
    journal.storage.works_again();
    journal.assert_off(journal.turn_off_with(Some(&blind.code)));
}

#[test]
fn a_yes_covers_what_was_shown_and_nothing_since() {
    let journal = one_upload(TAGS[0]);
    journal.holds("b2", TAGS[0], LONGER);
    let shown = journal.asks(None);
    journal.holds("c3", TAGS[0], OTHER);
    let more = journal.asks(Some(&shown.code));
    assert_eq!(more.copies.count, 3);
    journal.assert_off(journal.turn_off_with(Some(&more.code)));

    // The same when the backup couldn't be looked into.
    let journal = brought_back_and(|_| (), false, TAGS[0]);
    journal.storage.fail("snapshots", 1);
    let shown = journal.asks(None);
    assert_eq!(shown.copies, Amount::default());
    journal.lost(FIRST);
    let more = journal.asks(Some(&shown.code));
    assert_eq!(more.copies.count, 1);
    journal.assert_off(journal.turn_off_with(Some(&more.code)));
}

#[test]
fn nothing_is_deleted_when_the_backup_or_the_journal_changes_after_the_look() {
    // Another computer's backup arrives once this one has been looked at.
    let journal = one_upload(TAGS[0]);
    let storage = Arc::downgrade(&journal.storage);
    journal.storage.step(move |call| {
        if call[0] == "snapshots" {
            let storage = storage.upgrade().unwrap();
            storage.snapshots.lock().unwrap().push(id("d4"));
        }
        None
    });
    // The journal's own backup, the upload, and then the other computer's.
    assert_eq!(journal.stops(None), ("backup".to_owned(), vec![2, 3]));
    journal.storage.works_again();
    assert!(journal.asks(None).unread.is_some());

    // The recording that says an upload can go is lost: while its copy is
    // compared, and after the look is over. Or the owner deletes it, and then
    // there's only the other upload to ask about.
    for (at, by_owner) in [("cat", false), ("unlock", false), ("unlock", true)] {
        let journal = brought_back_and(|_| (), false, TAGS[0]);
        journal.holds("b2", TAGS[0], RECORDING);
        let folder = journal.folder(FIRST);
        journal.storage.step(move |call| {
            if call[0] == at {
                let _ = fs::remove_file(folder.join("audio.flac"));
                if by_owner {
                    let gone = note("original_deleted", "owner_raw_release", Some(3000));
                    fs::write(folder.join("events.jsonl"), gone).unwrap();
                }
            }
            None
        });
        let counts = if by_owner { vec![1, 0] } else { vec![1] };
        assert_eq!(journal.stops(None), ("journal".to_owned(), counts));
        journal.storage.works_again();
        let left = if by_owner { 1 } else { 2 };
        assert_eq!(journal.asks(None).copies.count, left);
    }
}

#[test]
fn nothing_is_deleted_when_the_record_is_lost_after_the_look() {
    for cut in [false, true] {
        let journal = one_upload(TAGS[0]);
        if cut {
            let line = uploaded(&journal, FIRST, "a1", RECORDING, 1);
            journal.record(&[line.clone(), line[..40].to_vec()]);
        }
        let record = journal.path().join("health/offload");
        journal.storage.step(move |call| {
            if call[0] == "unlock" {
                let _ = fs::remove_dir_all(&record);
            }
            None
        });
        assert_eq!(journal.stops(None), ("journal".to_owned(), vec![1, 0]));
    }

    // Only one of its lines, and every recording is still here.
    let journal = one_upload(TAGS[0]);
    journal.has(SECOND, LONGER);
    journal.holds("b2", TAGS[0], LONGER);
    let first = uploaded(&journal, FIRST, "a1", RECORDING, 1);
    let second = uploaded(&journal, SECOND, "b2", LONGER, 1);
    journal.record(&[first.clone(), second]);
    let ledger = crate::ledger::ledger_path_for_day(journal.path(), "20260101").unwrap();
    journal.storage.step(move |call| {
        if call[0] == "unlock" {
            fs::write(&ledger, &first).unwrap();
        }
        None
    });
    assert_eq!(journal.stops(None), ("journal".to_owned(), vec![2, 1]));
}

#[test]
fn a_backup_of_something_else_is_asked_about_as_that() {
    for (change, bytes) in [
        (json!({"tags":["theirs"]}), Some(7)),
        (json!({"paths":["/theirs", "/more"], "tags":null}), Some(7)),
        (json!({"tags":["theirs"], "summary":null}), None),
    ] {
        let journal = one_upload(TAGS[0]);
        journal.holds("e5", TAGS[0], b"sixteen");
        journal.row("e5", |row| {
            for (key, value) in change.as_object().unwrap() {
                row[key] = value.clone();
            }
            if row["tags"].is_null() {
                row.as_object_mut().unwrap().remove("tags");
            }
        });
        let question = journal.asks_then_finishes();
        assert_eq!(question.copies, Amount::default());
        assert_eq!((question.others.count, question.others.bytes), (1, bytes));
    }
}

#[test]
fn an_upload_is_known_by_its_id_and_by_the_one_it_had() {
    // The record's line gives eight characters, and another upload starts alike.
    let journal = brought_back_and(|_| (), true, TAGS[1]);
    journal.finishes_unasked();
    let journal = brought_back_and(|_| (), true, TAGS[1]);
    journal.holds("a1", TAGS[1], LONGER);
    let alike = format!("{}{}", "a1".repeat(4), "f".repeat(56));
    *journal
        .storage
        .snapshots
        .lock()
        .unwrap()
        .last_mut()
        .unwrap() = alike.clone();
    journal.storage.catalog.lock().unwrap()[2]["id"] = json!(alike);
    assert_eq!(journal.asks_then_finishes().copies.count, 1);

    // An erase took one of its two files and gave it a new id.
    let erased = |row: &mut serde_json::Value| {
        row["original"] = json!(id("a1"));
        row["paths"] = json!([
            format!("{STORED_IN}/audio.flac"),
            format!("{STORED_IN}/gone.webm")
        ]);
    };
    for (named, asked) in [(true, false), (false, true)] {
        let journal = one_upload(TAGS[0]);
        journal.holds("b2", TAGS[0], RECORDING);
        journal.storage.snapshots.lock().unwrap().remove(1);
        journal
            .storage
            .catalog
            .lock()
            .unwrap()
            .as_array_mut()
            .unwrap()
            .remove(1);
        journal.row("b2", erased);
        if named {
            journal.has(FIRST, RECORDING);
            fs::write(journal.folder(FIRST).join("gone.webm"), b"abc").unwrap();
            let line = uploaded(&journal, FIRST, "a1", RECORDING, 1);
            let mut line: serde_json::Value = serde_json::from_slice(&line).unwrap();
            let mut second = line["files"][0].clone();
            second["name"] = json!("gone.webm");
            second["witness_id"] = json!("witness-second");
            second["archive_path"] = json!(format!("{STORED_IN}/gone.webm"));
            second["bytes"] = json!(3);
            line["files"].as_array_mut().unwrap().push(second);
            journal.record(&[record_line(line)]);
        }
        if asked {
            journal.asks_then_finishes();
        } else {
            journal.finishes_unasked();
        }
    }
}

/// What a turn-off refuses by itself it still refuses, with any answer.
#[test]
fn no_answer_gets_past_a_refusal() {
    let gone = one_upload(TAGS[0]);
    gone.lost(FIRST);
    let unplaced = one_upload(TAGS[0]);
    fs::remove_dir_all(unplaced.folder(FIRST)).unwrap();
    // One that isn't here is looked for in the backup, which has it.
    for (journal, reason, looked) in [
        (gone, "backup_only_held", true),
        (unplaced, "backup_only_unplaced", false),
    ] {
        journal.holds("b2", TAGS[0], LONGER);
        let settings = journal.settings();
        for answer in [None, Some("0123456789abcdef")] {
            let outcome = journal.turn_off_with(answer);
            journal.assert_kept(&outcome, reason, &settings);
            assert!(outcome.refused_before_effects());
            assert_eq!(journal.storage.asked().is_empty(), !looked);
        }
    }
}

/// A line was cut from the record, which says nothing of what the line named.
#[test]
fn a_cut_record_goes_by_what_the_backup_holds() {
    let cut = |journal: &OwnStorage| {
        let line = uploaded(journal, FIRST, "a1", RECORDING, 1);
        journal.record(&[line.clone(), line[..40].to_vec()]);
    };
    // With every upload named and every recording here, nothing is asked.
    let journal = one_upload(TAGS[0]);
    cut(&journal);
    journal.finishes_unasked();
    // An upload that holds just what a named one does is no reason to ask.
    let journal = one_upload(TAGS[0]);
    journal.holds("b2", TAGS[0], RECORDING);
    cut(&journal);
    journal.finishes_unasked();
    let journal = one_upload(TAGS[0]);
    journal.holds("b2", TAGS[0], LONGER);
    cut(&journal);
    assert_eq!(journal.asks_then_finishes().copies.count, 1);
    // What the record says is only in the backup is brought back first.
    let journal = one_upload(TAGS[0]);
    cut(&journal);
    journal.lost(FIRST);
    let settings = journal.settings();
    let outcome = journal.turn_off();
    journal.assert_kept(&outcome, "backup_only_held", &settings);
    drop(outcome);
    // A yes to a backup that couldn't be looked into is none here.
    let journal = one_upload(TAGS[0]);
    journal.storage.fail("snapshots", 1);
    let code = journal.asks(None).code;
    cut(&journal);
    for answer in [None, Some(code.as_str())] {
        let settings = journal.settings();
        let outcome = journal.turn_off_with(answer);
        journal.assert_kept(&outcome, "backup_unread", &settings);
        assert_eq!(cause(&outcome).unwrap().code, "failed");
        assert!(outcome.refused_before_effects());
    }
}

#[test]
fn a_backup_that_cannot_be_looked_into_is_asked_about_as_that() {
    type Change = fn(&Storage);
    let changes: [(&str, Change); 4] = [
        ("listing_incomplete", |storage| {
            storage
                .catalog
                .lock()
                .unwrap()
                .as_array_mut()
                .unwrap()
                .pop();
        }),
        ("malformed", |storage| {
            *storage.catalog.lock().unwrap() = json!({})
        }),
        ("failed", |storage| storage.fail("snapshots", 1)),
        ("timeout", |storage| storage.fail("snapshots", 124)),
    ];
    for (code, change) in changes {
        for journal in [one_upload(TAGS[0]), OwnStorage::new(Storage::holding(1))] {
            change(&journal.storage);
            let cause = journal.asks_then_finishes().unread.unwrap();
            assert_eq!(cause.code, code);
            // Restic says nothing about one it left out, or in a listing it finished.
            let said =
                matches!(code, "failed" | "timeout").then(|| "Fatal: snapshots stopped".into());
            assert_eq!(cause.said, said);
        }
    }
}

#[test]
fn sizes_and_dates_are_given_only_when_they_are_known() {
    let journal = one_upload(TAGS[0]);
    journal.holds("b2", TAGS[0], LONGER);
    journal.holds("c3", TAGS[0], &RECORDING[..9]);
    journal.row("c3", |row| row["time"] = json!("2026-03-04T05:06:07Z"));
    let question = journal.asks(None);
    let both = LONGER.len() as u64 + 9;
    assert_eq!(
        (question.copies.count, question.copies.bytes),
        (2, Some(both))
    );
    assert_eq!(question.copies.uploaded, Some((UPLOADED, 1_772_600_767)));
    // A backup made by a restic that kept no summary.
    journal.row("c3", |row| row["summary"] = json!(null));
    let question = journal.asks(None);
    assert_eq!((question.copies.count, question.copies.bytes), (2, None));
}
