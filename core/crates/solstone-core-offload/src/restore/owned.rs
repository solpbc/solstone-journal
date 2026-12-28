// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owning restore execution and borrowed, independent effect facts.

use std::collections::BTreeMap;
use std::path::Path;

use solstone_core_journal_io::paths::SegmentLayout;
use std::sync::Arc;
use std::time::Duration;

use solstone_core_backup::archive_admission::AdmissionError;
use solstone_core_backup::archive_readback::{OwnedReadOperation, ReadbackError};
use solstone_core_journal_io::media::{
    Cleanup, Durability, PublicationReceipt, RemovalReceipt, RootActivityCarrier,
};
use solstone_core_journal_io::paths::Segment;
use solstone_core_journal_io::{JournalRoot, LockOptions};
use solstone_core_retention::archive_catalog::{
    ArchiveWitness, LegacyRestoreBinding, RestoreDisposition, SegmentCatalog, read_complete_catalog,
};
use solstone_core_retention::brought_back::discover;
use solstone_core_retention::let_go::{Digests, Evidence};
use solstone_core_retention::mark_mutation::{
    BoundMutationOutcome, BoundMutationRefusal, RestoredMarkRefusal,
};
use solstone_core_retention::restore_intent::AttemptEffects;

use super::{RestoreResult, base, refused_by_read, refused_selection};
use crate::restore_intent_store::transaction::{
    DetachedTransaction, SettledTransaction, SettlementFailure, StagedRestore, StagingFailure,
};
use crate::restore_prepared::PreparedRestore;

#[cfg(unix)]
pub enum IntentPublication<'a> {
    Create(
        &'a Result<
            solstone_core_journal_io::atomic::ExclusivePublication,
            solstone_core_journal_io::atomic::DetailedAtomicError,
        >,
    ),
    Update(
        &'a Result<
            solstone_core_journal_io::atomic::BoundAtomicOutcome,
            solstone_core_journal_io::atomic::DetailedAtomicError,
        >,
    ),
}

pub struct IntentWriteFacts<'a> {
    #[cfg(unix)]
    pub publication: Option<IntentPublication<'a>>,
    pub named_read_confirmed: bool,
    pub durability: [Option<Durability>; 4],
    pub failures: Vec<String>,
    #[cfg(not(unix))]
    pub(crate) lifetime: std::marker::PhantomData<&'a ()>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedgerEffect {
    AlreadyRecorded,
    Appended { bytes: usize },
    Attempted { written: Option<usize> },
}

pub struct LedgerFacts {
    pub effect: Option<LedgerEffect>,
    /// File, offload directory, health directory, journal root.
    pub durability: [bool; 4],
    pub confirmed: bool,
    pub failures: Vec<String>,
}

pub struct RetirementFacts<'a> {
    pub removal: Option<&'a RemovalReceipt>,
    pub retained_stage: bool,
    pub ancestors: [Durability; 4],
    pub failures: Vec<String>,
    pub retired: bool,
}

pub struct StorePreparationFacts<'a> {
    pub attempted: &'a [&'static str],
    pub durability: [Durability; 4],
    pub confirmed: bool,
    pub failures: Vec<String>,
}

pub struct SettlementCleanupFacts<'a> {
    pub cleanup: Cleanup,
    pub parent_sync: Option<&'a std::io::Result<()>>,
}

pub struct NoEffectCleanupFacts<'a> {
    pub cleanup: Cleanup,
    pub parent_sync: Option<&'a std::io::Result<()>>,
}

#[derive(Debug)]
pub enum RestoreRegisterRefusal {
    Bound(BoundMutationRefusal),
    Restored(RestoredMarkRefusal),
}

