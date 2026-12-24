// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::{archive_worker::begin_owned, operation};
use jiff::{Timestamp, tz::Offset};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_backup::archive_admission::Clock;
use solstone_core_backup::archive_readback::scripted::ScriptedRestic;
use solstone_core_backup::{record_backup_result, record_verification_result};
use solstone_core_journal_io::{
    activity::{ActivityLease, TeardownLease},
    atomic::{BoundPublicationPrimitive, run_with_bound_publication_fault},
    journal_root::JournalRoot,
    media::{MediaPrimitive, run_with_media_hook},
    paths::SegmentLayout,
};
use solstone_core_retention::{
    Target,
    archive_catalog::codec,
    archive_offer::OffloadOfferSelection,
    archive_proof::{AcceptedProcessingObservation, ArchiveFileProof, OffloadOffer, OffloadProof},
    marks::{Mark, MarkId, MarkState, Proposal, Register, RemovalClass},
};
use std::path::Path;
use std::{
    cell::{Cell, RefCell},
    fs,
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    thread,
    time::Duration,
};

#[derive(Clone, Copy, PartialEq)]
enum Cut {
    None,
    CancelAfterPreflight,
    ActorPanic,
}
thread_local! {
    static CUT: Cell<Cut> = const { Cell::new(Cut::None) };
    static CONTROL: RefCell<Option<UnixStream>> = const { RefCell::new(None) };
}
fn cut(label: &[u8; 8]) {
    CONTROL.with(|control| {
        if let Some(control) = control.borrow_mut().as_mut() {
            control.write_all(label).unwrap();
            if label == b"prepared" {
                control
                    .write_all(&std::process::id().to_be_bytes())
                    .unwrap();
            }
            let mut ack = [0];
            control.read_exact(&mut ack).unwrap();
            assert_eq!(ack, [b'a']);
        }
    });
}
pub(super) fn prepared() {
    cut(b"prepared");
}
pub(super) fn admitted() {
    cut(b"admitted");
}
pub(super) fn after_preflight(slot: &SharedOperationSlot) {
    cut(b"captured");
    if CUT.with(|cut| cut.get()) == Cut::CancelAfterPreflight {
        slot.lock()
            .unwrap()
            .current
            .as_ref()
            .unwrap()
            .archive_cancellation
            .as_ref()
            .unwrap()
            .cancel();
    }
}
pub(super) fn after_actor() {
    cut(b"created_");
    if CUT.with(|cut| cut.get()) == Cut::ActorPanic {
        panic!("after actual offload projection");
    }
}

