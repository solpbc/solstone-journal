// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The planner that runs, from its settings to what it offers.

use std::sync::Arc;

use solstone_core_journal_io::media::{MediaPrimitive, run_with_media_hook};
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_retention::archive_offer::OffloadOfferRefusal;
use solstone_core_retention::mark_mutation::PlannedMarkMutation;
use solstone_core_retention::marks::{Mark, MarkId, Register};

use super::planner::at;
use super::scripted::{Archive, open_handles};
use super::*;

fn budget(fixture: &CurrentFixture, bytes: Value) {
    fixture.change_config(|config| config["backup"]["offload"]["budget_bytes"] = bytes);
}

fn register(fixture: &CurrentFixture) -> Register {
    solstone_core_retention::review_context::load_at_root(&fixture.root).unwrap()
}

fn creation(plan: &OwnedOffloadPlan) -> &OwnedOffloadCreation {
    match plan.owner() {
        OwnedOffloadPlanOwner::Creation(creation) => creation,
        _ => panic!("the plan created nothing: {:?}", plan.reason()),
    }
}

fn settle(
    plan: OwnedOffloadPlan,
    outside: solstone_core_backup_runtime::DirectReadFinishOwner,
) -> SettledOffloadPlanReport {
    let settled = match plan.finish() {
        OwnedOffloadPlanFinish::Settled(settled) => settled,
        OwnedOffloadPlanFinish::Held(held) => {
            let creation = held.creation();
            panic!(
                "the plan did not settle: {:?}, {:?}, {:?}, {:?}",
                held.finish_refusal(),
                creation.and_then(|creation| creation.finish_refusal()),
                creation.and_then(|creation| creation.reason()),
                creation
                    .and_then(|creation| creation.offers())
                    .and_then(|offers| offers.reason()),
            )
        }
    };
    let (read, report) = settled.into_parts();
    assert!(matches!(
        outside.finish_owned(read).state(),
        solstone_core_backup_runtime::DirectReadFinishState::Completed
    ));
    report
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[test]
fn owning_planner_current_relief_avoids_capture_and_payload_capacity() {
    use solstone_core_segment::output_attempt::OutputClaims;
    for layout in [SegmentLayout::Direct, SegmentLayout::Named] {
        let fixture = CurrentFixture::new(layout);
        budget(&fixture, json!(16));
        let busy = OutputClaims::discover(
            &fixture.journal.path().join("chronicle/20260101/020000_001"),
            solstone_core_journal_io::LockOptions {
                timeout: std::time::Duration::ZERO,
                ..Default::default()
            },
        )
        .unwrap();
        let archive = Archive::new();
        let prepared = prepare_owned(&fixture.root, CURRENT_NOW);
        let carrier = Arc::clone(prepared.carrier());
        let ((plan, outside), copied) = run_with_media_hook(
            MediaPrimitive::StageCreated,
            || panic!("satisfied budget must not create a media-copy stage"),
            || archive.plan(prepared, at()),
        );
        assert!(!copied);
        let report = plan.planning();
        assert!(report.reconciliation().unwrap().is_ok());
        let projection = report.initial_projection().unwrap();
        assert_eq!(
            (
                projection.local.total_bytes,
                projection.eligible_bytes,
                projection.projected_local_bytes
            ),
            (23, 7, 16)
        );
        assert_eq!(report.decision().unwrap().eligible().count(), 3); // overlap earns no second P
        assert_eq!(report.phase(), OffloadPlanningPhase::AlreadySatisfied);
        assert!(plan.reason().is_none());
        assert!(Arc::ptr_eq(plan.carrier(), &carrier));
        assert!(matches!(plan.owner(), OwnedOffloadPlanOwner::Read(_)));
        archive.assert_no_transfer();
        assert_eq!(register(&fixture).marks.len(), 2);
        drop((busy, carrier));
        assert!(settle(plan, outside).creation().is_none());
        archive.assert_no_transfer();
    }
}

/// One mark covers both files, and only one of them still matches its record.
fn partly_credited() -> CurrentFixture {
    let mut fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.marks.truncate(1);
    fixture.save(&fixture.marks);
    budget(&fixture, json!(16));
    // Same size and accepted processing, but old second-file SHA no longer matches.
    fs::write(fixture.segment.join("second.webm"), b"else").unwrap();
    fixture
}

#[test]
fn owning_planner_partial_credit_preserves_whole_existing_mark_capture() {
    let fixture = partly_credited();
    let archive = Archive::refusing();
    let (plan, _outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    let report = plan.planning();
    let projection = report.initial_projection().unwrap();
    assert_eq!(
        (projection.eligible_bytes, projection.projected_local_bytes),
        (3, 20)
    );
    assert!(report.covered);
    let creation = creation(&plan);
    let observed = creation.observed().unwrap();
    assert_eq!(observed.groups().len(), 1);
    let group = &observed.groups()[0];
    assert_eq!(group.selection().names, fixture.marks[0].proposal.names);
    assert_eq!(group.expected_mark(), Some(&fixture.marks[0]));
    assert_eq!(
        group
            .files()
            .iter()
            .map(|file| file.observation().digest.size)
            .sum::<u64>(),
        7
    );
    assert_eq!(creation.source_copies().count(), 2); // N includes its credited sibling
    assert!(matches!(
        creation.reason(),
        Some(OffloadCreationRefusal::Archive(_))
    ));
    assert_eq!(archive.restic.ran("backup"), 1);
    assert_eq!(archive.restic.ran("dump"), 0);
    assert_eq!(creation.ledger_writes().count(), 0);
    assert_eq!(
        register(&fixture).marks.get(&fixture.marks[0].id),
        Some(&fixture.marks[0])
    );
}

#[test]
fn a_partly_credited_mark_is_replaced_by_one_proven_for_every_file() {
    let fixture = partly_credited();
    let archive = Archive::new();
    let (plan, outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    assert!(plan.reason().is_none(), "{:?}", plan.reason());
    settle(plan, outside);
    let register = register(&fixture);
    assert_eq!(register.marks.len(), 1);
    let mark = &register.marks[&fixture.marks[0].id];
    assert_ne!(mark, &fixture.marks[0]);
    let proof = &mark.offload.as_ref().unwrap().proof;
    assert_ne!(
        proof.snapshot_id,
        fixture.marks[0].offload.as_ref().unwrap().proof.snapshot_id
    );
    let files: Vec<_> = proof
        .files
        .iter()
        .map(|file| (file.name.as_str(), file.sha256.clone()))
        .collect();
    assert_eq!(
        files,
        [("first.webm", sha(b"one")), ("second.webm", sha(b"else"))]
    );
}

#[test]
fn owning_planner_withdraws_legacy_unbound_mark_and_offers_its_files_again() {
    let mut fixture = CurrentFixture::new(SegmentLayout::Direct);
    // An offload mark from before archive offers: same files, no offer, version 1.
    let recorded = fixture.marks[0].clone();
    let mut legacy = recorded.clone();
    legacy.offload = None;
    fixture.marks = vec![legacy.clone()];
    fixture.save(&fixture.marks);
    budget(&fixture, json!(16));
    let media =
        ["first.webm", "second.webm"].map(|name| fs::read(fixture.segment.join(name)).unwrap());
    let archive = Archive::new();
    archive.hold_what_was_offered(&recorded, &fixture.segment);
    let (plan, outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    let reconciled = plan
        .planning()
        .reconciliation()
        .unwrap()
        .as_ref()
        .unwrap_or_else(|failure| panic!("{:?}", failure.reason()));
    assert!(reconciled.register().marks.is_empty());
    assert_eq!(reconciled.register().version, 1);
    // The withdrawn row earned no credit, so its files are offered afresh,
    // as a new archive offer rather than an in-place replacement.
    let observed = creation(&plan).observed().unwrap();
    assert_eq!(observed.groups().len(), 1);
    let group = &observed.groups()[0];
    assert_eq!(group.selection().target, legacy.target);
    assert_eq!(group.selection().names, legacy.proposal.names);
    assert_eq!(group.expected_mark(), None);
    settle(plan, outside);
    let marks: Vec<Mark> = register(&fixture).marks.into_values().collect();
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].proposal.names, legacy.proposal.names);
    assert!(marks[0].offload.is_some());
    for (name, bytes) in ["first.webm", "second.webm"].iter().zip(&media) {
        assert_eq!(&fs::read(fixture.segment.join(name)).unwrap(), bytes);
    }
}

#[test]
fn owning_planner_reconciles_kept_empty_before_unset_budget() {
    let mut fixture = CurrentFixture::new(SegmentLayout::Direct);
    let directory = fixture.journal.path().join("chronicle/20260101/030000_001");
    fs::create_dir(&directory).unwrap();
    let raw = directory.join("empty.flac");
    fs::write(&raw, b"empty").unwrap();
    write_empty_audio_sidecar(&raw);
    let proof = fixture.observe_offer(
        SegmentLayout::Direct,
        "030000_001",
        &["empty.flac"],
        "kept-empty",
    );
    fixture.add_offer(proof);
    let empty_id: MarkId = fixture.marks.last().unwrap().id.clone();
    fixture.change_config(|config| config["retention"] = json!({"empty_audio":"keep"}));
    budget(&fixture, Value::Null);
    let archive = Archive::new();
    let (plan, outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    let report = plan.planning();
    let reconciled = report
        .reconciliation()
        .unwrap()
        .as_ref()
        .unwrap_or_else(|failure| panic!("{:?}", failure.reason()));
    assert!(!reconciled.register().marks.contains_key(&empty_id));
    for ordinary in &fixture.marks[..2] {
        assert_eq!(
            reconciled.register().marks.get(&ordinary.id),
            Some(ordinary)
        );
    }
    assert_eq!(report.budget_bytes(), None);
    assert!(report.initial_projection().is_some());
    assert!(matches!(plan.owner(), OwnedOffloadPlanOwner::Read(_)));
    assert!(plan.reason().is_none());
    settle(plan, outside);
    archive.assert_no_transfer();
    assert!(!register(&fixture).marks.contains_key(&empty_id));
    assert!(raw.exists());
}

#[test]
fn owning_planner_post_p_capacity_error_retains_same_admission() {
    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.save(&[]);
    budget(&fixture, json!(16));
    let archive = Archive::new();
    let prepared = prepare_owned(&fixture.root, CURRENT_NOW);
    let carrier = Arc::clone(prepared.carrier());
    let ((plan, _outside), consumed) =
        crate::run::with_payload_capacity_fault(|| archive.plan(prepared, at()));
    assert!(consumed);
    let OwnedOffloadPlanOwner::Admitted(original) = plan.owner() else {
        panic!("actual post-P capacity error must retain admission")
    };
    assert!(Arc::ptr_eq(original.carrier(), &carrier));
    let Some(OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Io(error))) = plan.reason() else {
        panic!("original native capacity error required")
    };
    assert_eq!(error.raw_os_error(), Some(13));
    let projection = plan.planning().initial_projection().unwrap();
    assert_eq!(
        (projection.local.total_bytes, projection.eligible_bytes),
        (23, 0)
    );
    let inputs = plan.capture_failure().unwrap();
    assert_eq!(inputs.observed().unwrap().groups().len(), 1);
    // Nothing was copied: the run's own empty folder is the only one there.
    let folders = std::fs::read_dir(fixture.root.canonical_path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().contains("/.tmp-offload-"))
        .collect::<Vec<_>>();
    assert_eq!(folders, [carrier.diagnostic_path()]);
    archive.assert_no_transfer();
    assert!(register(&fixture).marks.is_empty());
}

#[test]
fn owning_planner_keeps_which_check_of_the_backup_stopped_it() {
    use crate::run_record::{RunEnd, refused_plan};
    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.save(&[]);
    budget(&fixture, json!(1));
    fixture.change_config(|config| config["backup"]["last_verification"] = Value::Null);
    let archive = Archive::new();
    let (plan, _outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    assert_eq!(
        refused_plan(plan.reason(), plan.planning()),
        RunEnd::Stalled(OFFLOAD_STALL_VERIFICATION_MISSING)
    );
    archive.assert_no_transfer();
}

/// One plan holds every selected segment open until its offers publish, so a
/// plan stops at what one run can hold: open handles and a staged copy.
#[test]
fn owning_planner_takes_a_batch_one_run_can_hold() {
    // (handle budget, staging bytes free) -> (groups captured, batch limited)
    for (handles, available, expected) in [
        (u64::MAX, u64::MAX, (21, false)),
        (5 * (16 + 2 * 4), u64::MAX, (5, true)),
        (u64::MAX, 0, (1, true)),
    ] {
        let fixture = CurrentFixture::new(SegmentLayout::Named);
        fixture.save(&[]);
        for index in 0..20 {
            let dir = fixture
                .journal
                .path()
                .join(format!("chronicle/20260101/_default/03{index:02}00_300"));
            std::fs::create_dir_all(&dir).unwrap();
            for name in ["a.webm", "b.webm"] {
                let raw = dir.join(name);
                std::fs::write(&raw, [9u8; 32]).unwrap();
                write_eligible_sidecar(&raw);
            }
        }
        budget(&fixture, json!(1));
        let journal = fixture.journal.path().canonicalize().unwrap();
        let before = open_handles(&journal);
        let archive = Archive::refusing();
        let (plan, _outside) = crate::run::with_batch_limits(handles, available, || {
            archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at())
        });
        let groups = creation(&plan)
            .observed()
            .map(|observed| observed.groups().len());
        assert_eq!(
            (groups, plan.planning().batch_limited()),
            (Some(expected.0), expected.1)
        );
        // One of the fixture's files isn't processed, so not even all is enough.
        assert!(!plan.planning().covered);
        // The estimate covers what the captured batch actually holds open.
        let held = open_handles(&journal).saturating_sub(before) as u64;
        assert!(held > expected.0 as u64, "the count sees nothing");
        if handles != u64::MAX {
            assert!(held <= handles, "held={held} budget={handles}");
        }
    }
}

/// The whole of what a run does: upload, list, read back, record, offer, settle.
#[test]
fn a_run_uploads_reads_back_records_and_offers_and_keeps_the_original() {
    for layout in [SegmentLayout::Direct, SegmentLayout::Named] {
        let fixture = CurrentFixture::new(layout);
        fixture.save(&[]);
        fs::write(&fixture.ledger, b"").unwrap();
        budget(&fixture, json!(16));
        let archive = Archive::new();
        let (plan, outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
        assert!(plan.reason().is_none(), "{:?}", plan.reason());
        assert_eq!(creation(&plan).source_copies().count(), 2);
        let report = settle(plan, outside);
        assert_eq!(
            report.planning().phase(),
            OffloadPlanningPhase::OffersPublished
        );
        let created = report.creation().unwrap();
        assert_eq!(created.archives().len(), 1);
        assert_eq!(created.ledger_writes().count(), 1);
        assert!(
            created
                .source_copies()
                .iter()
                .all(|copy| copy.cleanup == solstone_core_journal_io::media::Cleanup::Complete)
        );
        // Told not to skip a file it thinks unchanged, to keep no copy of the
        // index here, and which tag marks these uploads.
        let uploads: Vec<_> = archive
            .restic
            .log()
            .into_iter()
            .filter(|line| line.starts_with("backup "))
            .collect();
        assert_eq!(uploads.len(), 1, "{uploads:?}");
        assert!(
            uploads[0].starts_with("backup --force --no-cache --tag spb-offload-archive "),
            "{uploads:?}"
        );
        assert_eq!(archive.restic.ran("dump"), 2);
        let snapshot = &created.archives()[0].as_ref().unwrap().snapshot_id;
        let catalog =
            solstone_core_retention::archive_catalog::read_complete_catalog(&fixture.root).unwrap();
        let marks: Vec<Mark> = register(&fixture).marks.into_values().collect();
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].proposal.bytes, 7);
        let proof = &marks[0].offload.as_ref().unwrap().proof;
        assert_eq!(proof.repository_id, CURRENT_REPO);
        assert_eq!(&proof.snapshot_id, snapshot);
        assert_eq!(proof.layout, layout);
        for (file, (name, bytes)) in proof
            .files
            .iter()
            .zip([("first.webm", &b"one"[..]), ("second.webm", &b"four"[..])])
        {
            assert_eq!(
                (file.name.as_str(), file.bytes, file.sha256.clone()),
                (name, bytes.len() as u64, sha(bytes))
            );
            assert!(catalog.active_witness(proof, file).is_some());
            assert_eq!(fs::read(fixture.segment.join(name)).unwrap(), bytes);
        }
    }
}

/// A run that stopped between its record and its offer left the record. The
/// next one offers from it, once it has read every file back.
#[test]
fn a_recorded_upload_is_offered_without_a_second_upload() {
    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.save(&[]);
    budget(&fixture, json!(16));
    let recorded = fs::read(&fixture.ledger).unwrap();
    let archive = Archive::new();
    archive.hold_what_was_offered(&fixture.marks[0], &fixture.segment);
    let (plan, outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    assert!(plan.reason().is_none(), "{:?}", plan.reason());
    let report = settle(plan, outside);
    let created = report.creation().unwrap();
    assert!(created.archives().is_empty());
    assert!(matches!(
        created.ledger_writes().collect::<Vec<_>>().as_slice(),
        [OffloadLedgerWrite::Recorded {
            effect: OffloadLedgerEffect::AlreadyRecorded,
            ..
        }]
    ));
    assert_eq!(archive.restic.ran("backup"), 0);
    assert_eq!(archive.restic.ran("dump"), 2);
    assert_eq!(fs::read(&fixture.ledger).unwrap(), recorded);
    let marks: Vec<Mark> = register(&fixture).marks.into_values().collect();
    assert_eq!(marks.len(), 1);
    assert_eq!(
        marks[0].offload.as_ref().unwrap().proof,
        fixture.marks[0].offload.as_ref().unwrap().proof
    );
}

/// The computer restarted, and gave the journal's disk another device number.
fn restart(fixture: &CurrentFixture) {
    use solstone_core_journal_io::saved_place::saved_before_a_restart;
    let before = |saved: &str| saved_before_a_restart(&fixture.root, saved);
    let ledger = fs::read_to_string(&fixture.ledger).unwrap();
    fs::write(&fixture.ledger, before(&ledger)).unwrap();
    let marks: Vec<Mark> = register(fixture)
        .marks
        .into_values()
        .map(|mut mark| {
            let offer = mark.offload.as_mut().unwrap();
            let mut proof = offer.proof.clone();
            proof.journal_id = before(&proof.journal_id);
            *offer = solstone_core_retention::archive_proof::OffloadOffer::new(proof).unwrap();
            mark
        })
        .collect();
    fixture.save(&marks);
}

/// An offer from before a restart can't be approved any more. The next run
/// asks again, and that one can.
#[test]
fn what_was_offered_before_a_restart_is_offered_again_and_can_be_approved() {
    use solstone_core_retention::review_context::{ReviewRefusal, read_review_context};
    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.save(&[]);
    fs::write(&fixture.ledger, b"").unwrap();
    budget(&fixture, json!(16));
    let archive = Archive::new();
    let offer = || {
        let (plan, outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
        assert!(plan.reason().is_none(), "{:?}", plan.reason());
        settle(plan, outside);
        let marks: Vec<Mark> = register(&fixture).marks.into_values().collect();
        assert_eq!(marks.len(), 1);
        marks.into_iter().map(|mark| mark.id).collect::<Vec<_>>()
    };
    let offered = offer();
    assert!(read_review_context(&fixture.root, &offered).is_ok());
    restart(&fixture);
    assert_eq!(register(&fixture).marks.len(), 1);
    assert!(matches!(
        read_review_context(&fixture.root, &offered),
        Err(ReviewRefusal::SourceRootChanged { .. })
    ));

    let again = offer();
    // Where the approval notes what it removed. A running journal has it.
    fs::create_dir_all(fixture.journal.path().join("chronicle/20260101/health")).unwrap();
    let approved = archive.approve(&fixture.root, &again);

    assert!(approved.refusal().is_none(), "{:?}", approved.refusal());
    for name in ["first.webm", "second.webm"] {
        assert!(!fixture.segment.join(name).exists(), "{name}");
    }
}

/// The record is what says a deleted original can be had back. One that may
/// not outlive a power cut offers nothing.
#[test]
fn a_record_not_known_to_be_saved_offers_nothing() {
    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.save(&[]);
    fs::write(&fixture.ledger, b"").unwrap();
    budget(&fixture, json!(16));
    let archive = Archive::new();
    let unsure = crate::ledger::writer::FileSyncUncertainty::arm().unwrap();
    let (plan, _outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    assert_eq!(unsure.observations(), (1, true));
    let creation = creation(&plan);
    assert!(
        matches!(creation.reason(), Some(OffloadCreationRefusal::Ledger)),
        "{:?}",
        creation.reason()
    );
    assert!(matches!(
        creation.owner(),
        OwnedOffloadCreationOwner::Verified(_)
    ));
    let writes: Vec<_> = creation.ledger_writes().collect();
    let [
        OffloadLedgerWrite::Recorded {
            effect: OffloadLedgerEffect::Appended { .. },
            durability,
            ..
        },
    ] = writes.as_slice()
    else {
        panic!("the record was not written")
    };
    assert_eq!(durability[0], OffloadLedgerSync::Uncertain);
    assert_eq!(archive.restic.ran("dump"), 2);
    assert!(register(&fixture).marks.is_empty());
    assert_eq!(
        fs::read(fixture.segment.join("first.webm")).unwrap(),
        b"one"
    );
}

/// The read-back is the only thing between an upload and an offer to delete
/// the original.
#[test]
fn a_file_that_reads_back_changed_is_never_recorded_or_offered() {
    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.save(&[]);
    fs::write(&fixture.ledger, b"").unwrap();
    budget(&fixture, json!(16));
    let archive = Archive::new();
    archive.restic.change_what_is_read_back().unwrap();
    let (plan, _outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    let creation = creation(&plan);
    assert!(
        matches!(
            creation.reason(),
            Some(OffloadCreationRefusal::Verification)
        ),
        "{:?}",
        creation.reason()
    );
    assert_eq!(archive.restic.ran("backup"), 1);
    assert!(archive.restic.ran("dump") > 0);
    assert_eq!(creation.ledger_writes().count(), 0);
    // The bytes were wrong, not the command that fetched them.
    let OwnedOffloadPlanFinish::Held(held) = plan.finish() else {
        panic!("a refused run settled")
    };
    let offers = held.creation().and_then(|creation| creation.offers());
    assert!(
        matches!(
            offers.and_then(|offers| offers.readback_error()),
            Some(solstone_core_backup::archive_readback::ReadbackError::NativeFailure)
        ),
        "{:?}",
        offers.and_then(|offers| offers.readback_error())
    );
    assert_eq!(fs::read(&fixture.ledger).unwrap(), b"");
    assert!(register(&fixture).marks.is_empty());
    assert_eq!(
        fs::read(fixture.segment.join("first.webm")).unwrap(),
        b"one"
    );
    assert_eq!(
        fs::read(fixture.segment.join("second.webm")).unwrap(),
        b"four"
    );
}

#[test]
fn a_run_that_stopped_keeps_what_was_said_for_the_owner() {
    use crate::run_record::{RunEnd, RunRecord, held_plan};
    let last = |fail: Option<&str>| {
        let fixture = CurrentFixture::new(SegmentLayout::Direct);
        fixture.save(&[]);
        fs::write(&fixture.ledger, b"").unwrap();
        budget(&fixture, json!(16));
        let archive = Archive::new();
        match fail {
            Some(command) => archive.restic.fail(command).unwrap(),
            None => archive.restic.change_what_is_read_back().unwrap(),
        }
        let (plan, _outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
        let OwnedOffloadPlanFinish::Held(held) = plan.finish() else {
            panic!("a refused run settled")
        };
        let mut record = RunRecord::default();
        record.held(&held);
        let journal = fixture.root.canonical_path();
        let failures = record.write(journal, || CURRENT_NOW, held_plan(&held));
        assert!(failures.is_empty(), "{failures:?}");
        let last =
            solstone_core_backup::get_backup_config(journal).unwrap()["last_offload"].clone();
        // The next run that ends well leaves nothing of it.
        let ok = RunEnd::Done {
            reason: None,
            ran_out: false,
        };
        RunRecord::default().write(journal, || CURRENT_NOW, ok);
        let after =
            solstone_core_backup::get_backup_config(journal).unwrap()["last_offload"].clone();
        assert!(after.get("error_text").is_none(), "{after}");
        (last["reason"].clone(), last["error_text"].clone())
    };
    let said = json!("scripted failure");
    assert_eq!(
        last(Some("backup")),
        (json!("archive_failed"), said.clone())
    );
    assert_eq!(
        last(Some("ls")),
        (json!("confirm_tool_failed"), said.clone())
    );
    assert_eq!(last(Some("dump")), (json!("confirm_tool_failed"), said));
    // Here the tool did as it was told, and what it brought back is wrong.
    let (reason, said) = last(None);
    assert_eq!(reason, "confirm_failed");
    assert!(said.as_str().is_some_and(|said| !said.is_empty()), "{said}");
}

/// A journal whose originals were uploaded and offered, with no answer yet.
fn offered() -> (CurrentFixture, Archive) {
    let fixture = CurrentFixture::new(SegmentLayout::Direct);
    fixture.save(&[]);
    fs::write(&fixture.ledger, b"").unwrap();
    // Where an approval notes what it removed. A running journal has it.
    fs::create_dir_all(fixture.journal.path().join("chronicle/20260101/health")).unwrap();
    budget(&fixture, json!(16));
    let archive = Archive::new();
    assert_eq!(offer(&fixture, &archive), Ok(1));
    (fixture, archive)
}

/// How many offers wait after a run, or why it stopped.
fn offer(fixture: &CurrentFixture, archive: &Archive) -> Result<usize, String> {
    let (plan, outside) = archive.plan(prepare_owned(&fixture.root, CURRENT_NOW), at());
    if let Some(reason) = plan.reason() {
        return Err(format!("{reason:?}"));
    }
    settle(plan, outside);
    Ok(register(fixture).marks.len())
}

fn approve(fixture: &CurrentFixture, archive: &Archive, offers: &[MarkId]) {
    let approved = archive.approve(&fixture.root, offers);
    assert!(approved.refusal().is_none(), "{:?}", approved.refusal());
}

fn approve_all(fixture: &CurrentFixture, archive: &Archive) {
    let offers: Vec<MarkId> = register(fixture).marks.into_keys().collect();
    approve(fixture, archive, &offers);
}

/// Bring back whatever the backup would, and say how many files came.
fn bring_back(fixture: &CurrentFixture, archive: &Archive) -> u64 {
    let (read, outside) =
        solstone_core_backup_runtime::admit_prepared_archive_owned_read_installed(
            prepare_owned(&fixture.root, CURRENT_NOW),
            CURRENT_REPO.into(),
            archive.restic.program(),
            "test",
            &solstone_core_backup_runtime::UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts();
    let now = u64::try_from(CURRENT_NOW).unwrap();
    let outcome = crate::restore::owned::restore_owned_all(read, now);
    let back = outcome.report().files_restored;
    match outcome.settle_direct() {
        Ok((read, _)) => drop(outside.finish_owned(read)),
        // A file the storage doesn't have ends it here.
        Err(held) => drop((held, outside)),
    }
    back
}

/// Whether the owner may turn the backup off, which deletes all of it.
fn may_turn_off(fixture: &CurrentFixture) -> bool {
    solstone_core_backup_runtime::admit_teardown(Arc::clone(&fixture.root))
        .unwrap()
        .check(&mut crate::teardown::read_teardown_coverage)
        .is_ok()
}

/// The owner deletes the originals that are in the fixture's recording, as the
/// command that releases a segment's originals does.
fn release_originals(fixture: &CurrentFixture) -> String {
    use solstone_core_retention::eligibility::{RawRelease, resolve};
    use solstone_core_retention::original_trash;
    let journal = fixture.journal.path();
    let found = solstone_core_retention::scan::scan_segment(
        &fixture.segment,
        &ClosedHandlerSet,
        &JournalMedia,
    );
    let RawRelease::Releasable(proven) = resolve(
        &ClosedHandlerSet,
        &JournalMedia,
        "20260101",
        "_default",
        "010000_001_exact",
        &found,
    ) else {
        panic!("the originals are the owner's to delete");
    };
    let class = solstone_core_retention::RawReleaseClass::Owner;
    let now = Timestamp::now();
    let linking = original_trash::link_before(
        journal,
        &original_trash::of_proven(&proven),
        class,
        solstone_core_removals::Action::RetentionTool,
        solstone_core_removals::Surface::Cli,
        false,
        now,
    )
    .unwrap();
    drop(solstone_core_retention::release_raw(
        journal, &proven, class, now,
    ));
    let kept = original_trash::keep_after(journal, linking.linked);
    let [item] = &kept.items[..] else {
        panic!("{kept:?}");
    };
    item.id.clone()
}

fn erase(fixture: &CurrentFixture, item: &str, backups: bool) {
    solstone_core_trash::erase_with(
        fixture.journal.path(),
        &[&solstone_core_retention::original_trash::Originals],
        item,
        solstone_core_removals::Action::Erase,
        solstone_core_removals::Surface::Cli,
        None,
        backups,
    )
    .unwrap();
}

/// Only the backup has what an offload moved there. A file that took its name
/// since says nothing about it when the owner deletes that one, even when the
/// two are the same.
#[test]
fn what_was_offloaded_comes_back_after_a_later_file_of_its_name_was_deleted() {
    for (approved, later) in [
        (true, &b"one"[..]),
        (true, b"another"),
        // Never approved, and another file took its place without a word.
        (false, b"another"),
    ] {
        for erased in [None, Some(false), Some(true)] {
            let (fixture, archive) = offered();
            if approved {
                approve_all(&fixture, &archive);
            } else {
                fs::remove_file(fixture.segment.join("second.webm")).unwrap();
            }
            let raw = fixture.segment.join("first.webm");
            fs::write(&raw, later).unwrap();
            write_eligible_sidecar(&raw);
            let item = release_originals(&fixture);
            // The recording's log names the later file last.
            let log =
                solstone_core_retention::original_deletion::original_deletions(&fixture.segment);
            assert_eq!(
                log["first.webm"].class,
                solstone_core_retention::RawReleaseClass::Owner
            );
            if let Some(backups) = erased {
                erase(&fixture, &item, backups);
            }
            let case = format!("{approved} {later:?} {erased:?}");
            assert!(!may_turn_off(&fixture), "{case}");
            assert_eq!(bring_back(&fixture, &archive), 2, "{case}");
            assert_eq!(fs::read(&raw).unwrap(), b"one", "{case}");
        }
    }
}

/// A later offload of the same file uses the old upload again and leaves no line
/// of its own. Then the backup has the only copy, whatever happened to the
/// first.
#[test]
fn an_upload_used_again_is_still_the_owners_to_bring_back() {
    for erased in [None, Some(false), Some(true)] {
        let (fixture, archive) = offered();
        let item = release_originals(&fixture);
        let recorded = fs::read(&fixture.ledger).unwrap();
        for (name, bytes) in [("first.webm", &b"one"[..]), ("second.webm", b"four")] {
            fs::write(fixture.segment.join(name), bytes).unwrap();
        }
        assert_eq!(offer(&fixture, &archive), Ok(1));
        assert_eq!(fs::read(&fixture.ledger).unwrap(), recorded);
        approve_all(&fixture, &archive);
        if let Some(backups) = erased {
            erase(&fixture, &item, backups);
        }
        assert!(!may_turn_off(&fixture), "{erased:?}");
        assert_eq!(bring_back(&fixture, &archive), 2, "{erased:?}");
    }
}

/// An approval can remove one file under a policy mark while an offload mark
/// names it too. The log then calls it a policy release, and only the backup
/// has it.
#[test]
fn an_offload_approved_beside_a_policy_release_still_comes_back() {
    let mut told = Vec::new();
    for policy_first in [true, false] {
        let (fixture, archive) = offered();
        fixture.change_config(|config| {
            config["retention"] = json!({"raw_media": "processed"});
        });
        let offload = register(&fixture).marks.into_values().next().unwrap();
        let mut policy = offload.clone();
        policy.class = solstone_core_retention::RemovalClass::PolicyRawRelease;
        policy.offload = None;
        policy.id = MarkId::derive(policy.class, &policy.target, &policy.proposal.names);
        fixture.save(&[offload.clone(), policy.clone()]);
        let mut marks = [offload.id, policy.id];
        if policy_first {
            marks.reverse();
        }
        let approved = archive.approve(&fixture.root, &marks);
        let refusal = approved.refusal().map(|refusal| format!("{refusal:?}"));
        drop(approved);
        let log = solstone_core_retention::original_deletion::original_deletions(&fixture.segment);
        let class = log.get("first.webm").map(|deletion| deletion.class.tag());
        told.push((policy_first, refusal, class, bring_back(&fixture, &archive)));
    }
    assert!(told.iter().all(|(.., back)| *back == 2), "{told:#?}");
    assert_eq!(told[0].2, Some("policy_raw_release"), "{told:#?}");
}

/// Taking an erased original out of an upload gives the upload another id. The
/// others in it are still there, to be offered, approved and brought back,
/// whether their offer still waits or is made anew.
#[test]
fn the_other_original_of_a_rewritten_upload_can_still_be_approved() {
    let mut told = Vec::new();
    for (rewritten, waits) in [(false, true), (false, false), (true, true), (true, false)] {
        let (fixture, archive) = offered();
        let offer_of_both = register(&fixture).marks.into_values().next().unwrap();
        fs::remove_file(fixture.segment.join("first.webm")).unwrap();
        if rewritten {
            let catalog =
                solstone_core_retention::archive_catalog::read_complete_catalog(&fixture.root)
                    .unwrap();
            let uploads = &catalog.days[0].segments[0].active;
            let second = uploads
                .iter()
                .find(|upload| upload.file.name == "second.webm")
                .unwrap();
            let (old, new) = (second.snapshot_id.clone(), "e".repeat(64));
            let path = second.archive_path.clone().unwrap();
            archive.restic.store(&new, &[(&path, b"four")]).unwrap();
            let storage = archive.restic.program().parent().unwrap();
            fs::remove_dir_all(storage.join(&old)).unwrap();
            fs::remove_file(storage.join(format!("{old}.ls"))).unwrap();
            crate::ledger::record_archive_moves(fixture.journal.path(), &[(old, new)]).unwrap();
        }
        // What still waits is an offer of the one that is left.
        let left = PlannedMarkMutation::remainder(&offer_of_both, &["second.webm".to_owned()]);
        let left = left.unwrap().replacement().unwrap().clone();
        fixture.save(if waits {
            std::slice::from_ref(&left)
        } else {
            &[]
        });
        let offers = offer(&fixture, &archive);
        let marks: Vec<MarkId> = register(&fixture).marks.into_keys().collect();
        let refusal = (!marks.is_empty()).then(|| {
            let approved = archive.approve(&fixture.root, &marks);
            approved.refusal().map(|refusal| format!("{refusal:?}"))
        });
        let second = fixture.segment.join("second.webm");
        let offloaded = !second.exists();
        let back = offloaded.then(|| {
            let files = bring_back(&fixture, &archive);
            (files, fs::read(&second).unwrap_or_default())
        });
        told.push(((rewritten, waits), offers, refusal, offloaded, back));
    }
    // Both files the record names are missing here. Only the one that is still
    // in the upload can come back.
    for (case, offers, refusal, offloaded, back) in &told {
        assert_eq!(
            (offers, refusal),
            (&Ok(1), &Some(None)),
            "{case:?}: {told:#?}"
        );
        let back = back.as_ref().is_some_and(|(_, second)| second == b"four");
        assert!(*offloaded && back, "{case:?}: {told:#?}");
    }
}
