// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::cli_restore::{CliRestoreSettlement, run_cli_restore};
use solstone_core_backup::archive_admission::Clock;
use solstone_core_journal_io::activity_obligations::{NativeObligation, observe_obligations};
use solstone_core_journal_io::archive_recovery::ArchiveRecoveryBinding;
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

#[test]
fn ordinary_cli_refuses_mixed_obligations_before_recovery_effects() {
    use solstone_core_journal_io::media::{MediaStage, REMOVAL_ORIGINAL_LEAF, RemovalEffect};
    for interrupted in [false, true] {
        let (f, path) = completed_fixture();
        let original = fs::read(&path).unwrap();
        let ledger = fs::read(f.ledger()).unwrap();
        let mut staged_original = None;
        if interrupted {
            fs::write(f.temp.path().join("source/foreign.bin"), b"foreign").unwrap();
            let activity = ActivityLease::try_acquire(Arc::clone(&f.root)).unwrap();
            let source = MediaDirectory::open(Arc::clone(&f.root), Path::new("source")).unwrap();
            let parent = MediaDirectory::open(Arc::clone(&f.root), Path::new("")).unwrap();
            let stage = MediaStage::create(parent, activity).unwrap();
            let actual_path = stage.diagnostic_path().join(REMOVAL_ORIGINAL_LEAF);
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
            assert_eq!(fs::read(&actual_path).unwrap(), b"foreign");
            drop(removal);
            staged_original = Some(actual_path);
        } else {
            fs::write(
                path.parent().unwrap().join("unknown.json"),
                b"not an intent",
            )
            .unwrap();
        }
        let census = observe_obligations(&f.root).unwrap().into_entries();
        let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        assert_eq!(run.result().status, "refused");
        assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
        assert_eq!(run.settlement(), CliRestoreSettlement::Held);
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
        assert_eq!(observe_obligations(&f.root).unwrap().into_entries(), census);
        assert!(run.local_native_removals().is_empty());
        assert!(run.local_native_creations().is_empty());
        if let Some(path) = staged_original {
            assert_eq!(fs::read(path).unwrap(), b"foreign");
        }
    }
}

