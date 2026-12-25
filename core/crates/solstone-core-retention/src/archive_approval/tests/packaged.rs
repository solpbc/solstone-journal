// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Explicit copied-package controls. The owning operator fixture supplies actual
//! process/transport/HTTP observations; these assertions alone do not certify
//! production cooperation, settlement or release authority.

#![cfg(all(test, feature = "full-tests"))]
#![cfg(unix)]

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use jiff::Timestamp;
use serde::Deserialize;
use solstone_core_backup::archive_admission::{
    AdmissionError, ArchiveBudget, ArchiveCancellation, Clock,
};

use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    case: String,
    journal: PathBuf,
    repository_id: String,
    expected_restic_path: PathBuf,
    marks: Vec<Mark>,
    control: Option<PathBuf>,
}

pub(super) fn stages(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(".tmp-offload-")
        {
            found.push(entry.path());
        }
    }
    found.sort();
    Ok(found)
}

pub(super) fn payloads(root: &Path) -> io::Result<Vec<(PathBuf, MediaIdentity, u64)>> {
    let mut found = Vec::new();
    for stage in stages(root)? {
        for entry in fs::read_dir(stage)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            found.push((
                entry.path(),
                MediaIdentity::Unix {
                    device: metadata.dev(),
                    inode: metadata.ino(),
                },
                metadata.len(),
            ));
        }
    }
    found.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(found)
}

pub(super) fn check_prepared(prepared: &PreparedRead) {
    assert_eq!(prepared.target_identity, prepared.media.identity());
    assert_eq!(prepared.file.bytes, prepared.media.digest().size);
    assert_eq!(prepared.file.sha256, prepared.media.digest().sha256);
}

// Additive parent controls: these consume only real actor return values. The
// original leaf evidence remains frozen; its setup above follows the original
// operation ABI. Production qualification is held.
struct ParentFixture {
    mark: Mark,
    directory: Arc<MediaDirectory>,
    raw: Vec<PathBuf>,
    sidecars: Vec<(PathBuf, Vec<u8>, Vec<u8>)>,
    ledger: PathBuf,
    register_bytes: Vec<u8>,
}

fn parent_fixture(input: &Input, root: &Arc<JournalRoot>) -> TestResult<ParentFixture> {
    assert_eq!(input.marks.len(), 2);
    parent_fixture_for(input, root, &input.marks)
}

fn parent_fixture_for(
    input: &Input,
    root: &Arc<JournalRoot>,
    marks: &[Mark],
) -> TestResult<ParentFixture> {
    use crate::archive_catalog::codec::Event;
    use crate::content::{ClosedHandlerSet, JournalMedia};
    use crate::layout::{day_health_rel, segment_rel};

    let mut configuration: serde_json::Value =
        serde_json::from_slice(&fs::read(input.journal.join("config/journal.json"))?)?;
    configuration
        .as_object_mut()
        .ok_or_else(|| invalid("fixture configuration must be an object"))?
        .insert(
            "retention".into(),
            serde_json::json!({"raw_media":"days","raw_media_days":30}),
        );
    fs::write(
        input.journal.join("config/journal.json"),
        serde_json::to_vec(&configuration)?,
    )?;
    let first = marks
        .first()
        .and_then(|mark| mark.offload.as_ref())
        .ok_or_else(|| invalid("actual first offer missing"))?;
    let mut proof = first.proof.clone();
    proof.files.clear();
    for mark in marks {
        let offered = mark
            .offload
            .as_ref()
            .ok_or_else(|| invalid("actual offered file missing"))?;
        assert_eq!(offered.proof.files.len(), 1);
        proof.files.extend(offered.proof.files.iter().cloned());
    }
    proof.files.sort_by(|a, b| a.name.cmp(&b.name));
    let relative = segment_rel(&proof.target.day, &proof.target.stream, &proof.target.dir);
    let segment = input.journal.join(&relative);
    fs::create_dir_all(&segment)?;
    fs::create_dir_all(input.journal.join(day_health_rel(&proof.target.day)))?;
    fs::create_dir_all(input.journal.join("health/offload"))?;
    let mut raw = Vec::new();
    let mut sidecars = Vec::new();
    for file in &proof.files {
        let destination = segment.join(&file.name);
        fs::write(&destination, fs::read(&file.archive_path)?)?;
        let stem = Path::new(&file.name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| invalid("actual media stem missing"))?;
        let sidecar = segment.join(format!("{stem}.jsonl"));
        let record = serde_json::json!({"_solstone_processing": {
            "schema":"solstone.processing.v1", "state":"analyzed",
            "reason_code":"ok", "handler":"transcribe", "input_size":file.bytes,
            "attempted_at":"2026-10-09T12:00:00Z"
        }});
        let mut header = serde_json::to_vec(&record)?;
        header.push(b'\n');
        let mut complete = header.clone();
        complete.extend_from_slice(b"{\"start\":0,\"text\":\"synthetic transcript\"}\n");
        fs::write(&sidecar, &complete)?;
        raw.push(destination);
        sidecars.push((sidecar, complete, header));
    }
    let directory = MediaDirectory::open(root.clone(), Path::new(&relative))?;
    let scan =
        crate::scan::scan_segment_bound(&directory, &ClosedHandlerSet, &JournalMedia, 65_536)?;
    assert_eq!(scan.files().len(), proof.files.len());
    for file in &mut proof.files {
        let current = scan
            .files()
            .iter()
            .find(|current| current.name.as_str() == file.name)
            .ok_or_else(|| invalid("actual scanned media missing"))?;
        let observed = directory
            .observe_file(std::ffi::OsStr::new(&file.name))?
            .ok_or_else(|| invalid("actual raw observation missing"))?;
        assert_eq!(observed.digest.size, file.bytes);
        assert_eq!(observed.digest.sha256, file.sha256);
        file.processing = AcceptedProcessingObservation::capture(
            &ClosedHandlerSet,
            &proof.target,
            &current.name,
            current.size,
            &current.sidecar,
        )?;
        assert!(file.processing.record.is_some());
        assert!(file.processing.has_analysis_row);
    }
    let offer = OffloadOffer::with_nonce(proof, first.nonce.clone())?;
    let names = offer
        .proof
        .files
        .iter()
        .map(|file| file.name.clone())
        .collect::<Vec<_>>();
    let mark = Mark {
        id: MarkId::derive(RemovalClass::OffloadRawRelease, &offer.proof.target, &names),
        class: RemovalClass::OffloadRawRelease,
        target: offer.proof.target.clone(),
        marked_at: "2026-10-09T12:00:00Z".into(),
        proposal: Proposal {
            bytes: offer.proof.bytes()?,
            reason: "synthetic parent control".into(),
            names,
        },
        state: MarkState::Marked,
        offload: Some(offer),
    };
    let offered = mark
        .offload
        .as_ref()
        .ok_or_else(|| invalid("typed offer missing"))?;
    let event = Event::ArchiveV2 {
        schema_version: 2,
        time: 1,
        day: mark.target.day.clone(),
        stream: mark.target.stream.clone(),
        segment: solstone_core_format::segment::segment_key(&mark.target.dir)
            .ok_or_else(|| invalid("actual segment key missing"))?,
        segment_dir: mark.target.dir.clone(),
        layout: offered.proof.layout,
        journal_id: offered.proof.journal_id.clone(),
        manifest_id: offered.proof.manifest_id.clone(),
        repository_id: offered.proof.repository_id.clone(),
        snapshot_id: offered.proof.snapshot_id.clone(),
        files: offered.proof.files.clone(),
    };
    let ledger = input
        .journal
        .join("health/offload")
        .join(format!("{}.jsonl", mark.target.day));
    solstone_core_journal_io::append_jsonl(&ledger, &event)?;
    let catalog =
        crate::archive_catalog::read_complete_catalog(root).map_err(|error| invalid(&error))?;
    for file in &offered.proof.files {
        assert!(catalog.active_witness(&offered.proof, file).is_some());
    }
    let register_bytes = parent_save_register(input, &mark)?;
    Ok(ParentFixture {
        mark,
        directory,
        raw,
        sidecars,
        ledger,
        register_bytes,
    })
}

