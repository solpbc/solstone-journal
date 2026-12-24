// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::cli_restore::{CliRestoreSettlement, run_cli_restore};
use solstone_core_backup::archive_admission::Clock;
use solstone_core_journal_io::activity_obligations::{NativeObligation, observe_obligations};
use solstone_core_journal_io::archive_recovery::ArchiveRecoveryBinding;
use solstone_core_journal_io::media::{
    MediaStage, REMOVAL_ORIGINAL_LEAF, RemovalEffect, retire_orphan_root_carriers,
    with_shared_storage,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

struct FixedClock;
impl Clock for FixedClock {
    fn now_unix(&self) -> i64 {
        3
    }
    fn iso_week(&self) -> u8 {
        41
    }
}

fn completed_fixture() -> (Fixture, PathBuf) {
    let f = Fixture::new(false);
    let allowed = Cell::new(true);
    let outcome = f.staged(&allowed).commit(2, options());
    assert!(outcome.hold.is_none(), "{:?}", outcome.hold);
    let intent = &outcome.record.as_ref().unwrap().intent;
    assert_eq!(
        intent.retirement,
        solstone_core_retention::restore_intent::MarkRetirement::NoMark
    );
    assert_eq!(intent.register, Obligation::NotRequired);
    assert_eq!(intent.event_recorded, Obligation::Complete);
    assert_eq!(intent.marker, Obligation::Complete);
    assert_eq!(intent.cleanup, Obligation::Complete);
    assert!(intent.recovery_binding.is_none());
    let operation_id = intent.event.operation_id.clone();
    let name =
        solstone_core_journal_io::activity_obligations::intent_filename(&operation_id).unwrap();
    let path = f
        .temp
        .path()
        .join("health/offload/restore-intents")
        .join(name);
    assert!(path.is_file());
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    drop(outcome);
    (f, path)
}

fn run(f: &Fixture) -> crate::cli_restore::OwnedRestoreCliRun {
    run_cli_restore(f.temp.path(), Arc::new(FixedClock), None)
}

fn nothing_left(f: &Fixture) {
    let left = observe_obligations(&f.root).unwrap();
    assert!(left.entries().is_empty(), "{:?}", left.entries());
}

fn leftovers(f: &Fixture) -> Vec<PathBuf> {
    let left = observe_obligations(&f.root).unwrap();
    left.entries()
        .iter()
        .map(|left| match left {
            NativeObligation::Stage { relative, .. }
            | NativeObligation::Intent { relative, .. } => relative.clone(),
        })
        .collect()
}

/// Nothing of `before` is left. A run that goes on to the backup makes an empty
/// folder of its own.
fn cleared(f: &Fixture, before: &[PathBuf]) {
    let left = leftovers(f);
    assert!(!before.is_empty());
    assert!(!left.iter().any(|left| before.contains(left)), "{left:?}");
    for own in left {
        let own = f.temp.path().join(own);
        assert_eq!(fs::read_dir(&own).unwrap().count(), 0, "{own:?}");
    }
}

/// Refused because of `left`, with the lock already let go.
fn held_by(f: &Fixture, run: &crate::cli_restore::OwnedRestoreCliRun, left: &str) {
    assert_eq!(run.result().status, "refused");
    assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
    assert_eq!(run.settlement(), CliRestoreSettlement::Held);
    let detail = run.result().reason_detail.as_deref().unwrap();
    assert!(detail.contains(left), "{detail:?}");
    assert!(ActivityLease::try_acquire(Arc::clone(&f.root)).is_ok());
}

/// The computer restarted, and gave the journal's disk another device number.
#[cfg(unix)]
fn restart(f: &Fixture, intent: &Path) {
    for saved in [intent, &f.ledger()] {
        let before = solstone_core_journal_io::saved_place::saved_before_a_restart(
            &f.root,
            &fs::read_to_string(saved).unwrap(),
        );
        fs::write(saved, before).unwrap();
    }
}

#[test]
fn ordinary_cli_retires_completed_no_mark_before_empty_selection() {
    retires_completed_no_mark(|_, _| ());
    #[cfg(unix)]
    retires_completed_no_mark(restart);
}

fn retires_completed_no_mark(since: impl Fn(&Fixture, &Path)) {
    let (f, path) = completed_fixture();
    since(&f, &path);
    let ledger = fs::read(f.ledger()).unwrap();
    let catalog = read_complete_catalog(&f.root).unwrap();
    assert!(
        catalog
            .days
            .iter()
            .flat_map(|day| &day.segments)
            .all(|segment| segment.active.is_empty())
    );
    let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
    assert_eq!(run.result().status, "no_op", "{:?}", run.result());
    assert_eq!(run.result().reason.as_deref(), Some("nothing_to_restore"));
    assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
    assert_eq!(run.result().files_restored, 0);
    assert_eq!(run.result().bytes_restored, 0);
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
    assert_eq!(read_complete_catalog(&f.root).unwrap(), catalog);
    assert!(
        !path.exists(),
        "ordinary CLI left the completed NoMark intent"
    );
    assert!(observe_obligations(&f.root).unwrap().entries().is_empty());
    assert!(!f.temp.path().join("health/retention-marks.json").exists());
}

/// An approved removal ended after it took the original out of its recording.
fn interrupted_removal(f: &Fixture) -> PathBuf {
    fs::write(f.temp.path().join("source/foreign.bin"), b"foreign").unwrap();
    let activity = ActivityLease::try_acquire(Arc::clone(&f.root)).unwrap();
    let source = MediaDirectory::open(Arc::clone(&f.root), Path::new("source")).unwrap();
    let parent = MediaDirectory::open(Arc::clone(&f.root), Path::new("")).unwrap();
    let stage = MediaStage::create(parent, activity).unwrap();
    let original = stage.diagnostic_path().join(REMOVAL_ORIGINAL_LEAF);
    let expected = source
        .observe_file(OsStr::new("foreign.bin"))
        .unwrap()
        .unwrap();
    let (removal, consumed) = run_with_media_hook(
        MediaPrimitive::AfterRemovalClaim,
        || Err(std::io::Error::other("interrupted original removal")),
        || source.remove_observed(OsStr::new("foreign.bin"), &expected, stage),
    );
    assert!(consumed);
    assert_eq!(removal.receipt().effect, RemovalEffect::Claimed);
    assert_eq!(fs::read(&original).unwrap(), b"foreign");
    original
}

#[test]
fn ordinary_cli_clears_a_restore_and_a_removal_that_were_cut_off() {
    for deleted in [false, true] {
        let (f, path) = completed_fixture();
        let ledger = fs::read(f.ledger()).unwrap();
        let moved = interrupted_removal(&f);
        if deleted {
            fs::write(f.temp.path().join("source/tombstone.json"), b"{}").unwrap();
        }
        let run = run(&f);
        assert_eq!(run.result().status, "no_op", "{:?}", run.result());
        assert_eq!(run.result().reason.as_deref(), Some("nothing_to_restore"));
        nothing_left(&f);
        assert!(!path.exists() && !moved.exists());
        // Back under its own name, unless the owner deleted its recording.
        let back = fs::read(f.temp.path().join("source/foreign.bin")).ok();
        assert_eq!(back.as_deref(), (!deleted).then_some(&b"foreign"[..]));
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    }
}

/// With nothing left in the backup either, it doesn't say that there's nothing
/// to restore.
#[test]
fn ordinary_cli_refuses_what_it_cannot_explain() {
    for (relative, why) in [
        (
            "health/offload/restore-intents/unknown.json",
            "unknown.json: restore record can't be read",
        ),
        (
            ".tmp-offload-unknown/payload",
            ".tmp-offload-unknown: folder couldn't be cleared",
        ),
    ] {
        let (f, path) = completed_fixture();
        let ledger = fs::read(f.ledger()).unwrap();
        let unknown = f.temp.path().join(relative);
        fs::create_dir_all(unknown.parent().unwrap()).unwrap();
        fs::write(&unknown, b"unknown").unwrap();
        let run = run(&f);
        held_by(&f, &run, why);
        assert_eq!(fs::read(&unknown).unwrap(), b"unknown");
        // The restore it can explain is finished all the same.
        assert!(!path.exists());
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    }
}

/// Only the computer that has the disk knows that nobody else is at work.
#[test]
fn ordinary_cli_clears_nothing_on_a_network_drive() {
    let (f, path) = completed_fixture();
    let temporary = path.with_file_name(".tmp_1_0.tmp");
    fs::write(&temporary, b"").unwrap();
    let census = observe_obligations(&f.root).unwrap().into_entries();
    let run = with_shared_storage(|| run(&f));
    held_by(&f, &run, "private local activity is not qualified");
    assert_eq!(observe_obligations(&f.root).unwrap().into_entries(), census);
    assert!(path.exists() && temporary.exists());
}

#[test]
fn ordinary_cli_lets_go_when_a_record_cannot_be_moved_aside() {
    let (f, path) = completed_fixture();
    let original = fs::read(&path).unwrap();
    let ledger = fs::read(f.ledger()).unwrap();
    let (run, consumed) = run_with_media_hook(
        MediaPrimitive::StageCreated,
        || Err(std::io::ErrorKind::PermissionDenied.into()),
        || run(&f),
    );
    assert!(consumed);
    held_by(&f, &run, "restore couldn't be cleared");
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
    assert_eq!(self::run(&f).result().status, "no_op");
    nothing_left(&f);
}

/// The clean-up is cut off while it removes a finished record. What it leaves is
/// cleared by the next one.
#[test]
fn ordinary_cli_clears_what_its_own_clean_up_left() {
    // The record is out of its folder, put aside, or already deleted.
    for cut in [
        MediaPrimitive::BeforeRemovalClaim,
        MediaPrimitive::AfterRemovalClaim,
        MediaPrimitive::BeforeClaimDelete,
        MediaPrimitive::AfterClaimDelete,
        MediaPrimitive::StageRemove,
    ] {
        let (f, path) = completed_fixture();
        let ledger = fs::read(f.ledger()).unwrap();
        let (cut_off, consumed) = run_with_media_hook(
            cut,
            || panic!("the process ended here"),
            || run_cli_restore(f.temp.path(), Arc::new(FixedClock), None),
        );
        assert!(consumed);
        assert_eq!(cut_off.settlement(), CliRestoreSettlement::Unknown);
        assert_eq!(cut_off.result().status, "error");
        assert_eq!(path.exists(), cut == MediaPrimitive::BeforeRemovalClaim);
        // Nothing is kept once it has answered.
        assert!(ActivityLease::try_acquire(Arc::clone(&f.root)).is_ok());
        assert!(!observe_obligations(&f.root).unwrap().entries().is_empty());
        let next = run(&f);
        assert_eq!(next.result().status, "no_op", "{cut:?} {:?}", next.result());
        nothing_left(&f);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
    }
}

#[test]
fn ordinary_cli_stopped_during_clean_up_finishes_one_removal_and_starts_no_other() {
    use solstone_core_backup::archive_admission::ArchiveCancellation;
    let (f, path) = completed_fixture();
    let ledger = fs::read(f.ledger()).unwrap();
    // Another record of the same restore. It goes after the first.
    let mut other: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    other["event"]["operation_id"] = "f".repeat(32).into();
    let second = path.with_file_name(format!("{}.json", "f".repeat(32)));
    fs::write(&second, serde_json::to_vec(&other).unwrap()).unwrap();
    let records = || [&path, &second].map(|path| path.exists());

    let cancellation = ArchiveCancellation::new();
    let signal = cancellation.clone();
    let (stopped, consumed) = run_with_media_hook(
        MediaPrimitive::AfterClaimDelete,
        move || {
            signal.cancel();
            Ok(())
        },
        || {
            crate::cli_restore::run_cli_restore_with_cancellation(
                f.temp.path(),
                Arc::new(FixedClock),
                None,
                cancellation,
            )
        },
    );
    assert!(consumed);
    held_by(&f, &stopped, "cancelled");
    assert_eq!(records().iter().filter(|there| **there).count(), 1);
    assert_eq!(run(&f).result().status, "no_op");
    assert_eq!(records(), [false, false]);
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
}

/// A whole-journal restore that starts waiting just before the lock is taken.
#[test]
fn ordinary_cli_clears_nothing_once_a_whole_journal_restore_waits() {
    use solstone_core_journal_io::whole_journal_restore::{
        hold_target_for_restore, release_target_for_restore,
    };
    /// Reads the clock at the end of each check.
    struct WaitsAfter(std::sync::atomic::AtomicUsize, PathBuf);
    impl Clock for WaitsAfter {
        fn now_unix(&self) -> i64 {
            if self.0.fetch_sub(1, std::sync::atomic::Ordering::SeqCst) == 1 {
                hold_target_for_restore(&self.1);
            }
            3
        }
        fn iso_week(&self) -> u8 {
            41
        }
    }
    let mut settled = vec![];
    for checks in 1..=8 {
        let (f, path) = completed_fixture();
        let clock = WaitsAfter(checks.into(), f.temp.path().to_owned());
        let run = run_cli_restore(f.temp.path(), Arc::new(clock), None);
        release_target_for_restore(f.temp.path());
        if run.settlement() == CliRestoreSettlement::Held && path.exists() {
            held_by(&f, &run, "whole-journal restore is pending");
        }
        settled.push((run.settlement(), path.exists()));
    }
    // It was asked before the lock, and again under it before anything went.
    assert!(settled.contains(&(CliRestoreSettlement::NotStarted, true)));
    assert!(
        settled.contains(&(CliRestoreSettlement::Held, true)),
        "{settled:?}"
    );
}

/// The process ends at `cut` while a file comes back.
fn killed(f: &Fixture, cut: MediaPrimitive) {
    let allowed = Cell::new(true);
    let staged = f.staged(&allowed);
    let ended = catch_unwind(AssertUnwindSafe(|| {
        run_with_media_hook(
            cut,
            || panic!("the process ended here"),
            || drop(staged.commit(2, options())),
        )
    }));
    assert!(ended.is_err());
}

#[test]
fn ordinary_cli_goes_on_after_a_restore_that_was_killed() {
    for (cut, back) in [
        (MediaPrimitive::BeforePublish, false),
        (MediaPrimitive::AfterPublish, true),
    ] {
        let f = Fixture::new(false);
        let ledger = fs::read(f.ledger()).unwrap();
        killed(&f, cut);
        assert_eq!(f.raw().exists(), back);
        let before = leftovers(&f);
        let run = run(&f);
        // On to a backup that this fixture doesn't have.
        assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
        assert_ne!(run.result().reason.as_deref(), Some("nothing_to_restore"));
        cleared(&f, &before);
        assert_eq!(fs::read(f.raw()).ok(), back.then(|| b"abc".to_vec()));
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
    }
}

/// Another file has the recording's name, so the restore placed nothing, said so
/// in its record, and ended.
#[test]
fn ordinary_cli_clears_a_restore_that_placed_nothing_beside_another_file() {
    use crate::teardown::read_teardown_coverage;
    use solstone_core_backup::teardown_configuration::TeardownConfiguration;
    use solstone_core_backup_runtime::TeardownReaderRefusal;
    for said_so in [true, false] {
        let f = Fixture::new(false);
        fs::create_dir(f.temp.path().join("config")).unwrap();
        fs::write(
            f.temp.path().join("config/journal.json"),
            br#"{"backup":{"mode":"byo"}}"#,
        )
        .unwrap();
        let ledger = fs::read(f.ledger()).unwrap();
        if said_so {
            fs::write(f.raw(), b"another file").unwrap();
            let allowed = Cell::new(true);
            let outcome = f.staged(&allowed).commit(2, options());
            assert_eq!(
                outcome.publication.as_ref().unwrap().effect,
                PublicationEffect::Conflict
            );
        } else {
            killed(&f, MediaPrimitive::BeforePublish);
            fs::write(f.raw(), b"another file").unwrap();
        }
        let listed = fs::read(f.ledger()).unwrap();
        let before = leftovers(&f);
        // It clears empty folders at the journal's root before it looks.
        let turn_off = || {
            let activity = ActivityLease::try_acquire(Arc::clone(&f.root)).unwrap();
            retire_orphan_root_carriers(&activity).unwrap();
            drop(activity);
            let settings = TeardownConfiguration::capture(&f.root).unwrap();
            read_teardown_coverage(&f.root, &settings, None)
        };
        assert_eq!(turn_off(), Err(TeardownReaderRefusal::RecoveryHeld));
        let run = run(&f);
        if said_so {
            assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
            cleared(&f, &before);
            drop(run);
            assert_eq!(turn_off(), Err(TeardownReaderRefusal::BackupOnlyHeld));
        } else {
            // It could also be a file that came back and was changed since.
            assert_eq!(listed, ledger);
            held_by(&f, &run, "another file is in place");
            drop(run);
            assert_eq!(turn_off(), Err(TeardownReaderRefusal::RecoveryHeld));
        }
        assert_eq!(fs::read(f.raw()).unwrap(), b"another file");
        assert_eq!(fs::read(f.ledger()).unwrap(), listed);
        // The upload is still offered.
        let catalog = read_complete_catalog(&f.root).unwrap();
        let offered: Vec<_> = catalog.days[0].segments[0]
            .active
            .iter()
            .map(|witness| &witness.witness_id)
            .collect();
        assert_eq!(offered, [&f.witness.witness_id]);
    }
}

/// A record that was still being written has a temporary name.
#[test]
fn ordinary_cli_clears_a_record_that_was_being_written() {
    for contents in [&b""[..], b"{\"version\":"] {
        let f = Fixture::new(false);
        let ledger = fs::read(f.ledger()).unwrap();
        let intents = f.temp.path().join("health/offload/restore-intents");
        fs::create_dir_all(&intents).unwrap();
        fs::write(intents.join(".tmp_1_0.tmp"), contents).unwrap();
        let before = leftovers(&f);
        let run = run(&f);
        assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
        cleared(&f, &before);
        assert_eq!(fs::read_dir(&intents).unwrap().count(), 0);
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
    }
}

/// All that's left of a job that ended before it wrote anything.
#[test]
fn ordinary_cli_clears_empty_folders() {
    let f = Fixture::new(false);
    let day = f.raw().parent().unwrap().parent().unwrap().to_owned();
    for (parent, id) in [(f.temp.path(), "c"), (&day, "d")] {
        fs::create_dir(parent.join(format!(".tmp-offload-{}", id.repeat(32)))).unwrap();
    }
    let before = leftovers(&f);
    assert_eq!(before.len(), 2);
    assert_eq!(run(&f).settlement(), CliRestoreSettlement::NotStarted);
    cleared(&f, &before);
}

#[test]
fn ordinary_cli_finishes_a_restore_that_stopped_beside_its_offer() {
    // The last write before the intent goes is its note that the offer changed.
    for (offer_changed, restarted) in [(false, false), (true, false), (false, cfg!(unix))] {
        let f = Fixture::new(true);
        let mut remainder = super::stuck::stop_before_the_offer_changes(&f);
        if restarted {
            remainder = super::stuck::restart(&f);
        }
        if offer_changed {
            super::stuck::note_the_offer_changed(&f, &remainder);
        }
        let ledger = fs::read(f.ledger()).unwrap();
        let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        // The other file in the offer is still in the backup, so the run goes on
        // past the cleanup to a backup this fixture doesn't have.
        assert_ne!(run.settlement(), CliRestoreSettlement::Held);
        drop(run);
        assert!(
            observe_obligations(&f.root)
                .unwrap()
                .entries()
                .iter()
                .all(|left| !matches!(left, NativeObligation::Intent { .. }))
        );
        assert_eq!(super::stuck::offers(&f), [remainder]);
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    }
}

#[test]
fn ordinary_cli_still_refuses_what_it_cannot_read_beside_that_restore() {
    let f = Fixture::new(true);
    let remainder = super::stuck::stop_before_the_offer_changes(&f);
    let unknown = f
        .temp
        .path()
        .join("health/offload/restore-intents/unknown.json");
    fs::write(&unknown, b"not an intent").unwrap();
    let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
    assert_eq!(run.result().status, "refused");
    assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
    held_by(&f, &run, "unknown.json: restore record can't be read");
    // The restore it can read is finished. Only the other one is held.
    assert_eq!(super::stuck::offers(&f), [remainder]);
    assert_eq!(fs::read(&unknown).unwrap(), b"not an intent");
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
}

/// Records of other restores it can't read, and things that aren't records.
#[test]
fn ordinary_cli_holds_every_restore_record_it_cannot_read() {
    use solstone_core_journal_io::activity_obligations::MAX_INTENT_BYTES;
    const OTHER: &str = "00000000000000000000000000000000";
    type Leave = fn(&Path, &[u8]);
    fn record(intents: &Path) -> PathBuf {
        intents.join(format!("{OTHER}.json"))
    }
    fn edited(finished: &[u8], edit: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
        let mut value: serde_json::Value = serde_json::from_slice(finished).unwrap();
        value["event"]["operation_id"] = OTHER.into();
        edit(&mut value);
        serde_json::to_vec(&value).unwrap()
    }
    let left: [(&str, Leave); 7] = [
        ("cut short", |intents, finished| {
            let whole = edited(finished, |_| ());
            RestoreIntent::decode(Ok(&whole)).unwrap();
            fs::write(record(intents), &whole[..whole.len() - 1]).unwrap();
        }),
        ("a field it doesn't know", |intents, finished| {
            let bytes = edited(finished, |value| value["later"] = 1.into());
            fs::write(record(intents), bytes).unwrap();
        }),
        ("a later version", |intents, finished| {
            let bytes = edited(finished, |value| value["version"] = 999.into());
            fs::write(record(intents), bytes).unwrap();
        }),
        ("too large", |intents, _| {
            fs::write(record(intents), vec![b' '; MAX_INTENT_BYTES + 1]).unwrap();
        }),
        ("another restore's name", |intents, finished| {
            fs::write(record(intents), finished).unwrap();
        }),
        ("not a record", |intents, _| {
            fs::write(intents.join("unknown.lock"), b"unknown").unwrap();
        }),
        ("a folder", |intents, _| {
            fs::create_dir(record(intents)).unwrap();
        }),
    ];
    for (what, leave) in left {
        let (f, path) = completed_fixture();
        let finished = fs::read(&path).unwrap();
        let ledger = fs::read(f.ledger()).unwrap();
        let records = || {
            let mut left = observe_obligations(&f.root).unwrap().into_entries();
            left.retain(|left| matches!(left, NativeObligation::Intent { .. }));
            left
        };
        let finished_one = records();
        leave(path.parent().unwrap(), &finished);
        // Only the finished restore's own record goes.
        let mut others = records();
        others.retain(|left| !finished_one.contains(left));
        assert_eq!((finished_one.len(), others.len()), (1, 1), "{what}");
        let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        assert_eq!(run.result().status, "refused", "{what}");
        assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
        assert_eq!(run.settlement(), CliRestoreSettlement::Held, "{what}");
        assert_eq!(records(), others, "{what}");
        assert!(!path.exists(), "{what}");
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger, "{what}");
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc", "{what}");
        held_by(&f, &run, "restore record can't be read");
    }
}