pub struct TransactionFacts<'a> {
    pub publication: Option<&'a PublicationReceipt>,
    pub intent_writes: Vec<IntentWriteFacts<'a>>,
    #[cfg(unix)]
    pub marker: Option<
        &'a Result<
            solstone_core_journal_io::health_marker::BoundStreamMarkerPublication,
            solstone_core_journal_io::health_marker::BoundStreamMarkerError,
        >,
    >,
    #[cfg(unix)]
    pub marker_ancestor_sync: &'a [std::io::Result<()>],
    pub ledger: Option<LedgerFacts>,
    pub register: Option<&'a Result<BoundMutationOutcome, RestoreRegisterRefusal>>,
    pub no_effect_cleanup: Option<NoEffectCleanupFacts<'a>>,
    pub settlement_cleanup: Option<SettlementCleanupFacts<'a>>,
    pub retirement: Option<RetirementFacts<'a>>,
    pub operation_id: Option<&'a str>,
    pub store_exclusion_retained: bool,
    pub retained_media: bool,
    pub preparation: Option<StorePreparationFacts<'a>>,
    pub preparation_failures: Vec<String>,
    pub hold: Option<String>,
    /// A report of this process's receipts, never an execution capability.
    pub completed: bool,
}

#[derive(Clone)]
pub struct StagingFacts {
    pub hold: String,
    pub retained_stage: bool,
    pub readback: Option<ReadbackError>,
}

pub enum FileEvidence<'a> {
    NotAttempted,
    Staging(StagingFacts),
    Transaction(Box<TransactionFacts<'a>>),
    /// A refused historical review whose probe or binding write is still owned.
    LegacyReview(legacy::LegacyReviewFacts<'a>),
}

pub struct RestoreFileFacts<'a> {
    pub day: &'a str,
    pub stream: &'a str,
    pub segment: &'a str,
    /// Includes the exact destination basename/layout and historical binding.
    pub witness: &'a ArchiveWitness,
    pub disposition: RestoreDisposition,
    pub reason: Option<&'a str>,
    pub files_restored: u64,
    pub bytes_restored: u64,
    /// What the backup tool said about a file it couldn't read, or the error a
    /// run stopped for.
    pub said: Option<&'a str>,
    pub evidence: FileEvidence<'a>,
}

enum FileOwner {
    None,
    Staging(Box<StagingFailure>),
    /// It couldn't be read, nothing of the attempt is left, and the run went
    /// on without it.
    PassedOver(StagingFacts),
    /// It isn't finished, or what finishing it left couldn't be settled.
    Transaction(Box<DetachedTransaction>),
    /// It's finished and settled. Only receipts are kept, so a run holds no
    /// more files open for many recordings than for one.
    Settled(Box<SettledTransaction>),
    Review(Box<legacy::ReviewRemnant>),
}

struct FileRecord {
    detail: usize,
    day: String,
    stream: String,
    segment: String,
    witness: ArchiveWitness,
    disposition: RestoreDisposition,
    reason: Option<&'static str>,
    files: u64,
    bytes: u64,
    /// It couldn't be read from the backup, and the run went on without it.
    passed_over: bool,
    /// The run stopped at it, so nothing after it was tried.
    stopped: bool,
    said: Option<String>,
    /// Why a finished one couldn't be settled.
    unsettled: Option<SettlementFailure>,
    owner: FileOwner,
}

impl FileRecord {
    /// Its copy in the backup couldn't be read. An older upload has reasons of
    /// its own for that, and one more for a file that was only held back by it.
    fn unreadable(&self) -> bool {
        matches!(
            self.reason,
            Some("file_unreadable" | "legacy_read_failed" | "legacy_verification_failed")
        )
    }

    /// Whether the run may go on after this failed read. Only when the failure
    /// is about this file alone and the storage still answers as this backup.
    fn pass_over(&mut self, failure: Box<StagingFailure>, operation: &OwnedReadOperation) -> bool {
        self.said = operation.last_words();
        let answers = failure.only_this_file().then(|| operation.check_backup());
        self.passed_over = answers == Some(Ok(()));
        self.reason = Some(match answers {
            Some(Ok(())) => "file_unreadable",
            // It's the backup that doesn't answer, not this file.
            Some(Err(error)) => {
                self.said = operation.last_words().or(self.said.take());
                refused_by_read(&error).unwrap_or("restore_held")
            }
            None => failure.stopped_by(),
        });
        if self.said.is_none() {
            self.said = failure.said();
        }
        self.disposition = failure.disposition();
        self.owner = if self.passed_over {
            FileOwner::PassedOver(failure.facts())
        } else {
            FileOwner::Staging(failure)
        };
        self.passed_over
    }