fn parent_save_register(input: &Input, mark: &Mark) -> TestResult<Vec<u8>> {
    let mut register = Register {
        version: if mark.offload.is_some() { 2 } else { 1 },
        marks: BTreeMap::new(),
    };
    register.marks.insert(mark.id.clone(), mark.clone());
    validate(&register)?;
    let bytes = serde_json::to_vec(&register)?;
    fs::write(input.journal.join("health/retention-marks.json"), &bytes)?;
    Ok(bytes)
}

fn parent_checked(
    root: &Arc<JournalRoot>,
    mark: &Mark,
) -> TestResult<crate::review_context::CheckedReviewContext> {
    let context = crate::review_context::read_review_context(root, std::slice::from_ref(&mark.id))
        .map_err(|reason| invalid(&format!("actual rendered context: {reason:?}")))?;
    crate::review_context::check_review_context(root.clone(), &context)
        .map_err(|reason| invalid(&format!("actual checked context: {reason:?}")).into())
}

fn parent_observer_cut(input: &Input, message: &[u8]) -> TestResult {
    let path = input
        .control
        .as_ref()
        .ok_or_else(|| invalid("owning observer missing"))?;
    let mut control = UnixStream::connect(path)?;
    control.set_read_timeout(Some(Duration::from_secs(30)))?;
    control.write_all(message)?;
    let mut acknowledged = [0_u8];
    control.read_exact(&mut acknowledged)?;
    assert_eq!(acknowledged, [b'a']);
    Ok(())
}

fn parent_raw_observations(
    fixture: &ParentFixture,
) -> TestResult<Vec<solstone_core_journal_io::media::MediaObservation>> {
    fixture
        .mark
        .proposal
        .names
        .iter()
        .map(|name| {
            fixture
                .directory
                .observe_file(std::ffi::OsStr::new(name))?
                .ok_or_else(|| invalid("actual original disappeared").into())
        })
        .collect()
}