/// Whatever its record still owes, the file is here with exactly the contents
/// that the backup holds, so the record goes.
#[test]
fn ordinary_cli_finishes_a_restore_whose_file_is_here() {
    type Unfinish = fn(&mut RestoreIntent);
    // The reference to its backup session that a record may carry.
    fn session(intent: &RestoreIntent) -> ArchiveRecoveryBinding {
        let root = "native-root-v1:unix:0000000000010306:0000000000000002";
        serde_json::from_value(serde_json::json!({
            "format_version": 1,
            "origin": {
                "format_version": 1,
                "boot_id": "11111111-1111-1111-1111-111111111111",
                "machine_app_id_sha256": "a".repeat(64),
                "root_identity": root,
                "canonical_chain": [
                    {"name": [], "identity": "native-root-v1:unix:0000000000010306:0000000000000001"},
                    {"name": b"journal", "identity": root},
                ],
                "filesystem": "ext4",
                "storage_topology": "direct-pcie-nvme",
                "filesystem_device": {"major": 259, "minor": 6},
                "namespace_device": {"major": 259, "minor": 0},
                "partition": 1,
            },
            "reservation_name": format!(".tmp-offload-{}", "b".repeat(32)),
            "reservation_identity": {"platform": "unix", "device": 66310, "inode": 3},
            "activity_lock_name": "backup-activity.lock",
            "activity_lock": {
                "device": 66310, "inode": 4, "size": 0,
                "modified_seconds": 5, "modified_nanoseconds": 6,
                "changed_seconds": 7, "changed_nanoseconds": 8,
                "mode": 33152, "links": 1,
            },
            "repository_id": intent.witness.repository_id,
        }))
        .unwrap()
    }
    let unfinished: &[(&str, Unfinish)] = &[
        ("the folder wasn't marked", |intent| {
            intent.marker = Obligation::Pending;
        }),
        ("the ledger doesn't have it", |intent| {
            intent.event_recorded = Obligation::Pending;
        }),
        ("its scratch folder wasn't removed", |intent| {
            intent.cleanup = Obligation::Pending;
        }),
        ("the scratch copy wasn't removed", |intent| {
            intent.outcome.as_mut().unwrap().cleanup = Cleanup::Refused;
        }),
        ("the file may not be on the disk", |intent| {
            intent.outcome.as_mut().unwrap().file_durability = Durability::Unproven;
        }),
        // Windows has no way to make a name durable on its own.
        #[cfg(not(windows))]
        ("its name may not be on the disk", |intent| {
            intent.outcome.as_mut().unwrap().parent_durability = Durability::Unproven;
        }),
        ("it names a backup session", |intent| {
            intent.recovery_binding = Some(session(intent));
        }),
        ("nobody saw it arrive", |intent| {
            intent.outcome.as_mut().unwrap().confirmation = Confirmation::Unverified;
            intent.event.files[0].disposition = RestoreDisposition::Unverified;
            intent.confirmed = None;
        }),
    ];
    for (what, unfinish) in unfinished {
        let (f, path) = completed_fixture();
        let mut intent = RestoreIntent::decode(Ok(&fs::read(&path).unwrap())).unwrap();
        assert_eq!(
            intent.outcome.as_ref().unwrap().effect,
            PublicationEffect::Published
        );
        unfinish(&mut intent);
        fs::write(&path, intent.encode().unwrap()).unwrap();
        let ledger = fs::read(f.ledger()).unwrap();
        let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        assert_eq!(run.result().status, "no_op", "{what} {:?}", run.result());
        assert_eq!(run.result().reason.as_deref(), Some("nothing_to_restore"));
        nothing_left(&f);
        assert!(!path.exists(), "{what}");
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger, "{what}");
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc", "{what}");
    }
}

