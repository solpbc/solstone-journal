// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A hosted turn-off past an uploaded file that isn't here and that the storage
//! doesn't have either. The last thing it deletes is what opens the backup, so a
//! try that stops there is finished by what an earlier one saved.

use std::path::PathBuf;

use solstone_core_backup::TURN_OFF_PROOF_FILE;

use super::super::super::{cause, held_reason};
use super::*;

const HELD: &str = "backup_only_held";

fn snapshot(id: &str) -> String {
    format!("owner/snapshots/{}", id.repeat(64))
}

impl HostedBackup {
    /// The recording folder is here, and the file offload uploaded isn't. The
    /// storage has one backup of the journal, without it, and no upload.
    fn past_a_gone_file() -> Self {
        let backup = Self::never_used();
        backup.journal.archive(true);
        assert!(backup.storage().keys.remove(&snapshot("b")));
        backup
    }

    /// The same, stopped once its last delete had taken `config`.
    fn at_the_end() -> Self {
        let backup = Self::past_a_gone_file();
        backup.cut("owner/config");
        backup
    }

    fn proof(&self) -> PathBuf {
        self.journal.temp.path().join(TURN_OFF_PROOF_FILE)
    }

    fn change_proof(&self, change: impl FnOnce(&mut serde_json::Value)) {
        let mut proof = serde_json::from_slice(&fs::read(self.proof()).unwrap()).unwrap();
        change(&mut proof);
        fs::write(self.proof(), proof.to_string()).unwrap();
    }

    /// Stopped by the storage once the delete that names `last` has taken it.
    fn cut(&self, last: &str) {
        self.storage().cut_after = Some(Box::leak(last.to_owned().into()));
        let result = self.journal.run();
        assert_eq!(held_reason(&result), Some("teardown_partial"), "{last}");
        assert!(!result.attempts().clear(), "{last}");
        assert!(!self.storage().keys.contains(last));
        assert!(self.proof().is_file(), "{last}");
    }

    /// The record names another file of the same upload, which isn't here either.
    fn one_more_is_gone(&self) {
        let (ledger, line) = archive_record(self.journal.temp.path(), "010000_001_full");
        let mut line: serde_json::Value = serde_json::from_str(&line).unwrap();
        let mut second = line["files"][0].clone();
        second["name"] = json!("second.webm");
        second["witness_id"] = json!("witness-second");
        second["archive_path"] = json!("/stage/second.webm");
        line["files"].as_array_mut().unwrap().push(second);
        fs::write(ledger, format!("{line}\n")).unwrap();
    }

    fn refuses_every_key(&self) {
        let keys = solstone_core_backup::get_keys(self.journal.temp.path());
        let keys = keys.unwrap().unwrap();
        self.storage()
            .refused_keys
            .extend([keys.daily_key, keys.recovery_key]);
    }
}

#[test]
fn a_turn_off_past_a_gone_file_can_be_finished_wherever_it_stopped() {
    let snapshot = snapshot("a");
    for last in [
        &snapshot[..],
        "owner/index/1",
        "owner/data/aa/1",
        "owner/config",
        "owner/keys/1",
    ] {
        println!("{last}");
        let backup = HostedBackup::past_a_gone_file();
        backup.cut(last);
        backup.finished();
        assert!(!backup.proof().exists(), "{last}");
    }
    // All of it is gone, and the settings weren't cleared yet.
    let backup = HostedBackup::at_the_end();
    backup.storage().keys.clear();
    backup.finished();
}

/// It's on the disk before anything is deleted, and only when there's something
/// to go by later.
#[test]
fn what_it_goes_by_is_saved_before_the_first_delete() {
    for (backup, expected) in [
        (HostedBackup::past_a_gone_file(), true),
        (HostedBackup::offloaded(), false),
        (HostedBackup::never_used(), false),
    ] {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (notes, proof) = (seen.clone(), backup.proof());
        backup.interrupt(
            |asked| matches!(asked.last(), Some(Asked::Delete(_))),
            move || {
                notes.lock().unwrap().push(proof.is_file());
                None
            },
        );
        backup.finished();
        assert_eq!(*seen.lock().unwrap(), [expected]);
        assert!(!backup.proof().exists());
    }
}