// Additive total-owned finish controls. Synthetic ledger data is grounded in the
// existing real snapshot; all admission, read, removal and finish owners are real.
fn parent_check_bookkeeping(
    input: &Input,
    fixture: &ParentFixture,
    expected_names: &[String],
) -> TestResult {
    let segment = fixture.directory.diagnostic_path();
    let events = segment.join("events.jsonl");
    if expected_names.is_empty() {
        assert!(!events.exists());
    } else {
        let rows = fs::read_to_string(events)?
            .lines()
            .map(serde_json::from_str::<serde_json::Value>)
            .collect::<Result<Vec<_>, _>>()?;
        let names = rows
            .iter()
            .map(|row| {
                assert_eq!(row.get("tract").and_then(|v| v.as_str()), Some("retention"));
                assert_eq!(
                    row.get("event").and_then(|v| v.as_str()),
                    Some("original_deleted")
                );
                assert_eq!(
                    row.get("class").and_then(|v| v.as_str()),
                    Some("offload_raw_release")
                );
                row.get("name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| invalid("actual event name missing"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(
            names,
            expected_names
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        );
    }
    let marker = solstone_core_journal_io::health_marker_path(
        &input.journal,
        &fixture.mark.target.day,
        solstone_core_journal_io::HealthMarkerKind::Stream,
    );
    if expected_names.is_empty() {
        assert!(!marker.exists());
    } else {
        let marker: solstone_core_journal_io::health_marker::HealthMarker =
            serde_json::from_slice(&fs::read(marker)?)?;
        assert_eq!(marker.version, 1);
        assert_eq!(marker.generation, u64::try_from(expected_names.len())?);
    }
    Ok(())
}

#[cfg(all(test, unix, feature = "full-tests"))]
mod owned_finish_qualification {
    use super::*;
    use crate::mark_mutation::{BoundMutationOutcome, BoundMutationRefusal, MutationStatus};
    use crate::remove_marked::{
        ArchiveReadState, OwnedReviewedArchiveFinish, ReviewedArchiveFinishRefusal,
        ReviewedFileRemoval, ReviewedRemovalRefusal, remove_reviewed_with_owned_archive,
    };
    use serde_json::{Value, json};
    use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
    use solstone_core_backup::archive_readback::ReadbackError;
    use solstone_core_backup_runtime::{
        DirectReadFinishState, admit_prepared_archive_owned_read_installed,
    };
    use solstone_core_journal_io::activity::{ActivityAdmissionError, TeardownLease};
    use solstone_core_journal_io::activity_obligations::{
        NativeObligation, observe_obligations, observe_with_carrier,
    };
    use solstone_core_journal_io::media::{
        ActivityCarrierRetirementEffect, Confirmation, Durability, OriginalName, RemovalEffect,
        RemovalReceipt,
    };

    struct NativeClock;
    impl Clock for NativeClock {
        fn now_unix(&self) -> i64 {
            Timestamp::now().as_second()
        }
        fn iso_week(&self) -> u8 {
            jiff::tz::Offset::UTC
                .to_datetime(Timestamp::now())
                .date()
                .iso_week_date()
                .week()
                .unsigned_abs()
        }
    }

    fn field(value: &Value, key: &str) -> TestResult<Value> {
        value
            .get(key)
            .cloned()
            .ok_or_else(|| invalid("actual evidence field missing").into())
    }

    fn file_facts(file: &ExactArchiveFile, identity: &MediaIdentity) -> Value {
        json!({"repository":file.repository_id,"snapshot":file.snapshot_id,
            "path":file.archive_path,"name":file.name,"bytes":file.bytes,
            "sha256":file.sha256,"identity":identity})
    }

    fn read_facts<'a>(reads: impl Iterator<Item = ArchiveReadState<'a>>) -> TestResult<Vec<Value>> {
        reads.map(|read| match read {
            ArchiveReadState::Prepared { file, target_identity, digest, cleanup } => {
                assert_eq!(cleanup, Some(Cleanup::Complete));
                assert_eq!(file.bytes, digest.size);
                assert_eq!(file.sha256, digest.sha256);
                Ok(json!({"kind":"prepared","file":file_facts(file,target_identity),
                    "owner_address":format!("{digest:p}"),"digest":digest,"cleanup":cleanup}))
            }
            ArchiveReadState::Readback { file, target_identity, failure, .. } => {
                assert_eq!(failure.reason(), ReadbackError::NativeFailure);
                Ok(json!({"kind":"readback_failure","file":file_facts(file,target_identity),
                    "owner_address":format!("{failure:p}"),"reason":format!("{:?}",failure.reason()),
                    "carrier_address":format!("{:p}",Arc::as_ptr(failure.carrier()))}))
            }
            _ => Err(invalid("actual allocated Prepared/readback owner missing").into()),
        }).collect()
    }

    fn native_facts(receipt: &RemovalReceipt) -> Value {
        json!({"effect":format!("{:?}",receipt.effect),
            "original_name":format!("{:?}",receipt.original_name),
            "claim_confirmation":format!("{:?}",receipt.claim_confirmation),
            "file_durability":format!("{:?}",receipt.file_durability),
            "source_durability":format!("{:?}",receipt.source_durability),
            "claim_durability":format!("{:?}",receipt.claim_durability),
            "stage_parent_durability":format!("{:?}",receipt.stage_parent_durability),
            "cleanup":receipt.cleanup,"claimed_identity":receipt.claimed_identity,
            "restoration_attempted":receipt.restoration_attempted,
            "failures":receipt.failures.iter().map(|f|format!("{:?}:{}",f.phase,f.error)).collect::<Vec<_>>()})
    }

    fn qualified_native(receipt: &RemovalReceipt) {
        assert_eq!(receipt.effect, RemovalEffect::Deleted);
        assert_eq!(receipt.original_name, OriginalName::Absent);
        assert_eq!(receipt.claim_confirmation, Confirmation::Confirmed);
        assert_eq!(receipt.cleanup, Cleanup::Complete);
        assert!(receipt.claimed_identity.is_some());
        assert!(!receipt.restoration_attempted);
        assert!(receipt.failures.is_empty());
        assert_eq!(receipt.file_durability, Durability::Unproven);
        for fact in [
            receipt.source_durability,
            receipt.claim_durability,
            receipt.stage_parent_durability,
        ] {
            assert_eq!(fact, Durability::Synced);
        }
    }

    fn bookkeeping_facts(
        append: Option<&solstone_core_journal_io::append::BoundAppendReceipt>,
        marker: Option<
            &Result<
                solstone_core_journal_io::health_marker::BoundStreamMarkerPublication,
                solstone_core_journal_io::health_marker::BoundStreamMarkerError,
            >,
        >,
        binding: Option<&io::Error>,
    ) -> TestResult<Value> {
        let append = append.ok_or_else(|| invalid("actual event receipt missing"))?;
        let marker = marker
            .ok_or_else(|| invalid("actual marker receipt missing"))?
            .as_ref()
            .map_err(|e| invalid(&format!("actual marker error: {e:?}")))?;
        assert_eq!(
            append.confirmation(),
            solstone_core_journal_io::append::BoundAppendConfirmation::Confirmed
        );
        assert_eq!(
            append.file_durability(),
            solstone_core_journal_io::append::BoundAppendDurability::Synced
        );
        assert_eq!(
            append.parent_durability(),
            solstone_core_journal_io::append::BoundAppendDurability::Synced
        );
        assert!(append.failures().is_empty());
        assert!(matches!(
            marker.publication(),
            solstone_core_journal_io::BoundAtomicOutcome::Published { .. }
        ));
        assert!(marker.binding_error().is_none());
        assert!(marker.lock_error().is_none());
        assert!(binding.is_none());
        Ok(
            json!({"append":format!("{append:?}"),"marker":format!("{marker:?}"),"binding_error":false}),
        )
    }

    fn attempt_facts(attempts: &[ReviewedFileRemoval]) -> TestResult<Vec<Value>> {
        attempts.iter().map(|a| {
            qualified_native(a.native().receipt());
            Ok(json!({"relative":a.relative(),"class":a.class(),"native":native_facts(a.native().receipt()),
                "bookkeeping":bookkeeping_facts(a.append(),a.marker(),a.binding_error())?}))
        }).collect()
    }

    fn mutation_facts(
        mutation: Option<&Result<BoundMutationOutcome, BoundMutationRefusal>>,
    ) -> TestResult<Value> {
        match mutation {
            None => Ok(Value::Null),
            Some(Ok(BoundMutationOutcome::Published(result))) => {
                assert_eq!(result.status, MutationStatus::Applied);
                Ok(
                    json!({"kind":"published","status":format!("{:?}",result.status),"register":result.register}),
                )
            }
            Some(Ok(BoundMutationOutcome::Unchanged(result))) => {
                assert_eq!(result.status, MutationStatus::AlreadyApplied);
                Ok(
                    json!({"kind":"unchanged","status":format!("{:?}",result.status),"register":result.register}),
                )
            }
            _ => Err(invalid("actual confirmed CAS result missing").into()),
        }
    }

    fn replace_second_digest(
        input: &Input,
        fixture: &mut ParentFixture,
        root: &Arc<JournalRoot>,
    ) -> TestResult {
        use crate::archive_catalog::codec::Event;
        let offer = fixture
            .mark
            .offload
            .as_ref()
            .ok_or_else(|| invalid("real offer missing"))?;
        let mut proof = offer.proof.clone();
        assert_eq!(proof.files.len(), 2);
        let second = proof
            .files
            .get_mut(1)
            .ok_or_else(|| invalid("second file missing"))?;
        second.sha256 = if second.sha256 == "0".repeat(64) {
            "1".repeat(64)
        } else {
            "0".repeat(64)
        };
        let rebuilt = OffloadOffer::with_nonce(proof, offer.nonce.clone())?;
        assert_ne!(rebuilt.revision, offer.revision);
        fixture.mark.offload = Some(rebuilt);
        fixture.register_bytes = parent_save_register(input, &fixture.mark)?;
        let proof = &fixture
            .mark
            .offload
            .as_ref()
            .ok_or_else(|| invalid("rebuilt offer missing"))?
            .proof;
        let event = Event::ArchiveV2 {
            schema_version: 2,
            time: 1,
            day: proof.target.day.clone(),
            stream: proof.target.stream.clone(),
            segment: solstone_core_format::segment::segment_key(&proof.target.dir)
                .ok_or_else(|| invalid("actual segment key missing"))?,
            segment_dir: proof.target.dir.clone(),
            layout: proof.layout,
            journal_id: proof.journal_id.clone(),
            manifest_id: proof.manifest_id.clone(),
            repository_id: proof.repository_id.clone(),
            snapshot_id: proof.snapshot_id.clone(),
            files: proof.files.clone(),
        };
        assert_eq!(fs::read_to_string(&fixture.ledger)?.lines().count(), 1);
        let mut bytes = serde_json::to_vec(&event)?;
        bytes.push(b'\n');
        fs::write(&fixture.ledger, bytes)?;
        let catalog =
            crate::archive_catalog::read_complete_catalog(root).map_err(|e| invalid(&e))?;
        for file in &proof.files {
            assert!(catalog.active_witness(proof, file).is_some());
        }
        Ok(())
    }

    fn unchanged(
        input: &Input,
        fixture: &ParentFixture,
        original: &[solstone_core_journal_io::media::MediaObservation],
    ) -> TestResult {
        assert_eq!(parent_raw_observations(fixture)?, original);
        assert_eq!(
            fs::read(input.journal.join("health/retention-marks.json"))?,
            fixture.register_bytes
        );
        for (path, complete, _) in &fixture.sidecars {
            assert_eq!(fs::read(path)?, *complete);
        }
        parent_check_bookkeeping(input, fixture, &[])
    }

    fn emit(case: &str, phase: &str, value: Value) -> TestResult {
        println!(
            "OWNED_FINISH_EVIDENCE {}",
            json!({"case":case,"phase":phase,"facts":value})
        );
        std::io::stdout().flush()?;
        Ok(())
    }

    #[test]
    #[ignore = "requires the exact total-owned Proof composition and owning historical-package-adapted synthetic fixture"]
    fn packaged_owned_finish_entry() -> TestResult {
        let input: Input = serde_json::from_slice(&fs::read(
            std::env::var_os("ARCHIVE_APPROVAL_PROBE_JSON")
                .ok_or_else(|| invalid("explicit owned finish input required"))?,
        )?)?;
        assert!(matches!(
            input.case.as_str(),
            "owned_finish_complete"
                | "owned_finish_unproven"
                | "owned_finish_late_obligation"
                | "owned_finish_second_failure"
        ));
        let root = Arc::new(JournalRoot::open(&input.journal)?);
        let mut fixture = parent_fixture(&input, &root)?;
        let original = parent_raw_observations(&fixture)?;
        if input.case == "owned_finish_second_failure" {
            replace_second_digest(&input, &mut fixture, &root)?;
        }
        let checked = parent_checked(&root, &fixture.mark)?;
        if input.case == "owned_finish_unproven" {
            fs::copy(
                fixture
                    .raw
                    .first()
                    .ok_or_else(|| invalid("real first raw missing"))?,
                fixture.directory.diagnostic_path().join("extra.flac"),
            )?;
        }
        let clock: Arc<dyn Clock + Send + Sync> = Arc::new(NativeClock);
        let budget = ArchiveBudget::new_cancellable(clock.as_ref(), ArchiveCancellation::new())?;
        let operation = OwnedPreparedArchiveOperation::prepare(root.clone(), budget, clock.clone())
            .map_err(|e| invalid(&format!("actual original preparation: {:?}", e.reason())))?;
        assert!(Arc::ptr_eq(operation.owned_clock(), &clock));
        let carrier_address = format!("{:p}", Arc::as_ptr(operation.carrier()));
        let activity_address = format!("{:p}", Arc::as_ptr(operation.activity()));
        let carrier_path = operation.carrier().diagnostic_path();
        let carrier_identity = {
            let m = fs::metadata(&carrier_path)?;
            (m.dev(), m.ino())
        };
        let installed = admit_prepared_archive_owned_read_installed(
            operation,
            input.repository_id.clone(),
            &input.expected_restic_path,
            env!("CARGO_PKG_VERSION"),
            &solstone_core_backup_runtime::UreqHttpTransport,
        )
        .map_err(|e| invalid(&format!("actual installed admission: {:?}", e.error())))?;
        let (read, outside) = installed.into_parts();
        assert!(Arc::ptr_eq(read.journal_root(), &root));
        assert!(Arc::ptr_eq(read.carrier(), outside.carrier()));
        assert!(Arc::ptr_eq(read.owned_clock(), &clock));
        assert!(Arc::ptr_eq(outside.owned_clock(), &clock));
        assert_eq!(
            format!("{:p}", Arc::as_ptr(read.carrier())),
            carrier_address
        );
        assert_eq!(
            format!("{:p}", Arc::as_ptr(read.activity())),
            activity_address
        );
        emit(
            &input.case,
            "admitted",
            json!({"carrier":carrier_path,"carrier_identity":carrier_identity,
            "carrier_address":carrier_address,"activity_address":activity_address,
            "clock_address":format!("{:p}",Arc::as_ptr(&clock)),"marks":[fixture.mark.clone()],
            "package_admission_version":env!("CARGO_PKG_VERSION")}),
        )?;
        parent_observer_cut(&input, b"admitted")?;
        let today = jiff::civil::Date::new(2026, 10, 11)
            .ok()
            .ok_or_else(|| invalid("date missing"))?;
        let now = jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 10, 11).at(12, 0, 0, 0))
            .ok()
            .ok_or_else(|| invalid("time missing"))?;
        let run = remove_reviewed_with_owned_archive(checked, read, today, now);
        assert!(Arc::ptr_eq(run.archive_journal_root(), &root));
        assert_eq!(
            format!("{:p}", Arc::as_ptr(run.archive_activity())),
            activity_address
        );
        assert_eq!(
            run.archive_expected_marks(),
            Some(std::slice::from_ref(&fixture.mark))
        );
        assert_eq!(run.selected_marks(), std::slice::from_ref(&fixture.mark));
        assert!(run.stage_failures().is_empty());
        let reads = read_facts(run.archive_reads())?;
        assert_eq!(reads.len(), 2);
        let first = reads
            .first()
            .ok_or_else(|| invalid("first real read missing"))?;
        let second_read = reads
            .get(1)
            .ok_or_else(|| invalid("second real read missing"))?;
        assert_eq!(field(first, "kind")?, "prepared");
        let attempts = attempt_facts(run.attempts())?;
        let mutation = mutation_facts(run.mutation())?;
        let outcome = serde_json::to_value(run.outcome())?;
        let failed = input.case == "owned_finish_second_failure";
        let unproven = input.case == "owned_finish_unproven";
        if failed {
            assert!(matches!(
                run.refusal(),
                Some(ReviewedRemovalRefusal::ArchiveApproval)
            ));
            assert_eq!(
                run.approval_readback_error(),
                Some(&ReadbackError::NativeFailure)
            );
            assert_eq!(field(second_read, "kind")?, "readback_failure");
            assert_eq!(field(second_read, "carrier_address")?, carrier_address);
            assert!(attempts.is_empty());
            assert!(run.mutation().is_none());
            let second = field(&field(second_read, "file")?, "identity")?;
            assert!(payloads(&input.journal)?.iter().any(|(_, id, bytes)| {
                serde_json::to_value(id).ok().as_ref() == Some(&second) && *bytes == 2097162
            }));
            unchanged(&input, &fixture, &original)?;
        } else {
            assert!(run.refusal().is_none(), "{:?}", run.refusal());
            assert_eq!(field(second_read, "kind")?, "prepared");
            if unproven {
                assert!(attempts.is_empty());
                assert_eq!(field(&mutation, "kind")?, "unchanged");
                assert_eq!(run.outcome().targets.len(), 1);
                assert_eq!(
                    run.outcome()
                        .targets
                        .first()
                        .ok_or_else(|| invalid("actual selected outcome missing"))?
                        .not_removed
                        .len(),
                    2
                );
                unchanged(&input, &fixture, &original)?;
            } else {
                assert_eq!(attempts.len(), 2);
                let expected = fixture
                    .mark
                    .proposal
                    .names
                    .iter()
                    .map(|name| {
                        crate::layout::content_rel(
                            &fixture.mark.target.day,
                            &fixture.mark.target.stream,
                            &fixture.mark.target.dir,
                            name,
                        )
                    })
                    .collect::<Vec<_>>();
                assert_eq!(
                    run.attempts()
                        .iter()
                        .map(|a| a.relative())
                        .collect::<Vec<_>>(),
                    expected.iter().map(String::as_str).collect::<Vec<_>>()
                );
                assert_eq!(field(&mutation, "kind")?, "published");
                assert!(fixture.raw.iter().all(|p| !p.exists()));
                assert!(
                    crate::review_context::load_at_root(&root)
                        .map_err(|e| invalid(&format!("register: {e:?}")))?
                        .marks
                        .is_empty()
                );
                parent_check_bookkeeping(&input, &fixture, &fixture.mark.proposal.names)?;
            }
        }
        let before = json!({"outcome":outcome,"attempts":attempts,"mutation":mutation,"reads":reads,
            "refusal":format!("{:?}",run.refusal()),"carrier":carrier_path,
            "marks":run.selected_marks(),"stages":stages(&input.journal)?});
        emit(&input.case, "returned", before.clone())?;
        parent_observer_cut(&input, b"returned")?;
        let late = input.case == "owned_finish_late_obligation";
        let mut late_identity = None;
        if late {
            let path = input.journal.join(".tmp-offload-finish-late-obligation");
            fs::create_dir(&path)?;
            let m = fs::metadata(&path)?;
            late_identity = Some(MediaIdentity::Unix {
                device: m.dev(),
                inode: m.ino(),
            });
            let census = observe_with_carrier(&root, outside.carrier().observation())?;
            assert!(census.unresolved_entries().any(|e|matches!(e,NativeObligation::Stage {relative,entry}
                if relative==Path::new(".tmp-offload-finish-late-obligation")&&Some(entry.identity)==late_identity)));
        }
        let before_stages = stages(&input.journal)?;
        let before_payloads = payloads(&input.journal)?;
        match run.finish() {
            OwnedReviewedArchiveFinish::Settled(settled) => {
                assert!(input.case == "owned_finish_complete" || unproven);
                if unproven {
                    unchanged(&input, &fixture, &original)?;
                }
                let (settled_read, report) = settled.into_parts();
                assert!(Arc::ptr_eq(settled_read.carrier(), outside.carrier()));
                assert!(Arc::ptr_eq(settled_read.owned_clock(), &clock));
                assert_eq!(
                    serde_json::to_value(report.completed().outcome())?,
                    field(&before, "outcome")?
                );
                assert_eq!(
                    serde_json::to_value(report.completed().selected_marks())?,
                    field(&before, "marks")?
                );
                assert_eq!(
                    mutation_facts(report.completed().mutation())?,
                    field(&before, "mutation")?
                );
                let report_attempts=report.completed().attempts().iter().map(|a| {
                    qualified_native(a.native());
                    Ok(json!({"relative":a.relative(),"class":a.class(),"native":native_facts(a.native()),
                        "bookkeeping":bookkeeping_facts(a.append(),a.marker(),a.binding_error())?}))
                }).collect::<TestResult<Vec<_>>>()?;
                assert_eq!(json!(report_attempts), field(&before, "attempts")?);
                assert_eq!(report.archive_reads().len(), 2);
                for (record, saved) in report.archive_reads().iter().zip(&reads) {
                    assert_eq!(
                        file_facts(record.file(), record.target_identity()),
                        field(saved, "file")?
                    );
                    assert_eq!(json!(record.digest()), field(saved, "digest")?);
                    assert_eq!(json!(record.cleanup()), field(saved, "cleanup")?);
                }
                let completed = outside.finish_owned(settled_read);
                assert_eq!(completed.state(), DirectReadFinishState::Completed);
                assert!(completed.reason().is_none());
                assert!(Arc::ptr_eq(completed.journal_root(), &root));
                assert!(Arc::ptr_eq(completed.owned_clock(), &clock));
                let retirement = &completed
                    .retirement()
                    .ok_or_else(|| invalid("actual retirement missing"))?
                    .receipt;
                assert_eq!(
                    retirement.effect(),
                    ActivityCarrierRetirementEffect::Removed
                );
                assert_eq!(retirement.root_durability(), Durability::Synced);
                assert_eq!(retirement.confirmation(), Confirmation::Confirmed);
                assert!(retirement.failures().is_empty());
                assert!(stages(&input.journal)?.is_empty());
                emit(
                    &input.case,
                    "finished",
                    json!({"finish":"Completed","retirement":format!("{retirement:?}"),
                    "before":before,"report_attempts":report_attempts,"stages":stages(&input.journal)?}),
                )?;
                parent_observer_cut(&input, b"finished")?;
                drop(completed);
                assert!(observe_obligations(&root)?.entries().is_empty());
                drop(ActivityLease::try_acquire(root.clone())?);
                drop(TeardownLease::try_acquire(root.clone())?);
                emit(
                    &input.case,
                    "released",
                    json!({"empty_census":true,"next_activity":true,"next_teardown":true}),
                )?;
            }
            OwnedReviewedArchiveFinish::Held(held) => {
                assert!(late || failed);
                if late {
                    let Some(ReviewedArchiveFinishRefusal::Obligations(entries)) =
                        held.finish_refusal()
                    else {
                        return Err(invalid("actual late census hold missing").into());
                    };
                    assert!(entries.iter().any(|e|matches!(e,NativeObligation::Stage {relative,entry}
                        if relative==Path::new(".tmp-offload-finish-late-obligation")&&Some(entry.identity)==late_identity)));
                } else {
                    assert!(matches!(
                        held.finish_refusal(),
                        Some(ReviewedArchiveFinishRefusal::IncompleteSelection)
                    ));
                }
                assert!(Arc::ptr_eq(held.archive_journal_root(), &root));
                assert_eq!(held.selected_marks(), std::slice::from_ref(&fixture.mark));
                assert_eq!(
                    held.archive_expected_marks(),
                    Some(std::slice::from_ref(&fixture.mark))
                );
                assert_eq!(read_facts(held.archive_reads())?, reads);
                assert_eq!(
                    serde_json::to_value(held.outcome())?,
                    field(&before, "outcome")?
                );
                assert_eq!(attempt_facts(held.attempts())?, attempts);
                assert_eq!(mutation_facts(held.mutation())?, mutation);
                assert_eq!(format!("{:?}", held.refusal()), field(&before, "refusal")?);
                assert!(held.stage_failures().is_empty());
                if failed {
                    assert_eq!(
                        held.approval_readback_error(),
                        Some(ReadbackError::NativeFailure)
                    );
                }
                assert_eq!(stages(&input.journal)?, before_stages);
                assert_eq!(payloads(&input.journal)?, before_payloads);
                assert_eq!(
                    format!("{:p}", Arc::as_ptr(outside.carrier())),
                    carrier_address
                );
                assert!(Arc::ptr_eq(outside.owned_clock(), &clock));
                let m = fs::metadata(&carrier_path)?;
                assert_eq!((m.dev(), m.ino()), carrier_identity);
                assert!(matches!(
                    TeardownLease::try_acquire(root.clone()),
                    Err(ActivityAdmissionError::Busy)
                ));
                if failed {
                    unchanged(&input, &fixture, &original)?;
                } else {
                    assert!(fixture.raw.iter().all(|p| !p.exists()));
                    parent_check_bookkeeping(&input, &fixture, &fixture.mark.proposal.names)?;
                }
                emit(
                    &input.case,
                    "finished",
                    json!({"finish":"Held","finish_refusal":if late {"Obligations"} else {"IncompleteSelection"},
                    "before":before,"reads":reads,"late_identity":late_identity,"stages":before_stages,
                    "payloads":before_payloads,"outside_original_retained":true,"teardown_busy":true}),
                )?;
                parent_observer_cut(&input, b"finished")?;
                // Whole real held and outside owners remain live until this final observation.
                assert_eq!(read_facts(held.archive_reads())?, reads);
                outside.carrier().revalidate()?;
            }
        }
        Ok(())
    }
}
// This appendix qualifies owning offer read/publication/settlement only. Its
// seeded archive history is synthetic data; it does not qualify the caller's
// durable witness writer or a forced archive creator.
#[cfg(all(test, feature = "full-tests"))]
mod owned_offer_qualification {
    use super::*;
    use crate::archive_offer::{
        OffloadOfferSelection, capture_offload_offers, publish_owned_offload_offers,
        verify_owned_offload_offers,
    };
    use crate::mark_mutation::BoundMutationOutcome;
    use crate::remove_marked::ArchiveReadState;
    use serde_json::json;
    use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
    use solstone_core_backup::archive_readback::ReadbackError;
    use solstone_core_backup_runtime::{
        DirectReadFinishState, admit_prepared_archive_owned_read_installed,
    };
    use solstone_core_journal_io::activity::{ActivityAdmissionError, TeardownLease};
    use solstone_core_journal_io::atomic::{
        BoundPublicationPrimitive, run_with_bound_publication_fault,
    };