struct ActualClock;
impl Clock for ActualClock {
    fn now_unix(&self) -> i64 {
        Timestamp::now().as_second()
    }
    fn iso_week(&self) -> u8 {
        Offset::UTC
            .to_datetime(Timestamp::now())
            .date()
            .iso_week_date()
            .week()
            .unsigned_abs()
    }
}
fn clock() -> super::super::OwnedClock {
    Arc::new(ActualClock)
}
fn blocked(slot: &SharedOperationSlot, root: &Arc<JournalRoot>, clock: &super::super::OwnedClock) {
    assert!(operation::is_busy(slot));
    assert!(operation::begin(slot, "restore", None, None, None).is_err());
    assert!(begin_owned(slot, "offload", Arc::clone(root), Arc::clone(clock)).is_err());
    assert!(ActivityLease::try_acquire(Arc::clone(root)).is_err());
    assert!(TeardownLease::try_acquire(Arc::clone(root)).is_err());
}
fn released(slot: &SharedOperationSlot, root: &Arc<JournalRoot>, clock: &super::super::OwnedClock) {
    assert!(!operation::is_busy(slot));
    assert!(slot.lock().unwrap().archive.retained.is_empty());
    assert!(
        solstone_core_journal_io::activity_obligations::observe_obligations(root)
            .unwrap()
            .entries()
            .is_empty()
    );
    drop(ActivityLease::try_acquire(Arc::clone(root)).unwrap());
    drop(TeardownLease::try_acquire(Arc::clone(root)).unwrap());
    drop(begin_owned(slot, "offload", Arc::clone(root), Arc::clone(clock)).unwrap());
}
fn config(journal: &Path, floor: Option<u64>) {
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(journal.join("config/journal.json"), serde_json::to_vec(&json!({"retention":{"empty_audio":"keep"},"backup":{"enabled":true,"mode":"byo","daily_key":"synthetic-readback-password","recovery_key":"0".repeat(64),"offload":{"enabled":true,"floor_bytes":floor,"budget_bytes":0},"destination":{"backend":"s3","repository":"s3:bucket/prefix","credentials":{"access_key_id":"synthetic-access","secret_access_key":"synthetic-secret"}}}})).unwrap()).unwrap();
}
fn selection(names: Vec<String>) -> OffloadOfferSelection {
    OffloadOfferSelection {
        target: Target {
            day: "20261009".into(),
            stream: "_default".into(),
            dir: "120000_60_fixture".into(),
        },
        layout: SegmentLayout::Direct,
        names,
    }
}
fn seed_offer(
    root: &Arc<JournalRoot>,
    journal: &Path,
    names: &[String],
    repository: &str,
    snapshot: &str,
    archive_paths: &[String],
    empty: bool,
) -> MarkId {
    let selection = selection(names.to_vec());
    let raw_dir = journal.join("chronicle/20261009/120000_60_fixture");
    let files = names
        .iter()
        .zip(archive_paths)
        .map(|(name, archive_path)| {
            let raw = fs::read(raw_dir.join(name)).unwrap();
            let sidecar = fs::read_to_string(raw_dir.join(name).with_extension("jsonl")).unwrap();
            let header: serde_json::Value =
                serde_json::from_str(sidecar.lines().next().unwrap()).unwrap();
            ArchiveFileProof {
                witness_id: format!("worker-fixture-{name}"),
                name: name.clone(),
                bytes: raw.len() as u64,
                sha256: format!("{:x}", Sha256::digest(&raw)),
                archive_path: archive_path.clone(),
                processing: AcceptedProcessingObservation {
                    record: Some(header["_solstone_processing"].clone()),
                    has_analysis_row: !empty,
                },
            }
        })
        .collect::<Vec<_>>();
    let proof = OffloadProof {
        journal_id: root.identity().observation_id(),
        manifest_id: "worker-fixture-manifest".into(),
        target: selection.target.clone(),
        layout: selection.layout,
        repository_id: repository.into(),
        snapshot_id: snapshot.into(),
        files,
    };
    proof.validate().unwrap();
    let mark = Mark {
        id: MarkId::derive(RemovalClass::OffloadRawRelease, &selection.target, names),
        class: RemovalClass::OffloadRawRelease,
        target: selection.target.clone(),
        marked_at: "2026-10-10T00:00:00Z".into(),
        proposal: Proposal {
            bytes: proof.bytes().unwrap(),
            reason: "synthetic archived recording".into(),
            names: names.to_vec(),
        },
        state: MarkState::Marked,
        offload: Some(OffloadOffer::new(proof.clone()).unwrap()),
    };
    let event = codec::Event::ArchiveV2 {
        schema_version: 2,
        time: Timestamp::now().as_second().try_into().unwrap(),
        day: selection.target.day,
        stream: selection.target.stream,
        segment: "120000_60".into(),
        segment_dir: selection.target.dir,
        layout: selection.layout,
        journal_id: proof.journal_id,
        manifest_id: proof.manifest_id,
        repository_id: proof.repository_id,
        snapshot_id: proof.snapshot_id,
        files: proof.files,
    };
    fs::create_dir_all(journal.join("health/offload")).unwrap();
    let mut bytes = serde_json::to_vec(&event).unwrap();
    bytes.push(b'\n');
    fs::write(journal.join("health/offload/20261009.jsonl"), bytes).unwrap();
    let id = mark.id.clone();
    // Test-only owning codecs seed a current full offer; no production factory.
    let register = Register {
        version: 2,
        marks: [(id.clone(), mark)].into_iter().collect(),
    };
    fs::write(
        journal.join("health/retention-marks.json"),
        serde_json::to_vec(&register).unwrap(),
    )
    .unwrap();
    id
}

