// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A restore that ended after the ledger recorded it and before its file left
//! the offer that was waiting on the owner.

use super::*;
use solstone_core_journal_io::activity_obligations::observe_obligations;
use solstone_core_journal_io::saved_place::saved_before_a_restart;
use solstone_core_retention::RemovalReason;
use solstone_core_retention::door::remove_segments;
use solstone_core_retention::leftovers::clear_leftovers;
use solstone_core_retention::mark_mutation::PlannedMarkMutation;
use solstone_core_retention::restore_intent::{
    AbandonedRestoreHold, AbandonedRestoreRelease, MarkRetirement,
};
use solstone_core_retention::{MarkId, MarkState, Proposal, Target};

/// Leaves the restore where a crash between the two writes does, and returns
/// the offer as it should end up: without the file that came back.
pub(super) fn stop_before_the_offer_changes(f: &Fixture) -> Mark {
    let allowed = Cell::new(true);
    let result = f.staged(&allowed).commit(2, options());
    // The offline fixture refuses the second write; nothing after it runs.
    assert!(matches!(result.hold, Some(Hold::Register)));
    let intent = &result.record.as_ref().unwrap().intent;
    assert_eq!(intent.event_recorded, Obligation::Complete);
    assert_eq!(intent.register, Obligation::Pending);
    drop(result);
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    assert_eq!(offers(f), [f.mark.clone().unwrap()]);
    PlannedMarkMutation::remainder(f.mark.as_ref().unwrap(), &["b.flac".to_owned()])
        .unwrap()
        .replacement()
        .unwrap()
        .clone()
}

/// The computer restarted, and gave the journal's disk another device number.
/// Everything saved before then has the old one. Returns the offer as it should
/// end up.
pub(super) fn restart(f: &Fixture) -> Mark {
    let before = |saved: &str| saved_before_a_restart(&f.root, saved);
    fs::write(f.ledger(), before(&fs::read_to_string(f.ledger()).unwrap())).unwrap();

    let mut mark = f.mark.clone().unwrap();
    let mut proof = mark.offload.take().unwrap().proof;
    proof.journal_id = before(&proof.journal_id);
    mark.offload = Some(OffloadOffer::new(proof).unwrap());
    let mut register = review_context::load_at_root(&f.root).unwrap();
    register.marks.insert(mark.id.clone(), mark.clone());
    save(f, &register);

    let plan = PlannedMarkMutation::remainder(&mark, &["b.flac".to_owned()]).unwrap();
    let remainder = plan.replacement().unwrap().clone();
    let path = intent_path(f);
    let mut intent: serde_json::Value =
        serde_json::from_str(&before(&fs::read_to_string(&path).unwrap())).unwrap();
    let plan = Box::new(plan);
    intent["retirement"] = serde_json::to_value(MarkRetirement::Exact { plan }).unwrap();
    let intent = serde_json::to_vec(&intent).unwrap();
    RestoreIntent::decode(Ok(&intent)).unwrap();
    fs::write(path, intent).unwrap();
    remainder
}

/// The same crash one write later, before the intent is removed.
pub(super) fn note_the_offer_changed(f: &Fixture, remainder: &Mark) {
    let mut register = review_context::load_at_root(&f.root).unwrap();
    register.marks.clear();
    register
        .marks
        .insert(remainder.id.clone(), remainder.clone());
    save(f, &register);
    edit_intent(f, |intent| intent.register = Obligation::Complete);
}

pub(super) fn offers(f: &Fixture) -> Vec<Mark> {
    review_context::load_at_root(&f.root)
        .unwrap()
        .marks
        .into_values()
        .collect()
}

fn intent_path(f: &Fixture) -> PathBuf {
    let mut intents = fs::read_dir(f.temp.path().join("health/offload/restore-intents"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        });
    let path = intents.next().unwrap();
    assert!(intents.next().is_none());
    path
}

fn edit_intent(f: &Fixture, edit: impl FnOnce(&mut RestoreIntent)) {
    let path = intent_path(f);
    let mut intent = RestoreIntent::decode(Ok(&fs::read(&path).unwrap())).unwrap();
    edit(&mut intent);
    fs::write(path, intent.encode().unwrap()).unwrap();
}

