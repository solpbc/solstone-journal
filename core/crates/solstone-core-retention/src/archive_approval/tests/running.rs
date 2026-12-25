// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The approval, the removal and the restored-mark update that run, admitted
//! to a scripted restic. Only the program the child process runs is a stand-in.

#![allow(
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test setup and assertions use concise infallible helpers"
)]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use serde_json::json;
use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
use solstone_core_backup::archive_admission::{
    ARCHIVE_BACKUP_TIMEOUT_SECONDS, AdmissionError, ArchiveBudget, ArchiveCancellation, Clock,
};
use solstone_core_backup::archive_readback::scripted::{REPOSITORY_ID, ScriptedRestic};
use solstone_core_backup::{Destination, generate_and_store_keys, set_destination, set_enabled};
use solstone_core_backup_runtime::{
    DirectReadFinishOwner, UreqHttpTransport, admit_prepared_archive_owned_read_installed,
};
use solstone_core_journal_io::media::{MediaObservation, MediaPrimitive, run_with_media_hook};

use super::packaged::{check_prepared, payloads, stages};
use super::*;
use crate::archive_catalog::codec::Event;
use crate::archive_catalog::{RestoreDisposition, RestoreFileV2, RestoreOperation};
use crate::archive_offer::{
    ObservedOffloadOffers, OffloadOfferRefusal, OffloadOfferSelection, OwnedOffloadOfferFailure,
    OwnedVerifiedOffloadOffers, capture_offload_offers, publish_owned_offload_offers,
    verify_owned_offload_offers,
};
use crate::content::{ClosedHandlerSet, JournalMedia};
use crate::mark_mutation::{
    BoundMutationOutcome, MutationStatus, PlannedMarkMutation, RestoredMarkMutation,
    RestoredMarkRefusal, conditional_retire_restored,
};
use crate::remove_marked::{
    OwnedReviewedArchiveFinish, OwnedReviewedArchiveRun, ReviewedCheckpoint,
    ReviewedRemovalRefusal, remove_reviewed_with_owned_archive,
    remove_reviewed_with_owned_archive_at,
};

mod one_at_a_time;

/// 2026-10-10T12:00:00Z, the day after the recordings: far too young for the
/// 30 days the journal keeps originals. Only the archive lets them go.
const NOW: i64 = 1_791_633_600;
const DAY: &str = "20261009";

struct SetClock(AtomicI64);

impl Clock for SetClock {
    fn now_unix(&self) -> i64 {
        self.0.load(Ordering::Relaxed)
    }
    fn iso_week(&self) -> u8 {
        1
    }
}

#[derive(Clone, Copy, Debug)]
enum Stop {
    Cancelled,
    OutOfTime,
}

impl Stop {
    const BOTH: [Self; 2] = [Self::Cancelled, Self::OutOfTime];

    fn error(self) -> AdmissionError {
        match self {
            Self::Cancelled => AdmissionError::Cancelled,
            Self::OutOfTime => AdmissionError::DeadlineExceeded,
        }
    }
}

/// What a test may stop part-way.
#[derive(Clone)]
struct Limits {
    clock: Arc<SetClock>,
    cancellation: ArchiveCancellation,
}

impl Limits {
    fn stop(&self, stop: Stop) {
        match stop {
            Stop::Cancelled => self.cancellation.cancel(),
            Stop::OutOfTime => self.clock.0.store(
                NOW + i64::try_from(ARCHIVE_BACKUP_TIMEOUT_SECONDS).unwrap(),
                Ordering::Relaxed,
            ),
        }
    }
}

struct Group {
    mark: Mark,
    directory: Arc<MediaDirectory>,
    segment: PathBuf,
}

impl Group {
    fn proof(&self) -> &OffloadProof {
        &self.mark.offload.as_ref().unwrap().proof
    }

    fn observed(&self) -> Vec<MediaObservation> {
        self.mark
            .proposal
            .names
            .iter()
            .map(|name| {
                self.directory
                    .observe_file(OsStr::new(name))
                    .unwrap()
                    .expect("an original is gone")
            })
            .collect()
    }
}

/// A journal whose offloaded recordings are all recorded, offered and in the
/// scripted backup. One group is one segment and one mark.
struct Running {
    restic: ScriptedRestic,
    limits: Limits,
    root: Arc<JournalRoot>,
    ledger: PathBuf,
    groups: Vec<Group>,
    journal: tempfile::TempDir,
    _folder: tempfile::TempDir,
}

impl Running {
    fn new(groups: &[&[&str]]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path();
        set_destination(
            path,
            &Destination {
                repository: "s3:bucket/prefix".into(),
                backend: "s3".into(),
                credentials: json!({"access_key_id":"ACCESS","secret_access_key":"SECRET"})
                    .as_object()
                    .unwrap()
                    .clone(),
            },
        )
        .unwrap();
        generate_and_store_keys(path).unwrap();
        set_enabled(path, true).unwrap();
        fs::create_dir_all(path.join("health/offload")).unwrap();
        fs::create_dir_all(path.join(crate::layout::day_health_rel(DAY))).unwrap();
        let running = Self {
            restic: ScriptedRestic::place(folder.path()).unwrap(),
            limits: Limits {
                clock: Arc::new(SetClock(AtomicI64::new(NOW))),
                cancellation: ArchiveCancellation::new(),
            },
            root: Arc::new(JournalRoot::open(path).unwrap()),
            ledger: path.join(format!("health/offload/{DAY}.jsonl")),
            groups: Vec::new(),
            journal,
            _folder: folder,
        };
        running.configure(&json!(7));
        let groups = groups
            .iter()
            .enumerate()
            .map(|(index, names)| running.group(index, names))
            .collect();
        let running = Self { groups, ..running };
        running.save(&running.marks());
        running
    }