    /// Whether the run has to stop here.
    fn accept(&mut self, outcome: DetachedTransaction, carrier: &Arc<RootActivityCarrier>) -> bool {
        let effects = outcome.effects();
        self.files = effects.files;
        self.bytes = effects.bytes;
        self.disposition = outcome.disposition();
        self.owner = FileOwner::Transaction(Box::new(outcome));
        let stopped = !self.settle(carrier);
        self.reason = if stopped {
            if let FileOwner::Transaction(outcome) = &self.owner {
                self.said = outcome.said(self.unsettled.as_ref());
            }
            Some("restore_held")
        } else {
            match self.disposition {
                RestoreDisposition::Conflict => Some("restore_conflict"),
                RestoreDisposition::Unattempted => Some("restore_not_published"),
                _ => None,
            }
        };
        stopped
    }

    /// Settle a finished recording, which closes every file it had open. One
    /// that can't be settled keeps them.
    fn settle(&mut self, carrier: &Arc<RootActivityCarrier>) -> bool {
        self.owner = match std::mem::replace(&mut self.owner, FileOwner::None) {
            FileOwner::Transaction(mut transaction) => {
                let effects = AttemptEffects {
                    files: self.files,
                    bytes: self.bytes,
                };
                match transaction.settle(carrier, &self.witness, self.disposition, effects) {
                    Ok(()) => FileOwner::Settled(Box::new(transaction.into_settled())),
                    Err(failure) => {
                        self.unsettled = Some(failure);
                        FileOwner::Transaction(transaction)
                    }
                }
            }
            owner => owner,
        };
        matches!(self.owner, FileOwner::Settled(_))
    }
}

/// Active execution remains worker-local; its consuming finish closes every normal return.
#[must_use = "retain the original operation, every native effect and unresolved obligation"]
pub struct OwnedRestoreRunOutcome {
    report: RestoreResult,
    _operation: OwnedReadOperation,
    files: Vec<FileRecord>,
    legacy: Vec<LegacyRestoreBinding>,
}

impl OwnedRestoreRunOutcome {
    pub fn report(&self) -> &RestoreResult {
        &self.report
    }

    pub fn files(&self) -> impl ExactSizeIterator<Item = RestoreFileFacts<'_>> {
        self.files.iter().map(finish::file_facts)
    }

    /// Historical bindings this execution confirmed in the ledger before reading.
    pub fn legacy_bindings(&self) -> impl ExactSizeIterator<Item = &LegacyRestoreBinding> {
        self.legacy.iter()
    }
}

/// Restores bound files, then reviews each historical manifest in the selection
/// on the same read and approves exactly the candidate that review produced.
pub fn restore_owned_day(
    operation: OwnedReadOperation,
    day: &str,
    time: u64,
) -> OwnedRestoreRunOutcome {
    legacy::continue_with_legacy(run(operation, "day", Some(day), time), time)
}

pub fn restore_owned_all(operation: OwnedReadOperation, time: u64) -> OwnedRestoreRunOutcome {
    legacy::continue_with_legacy(run(operation, "all", None, time), time)
}

fn metadata_allowance() -> Option<u64> {
    u64::try_from(solstone_core_retention::review_context::MAX_REGISTER_BYTES)
        .ok()?
        .checked_add(
            u64::try_from(solstone_core_journal_io::activity_obligations::MAX_INTENT_BYTES)
                .ok()?
                .checked_mul(4)?,
        )
}

fn run(
    operation: OwnedReadOperation,
    scope: &str,
    day: Option<&str>,
    time: u64,
) -> OwnedRestoreRunOutcome {
    let (mut report, mut files) = match select(operation.as_read().journal_root(), scope, day) {
        Ok(selected) => selected,
        Err(report) => {
            return OwnedRestoreRunOutcome {
                report: *report,
                _operation: operation,
                files: Vec::new(),
                legacy: Vec::new(),
            };
        }
    };
    if files.is_empty() {
        return OwnedRestoreRunOutcome {
            report,
            _operation: operation,
            files,
            legacy: Vec::new(),
        };
    }
    let Some(largest) = bound_maximum(&mut files, operation.as_read().repository_id()) else {
        summarize(&mut report, &files);
        return OwnedRestoreRunOutcome {
            report,
            _operation: operation,
            files,
            legacy: Vec::new(),
        };
    };
    let required = metadata_allowance().ok_or(None).and_then(|metadata| {
        let operation = operation.as_read();
        operation
            .offload_required_bytes(largest, metadata)
            .map_err(Some)
    });
    match required {
        Ok(required) => execute(operation, report, files, time, required),
        Err(error) => {
            for file in &mut files {
                file.reason.get_or_insert("restore_held");
            }
            summarize(&mut report, &files);
            // Being asked to stop is nothing that went wrong.
            let asked = ReadbackError::Admission(AdmissionError::Cancelled);
            let met = error.filter(|error| *error != asked);
            report.error_text = met.map(|error| error.to_string());
            report.reason_detail = Some(error.map_or_else(
                || "metadata allowance overflow".into(),
                |error| error.to_string(),
            ));
            OwnedRestoreRunOutcome {
                report,
                _operation: operation,
                files,
                legacy: Vec::new(),
            }
        }
    }
}