/// What became of the one restore that ended early. Its empty stage goes with
/// it, or stays with it.
fn recover(f: &Fixture) -> Result<AbandonedRestoreRelease, AbandonedRestoreHold> {
    let activity = ActivityLease::try_acquire(Arc::clone(&f.root)).unwrap();
    let mut restores = clear_leftovers(&activity, &|| true)
        .unwrap()
        .restores
        .into_iter()
        .filter(|recovered| recovered.operation_id.is_some());
    let outcome = restores.next().unwrap().outcome;
    assert!(restores.next().is_none());
    outcome
}

fn nothing_left_over(f: &Fixture) {
    let left = observe_obligations(&f.root).unwrap();
    assert!(left.entries().is_empty(), "{:?}", left.entries());
}

/// Approval refuses an offer as a whole if one of its files has no active
/// record of its backup copy.
fn every_offer_can_be_approved(f: &Fixture) -> bool {
    let catalog = read_complete_catalog(&f.root).unwrap();
    offers(f).iter().all(|mark| {
        let proof = &mark.offload.as_ref().unwrap().proof;
        proof
            .files
            .iter()
            .all(|file| catalog.active_witness(proof, file).is_some())
    })
}

fn delete_another_recording(f: &Fixture) -> bool {
    let target = Target {
        day: "20261009".into(),
        stream: "camera".into(),
        dir: "130000_60".into(),
    };
    let segment = f.temp.path().join("chronicle/20261009/camera/130000_60");
    fs::create_dir_all(&segment).unwrap();
    fs::write(segment.join("audio.jsonl"), b"{}\n").unwrap();
    let outcome = remove_segments(
        f.temp.path(),
        std::slice::from_ref(&target),
        "2026-10-11T00:00:00Z",
        RemovalReason::OwnerSegmentDelete,
        "fixture",
    );
    outcome.targets[0].not_removed.is_empty() && !outcome.targets[0].removed.is_empty()
}

/// Offload `a.flac` again: another archive, another copy, its own offer.
fn offload_again(f: &mut Fixture, generation: u32) -> Mark {
    let mut proof = f
        .mark
        .as_ref()
        .unwrap()
        .offload
        .as_ref()
        .unwrap()
        .proof
        .clone();
    proof.manifest_id = format!("manifest-again-{generation}");
    proof.snapshot_id = format!("{generation:064x}");
    proof.files.truncate(1);
    proof.files[0].witness_id = format!("witness-again-{generation}");
    let archived =
        crate::ledger::writer::append_archive_witness(&f.root, &proof, 10 + u64::from(generation))
            .unwrap();
    assert_eq!(archived.confirmation(), LedgerConfirmation::Confirmed);
    let names = vec!["a.flac".to_owned()];
    let mark = Mark {
        id: MarkId::derive(RemovalClass::OffloadRawRelease, &proof.target, &names),
        class: RemovalClass::OffloadRawRelease,
        target: proof.target.clone(),
        marked_at: "2026-10-12T00:00:00Z".into(),
        proposal: Proposal {
            bytes: proof.bytes().unwrap(),
            reason: "archive".into(),
            names,
        },
        state: MarkState::Marked,
        offload: Some(OffloadOffer::new(proof.clone()).unwrap()),
    };
    let mut register = review_context::load_at_root(&f.root).unwrap();
    register.marks.insert(mark.id.clone(), mark.clone());
    save(f, &register);
    f.witness = read_complete_catalog(&f.root)
        .unwrap()
        .active_witness(&proof, &proof.files[0])
        .unwrap()
        .clone();
    mark
}

fn save(f: &Fixture, register: &Register) {
    fs::write(
        f.temp.path().join("health/retention-marks.json"),
        serde_json::to_vec(register).unwrap(),
    )
    .unwrap();
}

