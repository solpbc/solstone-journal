// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The planner that runs, from its settings to what it offers.

use std::sync::Arc;

use solstone_core_journal_io::media::{MediaPrimitive, run_with_media_hook};
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_retention::archive_offer::OffloadOfferRefusal;
use solstone_core_retention::marks::{Mark, MarkId, Register};

use super::planner::at;
use super::scripted::Archive;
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
    /// What this process holds open in one journal. Other tests open their own.
    fn open_handles(journal: &Path) -> usize {
        std::fs::read_dir("/proc/self/fd")
            .unwrap()
            .filter_map(|entry| std::fs::read_link(entry.ok()?.path()).ok())
            .filter(|target| target.starts_with(journal))
            .count()
    }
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