#[cfg(unix)]
#[test]
fn ordinary_cli_keeps_the_record_of_a_restored_file_it_cannot_read() {
    let (f, path) = completed_fixture();
    let record = fs::read(&path).unwrap();
    let elsewhere = f.temp.path().join("elsewhere");
    fs::rename(f.raw(), &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, f.raw()).unwrap();
    let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
    assert_eq!(run.result().status, "refused");
    assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
    assert_eq!(run.settlement(), CliRestoreSettlement::Held);
    assert_eq!(fs::read(&path).unwrap(), record);
    assert_eq!(fs::read(&elsewhere).unwrap(), b"abc");
}

/// Copying or moving a journal carries its records along. The folders they name
/// are then no longer the ones the restore wrote to.
#[cfg(unix)]
#[test]
fn ordinary_cli_keeps_a_record_whose_journal_or_folder_is_another_one() {
    let copy = |from: &Path, to: &Path| {
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(from, to).unwrap();
    };
    let everywhere = ["a copied journal", "a moved day", "a replaced folder"];
    for (what, restarted) in everywhere.into_iter().flat_map(|w| [(w, false), (w, true)]) {
        let (f, path) = completed_fixture();
        if restarted {
            restart(&f, &path);
        }
        let elsewhere = tempfile::tempdir().unwrap();
        let parked = elsewhere.path().join("parked");
        let raw = f.raw().strip_prefix(f.temp.path()).unwrap().to_owned();
        let mut journal = f.temp.path().to_owned();
        if what == "a replaced folder" {
            let segment = f.raw().parent().unwrap().to_owned();
            fs::rename(&segment, &parked).unwrap();
            fs::create_dir(&segment).unwrap();
            fs::rename(parked.join("a.flac"), f.raw()).unwrap();
        } else {
            journal = elsewhere.path().join("journal");
            for file in [&path, &f.ledger()] {
                copy(
                    file,
                    &journal.join(file.strip_prefix(f.temp.path()).unwrap()),
                );
            }
            if what == "a moved day" {
                fs::rename(f.temp.path().join("chronicle"), journal.join("chronicle")).unwrap();
            } else {
                copy(&f.raw(), &journal.join(&raw));
            }
        }
        let record = journal.join(path.strip_prefix(f.temp.path()).unwrap());
        let ledger = journal.join(f.ledger().strip_prefix(f.temp.path()).unwrap());
        let before = (fs::read(&record).unwrap(), fs::read(&ledger).unwrap());
        let run = run_cli_restore(&journal, Arc::new(FixedClock), None);
        assert_eq!(run.result().status, "refused", "{what}");
        assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
        let detail = run.result().reason_detail.as_deref().unwrap_or("");
        assert!(
            detail.contains("restore destination changed"),
            "{what}: {detail:?}"
        );
        assert_eq!(run.settlement(), CliRestoreSettlement::Held, "{what}");
        let after = (fs::read(&record).unwrap(), fs::read(&ledger).unwrap());
        assert_eq!(after, before, "{what}");
        assert_eq!(fs::read(journal.join(&raw)).unwrap(), b"abc", "{what}");
    }
}