    struct NativeClock;
    impl Clock for NativeClock {
        fn now_unix(&self) -> i64 {
            Timestamp::now().as_second()
        }
        fn iso_week(&self) -> u8 {
            jiff::tz::Offset::UTC
                .to_datetime(Timestamp::now())
                .date()
                .iso_week_date()
                .week()
                .unsigned_abs()
        }
    }

    fn emit(case: &str, phase: &str, facts: serde_json::Value) -> TestResult {
        println!(
            "OWNED_OFFER_EVIDENCE {}",
            json!({"case":case,"phase":phase,"facts":facts})
        );
        std::io::stdout().flush()?;
        Ok(())
    }

    fn reads<'a>(
        states: impl Iterator<Item = ArchiveReadState<'a>>,
    ) -> TestResult<Vec<serde_json::Value>> {
        states
            .map(|state| match state {
                ArchiveReadState::Prepared {
                    file,
                    target_identity,
                    digest,
                    cleanup,
                } => {
                    assert_eq!(cleanup, Some(Cleanup::Complete));
                    assert_eq!(file.bytes, digest.size);
                    assert_eq!(file.sha256, digest.sha256);
                    Ok(
                        json!({"kind":"prepared","file":{"repository":file.repository_id,
                    "snapshot":file.snapshot_id,"path":file.archive_path,"name":file.name,
                    "bytes":file.bytes,"sha256":file.sha256,"identity":target_identity},
                    "owner_address":format!("{digest:p}"),"digest":digest,"cleanup":cleanup}),
                    )
                }
                _ => Err(invalid("actual prepared read required").into()),
            })
            .collect()
    }

    #[test]
    #[ignore = "requires the owning historical-package-adapted synthetic fixture"]
    fn packaged_owned_offer_entry() -> TestResult {
        let input: Input = serde_json::from_slice(&fs::read(
            std::env::var_os("ARCHIVE_APPROVAL_PROBE_JSON")
                .ok_or_else(|| invalid("explicit owning offer input required"))?,
        )?)?;
        assert!(matches!(
            input.case.as_str(),
            "owned_offer_complete" | "owned_offer_uncertain" | "owned_offer_cancelled"
        ));
        let root = Arc::new(JournalRoot::open(&input.journal)?);
        let first = input
            .marks
            .first()
            .ok_or_else(|| invalid("actual offered file missing"))?;
        let mut fixture = parent_fixture_for(&input, &root, std::slice::from_ref(first))?;
        fixture.register_bytes = serde_json::to_vec(&Register {
            version: 2,
            marks: BTreeMap::new(),
        })?;
        fs::write(
            input.journal.join("health/retention-marks.json"),
            &fixture.register_bytes,
        )?;
        let proof = fixture
            .mark
            .offload
            .as_ref()
            .ok_or_else(|| invalid("actual proof missing"))?
            .proof
            .clone();
        let raw_before = parent_raw_observations(&fixture)?;
        let ledger_before = fs::read(&fixture.ledger)?;
        let clock: Arc<dyn Clock + Send + Sync> = Arc::new(NativeClock);
        let cancellation = ArchiveCancellation::new();
        let operation = OwnedPreparedArchiveOperation::prepare(
            root.clone(),
            ArchiveBudget::new_cancellable(clock.as_ref(), cancellation.clone())?,
            clock.clone(),
        )
        .map_err(|e| invalid(&format!("actual original preparation: {:?}", e.reason())))?;
        let today = jiff::civil::Date::new(2026, 10, 11)
            .ok()
            .ok_or_else(|| invalid("date missing"))?;
        let now = jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 10, 11).at(12, 0, 0, 0))
            .ok()
            .ok_or_else(|| invalid("time missing"))?;
        let observed = capture_offload_offers(
            operation.as_prepared(),
            &[OffloadOfferSelection {
                target: proof.target.clone(),
                layout: proof.layout,
                names: fixture.mark.proposal.names.clone(),
            }],
            today,
            now,
        )
        .map_err(|e| invalid(&format!("actual capture: {e:?}")))?;
        assert_eq!(observed.groups().len(), 1);
        let observed_address = format!("{:p}", observed.groups().as_ptr());
        let installed = admit_prepared_archive_owned_read_installed(
            operation,
            input.repository_id.clone(),
            &input.expected_restic_path,
            env!("CARGO_PKG_VERSION"),
            &solstone_core_backup_runtime::UreqHttpTransport,
        )
        .map_err(|e| invalid(&format!("actual installed admission: {:?}", e.error())))?;
        let (read, outside) = installed.into_parts();
        assert!(Arc::ptr_eq(read.carrier(), outside.carrier()));
        assert!(Arc::ptr_eq(read.owned_clock(), &clock));
        emit(
            &input.case,
            "admitted",
            json!({"marks":[fixture.mark.clone()],
            "carrier":read.carrier().diagnostic_path(),"package_admission_version":env!("CARGO_PKG_VERSION"),
            "seeded_archive_history":"synthetic fixture data; no durable-writer qualification"}),
        )?;
        parent_observer_cut(&input, b"admitted")?;
        let verified = verify_owned_offload_offers(read, observed, vec![proof.clone()], today, now)
            .map_err(|e| invalid(&format!("actual owning verification: {:?}", e.reason())))?;
        assert_eq!(
            format!("{:p}", verified.observed().groups().as_ptr()),
            observed_address
        );
        let marks = verified.marks().to_vec();
        assert_eq!(marks.len(), 1);
        assert_eq!(
            marks.first().map(|mark| mark.state.clone()),
            Some(MarkState::Marked)
        );
        assert_ne!(marks.first(), Some(&fixture.mark));
        let prepared_reads = reads(verified.archive_reads())?;
        assert_eq!(prepared_reads.len(), 1);
        let uncertain = input.case == "owned_offer_uncertain";
        let outcome = if uncertain {
            let (outcome, consumed) = run_with_bound_publication_fault(
                BoundPublicationPrimitive::ParentSync,
                1,
                5,
                || publish_owned_offload_offers(verified, today, now),
            );
            assert!(consumed);
            assert!(
                matches!(outcome.publication(), Ok(BoundMutationOutcome::PublishedUncertain { uncertainty, .. })
                if uncertainty.durability.as_ref().and_then(|error|error.raw_os_error())==Some(5))
            );
            outcome
        } else {
            let outcome = publish_owned_offload_offers(verified, today, now);
            assert!(matches!(
                outcome.publication(),
                Ok(BoundMutationOutcome::Published(_))
            ));
            outcome
        };
        assert_eq!(reads(outcome.verified().archive_reads())?, prepared_reads);
        assert_eq!(parent_raw_observations(&fixture)?, raw_before);
        assert_eq!(fs::read(&fixture.ledger)?, ledger_before);
        for (sidecar, complete, _) in &fixture.sidecars {
            assert_eq!(fs::read(sidecar)?, *complete);
        }
        assert_ne!(
            fs::read(input.journal.join("health/retention-marks.json"))?,
            fixture.register_bytes
        );
        let publication = format!("{:?}", outcome.publication());
        emit(
            &input.case,
            "returned",
            json!({"reads":prepared_reads,"marks":marks,
            "publication":publication,"uncertainty_fault_consumed":uncertain,"raw_unchanged":true,"ledger_unchanged":true}),
        )?;
        parent_observer_cut(&input, b"returned")?;
        if input.case == "owned_offer_cancelled" {
            cancellation.cancel();
        }
        match outcome.settle() {
            Ok(settled) => {
                assert_eq!(input.case, "owned_offer_complete");
                assert_eq!(
                    format!("{:p}", settled.observed().groups().as_ptr()),
                    observed_address
                );
                assert_eq!(format!("{:?}", settled.report().publication()), publication);
                assert_eq!(settled.report().marks(), marks);
                assert_eq!(settled.report().archive_reads().len(), 1);
                let (read, observed, report) = settled.into_parts();
                assert!(Arc::ptr_eq(read.carrier(), outside.carrier()));
                assert!(Arc::ptr_eq(read.owned_clock(), &clock));
                drop(observed);
                let completed = outside.finish_owned(read);
                assert_eq!(completed.state(), DirectReadFinishState::Completed);
                assert!(completed.reason().is_none());
                assert!(stages(&input.journal)?.is_empty());
                assert_eq!(format!("{:?}", report.publication()), publication);
                emit(
                    &input.case,
                    "finished",
                    json!({"finish":"Completed","publication":publication,
                    "read_report_count":report.archive_reads().len(),"stages":stages(&input.journal)?}),
                )?;
                parent_observer_cut(&input, b"finished")?;
                drop(completed);
                drop(ActivityLease::try_acquire(root.clone())?);
                drop(TeardownLease::try_acquire(root.clone())?);
                emit(
                    &input.case,
                    "released",
                    json!({"next_activity":true,"next_teardown":true}),
                )?;
            }
            Err(held) => {
                assert_ne!(input.case, "owned_offer_complete");
                assert!(Arc::ptr_eq(held.carrier(), outside.carrier()));
                assert_eq!(
                    format!("{:p}", held.observed().groups().as_ptr()),
                    observed_address
                );
                assert_eq!(
                    held.publication().map(|result| format!("{result:?}")),
                    Some(publication.clone())
                );
                assert_eq!(held.marks(), marks);
                assert_eq!(reads(held.archive_reads())?, prepared_reads);
                if uncertain {
                    assert!(held.readback_error().is_none());
                } else {
                    assert_eq!(
                        held.readback_error(),
                        Some(ReadbackError::Admission(AdmissionError::Cancelled))
                    );
                }
                assert!(held.reason().is_none());
                assert!(matches!(
                    ActivityLease::try_acquire(root.clone()),
                    Err(ActivityAdmissionError::Busy)
                ));
                assert!(matches!(
                    TeardownLease::try_acquire(root.clone()),
                    Err(ActivityAdmissionError::Busy)
                ));
                emit(
                    &input.case,
                    "finished",
                    json!({"finish":"Held","publication":publication,
                    "readback_error":format!("{:?}",held.readback_error()),"reads":reads(held.archive_reads())?,
                    "same_observations":true,"exclusion_busy":true,"stages":stages(&input.journal)?}),
                )?;
                parent_observer_cut(&input, b"finished")?;
                drop((held, outside));
            }
        }
        assert_eq!(parent_raw_observations(&fixture)?, raw_before);
        assert_eq!(fs::read(&fixture.ledger)?, ledger_before);
        Ok(())
    }
}