fn bound_maximum(files: &mut [FileRecord], current: &str) -> Option<u64> {
    files
        .iter_mut()
        .filter_map(|file| {
            if file.witness.repository_id.is_none() {
                file.reason = Some("archive_unbound");
                None
            } else if file.witness.repository_id.as_deref() != Some(current) {
                file.reason = Some("repository_mismatch");
                None
            } else {
                Some(file.witness.file.bytes)
            }
        })
        .max()
}

fn options() -> LockOptions {
    LockOptions {
        timeout: Duration::ZERO,
        poll_interval: Duration::ZERO,
        mode: Some(0o600),
    }
}

fn select(
    root: &Arc<JournalRoot>,
    scope: &str,
    day: Option<&str>,
) -> Result<(RestoreResult, Vec<FileRecord>), Box<RestoreResult>> {
    if day
        .is_some_and(|day| crate::ledger::ledger_path_for_day(root.canonical_path(), day).is_err())
    {
        return Err(Box::new(base("error", Some("ledger_degraded"), scope, day)));
    }
    let catalog = read_complete_catalog(root).map_err(|error| {
        Box::new(base("error", Some("ledger_degraded"), scope, day).with_reason_detail(error))
    })?;
    if catalog.degraded() {
        return Err(Box::new(base("error", Some("ledger_degraded"), scope, day)));
    }
    let digests = Digests::default();
    let evidence = crate::teardown::passes_over().then(|| Evidence::read(root, &digests));
    let segments: Vec<SegmentCatalog> = catalog
        .days
        .into_iter()
        .filter(|candidate| day.is_none_or(|day| candidate.day == day))
        .flat_map(|day| day.segments)
        // An original its owner deleted while its upload was only offered
        // isn't one to bring back, whether the trash still has it or not.
        .map(|mut segment| {
            if let Some(evidence) = &evidence {
                let mut active = std::mem::take(&mut segment.active);
                active.retain(|witness| !evidence.let_go(&segment, witness));
                segment.active = active;
            }
            segment
        })
        .filter(|segment| !segment.active.is_empty())
        // A recording in the trash, or erased from it, has nothing here to
        // restore into. It is left out rather than reported as a problem.
        .filter(|segment| !removed_from_journal(root.canonical_path(), segment))
        .collect();
    let mut files = Vec::new();
    for (detail, segment) in segments.iter().enumerate() {
        for witness in &segment.active {
            files.push(FileRecord {
                detail,
                day: segment.day.clone(),
                stream: segment.stream.clone(),
                segment: segment.segment.clone(),
                witness: witness.clone(),
                disposition: RestoreDisposition::Unattempted,
                reason: None,
                files: 0,
                bytes: 0,
                passed_over: false,
                stopped: false,
                said: None,
                unsettled: None,
                owner: FileOwner::None,
            });
        }
    }
    let report = refused_selection(scope, day, segments).map_err(|error| {
        Box::new(base("error", Some("failed"), scope, day).with_reason_detail(error.into()))
    })?;
    Ok((report, files))
}

/// Whether the owner removed this recording: its place holds a tombstone or a
/// removal of it is under way. An unreadable place is not taken for removed, so
/// the ordinary restore path reports it.
fn removed_from_journal(journal: &Path, segment: &SegmentCatalog) -> bool {
    let chronicle = journal.join("chronicle").join(&segment.day);
    segment.active.iter().any(|witness| {
        let name = witness
            .segment_dir
            .as_deref()
            .unwrap_or(segment.segment.as_str());
        let direct = match witness.layout {
            Some(layout) => layout == SegmentLayout::Direct,
            None => segment.stream == solstone_core_journal_io::DEFAULT_STREAM,
        };
        let place = if direct {
            chronicle.join(name)
        } else {
            chronicle.join(&segment.stream).join(name)
        };
        solstone_core_segment::owner_deleted(&place).unwrap_or(false)
    })
}