#[test]
fn ordinary_cli_retains_actual_creation_failure_before_intent_removal() {
    let (f, path) = completed_fixture();
    let original = fs::read(&path).unwrap();
    let ledger = fs::read(f.ledger()).unwrap();
    let (run, consumed) = run_with_media_hook(
        MediaPrimitive::StageCreated,
        || Err(std::io::ErrorKind::PermissionDenied.into()),
        || run_cli_restore(f.temp.path(), Arc::new(FixedClock), None),
    );
    assert!(consumed);
    assert_eq!(run.settlement(), CliRestoreSettlement::Held);
    assert!(run.local_native_removals().is_empty());
    let creations = run.local_native_creations();
    assert_eq!(creations.len(), 1);
    assert_eq!(
        creations[0].error().unwrap().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
    assert!(ActivityLease::try_acquire(Arc::clone(&f.root)).is_err());
    drop(run);
    assert!(ActivityLease::try_acquire(Arc::clone(&f.root)).is_ok());
}

#[test]
fn ordinary_cli_retains_native_metadata_effect_after_cleanup_failure_or_unwind() {
    use solstone_core_journal_io::media::RemovalEffect;
    for unwinding in [false, true] {
        let (f, path) = completed_fixture();
        let ledger = fs::read(f.ledger()).unwrap();
        let (run, consumed) = run_with_media_hook(
            if unwinding {
                MediaPrimitive::AfterClaimDelete
            } else {
                MediaPrimitive::StageRemove
            },
            move || {
                assert!(!unwinding, "after actual intent deletion");
                Err(std::io::ErrorKind::PermissionDenied.into())
            },
            || run_cli_restore(f.temp.path(), Arc::new(FixedClock), None),
        );
        // An unwind clears the hook guard; it is still consumed before the
        // retained CLI catches the actor, so the returned owner remains inspectable.
        assert!(consumed);
        assert_eq!(
            run.settlement(),
            if unwinding {
                CliRestoreSettlement::Unknown
            } else {
                CliRestoreSettlement::Held
            }
        );
        assert!(!path.exists());
        let removals = run.local_native_removals();
        assert_eq!(removals.len(), 1);
        let receipt = removals[0].receipt();
        assert_eq!(
            receipt.effect,
            if unwinding {
                RemovalEffect::DeletePending
            } else {
                RemovalEffect::Deleted
            }
        );
        assert_ne!(receipt.cleanup, Cleanup::Complete);
        let stage_name = removals[0]
            .stage_observation()
            .unwrap()
            .directory_name
            .clone();
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
        assert!(ActivityLease::try_acquire(Arc::clone(&f.root)).is_err());
        // Windows retains exclusive native handles until this owner closes.
        // Inspect the persisted stage through a fresh reader only afterward.
        drop(run);
        let health =
            MediaDirectory::open(Arc::clone(&f.root), Path::new("health/offload")).unwrap();
        let stage = health.open_child(OsStr::new(&stage_name)).unwrap().unwrap();
        let contents = stage.entries(1).unwrap().unwrap();
        if unwinding {
            assert_eq!(contents.len(), 1);
            assert_eq!(
                contents[0].name,
                OsStr::new(solstone_core_journal_io::media::REMOVAL_RECORD_LEAF)
            );
        } else {
            assert!(
                contents.is_empty(),
                "only the empty directory retirement failed"
            );
        }
        drop(stage);
        drop(health);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
        // A cold retry must hold an unqualified nonempty claim. A freshly
        // observed empty orphan needs no reconstructed claim authority.
        let retry = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        if unwinding {
            assert_eq!(retry.result().reason.as_deref(), Some("restore_held"));
            assert_ne!(retry.result().status, "no_op");
        } else {
            assert_eq!(retry.result().reason.as_deref(), Some("nothing_to_restore"));
            assert_eq!(retry.result().status, "no_op");
        }
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    }
}

#[test]
fn ordinary_cli_cancellation_after_metadata_effect_retains_the_native_owner() {
    use solstone_core_backup::archive_admission::ArchiveCancellation;
    use solstone_core_journal_io::media::RemovalEffect;
    let (f, path) = completed_fixture();
    let ledger = fs::read(f.ledger()).unwrap();
    let cancellation = ArchiveCancellation::new();
    let signal = cancellation.clone();
    let (run, consumed) = run_with_media_hook(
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
    assert_eq!(run.settlement(), CliRestoreSettlement::Held);
    assert_eq!(run.result().reason_detail.as_deref(), Some("cancelled"));
    let removals = run.local_native_removals();
    assert_eq!(removals.len(), 1);
    assert_eq!(removals[0].receipt().effect, RemovalEffect::Deleted);
    assert_ne!(removals[0].receipt().cleanup, Cleanup::Complete);
    assert!(!path.exists());
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    assert_eq!(fs::read(f.ledger()).unwrap(), ledger);
    assert!(ActivityLease::try_acquire(Arc::clone(&f.root)).is_err());
    drop(run);
    assert!(ActivityLease::try_acquire(Arc::clone(&f.root)).is_ok());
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
        let before = observe_obligations(&f.root).unwrap().into_entries();
        leave(path.parent().unwrap(), &finished);
        let census = observe_obligations(&f.root).unwrap().into_entries();
        assert_eq!(census.len(), before.len() + 1, "{what}");
        let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        assert_eq!(run.result().status, "refused", "{what}");
        assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
        assert_eq!(run.settlement(), CliRestoreSettlement::Held, "{what}");
        assert_eq!(
            observe_obligations(&f.root).unwrap().into_entries(),
            census,
            "{what}"
        );
        assert_eq!(fs::read(&path).unwrap(), finished, "{what}");
        assert_eq!(fs::read(f.ledger()).unwrap(), ledger, "{what}");
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc", "{what}");
    }
}

#[test]
fn ordinary_cli_keeps_the_record_of_a_restore_that_did_not_finish() {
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
        let bytes = intent.encode().unwrap();
        fs::write(&path, &bytes).unwrap();
        let ledger = fs::read(f.ledger()).unwrap();
        let run = run_cli_restore(f.temp.path(), Arc::new(FixedClock), None);
        assert_eq!(run.result().status, "refused", "{what}");
        assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
        assert_eq!(run.settlement(), CliRestoreSettlement::Held, "{what}");
        assert_eq!(fs::read(&path).unwrap(), bytes, "{what}");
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
        assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
        assert_eq!(run.settlement(), CliRestoreSettlement::NotStarted);
        assert_eq!(fs::read(path).unwrap(), original);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
        assert!(run.local_native_removals().is_empty());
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
    assert_eq!(run.result().reason.as_deref(), Some("restore_held"));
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