#[test]
fn owner_deletion_finishes_it_and_proceeds() {
    for restarted in [false, cfg!(unix)] {
        let f = Fixture::new(true);
        let mut remainder = stop_before_the_offer_changes(&f);
        if restarted {
            remainder = restart(&f);
        }
        assert!(!every_offer_can_be_approved(&f));
        let ledger = fs::read(f.ledger()).unwrap();

        assert!(delete_another_recording(&f), "restarted: {restarted}");

        nothing_left_over(&f);
        assert_eq!(offers(&f), [remainder]);
        assert!(every_offer_can_be_approved(&f));
        assert_eq!(
            fs::read(f.ledger()).unwrap(),
            ledger,
            "nothing is recorded twice"
        );
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    }
}

#[test]
fn the_ledger_decides_when_the_intent_never_noted_the_record() {
    let f = Fixture::new(true);
    let remainder = stop_before_the_offer_changes(&f);
    edit_intent(&f, |intent| intent.event_recorded = Obligation::Pending);
    assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
    assert_eq!(offers(&f), [remainder]);
}

#[test]
fn a_file_that_never_left_is_treated_the_same() {
    let f = Fixture::new(true);
    fs::write(f.raw(), b"abc").unwrap();
    let remainder = stop_before_the_offer_changes(&f);
    let intent = RestoreIntent::decode(Ok(&fs::read(intent_path(&f)).unwrap())).unwrap();
    assert_eq!(
        intent.event.files[0].disposition,
        RestoreDisposition::AlreadyPresent
    );
    assert!(delete_another_recording(&f));
    nothing_left_over(&f);
    assert_eq!(offers(&f), [remainder]);
    assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
}

#[test]
fn an_offer_already_changed_is_left_alone() {
    let f = Fixture::new(true);
    let remainder = stop_before_the_offer_changes(&f);
    note_the_offer_changed(&f, &remainder);
    edit_intent(&f, |intent| intent.register = Obligation::Pending);
    let path = f.temp.path().join("health/retention-marks.json");
    let saved = fs::read(&path).unwrap();
    assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
    assert_eq!(fs::read(&path).unwrap(), saved);
}

#[test]
fn a_damaged_ledger_row_does_not_block_deletions_it_did_not_block_before() {
    for noted in [false, true] {
        let f = Fixture::new(true);
        stop_before_the_offer_changes(&f);
        if !noted {
            edit_intent(&f, |intent| intent.event_recorded = Obligation::Pending);
        }
        // A full disk or lost power can cut the last row short.
        let ledger = fs::read(f.ledger()).unwrap();
        fs::write(f.ledger(), &ledger[..ledger.len() - 9]).unwrap();
        assert!(read_complete_catalog(&f.root).is_err());

        assert_eq!(delete_another_recording(&f), !noted);
        assert_eq!(offers(&f), [f.mark.clone().unwrap()]);
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
    }
}

#[test]
fn an_unrecorded_restore_keeps_its_offer() {
    let f = Fixture::new(true);
    let archived = fs::read(f.ledger()).unwrap();
    stop_before_the_offer_changes(&f);
    fs::write(f.ledger(), &archived).unwrap();

    // An intent that says it was recorded, against a ledger that doesn't, is
    // evidence of something lost. Nothing changes.
    let intent = fs::read(intent_path(&f)).unwrap();
    assert_eq!(recover(&f), Err(AbandonedRestoreHold::Recorded));
    assert_eq!(fs::read(intent_path(&f)).unwrap(), intent);
    assert_eq!(offers(&f), [f.mark.clone().unwrap()]);

    // One that ended before the ledger leaves the backup copy active, and the
    // offer that names it stays good.
    edit_intent(&f, |intent| intent.event_recorded = Obligation::Pending);
    assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
    assert_eq!(offers(&f), [f.mark.clone().unwrap()]);
    assert!(every_offer_can_be_approved(&f));
}

#[test]
fn an_offer_that_changed_or_went_since_is_handled_as_it_is_now() {
    // Declined: the owner or the planner took the whole offer back.
    let f = Fixture::new(true);
    stop_before_the_offer_changes(&f);
    let mut register = review_context::load_at_root(&f.root).unwrap();
    register.marks.clear();
    save(&f, &register);
    assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
    assert!(offers(&f).is_empty());

    // Changed: a removal of the offer failed after the restore began.
    let f = Fixture::new(true);
    stop_before_the_offer_changes(&f);
    let failure = solstone_core_retention::marks::Failure {
        at: "2026-10-11T00:00:00Z".into(),
        reason: "fixture".into(),
        staged: None,
    };
    let mut register = review_context::load_at_root(&f.root).unwrap();
    for mark in register.marks.values_mut() {
        mark.state = MarkState::Failed(failure.clone());
    }
    save(&f, &register);
    assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
    let [left] = offers(&f).try_into().unwrap();
    assert_eq!(left.proposal.names, ["b.flac"]);
    assert_eq!(left.state, MarkState::Failed(failure));
}