fn destination<'a>(
    file: &FileRecord,
    segments: &'a [Segment],
) -> Result<&'a Segment, &'static str> {
    let (Some(layout), Some(name)) = (file.witness.layout, file.witness.segment_dir.as_deref())
    else {
        return Err("archive_unbound");
    };
    if file.witness.repository_id.is_none()
        || file.witness.archive_path.is_none()
        || file.witness.journal_id.is_none()
        || file.witness.processing.is_none()
    {
        return Err("archive_unbound");
    }
    let mut matching = segments.iter().filter(|segment| {
        segment.locator_identity().is_ok_and(|identity| {
            identity.layout == layout
                && identity.name == name
                && identity.stream == file.stream
                && identity.key == file.segment
        })
    });
    let selected = matching.next().ok_or("segment_missing")?;
    if matching.next().is_some() {
        return Err("segment_identity");
    }
    Ok(selected)
}

/// As many as fit in what an owner sends.
const NAMED_FILES: usize = 20;

/// The files that couldn't be read, and the one a run stopped at, each with what
/// was said about it.
fn what_was_said(files: &[FileRecord]) -> Option<String> {
    let mut lines = files.iter().filter_map(|file| {
        let said = file.said.as_deref()?;
        let name = &file.witness.file.name;
        Some(format!(
            "{}/{}/{}/{name}: {said}",
            file.day, file.stream, file.segment
        ))
    });
    let mut text: Vec<String> = lines.by_ref().take(NAMED_FILES).collect();
    let more = lines.count();
    if more > 0 {
        text.push(format!("(+{more})"));
    }
    (!text.is_empty()).then(|| solstone_core_backup::shortened(&text.join("\n")))
}

/// Keep the reason that says more about what a run went on without. A count of
/// files takes in an older upload too, and that one takes in what it held back.
fn went_without(kept: &mut Option<String>, reason: &str) {
    let says = |reason: &str| match reason {
        "file_unreadable" => 2,
        "legacy_review_held" => 0,
        _ => 1,
    };
    if kept.as_deref().is_none_or(|kept| says(reason) > says(kept)) {
        *kept = Some(reason.into());
    }
}