#[test]
#[cfg(unix)]
fn a_restart_of_the_computer_does_not_keep_it_from_being_finished() {
    use solstone_core_journal_io::saved_place::saved_before_a_restart;
    let backup = HostedBackup::at_the_end();
    let root = JournalRoot::open(backup.journal.temp.path()).unwrap();
    let saved = fs::read_to_string(backup.proof()).unwrap();
    let before = saved_before_a_restart(&root, &saved);
    assert_ne!(before, saved);
    fs::write(backup.proof(), before).unwrap();
    backup.finished();
}

/// Once nothing opens the backup, only a saved one that fits goes on, and only
/// while the storage itself says that this is its end.
#[test]
fn the_end_is_refused_unless_what_was_saved_fits_and_nothing_is_left() {
    const UNSAID: &str = "<ListBucketResult></ListBucketResult>";
    type Change = fn(&HostedBackup);
    let listing = |answer: Instead| {
        move |backup: &HostedBackup| {
            backup.interrupt(
                |asked| asked.last() == Some(&Asked::Objects),
                move || Some(answer),
            );
        }
    };
    let changes: [(&str, Change); 13] = [
        ("nothing was saved", |backup| {
            fs::remove_file(backup.proof()).unwrap();
        }),
        ("it is damaged", |backup| {
            fs::write(backup.proof(), "{").unwrap();
        }),
        ("it is cut short", |backup| {
            let saved = fs::read(backup.proof()).unwrap();
            fs::write(backup.proof(), &saved[..saved.len() - 1]).unwrap();
        }),
        ("it is of another version", |backup| {
            backup.change_proof(|proof| proof["version"] = json!(2));
        }),
        ("it is of another journal", |backup| {
            backup.change_proof(|proof| proof["journal_path"] = json!("/elsewhere"));
        }),
        ("the sign-in is another", |backup| {
            let saved = fs::read(backup.proof()).unwrap();
            let journal = backup.journal.temp.path();
            let mut binding = solstone_core_backup::load_hosted_binding(journal).unwrap();
            binding.broker_token = "another".into();
            save_hosted_binding(journal, &binding).unwrap();
            assert!(!backup.proof().exists(), "another setup forgets it");
            fs::write(backup.proof(), saved).unwrap();
        }),
        ("another file is gone", |backup| backup.one_more_is_gone()),
        ("a snapshot is left", |backup| {
            backup.storage().keys.insert(snapshot("d"));
        }),
        ("something is left where snapshots are", |backup| {
            let key = "owner/snapshots/notes.txt".to_owned();
            backup.storage().keys.insert(key);
        }),
        ("a key that should open it doesn't", |backup| {
            backup.storage().keys.insert("owner/config".into());
            backup.refuses_every_key();
        }),
        ("it is another backup", |backup| {
            let mut storage = backup.storage();
            storage.keys.insert("owner/config".into());
            storage.id = Some("d".repeat(64));
        }),
        ("another copy of the journal has it", |backup| {
            backup.storage().taken_over = true;
        }),
        ("the snapshots can't be listed", |backup| {
            backup.storage().odd_listing = Some(None);
        }),
    ];
    for (case, change) in changes {
        println!("{case}");
        let backup = HostedBackup::at_the_end();
        change(&backup);
        let deletes_before = deletes(&backup.storage().asked);
        backup.refused(HELD);
        assert_eq!(deletes(&backup.storage().asked), deletes_before, "{case}");
    }
    for answer in [Instead::Fail, Instead::Answer(UNSAID), Instead::Silence] {
        let backup = HostedBackup::at_the_end();
        listing(answer)(&backup);
        backup.refused(HELD);
        backup.finished();
    }
}

/// The rest of the backup is still there to look through, so that is what counts.
#[test]
fn what_was_saved_is_no_reason_not_to_look_again() {
    // One that says too little is replaced by what this look showed.
    let backup = HostedBackup::past_a_gone_file();
    backup.cut("owner/data/aa/1");
    fs::write(backup.proof(), "{").unwrap();
    backup.cut("owner/config");
    backup.finished();
    // One that fits stays as it was, so another file that is gone since can be
    // passed now, and not once nothing opens the backup.
    let backup = HostedBackup::past_a_gone_file();
    backup.cut("owner/data/aa/1");
    let saved = fs::read(backup.proof()).unwrap();
    backup.one_more_is_gone();
    backup.cut("owner/config");
    assert_eq!(fs::read(backup.proof()).unwrap(), saved);
    backup.refused(HELD);
    // Something arrived since that has the file.
    let backup = HostedBackup::past_a_gone_file();
    backup.cut(&snapshot("a"));
    backup.holds_upload("b", 3);
    backup.refused(HELD);
}