    /// Keep originals 30 days, and leave `floor` bytes free.
    fn configure(&self, floor: &serde_json::Value) {
        let path = self.journal.path().join("config/journal.json");
        let mut config: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        config["retention"] = json!({"raw_media":"days","raw_media_days":30});
        config["backup"]["offload"] = json!({"enabled":true,"floor_bytes":floor});
        fs::write(path, serde_json::to_vec(&config).unwrap()).unwrap();
    }

    fn group(&self, index: usize, names: &[&str]) -> Group {
        let target = Target {
            day: DAY.into(),
            stream: DEFAULT_STREAM.into(),
            dir: format!("{:02}0000_060_running", index + 1),
        };
        let relative = crate::layout::segment_rel(&target.day, &target.stream, &target.dir);
        let segment = self.root.canonical_path().join(&relative);
        fs::create_dir_all(&segment).unwrap();
        for name in names {
            fs::write(segment.join(name), name.as_bytes()).unwrap();
            fs::write(sidecar(&segment, name), transcript(name, true)).unwrap();
        }
        let paths = names
            .iter()
            .map(|name| format!("/uploaded/{index}/{name}"))
            .collect::<Vec<_>>();
        let snapshot_id = format!("{:0>64}", index + 1);
        self.restic
            .store(
                &snapshot_id,
                &paths
                    .iter()
                    .zip(names)
                    .map(|(path, name)| (path.as_str(), name.as_bytes()))
                    .collect::<Vec<_>>(),
            )
            .unwrap();
        let directory = MediaDirectory::open(Arc::clone(&self.root), Path::new(&relative)).unwrap();
        let scan =
            crate::scan::scan_segment_bound(&directory, &ClosedHandlerSet, &JournalMedia, 65_536)
                .unwrap();
        let files = names
            .iter()
            .zip(&paths)
            .map(|(name, path)| {
                let found = scan
                    .files()
                    .iter()
                    .find(|found| found.name.as_str() == *name)
                    .unwrap();
                let observed = directory.observe_file(OsStr::new(name)).unwrap().unwrap();
                ArchiveFileProof {
                    witness_id: format!("witness-{index}-{name}"),
                    name: (*name).into(),
                    bytes: observed.digest.size,
                    sha256: observed.digest.sha256,
                    archive_path: path.clone(),
                    processing: AcceptedProcessingObservation::capture(
                        &ClosedHandlerSet,
                        &target,
                        &found.name,
                        found.size,
                        &found.sidecar,
                    )
                    .unwrap(),
                }
            })
            .collect::<Vec<_>>();
        let proof = OffloadProof {
            journal_id: self.root.identity().observation_id(),
            manifest_id: format!("manifest-{index}"),
            target,
            layout: SegmentLayout::Direct,
            repository_id: REPOSITORY_ID.into(),
            snapshot_id,
            files,
        };
        record_archive(&self.ledger, &proof);
        let offer = OffloadOffer::new(proof).unwrap();
        let names = names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>();
        Group {
            mark: Mark {
                id: MarkId::derive(RemovalClass::OffloadRawRelease, &offer.proof.target, &names),
                class: RemovalClass::OffloadRawRelease,
                target: offer.proof.target.clone(),
                marked_at: "2026-10-09T12:00:00Z".into(),
                proposal: Proposal {
                    bytes: offer.proof.bytes().unwrap(),
                    reason: "archived recording".into(),
                    names,
                },
                state: MarkState::Marked,
                offload: Some(offer),
            },
            directory,
            segment,
        }
    }

    fn marks(&self) -> Vec<Mark> {
        self.groups.iter().map(|group| group.mark.clone()).collect()
    }

    fn save(&self, marks: &[Mark]) {
        let mut register = Register::empty();
        register.version = 2;
        for mark in marks {
            register.marks.insert(mark.id.clone(), mark.clone());
        }
        validate(&register).unwrap();
        fs::write(self.register_path(), serde_json::to_vec(&register).unwrap()).unwrap();
    }

    fn register_path(&self) -> PathBuf {
        self.journal.path().join("health/retention-marks.json")
    }

    fn register(&self) -> Register {
        crate::review_context::load_at_root(&self.root).unwrap()
    }

    fn prepare(&self) -> OwnedPreparedArchiveOperation {
        let clock = Arc::clone(&self.limits.clock);
        OwnedPreparedArchiveOperation::prepare(
            Arc::clone(&self.root),
            ArchiveBudget::new_cancellable(clock.as_ref(), self.limits.cancellation.clone())
                .unwrap(),
            clock,
        )
        .unwrap_or_else(|failure| panic!("preparation: {:?}", failure.reason()))
    }