#[test]
fn the_file_can_be_offloaded_again_in_another_group_and_restored() {
    for approved in [true, false] {
        let mut f = Fixture::new(true);
        let remainder = stop_before_the_offer_changes(&f);
        assert!(delete_another_recording(&f));

        let again = offload_again(&mut f, 1);
        assert!(every_offer_can_be_approved(&f));
        if approved {
            // What an approval does: the file goes, and so does its offer.
            fs::remove_file(f.raw()).unwrap();
            let mut register = review_context::load_at_root(&f.root).unwrap();
            register.marks.remove(&again.id).unwrap();
            save(&f, &register);
        }

        let allowed = Cell::new(true);
        let result = f.staged(&allowed).commit(3, options());
        if approved {
            assert!(result.hold.is_none(), "{:?}", result.hold);
            assert!(result.retire_intent(options()).into_owned().completed());
            // The offline fixture leaves the empty stage for the next recovery.
            let activity = ActivityLease::try_acquire(Arc::clone(&f.root)).unwrap();
            clear_leftovers(&activity, &|| true).unwrap();
        } else {
            // Still offered: the offline fixture stops at the same step again.
            assert!(matches!(result.hold, Some(Hold::Register)));
            drop(result);
            assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
        }
        assert_eq!(fs::read(f.raw()).unwrap(), b"abc");
        assert_eq!(offers(&f), [remainder], "approved: {approved}");
        assert!(every_offer_can_be_approved(&f));
        nothing_left_over(&f);
    }
}

#[test]
fn offers_that_cannot_be_changed_keep_the_restore_on_record() {
    let f = Fixture::new(true);
    let remainder = stop_before_the_offer_changes(&f);
    let path = f.temp.path().join("health/retention-marks.json");
    let saved = fs::read(&path).unwrap();
    let intent = fs::read(intent_path(&f)).unwrap();
    fs::write(&path, b"{").unwrap();
    assert_eq!(recover(&f), Err(AbandonedRestoreHold::Recorded));
    assert_eq!(fs::read(&path).unwrap(), b"{");
    assert_eq!(fs::read(intent_path(&f)).unwrap(), intent);

    fs::write(&path, saved).unwrap();
    assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
    assert_eq!(offers(&f), [remainder]);
}

#[test]
fn a_file_of_the_same_name_in_another_recording_stays_offered() {
    let f = Fixture::new(true);
    let remainder = stop_before_the_offer_changes(&f);
    let mut elsewhere = f.mark.clone().unwrap();
    let mut proof = elsewhere.offload.as_ref().unwrap().proof.clone();
    let dir = std::mem::replace(&mut proof.target.dir, "130000_60".to_owned());
    proof.manifest_id = "manifest-elsewhere".into();
    for file in &mut proof.files {
        file.witness_id = format!("{}-elsewhere", file.witness_id);
        file.archive_path = file.archive_path.replace(&dir, "130000_60");
    }
    assert!(proof.files.iter().any(|file| file.name == "a.flac"));
    elsewhere.target = proof.target.clone();
    elsewhere.id = MarkId::derive(
        elsewhere.class,
        &elsewhere.target,
        &elsewhere.proposal.names,
    );
    elsewhere.offload = Some(OffloadOffer::new(proof).unwrap());
    let mut register = review_context::load_at_root(&f.root).unwrap();
    register
        .marks
        .insert(elsewhere.id.clone(), elsewhere.clone());
    save(&f, &register);

    assert_eq!(recover(&f), Ok(AbandonedRestoreRelease::PublishedExact));
    let left = offers(&f);
    assert_eq!(left.len(), 2);
    assert!(left.contains(&elsewhere));
    assert!(left.contains(&remainder));
}