/// The recovery key opens a backup whose daily key is gone.
#[test]
fn the_storage_is_known_by_either_key() {
    let daily = |backup: &HostedBackup| {
        let keys = solstone_core_backup::get_keys(backup.journal.temp.path());
        let daily = keys.unwrap().unwrap().daily_key;
        backup.storage().refused_keys.insert(daily);
    };
    let backup = HostedBackup::past_a_gone_file();
    assert!(backup.storage().keys.remove(&snapshot("a")));
    daily(&backup);
    backup.finished();
    let changes: [fn(&mut HostedStorage); 2] = [
        |storage| storage.id = Some("d".repeat(64)),
        // What is in it is read with the daily key only.
        |storage| assert!(storage.keys.insert(snapshot("a"))),
    ];
    for change in changes {
        let backup = HostedBackup::past_a_gone_file();
        assert!(backup.storage().keys.remove(&snapshot("a")));
        daily(&backup);
        change(&mut backup.storage());
        backup.refused(HELD);
    }
}

#[test]
fn a_file_hosted_storage_may_still_have_keeps_a_backup_on() {
    type Change = fn(&HostedBackup);
    let changes: [(&str, Change); 6] = [
        ("its upload has it", |backup| backup.holds_upload("b", 3)),
        ("a backup has it", |backup| {
            let place = "/journal/chronicle/20260101/010000_001_full/clip.webm";
            let file = ("a".repeat(64), place.to_owned());
            backup.storage().files.push(file);
        }),
        ("nothing opens it", |backup| {
            assert!(backup.storage().keys.remove("owner/config"));
        }),
        ("the keys are gone", |backup| backup.without_keys()),
        ("it can't be reached", |backup| {
            backup.storage().odd_listing = Some(None);
        }),
        ("another copy of the journal has it", |backup| {
            backup.storage().taken_over = true;
        }),
    ];
    for (case, change) in changes {
        println!("{case}");
        let backup = HostedBackup::past_a_gone_file();
        change(&backup);
        backup.refused(HELD);
        assert!(backup.storage().asked.is_empty(), "{case}");
        assert!(!backup.proof().exists(), "{case}");
    }
    let mut backup = HostedBackup::past_a_gone_file();
    let loopback = backup.without_restic();
    backup.refused(HELD);
    drop(loopback);
}

#[test]
fn a_hosted_delete_past_a_gone_file_stops_when_another_is_gone() {
    let backup = HostedBackup::past_a_gone_file();
    let held = backup.storage().keys.clone();
    let (ledger, line) = archive_record(backup.journal.temp.path(), "010000_001_full");
    let second = line
        .replace("clip.webm", "second.webm")
        .replace("\"witness\"", "\"witness-second\"")
        .replace("\"manifest\"", "\"manifest-second\"");
    assert_ne!(line, second);
    backup.interrupt(
        |asked| asked.last() == Some(&Asked::Objects),
        move || {
            fs::write(&ledger, format!("{line}{second}")).unwrap();
            None
        },
    );
    assert_eq!(backup.stopped("backup_changed"), [0; 4]);
    assert_eq!(backup.storage().keys, held);
}

/// Nothing is deleted that couldn't be finished later, and the storage isn't
/// what is said to have failed.
#[test]
fn nothing_is_deleted_when_it_cannot_be_saved() {
    let backup = HostedBackup::past_a_gone_file();
    fs::create_dir_all(backup.proof().join("in the way")).unwrap();
    let (before, held) = (backup.journal.effects(), backup.storage().keys.clone());
    let result = backup.journal.run();
    assert_eq!(held_reason(&result), Some("teardown_not_started"));
    assert_eq!(cause(&result).unwrap().code, "turn_off_record_unsaved");
    assert!(!result.attempts().clear());
    drop(result);
    assert_eq!(backup.journal.effects(), before);
    assert_eq!(backup.storage().keys, held);
    assert!(backup.storage().asked.is_empty());
    fs::remove_dir_all(backup.proof()).unwrap();
    backup.finished();
}