    fn admit(
        &self,
        operation: OwnedPreparedArchiveOperation,
    ) -> (OwnedReadOperation, DirectReadFinishOwner) {
        admit_prepared_archive_owned_read_installed(
            operation,
            REPOSITORY_ID.into(),
            self.restic.program(),
            "test",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts()
    }

    fn read(&self) -> (OwnedReadOperation, DirectReadFinishOwner) {
        self.admit(self.prepare())
    }

    /// Look at every group, as a run does before it asks the backup.
    fn capture(&self, operation: &OwnedPreparedArchiveOperation) -> ObservedOffloadOffers {
        let (today, now) = today_and_now();
        let selections = self
            .groups
            .iter()
            .map(|group| OffloadOfferSelection {
                target: group.proof().target.clone(),
                layout: group.proof().layout,
                names: group.mark.proposal.names.clone(),
            })
            .collect::<Vec<_>>();
        capture_offload_offers(operation.as_prepared(), &selections, today, now)
            .unwrap_or_else(|refusal| panic!("capture: {refusal:?}"))
    }

    /// Check what was captured against the backup, before it's offered.
    fn check(
        &self,
        operation: OwnedPreparedArchiveOperation,
        observed: ObservedOffloadOffers,
    ) -> Result<OwnedVerifiedOffloadOffers, OwnedOffloadOfferFailure> {
        let (today, now) = today_and_now();
        let proofs = self.groups.iter().map(|group| group.proof().clone());
        let (read, _finish) = self.admit(operation);
        verify_owned_offload_offers(read, observed, proofs.collect(), today, now)
    }

    fn verify(&self) -> Result<OwnedVerifiedOffloadOffers, OwnedOffloadOfferFailure> {
        let operation = self.prepare();
        let observed = self.capture(&operation);
        self.check(operation, observed)
    }

    fn approve(
        &self,
        marks: &[Mark],
    ) -> Result<OwnedArchiveApprovalBatch, OwnedArchiveApprovalFailure> {
        let (read, _finish) = self.read();
        create_owned_archive_approval_batch(read, marks)
    }

    fn checked(&self) -> crate::review_context::CheckedReviewContext {
        let ids = self
            .groups
            .iter()
            .map(|group| group.mark.id.clone())
            .collect::<Vec<_>>();
        let context = crate::review_context::read_review_context(&self.root, &ids).unwrap();
        crate::review_context::check_review_context(Arc::clone(&self.root), &context).unwrap()
    }

    fn remove(&self) -> OwnedReviewedArchiveRun {
        let checked = self.checked();
        let (read, _finish) = self.read();
        let (today, now) = today_and_now();
        remove_reviewed_with_owned_archive(checked, read, today, now)
    }

    /// Nothing is left at the journal root but the admission's own stage.
    fn assert_no_copy_is_left(&self) {
        let root = self.root.canonical_path();
        assert_eq!(stages(root).unwrap().len(), 1);
        assert!(payloads(root).unwrap().is_empty());
    }

    /// Every original, record and mark is as it was.
    fn assert_untouched(&self, before: &Before) {
        assert_eq!(self.before(), *before);
        for group in &self.groups {
            assert!(!group.segment.join("events.jsonl").exists());
        }
    }

    fn before(&self) -> Before {
        Before {
            originals: self.groups.iter().map(Group::observed).collect(),
            register: fs::read(self.register_path()).unwrap(),
            ledger: fs::read(&self.ledger).unwrap(),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Before {
    originals: Vec<Vec<MediaObservation>>,
    register: Vec<u8>,
    ledger: Vec<u8>,
}

fn today_and_now() -> (jiff::civil::Date, jiff::Timestamp) {
    (
        jiff::civil::date(2026, 10, 10),
        jiff::Timestamp::new(NOW, 0).unwrap(),
    )
}

fn sidecar(segment: &Path, name: &str) -> PathBuf {
    segment.join(name).with_extension("jsonl")
}

fn transcript(name: &str, complete: bool) -> String {
    let header = json!({"_solstone_processing":{
        "schema":"solstone.processing.v1","state":"analyzed","reason_code":"ok",
        "handler":"transcribe","input_size":name.len(),"attempted_at":"2026-10-09T12:00:00Z"
    }});
    let row = if complete {
        "{\"start\":0,\"text\":\"synthetic\"}\n"
    } else {
        ""
    };
    format!("{header}\n{row}")
}

fn segment_key(proof: &OffloadProof) -> String {
    solstone_core_format::segment::segment_key(&proof.target.dir).unwrap()
}

fn record_archive(ledger: &Path, proof: &OffloadProof) {
    let event = Event::ArchiveV2 {
        schema_version: 2,
        time: 1,
        day: proof.target.day.clone(),
        stream: proof.target.stream.clone(),
        segment: segment_key(proof),
        segment_dir: proof.target.dir.clone(),
        layout: proof.layout,
        journal_id: proof.journal_id.clone(),
        manifest_id: proof.manifest_id.clone(),
        repository_id: proof.repository_id.clone(),
        snapshot_id: proof.snapshot_id.clone(),
        files: proof.files.clone(),
    };
    solstone_core_journal_io::append_jsonl(ledger, &event).unwrap();
}

fn record_restore(ledger: &Path, proof: &OffloadProof, operation: &RestoreOperation) {
    let event = Event::RestoreV2 {
        schema_version: 2,
        time: 2,
        day: proof.target.day.clone(),
        stream: proof.target.stream.clone(),
        segment: segment_key(proof),
        operation_id: operation.operation_id.clone(),
        files: operation.files.clone(),
    };
    solstone_core_journal_io::append_jsonl(ledger, &event).unwrap();
}

fn restored(
    id: &str,
    file: &ArchiveFileProof,
    disposition: RestoreDisposition,
) -> RestoreOperation {
    RestoreOperation {
        operation_id: id.into(),
        files: vec![RestoreFileV2 {
            witness_id: file.witness_id.clone(),
            name: file.name.clone(),
            disposition,
        }],
    }
}

fn approved(
    result: Result<OwnedArchiveApprovalBatch, OwnedArchiveApprovalFailure>,
) -> OwnedArchiveApprovalBatch {
    result.unwrap_or_else(|failure| panic!("approval: {:?}", failure.reason()))
}

fn refused(
    result: Result<OwnedArchiveApprovalBatch, OwnedArchiveApprovalFailure>,
) -> OwnedArchiveApprovalFailure {
    result.err().expect("the approval must refuse")
}

fn assert_stopped(reason: &ArchiveApprovalError, stop: Stop) {
    assert!(
        matches!(
            reason,
            ArchiveApprovalError::Readback(ReadbackError::Admission(actual))
                if *actual == stop.error()
        ),
        "{stop:?}: {reason:?}"
    );
}

/// Each named file was read back exactly and its copy removed, and nothing of
/// it is still open.
fn assert_read_back(held: &[HeldResource], names: &[&str]) {
    let read = held
        .iter()
        .map(|held| {
            let HeldResource::Read(read) = held else {
                panic!("a file was not read back")
            };
            assert_eq!(read.file().bytes, read.digest().size);
            assert_eq!(read.file().sha256, read.digest().sha256);
            assert_eq!(read.cleanup(), Some(Cleanup::Complete));
            read.file().name.as_str()
        })
        .collect::<Vec<_>>();
    assert_eq!(read, names);
}

#[test]
fn an_approval_reads_back_every_file_in_order_and_keeps_no_copy() {
    let running = Running::new(&[&["first.flac", "second.flac"], &["third.flac"]]);
    let batch = approved(running.approve(&running.marks()));
    assert_read_back(
        &batch.owner.resources.held,
        &["first.flac", "second.flac", "third.flac"],
    );
    assert_eq!(batch.expected_marks(), running.marks());
    assert!(Arc::ptr_eq(batch.journal_root(), &running.root));
    assert_eq!(running.restic.ran("dump"), 3);
    running.assert_no_copy_is_left();
    batch.revalidate_admission().unwrap();
}

#[test]
fn an_approval_is_worth_nothing_once_cancelled_or_out_of_time() {
    for stop in Stop::BOTH {
        let running = Running::new(&[&["first.flac"]]);
        let batch = approved(running.approve(&running.marks()));
        batch.revalidate_admission().unwrap();
        running.limits.stop(stop);
        assert_stopped(&batch.revalidate_admission().unwrap_err(), stop);
    }
}

#[test]
fn an_approval_stopped_before_its_first_read_starts_none() {
    for stop in Stop::BOTH {
        let running = Running::new(&[&["first.flac"]]);
        let (read, _finish) = running.read();
        let started = running.restic.log().len();
        running.limits.stop(stop);
        let failure = refused(create_owned_archive_approval_batch(read, &running.marks()));
        assert_stopped(failure.reason(), stop);
        assert!(failure.owner.resources.held.is_empty());
        assert_eq!(running.restic.log().len(), started);
        running.assert_no_copy_is_left();
    }
}

/// The stop lands while a finished read's copy is being removed.
#[test]
fn an_approval_stopped_after_a_read_goes_no_further() {
    for (stop, names) in [
        (Stop::OutOfTime, &["first.flac", "second.flac"][..]),
        (Stop::OutOfTime, &["first.flac"][..]),
        (Stop::Cancelled, &["first.flac"][..]),
    ] {
        let running = Running::new(&[names]);
        let limits = running.limits.clone();
        let (result, consumed) = run_with_media_hook(
            MediaPrimitive::StageRemove,
            move || {
                limits.stop(stop);
                Ok(())
            },
            || running.approve(&running.marks()),
        );
        assert!(consumed);
        let failure = refused(result);
        assert_stopped(failure.reason(), stop);
        assert_read_back(&failure.owner.resources.held, &["first.flac"]);
        assert_eq!(running.restic.ran("dump"), 1);
        running.assert_no_copy_is_left();
    }
}

#[test]
fn cancelling_an_approval_ends_the_read_it_is_waiting_for() {
    let running = Running::new(&[&["first.flac", "second.flac"]]);
    running.restic.hold("dump").unwrap();
    let result = std::thread::scope(|scope| {
        let (restic, limits) = (&running.restic, &running.limits);
        scope.spawn(move || {
            let waiting = Instant::now();
            while !restic.holding("dump") && waiting.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(5));
            }
            // Cancelled either way, so a read that never starts still ends.
            limits.stop(Stop::Cancelled);
        });
        running.approve(&running.marks())
    });
    assert!(running.restic.holding("dump"));
    let failure = refused(result);
    assert_stopped(failure.reason(), Stop::Cancelled);
    assert_eq!(running.restic.ran("dump"), 1);
    let [HeldResource::Readback(failed)] = failure.owner.resources.held.as_slice() else {
        panic!("the read that was cancelled is not held")
    };
    assert_eq!(failed.file.name, "first.flac");
    assert_eq!(failed.cleanup, Cleanup::Complete);
    running.assert_no_copy_is_left();
}

#[test]
fn a_file_that_reads_back_different_ends_the_approval() {
    let running = Running::new(&[&["first.flac", "second.flac"], &["third.flac"]]);
    let mut marks = running.marks();
    let offer = marks[0].offload.take().unwrap();
    let mut proof = offer.proof;
    proof.files[1].sha256 = "d".repeat(64);
    marks[0].offload = Some(OffloadOffer::with_nonce(proof, offer.nonce).unwrap());
    let failure = refused(running.approve(&marks));
    assert!(
        matches!(
            failure.reason(),
            ArchiveApprovalError::Readback(ReadbackError::NativeFailure)
        ),
        "{:?}",
        failure.reason()
    );
    let [first, HeldResource::Readback(second)] = failure.owner.resources.held.as_slice() else {
        panic!("the file that read back different is not held")
    };
    assert_read_back(std::slice::from_ref(first), &["first.flac"]);
    assert_eq!(second.file.name, "second.flac");
    assert_eq!(running.restic.ran("dump"), 2);
}

#[test]
fn an_approval_that_cannot_make_its_copy_keeps_the_stage_and_reads_nothing() {
    for collides in [false, true] {
        let running = Running::new(&[&["first.flac"]]);
        let root = running.root.canonical_path().to_owned();
        let (read, _finish) = running.read();
        let admission = stages(&root).unwrap();
        let observed = root.clone();
        let (result, consumed) = run_with_media_hook(
            MediaPrimitive::StageCreated,
            move || {
                if !collides {
                    return Err(io::Error::from_raw_os_error(28));
                }
                let made = stages(&observed)?
                    .into_iter()
                    .find(|stage| !admission.contains(stage))
                    .unwrap();
                fs::write(made.join(READBACK_DOWNLOAD_LEAF), b"already here")
            },
            || create_owned_archive_approval_batch(read, &running.marks()),
        );
        assert!(consumed);
        let failure = refused(result);
        let ArchiveApprovalError::Native(error) = failure.reason() else {
            panic!("{:?}", failure.reason())
        };
        if collides {
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        } else {
            assert_eq!(error.raw_os_error(), Some(28));
        }
        let [HeldResource::Stage(Some(stage))] = failure.owner.resources.held.as_slice() else {
            panic!("the stage is not held")
        };
        assert!(stage.diagnostic_path().is_dir());
        assert_eq!(running.restic.ran("dump"), 0);
        let left = payloads(&root).unwrap();
        assert_eq!(left.len(), usize::from(collides));
        if let Some((path, ..)) = left.first() {
            assert_eq!(fs::read(path).unwrap(), b"already here");
        }
    }
}

#[test]
fn an_approval_that_cannot_remove_its_copy_ends_there() {
    for (primitive, kind, expected, left) in [
        (
            MediaPrimitive::StageUnlink,
            io::ErrorKind::Other,
            Cleanup::Pending,
            1,
        ),
        (
            MediaPrimitive::StageRemove,
            io::ErrorKind::InvalidData,
            Cleanup::Refused,
            0,
        ),
    ] {
        let running = Running::new(&[&["first.flac", "second.flac"]]);
        let (result, consumed) = run_with_media_hook(
            primitive,
            move || Err(io::Error::from(kind)),
            || running.approve(&running.marks()),
        );
        assert!(consumed);
        let failure = refused(result);
        assert!(
            matches!(failure.reason(), ArchiveApprovalError::Cleanup(actual) if *actual == expected),
            "{:?}",
            failure.reason()
        );
        let [HeldResource::Prepared(prepared)] = failure.owner.resources.held.as_slice() else {
            panic!("the copy that stayed is not held")
        };
        check_prepared(prepared);
        assert_eq!(prepared.cleanup, Some(expected));
        assert_eq!(running.restic.ran("dump"), 1);
        let root = running.root.canonical_path();
        assert_eq!(stages(root).unwrap().len(), 2);
        assert_eq!(payloads(root).unwrap().len(), left);
    }
}

#[test]
fn an_invalid_later_mark_stops_the_approval_before_any_read() {
    let running = Running::new(&[&["first.flac"], &["second.flac"]]);
    let mut marks = running.marks();
    marks[1].proposal.bytes = 0;
    let failure = refused(running.approve(&marks));
    assert!(matches!(
        failure.reason(),
        ArchiveApprovalError::InvalidSelection
    ));
    assert_eq!(failure.expected_marks(), marks);
    assert!(failure.owner.resources.held.is_empty());
    assert_eq!(running.restic.ran("dump"), 0);
    running.assert_no_copy_is_left();
}

/// The record alone offers nothing: the recording is looked at again.
#[test]
fn processing_that_changes_after_the_check_is_never_offered() {
    for changes in [false, true] {
        let running = Running::new(&[&["first.flac", "second.flac"]]);
        running.save(&[]);
        let verified = running
            .verify()
            .unwrap_or_else(|failure| panic!("verify: {:?}", failure.reason()));
        assert_eq!(running.restic.ran("dump"), 2);
        if changes {
            fs::write(
                sidecar(&running.groups[0].segment, "second.flac"),
                transcript("second.flac", false),
            )
            .unwrap();
        }
        let before = running.before();
        let (today, now) = today_and_now();
        let outcome = publish_owned_offload_offers(verified, today, now);
        if changes {
            assert!(
                matches!(outcome.publication(), Err(OffloadOfferRefusal::Changed)),
                "{:?}",
                outcome.publication()
            );
            running.assert_untouched(&before);
        } else {
            assert!(
                matches!(
                    outcome.publication(),
                    Ok(BoundMutationOutcome::Published(done))
                        if done.status == MutationStatus::Applied
                ),
                "{:?}",
                outcome.publication()
            );
            assert_eq!(running.register().marks.len(), 1);
        }
    }
}

#[test]
fn every_recording_in_every_folder_is_checked_and_offered() {
    let running = Running::new(&[&["first.flac", "second.flac"], &["third.flac"]]);
    running.save(&[]);
    let verified = running
        .verify()
        .unwrap_or_else(|failure| panic!("verify: {:?}", failure.reason()));
    assert_eq!(running.restic.ran("dump"), 3);
    let (today, now) = today_and_now();
    let outcome = publish_owned_offload_offers(verified, today, now);
    assert!(
        matches!(
            outcome.publication(),
            Ok(BoundMutationOutcome::Published(_))
        ),
        "{:?}",
        outcome.publication()
    );
    let offered = running.register().marks;
    for group in &running.groups {
        assert_eq!(
            offered[&group.mark.id].proposal.names,
            group.mark.proposal.names
        );
    }
    assert_eq!(offered.len(), 2);
}

/// Once the second folder was captured, or once it was checked, `during` does
/// something to it. The next step stops with `expected` and nothing is offered.
fn assert_stops<T>(
    during: impl Fn(&Running) -> T,
    expected: impl Fn(&OffloadOfferRefusal) -> bool,
) {
    let running = || {
        let running = Running::new(&[&["first.flac"], &["second.flac", "third.flac"]]);
        running.save(&[]);
        let register = fs::read(running.register_path()).unwrap();
        (running, register)
    };
    let (captured, register) = running();
    let operation = captured.prepare();
    let observed = captured.capture(&operation);
    let during_check = during(&captured);
    let failure = captured.check(operation, observed);
    let failure = failure.err().expect("it was checked");
    assert!(expected(failure.reason()), "{:?}", failure.reason());
    assert_eq!(captured.restic.ran("dump"), 0);
    assert_eq!(fs::read(captured.register_path()).unwrap(), register);
    drop(during_check);

    let (checked, register) = running();
    let verified = checked
        .verify()
        .unwrap_or_else(|failure| panic!("verify: {:?}", failure.reason()));
    let during_publication = during(&checked);
    let (today, now) = today_and_now();
    let outcome = publish_owned_offload_offers(verified, today, now);
    let refusal = outcome.publication().as_ref().expect_err("it was offered");
    assert!(expected(refusal), "{refusal:?}");
    assert_eq!(fs::read(checked.register_path()).unwrap(), register);
    drop(during_publication);
}

/// The files are the same. The folder they're in isn't.
#[test]
#[allow(clippy::disallowed_methods, reason = "a disposable journal")]
fn a_folder_replaced_by_its_copy_is_never_offered() {
    assert_stops(
        |running| {
            let segment = &running.groups[1].segment;
            let moved = running.journal.path().join("moved");
            fs::rename(segment, &moved).unwrap();
            fs::create_dir(segment).unwrap();
            for entry in fs::read_dir(&moved).unwrap() {
                let entry = entry.unwrap();
                fs::copy(entry.path(), segment.join(entry.file_name())).unwrap();
            }
        },
        |refusal| matches!(refusal, OffloadOfferRefusal::Changed),
    );
}

/// With both gone, nothing holds the transcript's name for the offer.
#[test]
#[allow(clippy::disallowed_methods, reason = "a disposable journal")]
fn a_recording_gone_with_its_transcript_is_never_offered() {
    assert_stops(
        |running| {
            let segment = &running.groups[1].segment;
            fs::remove_file(segment.join("third.flac")).unwrap();
            fs::remove_file(sidecar(segment, "third.flac")).unwrap();
        },
        |refusal| {
            matches!(refusal, OffloadOfferRefusal::Io(error)
                if error.kind() == std::io::ErrorKind::Other)
        },
    );
}

#[test]
fn a_folder_something_is_writing_in_is_never_offered() {
    use solstone_core_journal_io::LockOptions;
    use solstone_core_segment::output_attempt::{OutputClaims, SegmentMutation};

    let busy = |refusal: &OffloadOfferRefusal| {
        matches!(refusal, OffloadOfferRefusal::Io(error)
            if error.kind() == std::io::ErrorKind::WouldBlock)
    };
    let at_once = LockOptions {
        timeout: Duration::ZERO,
        ..LockOptions::default()
    };
    assert_stops(
        |running| {
            let output = sidecar(&running.groups[1].segment, "third.flac");
            OutputClaims::acquire([output], at_once).unwrap()
        },
        busy,
    );
    assert_stops(
        |running| SegmentMutation::acquire(&running.groups[1].segment, at_once).unwrap(),
        busy,
    );
}

#[test]
fn a_check_without_a_space_floor_reads_nothing_and_offers_nothing() {
    let running = Running::new(&[&["first.flac", "second.flac"]]);
    running.save(&[]);
    running.configure(&json!(null));
    let before = running.before();
    let failure = running.verify().err().expect("no floor, no check");
    assert!(
        matches!(
            failure.reason(),
            OffloadOfferRefusal::Readback(ReadbackError::Admission(
                AdmissionError::ConfigurationUnavailable
            ))
        ),
        "{:?}",
        failure.reason()
    );
    assert_eq!(running.restic.ran("dump"), 0);
    running.assert_untouched(&before);
    running.assert_no_copy_is_left();
}

/// Without this one, a removal that always refused would pass the rest.
#[test]
fn a_confirmed_removal_takes_the_originals_and_keeps_their_records() {
    use solstone_core_journal_io::media::{Confirmation, OriginalName, RemovalEffect};

    let running = Running::new(&[&["first.flac", "second.flac"]]);
    let group = &running.groups[0];
    let run = running.remove();
    assert!(run.refusal().is_none(), "{:?}", run.refusal());
    assert_eq!(running.restic.ran("dump"), 2);
    assert_eq!(run.attempts().len(), 2);
    for attempt in run.attempts() {
        let native = attempt.native().receipt();
        assert_eq!(native.effect, RemovalEffect::Deleted);
        assert_eq!(native.original_name, OriginalName::Absent);
        assert_eq!(native.claim_confirmation, Confirmation::Confirmed);
        assert_eq!(native.cleanup, Cleanup::Complete);
        assert!(attempt.append().unwrap().failures().is_empty());
        assert!(attempt.marker().unwrap().is_ok());
        assert!(attempt.binding_error().is_none());
    }
    assert_eq!(run.outcome().removed_paths().count(), 2);
    let catalog = crate::archive_catalog::read_complete_catalog(&running.root).unwrap();
    for file in &group.proof().files {
        assert!(!group.segment.join(&file.name).exists());
        assert!(catalog.active_witness(group.proof(), file).is_some());
        assert_eq!(
            fs::read_to_string(sidecar(&group.segment, &file.name)).unwrap(),
            transcript(&file.name, true)
        );
    }
    // Which upload each is about to depend on, and then that it is gone.
    let recorded = running
        .events(0)
        .iter()
        .map(|event| {
            ["event", "name", "manifest_id", "witness_id"].map(|field| event[field].clone())
        })
        .collect::<Vec<_>>();
    let expected = group
        .proof()
        .files
        .iter()
        .flat_map(|file| {
            [
                [
                    json!("original_offloading"),
                    json!(file.name),
                    json!(group.proof().manifest_id),
                    json!(file.witness_id),
                ],
                [
                    json!("original_deleted"),
                    json!(file.name),
                    json!(null),
                    json!(null),
                ],
            ]
        })
        .collect::<Vec<_>>();
    assert_eq!(recorded, expected);
    assert!(running.register().marks.is_empty());
    assert!(matches!(
        run.finish(),
        OwnedReviewedArchiveFinish::Settled(_)
    ));
}

#[test]
fn a_file_whose_record_goes_mid_removal_stays_and_keeps_its_mark() {
    let running = Running::new(&[&["first.flac", "second.flac"]]);
    let group = &running.groups[0];
    let original = group.observed();
    let [first, second] = group.proof().files.as_slice() else {
        panic!("two files")
    };
    let checked = running.checked();
    let (read, _finish) = running.read();
    let (today, now) = today_and_now();
    let mut taken = Vec::new();
    let run =
        remove_reviewed_with_owned_archive_at(checked, read, today, now, |checkpoint, path| {
            if checkpoint == ReviewedCheckpoint::AfterRaw {
                taken.push(path.to_owned());
                record_restore(
                    &running.ledger,
                    group.proof(),
                    &restored("mid-removal", second, RestoreDisposition::Published),
                );
            }
        });
    assert_eq!(taken, [group.segment.join("first.flac")]);
    assert!(
        matches!(run.refusal(), Some(ReviewedRemovalRefusal::Changed)),
        "{:?}",
        run.refusal()
    );
    assert_eq!(run.attempts().len(), 1);
    assert_eq!(run.outcome().removed_paths().count(), 1);
    assert!(!group.segment.join(&first.name).exists());
    assert_eq!(
        group
            .directory
            .observe_file(OsStr::new(&second.name))
            .unwrap()
            .as_ref(),
        original.get(1)
    );
    let plan =
        PlannedMarkMutation::remainder(&group.mark, std::slice::from_ref(&second.name)).unwrap();
    let left = plan.replacement().unwrap();
    assert_eq!(
        running.register().marks,
        BTreeMap::from([(left.id.clone(), left.clone())])
    );
    assert_eq!(left.proposal.bytes, second.bytes);
    // What became of each file is known, so the approval is over.
    let OwnedReviewedArchiveFinish::Settled(settled) = run.finish() else {
        panic!("a known end is held")
    };
    assert!(matches!(
        settled.report().completed().refusal(),
        Some(ReviewedRemovalRefusal::Changed)
    ));
    assert_eq!(settled.report().archive_reads().len(), 2);
}

#[test]
fn a_removal_without_a_usable_space_floor_reads_nothing_and_takes_nothing() {
    for floor in [json!(null), json!(u64::MAX)] {
        let running = Running::new(&[&["first.flac", "second.flac"]]);
        running.configure(&floor);
        let before = running.before();
        let run = running.remove();
        assert!(
            matches!(
                run.refusal(),
                Some(ReviewedRemovalRefusal::OffloadFloorRequired)
            ),
            "{floor}: {:?}",
            run.refusal()
        );
        assert!(run.attempts().is_empty());
        assert!(run.mutation().is_none());
        assert!(run.archive_expected_marks().is_none());
        assert_eq!(run.archive_reads().count(), 0);
        assert_eq!(running.restic.ran("dump"), 0);
        running.assert_untouched(&before);
    }
}

#[test]
fn processing_that_changed_since_the_offer_keeps_every_original() {
    // Made again, and just as complete; then with nothing in it.
    let remade =
        transcript("second.flac", true).replace("2026-10-09T12:00:00Z", "2026-10-09T13:00:00Z");
    assert_ne!(remade, transcript("second.flac", true));
    for changed in [remade, transcript("second.flac", false)] {
        keeps_every_original_when_processing_is(&changed);
    }
}

fn keeps_every_original_when_processing_is(changed: &str) {
    let running = Running::new(&[&["first.flac"], &["second.flac"]]);
    let checked = running.checked();
    let before = running.before();
    // The recording is the same. What was made from it is not.
    fs::write(sidecar(&running.groups[1].segment, "second.flac"), changed).unwrap();
    let (read, _finish) = running.read();
    let (today, now) = today_and_now();
    let mut reached = Vec::new();
    let run =
        remove_reviewed_with_owned_archive_at(checked, read, today, now, |checkpoint, path| {
            reached.push((checkpoint, path.to_owned()));
        });
    assert!(
        matches!(run.refusal(), Some(ReviewedRemovalRefusal::Changed)),
        "{:?}",
        run.refusal()
    );
    assert_eq!(running.restic.ran("dump"), 2);
    // The first group had passed, and still nothing was taken from it.
    assert_eq!(
        reached.first(),
        Some(&(
            ReviewedCheckpoint::Hashed,
            running.groups[0].segment.join("first.flac")
        ))
    );
    assert!(
        reached
            .iter()
            .all(|(step, _)| *step == ReviewedCheckpoint::Hashed),
        "{reached:?}"
    );
    assert!(run.attempts().is_empty());
    assert!(run.mutation().is_none());
    running.assert_untouched(&before);
    // It touched nothing, so it ends as a refusal, never as a success.
    let OwnedReviewedArchiveFinish::Held(held) = run.finish() else {
        panic!("a refusal that touched nothing settled")
    };
    let (_read, report) = held
        .release_refused()
        .unwrap_or_else(|_| panic!("a refusal that touched nothing is kept"));
    assert!(matches!(
        report.completed().refusal(),
        Some(ReviewedRemovalRefusal::Changed)
    ));
}

#[test]
fn a_read_back_copy_that_stays_keeps_every_original() {
    let running = Running::new(&[&["first.flac", "second.flac"]]);
    let before = running.before();
    let (run, consumed) = run_with_media_hook(
        MediaPrimitive::StageUnlink,
        || Err(io::Error::from_raw_os_error(5)),
        || running.remove(),
    );
    assert!(consumed);
    assert!(
        matches!(run.refusal(), Some(ReviewedRemovalRefusal::ArchiveApproval)),
        "{:?}",
        run.refusal()
    );
    assert_eq!(run.approval_cleanup(), Some(Cleanup::Pending));
    assert!(run.attempts().is_empty());
    assert!(run.mutation().is_none());
    assert_eq!(payloads(running.root.canonical_path()).unwrap().len(), 1);
    running.assert_untouched(&before);
    assert!(matches!(run.finish(), OwnedReviewedArchiveFinish::Held(_)));
}

#[test]
fn a_changed_byte_in_the_read_back_keeps_every_original() {
    let running = Running::new(&[&["first.flac", "second.flac"]]);
    let before = running.before();
    running.restic.change_what_is_read_back().unwrap();
    let run = running.remove();
    assert!(
        matches!(run.refusal(), Some(ReviewedRemovalRefusal::ArchiveApproval)),
        "{:?}",
        run.refusal()
    );
    assert!(matches!(
        run.approval_readback_error(),
        Some(ReadbackError::NativeFailure)
    ));
    assert_eq!(running.restic.ran("dump"), 1);
    assert!(run.attempts().is_empty());
    assert!(run.mutation().is_none());
    running.assert_untouched(&before);
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Restored {
    Applies,
    NewerMark,
    RemainderTaken,
    ManifestTwice,
    WitnessTwice,
    OperationTwice,
}

/// A restored file leaves its mark only when that mark, and the one record of
/// the archive and the restore, are what was read.
#[test]
fn a_restored_file_leaves_its_mark_only_while_nothing_else_has_changed() {
    for case in [
        Restored::Applies,
        Restored::NewerMark,
        Restored::RemainderTaken,
        Restored::ManifestTwice,
        Restored::WitnessTwice,
        Restored::OperationTwice,
    ] {
        restored_mark(case);
    }
}

fn restored_mark(case: Restored) {
    let running = Running::new(&[&["first.flac", "second.flac"]]);
    let group = &running.groups[0];
    let [first, second] = group.proof().files.as_slice() else {
        panic!("two files")
    };
    let plan =
        PlannedMarkMutation::remainder(&group.mark, std::slice::from_ref(&second.name)).unwrap();
    let remainder = plan.replacement().unwrap().clone();
    let mut unrelated = group.mark.clone();
    unrelated.class = RemovalClass::OwnerRawRelease;
    unrelated.offload = None;
    unrelated.proposal.names.truncate(1);
    unrelated.proposal.bytes = first.bytes;
    unrelated.id = MarkId::derive(
        unrelated.class,
        &unrelated.target,
        &unrelated.proposal.names,
    );
    let mut marks = vec![group.mark.clone(), unrelated.clone()];
    if case == Restored::NewerMark {
        marks[0].proposal.reason = "a newer proposal".into();
    }
    if case == Restored::RemainderTaken {
        let mut taken = remainder.clone();
        taken.proposal.reason = "someone else's".into();
        marks.push(taken);
    }
    running.save(&marks);
    let operation = restored("the-restore", first, RestoreDisposition::AlreadyPresent);
    record_restore(&running.ledger, group.proof(), &operation);
    let elsewhere = record_elsewhere(&running, case, &operation);
    let before = running.before();

    let (read, _finish) = running.read();
    let outputs = group
        .mark
        .proposal
        .names
        .iter()
        .map(|name| sidecar(&group.segment, name))
        .collect::<Vec<_>>();
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        outputs,
        crate::marks::register_lock_options(),
    )
    .unwrap();
    let commit = claims.commit(&group.segment).unwrap();
    let confirmed = group.observed().remove(0);
    let retire = || {
        conditional_retire_restored(RestoredMarkMutation {
            read: read.as_read(),
            operation: &operation,
            confirmed: &confirmed,
            plan: &plan,
            claims: &claims,
            commit: &commit,
        })
    };
    let result = retire();
    match case {
        Restored::Applies => {
            let Ok(BoundMutationOutcome::Published(done)) = result else {
                panic!("{case:?}: {result:?}")
            };
            assert_eq!(done.status, MutationStatus::Applied);
            let expected = BTreeMap::from([
                (remainder.id.clone(), remainder),
                (unrelated.id.clone(), unrelated),
            ]);
            assert_eq!(running.register().marks, expected);
            let published = fs::read(running.register_path()).unwrap();
            let Ok(BoundMutationOutcome::Unchanged(again)) = retire() else {
                panic!("a second try wrote again")
            };
            assert_eq!(again.status, MutationStatus::AlreadyApplied);
            assert_eq!(fs::read(running.register_path()).unwrap(), published);
            assert_eq!(running.before().originals, before.originals);
            return;
        }
        Restored::NewerMark | Restored::RemainderTaken => {
            let Ok(BoundMutationOutcome::Unchanged(kept)) = &result else {
                panic!("{case:?}: {result:?}")
            };
            let expected = if case == Restored::NewerMark {
                MutationStatus::Stale
            } else {
                MutationStatus::Collision
            };
            assert_eq!(kept.status, expected);
        }
        Restored::ManifestTwice | Restored::WitnessTwice | Restored::OperationTwice => assert!(
            matches!(result, Err(RestoredMarkRefusal::Changed)),
            "{case:?}: {result:?}"
        ),
    }
    running.assert_untouched(&before);
    if let Some((path, bytes)) = elsewhere {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
}

/// Another day whose record shares one id with this one, for the cases that
/// need it. Everything else about it is its own.
fn record_elsewhere(
    running: &Running,
    case: Restored,
    operation: &RestoreOperation,
) -> Option<(PathBuf, Vec<u8>)> {
    if !matches!(
        case,
        Restored::ManifestTwice | Restored::WitnessTwice | Restored::OperationTwice
    ) {
        return None;
    }
    let mut other = running.groups[0].proof().clone();
    other.target.day = "20261008".into();
    other.files.truncate(1);
    if case != Restored::ManifestTwice {
        other.manifest_id = "another-manifest".into();
    }
    if case != Restored::WitnessTwice {
        other.files[0].witness_id = "another-witness".into();
    }
    other.validate().unwrap();
    let ledger = running.ledger.with_file_name("20261008.jsonl");
    record_archive(&ledger, &other);
    if case == Restored::OperationTwice {
        record_restore(
            &ledger,
            &other,
            &restored(
                &operation.operation_id,
                &other.files[0],
                RestoreDisposition::AlreadyPresent,
            ),
        );
    }
    let bytes = fs::read(&ledger).unwrap();
    Some((ledger, bytes))
}