fn summarize(report: &mut RestoreResult, files: &[FileRecord]) {
    report.error_text = what_was_said(files);
    report.files_unreadable = files.iter().filter(|file| file.unreadable()).count() as u64;
    report.files_restored = 0;
    report.bytes_restored = 0;
    report.segments_restored = 0;
    let mut complete = true;
    let mut attempted = false;
    // What stopped the run says more than a file it never tried, or one it went
    // on without.
    let mut stopped_by = None;
    let mut without = None;
    report.reason = None;
    // Selection retains catalog order, grouping file records by detail.
    let mut remaining = files.iter().peekable();
    for (index, detail) in report.details.iter_mut().enumerate() {
        let mut detail_complete = true;
        let mut passed_over = None;
        detail.files_restored = 0;
        detail.bytes_restored = 0;
        detail.reason = None;
        while remaining.peek().is_some_and(|file| file.detail == index) {
            let Some(file) = remaining.next() else {
                break;
            };
            // Expected totals were checked before effects; each selected file
            // contributes at most its own declared bytes once.
            detail.files_restored += file.files;
            detail.bytes_restored += file.bytes;
            let done = matches!(file.owner, FileOwner::Settled(_))
                && matches!(
                    file.disposition,
                    RestoreDisposition::Published | RestoreDisposition::AlreadyPresent
                );
            detail_complete &= done;
            attempted |= !matches!(file.owner, FileOwner::None);
            let reason = file.reason.unwrap_or("restore_held");
            detail.skipped_elsewhere |= reason == "repository_mismatch";
            if !done && file.passed_over {
                went_without(&mut passed_over, reason);
            } else if !done {
                if file.stopped || detail.reason.is_none() {
                    detail.reason = Some(reason.into());
                }
                if file.stopped {
                    stopped_by = Some(reason);
                }
                let hold = match &file.owner {
                    FileOwner::Staging(failure) => Some(failure.facts().hold),
                    FileOwner::Transaction(outcome) => outcome.facts().hold.or_else(|| {
                        let failure = file.unsettled.as_ref()?;
                        Some(failure.reason.into())
                    }),
                    FileOwner::None
                    | FileOwner::PassedOver(_)
                    | FileOwner::Settled(_)
                    | FileOwner::Review(_) => None,
                };
                if let Some(hold) = hold {
                    match &mut report.reason_detail {
                        // A run with older uploads is summed up twice.
                        Some(existing) if existing.contains(&hold) => {}
                        Some(existing) => {
                            existing.push_str("; ");
                            existing.push_str(&hold);
                        }
                        None => report.reason_detail = Some(hold),
                    }
                }
            }
        }
        complete &= detail_complete;
        report.files_restored += detail.files_restored;
        report.bytes_restored += detail.bytes_restored;
        if detail_complete {
            report.segments_restored += 1;
        }
        detail.status = if detail_complete {
            "ok"
        } else if detail.files_restored > 0 {
            "degraded"
        } else {
            "refused"
        }
        .into();
        if report.reason.is_none() {
            report.reason = detail.reason.clone();
        }
        if let Some(reason) = &passed_over {
            went_without(&mut without, reason);
        }
        if detail.reason.is_none() {
            detail.reason = passed_over;
        }
    }
    if let Some(reason) = stopped_by {
        report.reason = Some(reason.into());
    } else if report.reason.is_none() {
        report.reason = without;
    }
    report.status = if complete {
        if files.is_empty() { "no_op" } else { "ok" }
    } else if attempted {
        "degraded"
    } else {
        "refused"
    }
    .into();
    if files.is_empty() {
        report.reason = Some("nothing_to_restore".into());
    }
}

// The public entry computes this requirement through the original operation's
// retained configuration. It is repeated on the actual stage before any WAN.
fn execute(
    mut operation: OwnedReadOperation,
    mut report: RestoreResult,
    mut files: Vec<FileRecord>,
    time: u64,
    required_capacity: u64,
) -> OwnedRestoreRunOutcome {
    let root = Arc::clone(operation.as_read().journal_root());
    let mut discovered = BTreeMap::new();
    let mut stopped = false;
    for file in &mut files {
        if stopped {
            file.reason.get_or_insert("restore_held");
            continue;
        }
        // Neither another storage's files nor old unbound uploads need a stage.
        if file.reason.is_some() {
            continue;
        }
        let segments = discovered
            .entry(file.day.clone())
            .or_insert_with(|| discover(&root, &file.day));
        let segments = match segments {
            Ok(segments) => segments,
            Err(error) => {
                report.reason_detail.get_or_insert_with(|| error.clone());
                file.reason = Some("segment_identity");
                continue;
            }
        };
        let segment = match destination(file, segments) {
            Ok(segment) => segment,
            Err(reason) => {
                file.reason = Some(reason);
                continue;
            }
        };
        let destination = match PreparedRestore::admit(Arc::clone(&root), &file.day, segment) {
            Ok(destination) => destination,
            Err(error) => {
                report.reason_detail.get_or_insert(error.detail);
                file.reason = Some("segment_identity");
                continue;
            }
        };
        match StagedRestore::read(
            destination,
            &mut operation,
            file.witness.clone(),
            required_capacity,
        ) {
            Err(failure) => stopped = !file.pass_over(failure, &operation),
            Ok(staged) => {
                let outcome = staged
                    .commit(time, options())
                    .retire_intent(options())
                    .into_owned();
                stopped = file.accept(outcome, operation.carrier());
            }
        }
        file.stopped = stopped;
    }
    summarize(&mut report, &files);
    OwnedRestoreRunOutcome {
        report,
        _operation: operation,
        files,
        legacy: Vec::new(),
    }
}

#[cfg(all(test, feature = "full-tests", any(unix, windows)))]
pub(crate) mod tests;

mod finish;
pub mod legacy;
pub use finish::{OwnedRestoreFinishHold, RestoreFinishRefusal, SettledRestoreReport};