#[test]
fn ordinary_cli_refuses_busy_activity_and_pending_whole_restore() {
    use solstone_core_journal_io::whole_journal_restore::{
        hold_target_for_restore, release_target_for_restore,
    };
    for pending in [false, true] {
        let (f, path) = completed_fixture();
        let original = fs::read(&path).unwrap();
        let activity = if pending {
            hold_target_for_restore(f.temp.path());
            None
        } else {
            Some(ActivityLease::try_acquire(Arc::clone(&f.root)).unwrap())
        };
        struct Release(PathBuf, bool);
        impl Drop for Release {
            fn drop(&mut self) {
                if self.1 {
                    release_target_for_restore(&self.0);
                }
            }
        }
        let _release = Release(f.temp.path().to_owned(), pending);
        let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        // A job passes by itself; the other needs its restore finished.
        let reason = if pending { "restore_held" } else { "locked" };
        assert_eq!(run.result().reason.as_deref(), Some(reason));
        assert!(run.result().reason_detail.is_some());
        assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
        assert_eq!(fs::read(path).unwrap(), original);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
        drop(activity);
    }
}

#[cfg(unix)]
#[test]
fn ordinary_cli_never_reopens_a_replaced_root_before_activity_admission() {
    let (f, path) = completed_fixture();
    let relative_intent = path.strip_prefix(f.temp.path()).unwrap().to_owned();
    let original_intent = fs::read(path).unwrap();
    let parking = tempfile::tempdir().unwrap();
    let parked = parking.path().join("original");
    let root_path = f.temp.path().to_owned();
    let old_root = root_path.clone();
    let moved = parked.clone();
    let (run, consumed) = run_with_media_hook(
        MediaPrimitive::AfterFirstEnumeration,
        move || {
            fs::rename(&old_root, &moved)?;
            fs::create_dir(&old_root)?;
            fs::write(old_root.join("sentinel"), b"successor")
        },
        || run_cli_restore(&root_path, Arc::new(FixedClock), None),
    );
    assert!(consumed);
    assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
    assert_ne!(run.result().status, "no_op");
    assert_eq!(fs::read(root_path.join("sentinel")).unwrap(), b"successor");
    let entries: Vec<_> = fs::read_dir(&root_path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("sentinel")]);
    assert_eq!(
        fs::read(parked.join(relative_intent)).unwrap(),
        original_intent
    );
}

#[test]
fn busy_activity_lease_refuses_cli_restore_as_activity_busy_not_identity_changed() {
    let f = Fixture::new(false);
    let activity =
        solstone_core_journal_io::activity::ActivityLease::try_acquire(Arc::clone(&f.root))
            .unwrap();
    let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
    assert_eq!(run.result().status, "refused");
    assert_eq!(run.result().reason.as_deref(), Some("locked"));
    assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
    let detail = run.result().reason_detail.as_deref().unwrap_or("");
    assert!(
        detail.starts_with("activity_busy"),
        "busy restore must report activity_busy, not journal_identity_changed: {detail:?}"
    );
    assert!(
        !detail.contains("journal_identity_changed"),
        "busy restore must not report journal_identity_changed: {detail:?}"
    );
    drop(activity);
}