#[test]
fn offload_preflight_and_ready_admission_refusals_release_without_effects() {
    for case in ["planner_floor", "ready_cancel"] {
        for fault in [
            None,
            Some(MediaPrimitive::CarrierRetirementRootSync),
            Some(MediaPrimitive::CarrierRetirementConfirmation),
        ] {
            let dir = tempfile::tempdir().unwrap();
            config(
                dir.path(),
                if case == "planner_floor" {
                    None
                } else {
                    Some(1)
                },
            );
            let root = Arc::new(JournalRoot::open(dir.path()).unwrap());
            let config_before = fs::read(dir.path().join("config/journal.json")).unwrap();
            let segment = dir.path().join("chronicle/20261009/120000_60_fixture");
            fs::create_dir_all(&segment).unwrap();
            fs::write(segment.join("empty.flac"), b"empty").unwrap();
            fs::write(segment.join("empty.jsonl"),format!("{}\n",json!({"_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"empty","reason_code":"no_decodable_audio","input_size":5,"attempted_at":"2026-10-09T00:00:00Z"}}))).unwrap();
            let id = seed_offer(
                &root,
                dir.path(),
                &["empty.flac".into()],
                &"a".repeat(64),
                &"b".repeat(64),
                &["/owned/empty.flac".into()],
                true,
            );
            let slot = operation::new_slot();
            let clock = clock();
            let begin =
                begin_owned(&slot, "offload", Arc::clone(&root), Arc::clone(&clock)).unwrap();
            let worker_slot = Arc::clone(&slot);
            let fired = thread::spawn(move || {
                let work = || {
                    if case == "ready_cancel" {
                        CUT.with(|cut| cut.set(Cut::CancelAfterPreflight));
                    }
                    create_planned(
                        &worker_slot,
                        begin,
                        solstone_core_time::at_offset(Timestamp::now(), Offset::UTC),
                        Path::new("/must-not-open/restic"),
                    );
                };
                if let Some(fault) = fault {
                    run_with_media_hook(
                        fault,
                        || Err(std::io::Error::other("offload retirement fault")),
                        work,
                    )
                    .1
                } else {
                    work();
                    false
                }
            })
            .join()
            .unwrap();
            assert_eq!(fired, fault.is_some(), "{case} {fault:?}");
            assert_eq!(
                fs::read(dir.path().join("config/journal.json")).unwrap(),
                config_before
            );
            if fault.is_some() {
                let mut deps = crate::BackupWebDeps::new(dir.path().to_path_buf());
                deps.operations = Arc::clone(&slot);
                let lifetime = deps.lifetime();
                lifetime.request_stop();
                for clone in [lifetime.clone(), lifetime.clone()] {
                    assert_eq!(
                        clone.drain(
                            crate::test_support::join_executor(),
                            std::time::Instant::now() + Duration::from_millis(100)
                        ),
                        crate::BackupRouteDrain::Pending
                    );
                }
                let state = slot.lock().unwrap();
                let super::super::ArchivePayload::Offload(owner) =
                    state.archive.retained.first().unwrap().payload()
                else {
                    panic!("actual offload custody");
                };
                let retirement = match &owner.state {
                    ReturnState::UnusedRetirement(retirement) => retirement.as_ref(),
                    ReturnState::AdmissionClosed(failure) => failure
                        .unused_retirement()
                        .expect("actual admission retirement"),
                    _ => panic!("unexpected closed offload custody"),
                };
                assert!(Arc::ptr_eq(retirement.journal_root(), &root));
                assert!(Arc::ptr_eq(retirement.owned_clock(), &clock));
                assert!(
                    retirement
                        .retirement_receipts()
                        .any(|receipt| !receipt.failures().is_empty())
                );
                assert!(ActivityLease::try_acquire(Arc::clone(&root)).is_err());
                assert!(TeardownLease::try_acquire(Arc::clone(&root)).is_err());
                continue;
            }
            let view = operation::current(&slot).unwrap();
            assert!(operation::is_terminal(&view.phase), "{case}");
            // Refused before any archive writer, copy or record: nothing is held.
            released(&slot, &root, &clock);
            let report = view.report.unwrap();
            match case {
                "planner_floor" => assert!(report.get("admission").is_none()),
                "ready_cancel" => assert!(report.get("admission").is_some()),
                _ => unreachable!(),
            }
            let register = solstone_core_retention::review_context::load_at_root(&root).unwrap();
            assert!(!register.marks.contains_key(&id));
            let groups = report["planning"]["reconciliation"]["groups"]
                .as_array()
                .unwrap();
            assert!(
                groups
                    .iter()
                    .any(|group| group["disposition"]["publication"]["effect"] == "published")
            );
            assert_eq!(
                fs::read(
                    dir.path()
                        .join("chronicle/20261009/120000_60_fixture/empty.flac")
                )
                .unwrap(),
                b"empty"
            );
        }
    }
}

#[test]
fn a_cut_line_in_the_record_does_not_stop_a_planned_run() {
    let ends = |tail: &[u8]| {
        let dir = tempfile::tempdir().unwrap();
        config(dir.path(), None);
        let root = Arc::new(JournalRoot::open(dir.path()).unwrap());
        fs::create_dir_all(dir.path().join("chronicle")).unwrap();
        fs::create_dir_all(dir.path().join("health/offload")).unwrap();
        let ledger = dir.path().join("health/offload/20261009.jsonl");
        fs::write(&ledger, tail).unwrap();
        let slot = operation::new_slot();
        let begin = begin_owned(&slot, "offload", Arc::clone(&root), clock()).unwrap();
        let worker_slot = Arc::clone(&slot);
        thread::spawn(move || {
            create_planned(
                &worker_slot,
                begin,
                solstone_core_time::at_offset(Timestamp::now(), Offset::UTC),
                Path::new("/must-not-open/restic"),
            );
        })
        .join()
        .unwrap();
        assert_eq!(fs::read(&ledger).unwrap(), b"");
        released(&slot, &root, &clock());
        let view = operation::current(&slot).unwrap();
        (view.phase, view.reason_code)
    };
    let expected = ends(b"");
    for tail in [
        &b"{"[..],
        b"{\"event_kind\":\"offload_archive_v2\",\"sch",
        &[0; 32],
    ] {
        assert_eq!(ends(tail), expected);
    }
}

/// Two files, analyzed and backed up, in one segment.
fn ready_to_offload(journal: &Path) -> PathBuf {
    config(journal, Some(1));
    let now = json!(Timestamp::now().as_second());
    record_backup_result(
        journal,
        "ok",
        now.clone(),
        json!("ready"),
        serde_json::Value::Null,
        None,
        None,
    )
    .unwrap();
    record_verification_result(
        journal,
        "ok",
        now,
        serde_json::Value::Null,
        json!("1/52"),
        None,
    )
    .unwrap();
    let segment = journal.join("chronicle/20261009/120000_60_fixture");
    fs::create_dir_all(&segment).unwrap();
    for name in ["file1.flac", "file2.flac"] {
        fs::write(segment.join(name), name).unwrap();
        let header = json!({"_solstone_processing":{
            "schema":"solstone.processing.v1","handler":"transcribe","state":"analyzed",
            "reason_code":"ok","input_size":name.len(),"attempted_at":"2026-10-09T00:00:00Z"
        }});
        fs::write(
            segment.join(name).with_extension("jsonl"),
            format!("{header}\n{{\"start\":0,\"text\":\"synthetic\"}}\n"),
        )
        .unwrap();
    }
    segment
}

/// How a run that uploaded and offered both files ended.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Created {
    Settled,
    OfferSaveUnsure,
    ActorPanicked,
}

/// The worker lets go of the backup only when everything it did is known to
/// have settled. Anything less keeps the slot and the journal, and says so.
#[test]
fn a_run_that_offered_lets_go_only_when_all_of_it_settled() {
    for case in [
        Created::Settled,
        Created::OfferSaveUnsure,
        Created::ActorPanicked,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let folder = tempfile::tempdir().unwrap();
        let restic = ScriptedRestic::place(folder.path()).unwrap();
        let segment = ready_to_offload(dir.path());
        let root = Arc::new(JournalRoot::open(dir.path()).unwrap());
        let clock = clock();
        let slot = operation::new_slot();
        let begin = begin_owned(&slot, "offload", Arc::clone(&root), Arc::clone(&clock)).unwrap();
        let worker_slot = Arc::clone(&slot);
        let program = restic.program().to_owned();
        thread::spawn(move || {
            if case == Created::ActorPanicked {
                CUT.with(|cut| cut.set(Cut::ActorPanic));
            }
            let run = || {
                create_planned(
                    &worker_slot,
                    begin,
                    solstone_core_time::at_offset(Timestamp::now(), Offset::UTC),
                    &program,
                );
            };
            if case == Created::OfferSaveUnsure {
                // Nothing needed reconciling, so the first save is the offer's.
                let (_, fired) = run_with_bound_publication_fault(
                    BoundPublicationPrimitive::ParentSync,
                    1,
                    13,
                    run,
                );
                assert!(fired);
            } else {
                run();
            }
        })
        .join()
        .unwrap();
        let view = operation::current(&slot).unwrap();
        let report = view.report.unwrap();
        assert_eq!(restic.ran("backup"), 1, "{case:?}: {report}");
        assert_eq!(restic.ran("dump"), 2);
        assert_eq!(report["planning"]["reconciliation"]["groups"], json!([]));
        let creation = &report["creation"];
        assert_eq!(creation["source_copies"].as_array().unwrap().len(), 2);
        assert_eq!(
            creation["offers"]["archive_reads"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let effect = &creation["offers"]["publication"]["effect"];
        if case == Created::Settled {
            assert_eq!(view.phase, "done", "{report}");
            assert_eq!(effect, "published");
            assert_eq!(report["settlement"]["state"], "settled");
            assert_eq!(report["runtime"]["state"], "completed");
            assert!(
                creation["source_copies"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|copy| copy["cleanup"] == "complete")
            );
            assert!(slot.lock().unwrap().archive.reservation.is_none());
            released(&slot, &root, &clock);
        } else {
            assert_ne!(view.phase, "done", "{case:?}");
            let state = slot.lock().unwrap();
            let [retained] = state.archive.retained.as_slice() else {
                panic!("{case:?}: the run is not held")
            };
            assert!(retained.custody().is_some());
            let ArchivePayload::Offload(owner) = retained.payload() else {
                panic!("actual offload owner")
            };
            if case == Created::OfferSaveUnsure {
                assert_eq!(effect, "published_uncertain");
                assert_eq!(report["settlement"]["state"], "held");
                assert!(owner.runtime().is_none());
            } else {
                assert_eq!(effect, "published");
                assert_eq!(report["settlement"]["state"], "unknown");
                assert_eq!(
                    owner.runtime().unwrap().state(),
                    DirectReadFinishState::Unknown
                );
            }
            drop(state);
            blocked(&slot, &root, &clock);
        }
        // Whatever the run came to, the originals are the owner's to delete.
        for name in ["file1.flac", "file2.flac"] {
            assert_eq!(fs::read(segment.join(name)).unwrap(), name.as_bytes());
        }
    }
}

/// A phone's run stopped after its upload keeps the journal until the app
/// starts again, so a lock isn't what it waits for and isn't named.
#[test]
fn a_refused_run_here_says_what_failed_and_never_a_lock() {
    for (command, nth, reason) in [
        ("cat", 1, run::OFFLOAD_STALL_CONFIRM_TOOL_FAILED),
        ("backup", 1, run::OFFLOAD_STALL_ARCHIVE_FAILED),
        ("dump", 1, run::OFFLOAD_STALL_CONFIRM_TOOL_FAILED),
    ] {
        for code in [1, 10, 11, 12] {
            let dir = tempfile::tempdir().unwrap();
            let folder = tempfile::tempdir().unwrap();
            let restic = ScriptedRestic::place(folder.path()).unwrap();
            restic
                .during(command, nth, &format!("exit {code}"))
                .unwrap();
            ready_to_offload(dir.path());
            let root = Arc::new(JournalRoot::open(dir.path()).unwrap());
            let slot = operation::new_slot();
            let begin = begin_owned(&slot, "offload", root, clock()).unwrap();
            let at = solstone_core_time::at_offset(Timestamp::now(), Offset::UTC);
            let planned = create_planned(&slot, begin, at, restic.program());
            assert_eq!(restic.ran(command), nth);
            assert_eq!(planned.end, RunEnd::Stalled(reason), "{command} {code}");
        }
    }
}

#[test]
fn closed_offload_returns_are_send_static() {
    fn check<T: Send + 'static>() {}
    check::<OffloadReturn>();
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum InstalledCut {
    PlannedComplete,
    PlannedFinishPanic,
}
#[derive(Deserialize)]
struct Input {
    case: InstalledCut,
    journal: PathBuf,
    repository_id: String,
    snapshot_id: String,
    archive_paths: Vec<String>,
    expected_restic_path: PathBuf,
    control: PathBuf,
}

#[test]
#[ignore = "requires exact copied package and synthetic owning offload worker fixture"]
fn packaged_owned_offload_worker() {
    let input: Input = serde_json::from_slice(
        &fs::read(std::env::var_os("OWNED_OFFLOAD_WORKER_JSON").unwrap()).unwrap(),
    )
    .unwrap();
    let root = Arc::new(JournalRoot::open(&input.journal).unwrap());
    seed_offer(
        &root,
        &input.journal,
        &["file1.flac".into(), "file2.flac".into()],
        &input.repository_id,
        &input.snapshot_id,
        &input.archive_paths,
        false,
    );
    let clock = clock();
    let slot = operation::new_slot();
    let begin = begin_owned(&slot, "offload", Arc::clone(&root), Arc::clone(&clock)).unwrap();
    let worker_slot = Arc::clone(&slot);
    let mode = input.case;
    let restic = input.expected_restic_path.clone();
    let worker = thread::spawn(move || {
        let stream = UnixStream::connect(input.control).unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(170)))
            .unwrap();
        stream
            .set_write_timeout(Some(std::time::Duration::from_secs(30)))
            .unwrap();
        CONTROL.with(|control| *control.borrow_mut() = Some(stream));
        let run = || {
            create_planned(
                &worker_slot,
                begin,
                solstone_core_time::at_offset(Timestamp::now(), Offset::UTC),
                &restic,
            );
        };
        if mode == InstalledCut::PlannedFinishPanic {
            let (_, fired) = run_with_media_hook(
                MediaPrimitive::CarrierRetirementRootSync,
                || panic!("actual consuming Runtime finish cut"),
                run,
            );
            assert!(fired);
        } else {
            run();
        }
        cut(b"returned");
        CONTROL.with(|control| *control.borrow_mut() = None);
    });
    worker.join().unwrap();
    let state = slot.lock().unwrap();
    let current = state.current.as_ref().unwrap();
    let view = current.view.clone();
    assert!(!current.worker_active);
    let complete = mode == InstalledCut::PlannedComplete;
    let report = view.report.as_ref().unwrap();
    if complete {
        assert_eq!(view.phase, "done", "actual report={report}");
        assert!(state.archive.retained.is_empty());
        assert_eq!(report["runtime"]["state"], "completed");
        assert!(state.archive.reservation.is_none());
    } else {
        assert_eq!(state.archive.retained.len(), 1);
        let retained = &state.archive.retained[0];
        assert!(retained.custody().is_some());
        let ArchivePayload::Offload(owner) = retained.payload() else {
            panic!("actual offload owner")
        };
        assert!(owner.plan_report().is_some());
        assert!(owner.runtime().is_none());
        assert_eq!(report["runtime"]["state"], "unknown");
        assert_eq!(report["settlement"]["state"], "settled");
    }
    assert_eq!(report["planning"]["phase"], "already_satisfied");
    assert!(report["creation"].is_null());
    assert_eq!(report["planning"]["local"]["total"]["total_bytes"], 4194324);
    assert_eq!(
        report["planning"]["initial_projection"]["eligible_bytes"],
        4194324
    );
    assert_eq!(
        report["planning"]["initial_projection"]["projected_local_bytes"],
        0
    );
    let facts = json!({"case":mode,"harness_pid":std::process::id(),"report":report,"complete":complete,"retained":state.archive.retained.len(),"original_guard":!complete});
    drop(state);
    if complete {
        assert!(!operation::is_busy(&slot));
        let next = begin_owned(&slot, "next", Arc::clone(&root), Arc::clone(&clock)).unwrap();
        next.cancel_before_preparation(&slot);
        let lease = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
        drop(lease);
    } else {
        blocked(&slot, &root, &clock);
    }
    println!("OWNED_OFFLOAD_WORKER_JSON={facts}");
    std::hint::black_box(&slot);
}
