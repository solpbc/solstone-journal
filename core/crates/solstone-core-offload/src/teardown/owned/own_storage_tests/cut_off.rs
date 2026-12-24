// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Turning off a backup after a restore or a delete was cut off.

use std::ffi::OsStr;
use std::panic::{AssertUnwindSafe, catch_unwind};

use solstone_core_journal_io::media::{
    MediaDirectory, MediaPrimitive, MediaStage, REMOVAL_ORIGINAL_LEAF, run_with_media_hook,
};
use solstone_core_retention::restore_intent::RESTORE_DOWNLOAD_LEAF;

use super::question::{TAGS, restored, uploaded};
use super::*;

const DAY: &str = "chronicle/20260101";
/// Just before the file goes, and just after.
const BEFORE: MediaPrimitive = MediaPrimitive::BeforeClaimDelete;
const AFTER: MediaPrimitive = MediaPrimitive::AfterClaimDelete;

/// Two uploads the backup holds, of two recordings that are here.
fn two_uploads() -> OwnStorage {
    let journal = OwnStorage::offloaded();
    let lines = [(FIRST, "ab", 1), (SECOND, "cd", 2)].map(|(segment, upload, at)| {
        journal.holds(upload, TAGS[0], RECORDING);
        journal.has(segment, RECORDING);
        uploaded(&journal, segment, upload, RECORDING, at)
    });
    journal.record(&lines);
    journal
}

/// A delete of the first recording that ended at `cut`, and a restore that ended
/// while it wrote its record and its download.
fn cut_off(journal: &OwnStorage, cut: MediaPrimitive) {
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    let activity = ActivityLease::try_acquire(root.clone()).unwrap();
    let day = MediaDirectory::open(root, Path::new(DAY)).unwrap();
    let source = day.open_child(OsStr::new(FIRST)).unwrap().unwrap();
    let name = OsStr::new("audio.flac");
    let expected = source.observe_file(name).unwrap().unwrap();
    let stage = MediaStage::create(day, activity).unwrap();
    let moved = stage.diagnostic_path().join(REMOVAL_ORIGINAL_LEAF);
    let ended = catch_unwind(AssertUnwindSafe(|| {
        run_with_media_hook(
            cut,
            || -> io::Result<()> { panic!("the process ended here") },
            || source.remove_observed(name, &expected, stage),
        )
    }));
    assert!(ended.is_err());
    assert_eq!(moved.is_file(), cut == BEFORE);
    assert!(!journal.folder(FIRST).join(name).exists());
    let download = journal.path().join(DAY).join(".tmp-offload-cut-off");
    fs::create_dir(&download).unwrap();
    fs::write(download.join(RESTORE_DOWNLOAD_LEAF), &RECORDING[..4]).unwrap();
    let records = journal.path().join("health/offload/restore-intents");
    fs::create_dir_all(&records).unwrap();
    fs::write(records.join(".tmp_cut_off.tmp"), b"{\"version\"").unwrap();
}

fn left(journal: &OwnStorage) -> usize {
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    observe_obligations(&root).unwrap().entries().len()
}

/// The original that was put back counts as here, so nothing is asked.
#[test]
fn what_a_cut_off_job_left_does_not_keep_a_backup_on() {
    let journal = two_uploads();
    cut_off(&journal, BEFORE);
    assert_eq!(left(&journal), 3);
    let original = journal.folder(FIRST).join("audio.flac");
    journal.assert_off(journal.turn_off());
    assert_eq!(left(&journal), 0);
    assert_eq!(fs::read(original).unwrap(), RECORDING);
}

/// Clearing up lets a turn-off start. What it then finds is what it would have
/// found in a journal with nothing left over.
#[test]
fn what_is_only_in_the_backup_still_counts_after_a_cut_off_job() {
    for cut in [BEFORE, AFTER] {
        let journal = two_uploads();
        cut_off(&journal, cut);
        if cut == BEFORE {
            journal.lost(SECOND);
        }
        let settings = journal.settings();
        let outcome = journal.turn_off();
        journal.assert_kept(&outcome, "backup_only_held", &settings);
        assert!(*journal.storage.data.lock().unwrap());
        assert_eq!(left(&journal), 0);
    }

    // It had been brought back, so its owner may say yes to losing the copy.
    let journal = two_uploads();
    let ledger = crate::ledger::ledger_path_for_day(journal.path(), "20260101").unwrap();
    let mut lines = fs::read(&ledger).unwrap();
    lines.extend(restored(SECOND, "cd", 3));
    fs::write(&ledger, lines).unwrap();
    cut_off(&journal, BEFORE);
    journal.lost(SECOND);
    let question = journal.asks(None);
    assert_eq!(question.copies.count, 1);
    assert_eq!(left(&journal), 0);
    journal.assert_off(journal.turn_off_with(Some(&question.code)));
}

/// While another job has the journal, nothing is cleared under it. Something no
/// job can clear still refuses, and the owner can read what it is.
#[test]
fn what_cannot_be_cleared_still_keeps_a_backup_on_and_says_why() {
    let journal = two_uploads();
    cut_off(&journal, BEFORE);
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    let busy = ActivityLease::try_acquire(root).unwrap();
    assert_eq!(held_reason(&journal.turn_off()), Some("backup_busy"));
    drop(busy);
    assert_eq!(left(&journal), 3);

    let unknown = journal.path().join("health/offload/restore-intents/a.json");
    fs::write(&unknown, b"not a record").unwrap();
    let outcome = journal.turn_off();
    assert_eq!(held_reason(&outcome), None);
    assert!(outcome.refused_before_effects());
    let said = cause(&outcome).unwrap().said.unwrap();
    assert!(
        said.starts_with("the journal still has something from a restore"),
        "{said}"
    );
    assert!(unknown.exists() && *journal.storage.data.lock().unwrap());
}
