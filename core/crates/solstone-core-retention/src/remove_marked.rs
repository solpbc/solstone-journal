// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Execute approved raw-release marks after proving them again from disk.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use jiff::Timestamp;
use jiff::civil::Date;
use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::{LockOptions, hold_lock};

use crate::class::partition_empty_audio;
use crate::content::{ClosedHandlerSet, JournalMedia};
use crate::door::{
    admit_legacy_raw_activity, release_raw_with_activity, require_legacy_raw_target,
};
use crate::eligibility::{Blocker, FoundContent, ProvenRaw};
use crate::grouped::{DecisionPurpose, SideDecision};
use crate::mark_mutation::{PlannedMarkMutation, conditional_mutate};
use crate::marks::{
    Failure, Mark, MarkId, PreflightMarks, PreflightRefusal, RemovalClass, load as load_marks,
};
use crate::original_deletion::RawReleaseClass;
use crate::receipt::{NotRemoved, Outcome, RunHalt, TargetOutcome};
use crate::scan::scan_segment;
use crate::{Eligibility, Policy};

const TOO_YOUNG: &str = "this one isn't old enough to delete yet.";
const KEPT_FOREVER: &str = "this one is kept indefinitely.";
const ANCHOR_MISSING: &str = "there's no date on this one, so it can't be deleted.";
const NOT_ON_REMOVAL_LIST: &str =
    "this file was proven releasable but is not on the removal list, so it is left in place";
const NO_LONGER_PRESENT: &str = "this file was on the removal list but is no longer present";
const NO_LONGER_ON_REMOVAL_LIST: &str =
    "this entry is no longer on the removal list, so nothing was removed";

struct RemovalContext<'a> {
    activity: &'a Arc<ActivityLease>,
    halted: Option<String>,
    policy: &'a Policy,
    today: Date,
    now: Timestamp,
    register_errors: &'a mut Vec<String>,
}

/// Execute marks already proven valid by preflight.
///
/// A row describes a target the run reached; `halted` describes the target it
/// could not start and every requested target after it.
pub fn remove_marked(
    journal: &Path,
    marks: &PreflightMarks,
    policy: &Policy,
    today: Date,
    now: Timestamp,
    register_errors: &mut Vec<String>,
) -> Outcome {
    if marks.as_slice().is_empty() {
        return Outcome {
            targets: Vec::new(),
            halted: None,
        };
    }
    let activity = match admit_legacy_raw_activity(journal) {
        Ok(activity) => activity,
        Err(reason) => return Outcome::halted_before_start(reason),
    };
    let journal = activity.journal_root().canonical_path();
    let mut context = RemovalContext {
        activity: &activity,
        halted: None,
        policy,
        today,
        now,
        register_errors,
    };
    let mut outcome = Outcome {
        targets: Vec::new(),
        halted: None,
    };
    for (index, (id, mark)) in marks.as_slice().iter().enumerate() {
        match remove_one(journal, id, mark, &mut context) {
            Ok(row) => {
                outcome.targets.push(row);
                if let Some(reason) = context.halted.take() {
                    outcome.halted = Some(RunHalt { reason });
                    break;
                }
            }
            Err(()) => {
                let remaining = marks.as_slice().len().saturating_sub(index);
                let reason = format!(
                    "the originals for {} couldn't be started on because something else is using them. the rest of the removal list wasn't attempted ({remaining} remaining).",
                    id.as_str()
                );
                if outcome.targets.is_empty() {
                    return Outcome::halted_before_start(reason);
                }
                outcome.halted = Some(RunHalt { reason });
                break;
            }
        }
    }
    outcome
}

const UNBOUND_OFFLOAD: &str =
    "this offload proposal has no record of its backup copy, so its originals were kept";

fn remove_one(
    journal: &Path,
    id: &MarkId,
    mark: &Mark,
    context: &mut RemovalContext<'_>,
) -> Result<TargetOutcome, ()> {
    let target = &mark.target;
    if mark.offload.is_some() {
        return Ok(refused(
            mark,
            &PreflightRefusal::ArchiveBound { id: id.clone() }.to_string(),
        ));
    }
    // An offload proposal without its backup proof never falls through to the
    // retention policy: the policy verdict is not evidence of a backup copy.
    if mark.class == RemovalClass::OffloadRawRelease {
        return Ok(refused(mark, UNBOUND_OFFLOAD));
    }
    let live = crate::layout::segment_rel(&target.day, &target.stream, &target.dir);
    if let Err(reason) = require_legacy_raw_target(context.activity, target) {
        context.halted = Some(reason.clone());
        return Ok(refused(mark, &reason));
    }
    let _segment_lock = hold_lock(journal.join(&live), LockOptions::default()).map_err(|_| ())?;
    let (row, complete, staged) = {
        let register = match load_marks(journal) {
            Ok(register) => register,
            Err(error) => return Ok(refused(mark, &error.to_string())),
        };
        if register.version != 1 {
            return Ok(refused(
                mark,
                &crate::marks::StoreError::WriterHeld.to_string(),
            ));
        }
        if register.marks.get(id) != Some(mark) {
            return Ok(refused(mark, NO_LONGER_ON_REMOVAL_LIST));
        }
        let raw_class = match mark.class {
            RemovalClass::PolicyRawRelease => RawReleaseClass::Policy,
            RemovalClass::OffloadRawRelease => RawReleaseClass::Offload,
            RemovalClass::OwnerRawRelease | RemovalClass::OwnerSegmentRemoval => {
                let reason =
                    "this mark is not an original-media deletion that can be approved from the removal list"
                        .to_owned();
                let not_removed = mark
                    .proposal
                    .names
                    .iter()
                    .map(|name| NotRemoved {
                        entry: crate::layout::content_rel(
                            &target.day,
                            &target.stream,
                            &target.dir,
                            name,
                        ),
                        reason: reason.clone(),
                        staged: None,
                    })
                    .collect();
                return Ok(TargetOutcome {
                    target: target.clone(),
                    removed: Vec::new(),
                    not_removed,
                    post_commit_failure: None,
                });
            }
        };
        let found = scan_segment(&journal.join(&live), &ClosedHandlerSet, &JournalMedia);
        let found_names = found
            .iter()
            .map(|item| item.name.as_str().to_owned())
            .collect::<BTreeSet<_>>();
        let (empty, ordinary) = partition_empty_audio(found, &ClosedHandlerSet);
        let empty_side = decide_side(&empty, target, context);
        let ordinary_side = decide_side(&ordinary, target, context);
        let mut side_refusal = BTreeMap::new();
        record_side_refusal(&empty, &empty_side, &mut side_refusal);
        record_side_refusal(&ordinary, &ordinary_side, &mut side_refusal);
        let ready = ready_union(empty_side, ordinary_side);
        let proved_names = ready
            .iter()
            .map(|item| item.name().to_owned())
            .collect::<BTreeSet<_>>();
        let desired = mark
            .proposal
            .names
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let not_approved = ready
            .iter()
            .filter(|item| !desired.contains(item.name()))
            .map(|item| item.name().to_owned())
            .collect::<Vec<_>>();
        let ready = ready
            .into_iter()
            .filter(|item| desired.contains(item.name()))
            .collect::<Vec<_>>();
        let (partial, _) =
            release_raw_with_activity(context.activity, None, &ready, raw_class, context.now);
        let mut row = partial.targets.into_iter().next().unwrap_or(TargetOutcome {
            target: target.clone(),
            removed: Vec::new(),
            not_removed: Vec::new(),
            post_commit_failure: None,
        });
        for name in not_approved {
            row.not_removed.push(NotRemoved {
                entry: crate::layout::content_rel(&target.day, &target.stream, &target.dir, &name),
                reason: NOT_ON_REMOVAL_LIST.to_owned(),
                staged: None,
            });
        }
        for name in &mark.proposal.names {
            if !found_names.contains(name.as_str()) {
                row.not_removed.push(NotRemoved {
                    entry: crate::layout::content_rel(
                        &target.day,
                        &target.stream,
                        &target.dir,
                        name,
                    ),
                    reason: NO_LONGER_PRESENT.to_owned(),
                    staged: None,
                });
            }
        }
        for name in &mark.proposal.names {
            if found_names.contains(name.as_str())
                && !proved_names.contains(name)
                && let Some(reason) = side_refusal.get(name)
            {
                row.not_removed.push(NotRemoved {
                    entry: crate::layout::content_rel(
                        &target.day,
                        &target.stream,
                        &target.dir,
                        name,
                    ),
                    reason: reason.clone(),
                    staged: None,
                });
            }
        }
        let removed = row
            .removed
            .iter()
            .map(|path| path.as_str())
            .collect::<BTreeSet<_>>();
        let accounted = mark.proposal.names.iter().all(|name| {
            let rel = crate::layout::content_rel(&target.day, &target.stream, &target.dir, name);
            removed.contains(rel.as_str()) || !found_names.contains(name.as_str())
        });
        let complete = accounted && !row.not_removed.iter().any(|item| item.staged.is_some());
        let staged = row.not_removed.iter().find_map(|item| {
            item.staged
                .as_ref()
                .map(|path| (path.to_owned(), item.reason.to_owned()))
        });
        (row, complete, staged)
    };
    // Segment lock, then register lock: marks owns the second lock internally.
    // Only a reviewed run takes them the other way round, and it never waits
    // for a segment.
    #[cfg(all(test, unix, feature = "full-tests"))]
    crate::door::cooperation_tests::checkpoint(
        crate::door::cooperation_tests::Phase::BeforeRawCas,
        target,
    );
    if let Err(reason) = require_legacy_raw_target(context.activity, target) {
        context.register_errors.push(reason.clone());
        context.halted = Some(reason);
        return Ok(row);
    }
    let plan = if complete {
        Some(PlannedMarkMutation::resolve(mark))
    } else {
        staged.map(|(staged, reason)| {
            PlannedMarkMutation::failure(
                mark,
                Failure {
                    at: solstone_core_time::utc_z(context.now, solstone_core_time::Precision::Secs),
                    reason,
                    staged: Some(staged),
                },
            )
        })
    };
    if let Some(plan) = plan
        && let Err(error) = plan.and_then(|plan| conditional_mutate(journal, &plan))
    {
        context.register_errors.push(error.to_string());
    }
    Ok(row)
}

enum SideOutcome {
    None,
    Policy(Eligibility),
    Held(Vec<Blocker>),
    Proved(Vec<ProvenRaw>),
}

fn decide_side(
    side: &[FoundContent],
    target: &crate::Target,
    context: &RemovalContext<'_>,
) -> SideOutcome {
    match crate::grouped::decide_side(
        side,
        &ClosedHandlerSet,
        &JournalMedia,
        context.policy,
        target,
        context.today,
        context.now,
        DecisionPurpose::PolicyRelease,
    ) {
        SideDecision::NoMedia => SideOutcome::None,
        SideDecision::Kept(verdict) => SideOutcome::Policy(verdict),
        SideDecision::Unproven(blockers) => SideOutcome::Held(blockers),
        SideDecision::Eligible { proven, .. } => SideOutcome::Proved(proven),
    }
}

fn ready_union(empty: SideOutcome, ordinary: SideOutcome) -> Vec<ProvenRaw> {
    let mut ready = match empty {
        SideOutcome::Proved(proven) => proven,
        _ => Vec::new(),
    };
    if let SideOutcome::Proved(proven) = ordinary {
        ready.extend(proven);
    }
    ready
}

fn record_side_refusal(
    side: &[FoundContent],
    outcome: &SideOutcome,
    side_refusal: &mut BTreeMap<String, String>,
) {
    let reason = match outcome {
        SideOutcome::Policy(Eligibility::TooYoung { .. }) => TOO_YOUNG.to_owned(),
        SideOutcome::Policy(Eligibility::KeptForever) => KEPT_FOREVER.to_owned(),
        SideOutcome::Policy(Eligibility::AnchorMissing { .. }) => ANCHOR_MISSING.to_owned(),
        SideOutcome::Policy(Eligibility::Eligible { .. })
        | SideOutcome::None
        | SideOutcome::Proved(_) => {
            return;
        }
        SideOutcome::Held(blockers) => format!(
            "the current processing proof no longer permits this release: {}",
            blockers
                .iter()
                .map(|blocker| blocker.name())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    for item in side {
        side_refusal.insert(item.name.as_str().to_owned(), reason.clone());
    }
}

fn refused(mark: &Mark, reason: &str) -> TargetOutcome {
    TargetOutcome {
        target: mark.target.clone(),
        removed: Vec::new(),
        not_removed: vec![NotRemoved {
            entry: crate::layout::segment_rel(
                &mark.target.day,
                &mark.target.stream,
                &mark.target.dir,
            ),
            reason: reason.to_owned(),
            staged: None,
        }],
        post_commit_failure: None,
    }
}

pub(crate) const REVIEW_REFUSED: &str =
    "the originals couldn't be deleted because their current state couldn't be confirmed.";
#[cfg(any(unix, windows))]
fn review_uncertain() -> String {
    solstone_core_cli_copy::render_for(
        solstone_core_cli_copy::ENGLISH,
        "journal.cli.retention.removal.uncertain",
        &[],
    )
}
const REVIEW_POST_COMMIT: &str =
    "this file was deleted, but the change or its records couldn't be fully saved.";
const REVIEW_HALTED: &str =
    "the remaining originals were left in place because the current removal couldn't be completed.";

/// Diagnostic facts; no variant supplies release or cleanup authority.
#[derive(Debug)]
pub enum ReviewedRemovalRefusal {
    Unsupported,
    InvalidSelection,
    Io(std::io::Error),
    Mutation(crate::mark_mutation::BoundMutationRefusal),
    Activity(solstone_core_journal_io::activity::ActivityAdmissionError),
    Census(solstone_core_journal_io::activity_obligations::RecoveryObservationError),
    Obligations(solstone_core_journal_io::activity_obligations::NativeObligations),
    Configuration(solstone_core_journal_config::ConfigLoadError),
    #[cfg(any(unix, windows))]
    Directory(solstone_core_journal_io::FlatDirectoryError),
    Changed,
    CarrierPreparation,
    ArchiveApproval,
    Catalog(String),
    Readback(solstone_core_backup::archive_readback::ReadbackError),
    OffloadFloorRequired,
    InsufficientSpace {
        available: u64,
        required: u64,
    },
}

impl From<std::io::Error> for ReviewedRemovalRefusal {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}
#[cfg(any(unix, windows))]
impl From<solstone_core_journal_io::FlatDirectoryError> for ReviewedRemovalRefusal {
    fn from(value: solstone_core_journal_io::FlatDirectoryError) -> Self {
        Self::Directory(value)
    }
}
impl From<crate::mark_mutation::BoundMutationRefusal> for ReviewedRemovalRefusal {
    fn from(value: crate::mark_mutation::BoundMutationRefusal) -> Self {
        Self::Mutation(value)
    }
}

/// What a removal still owns: its files and folders while anything about it is
/// unsettled, only its receipt once it is.
pub enum ReviewedNative {
    Open(Box<solstone_core_journal_io::media::MediaRemoval>),
    Settled(Box<solstone_core_journal_io::media::RemovalReceipt>),
}

impl ReviewedNative {
    pub fn receipt(&self) -> &solstone_core_journal_io::media::RemovalReceipt {
        match self {
            Self::Open(removal) => removal.receipt(),
            Self::Settled(receipt) => receipt,
        }
    }
    pub fn stage_observation(&self) -> Option<&solstone_core_journal_io::media::StageObservation> {
        match self {
            Self::Open(removal) => removal.stage_observation(),
            Self::Settled(_) => None,
        }
    }
    #[cfg(any(unix, windows))]
    fn cleanup(&mut self) -> solstone_core_journal_io::media::Cleanup {
        match self {
            Self::Open(removal) => removal.cleanup(),
            Self::Settled(receipt) => receipt.cleanup,
        }
    }
    #[cfg(any(unix, windows))]
    fn into_receipt(self) -> solstone_core_journal_io::media::RemovalReceipt {
        match self {
            Self::Open(removal) => removal.into_receipt(),
            Self::Settled(receipt) => *receipt,
        }
    }
}

/// Actual per-file owners and bookkeeping. Drop never repairs an uncertain claim.
pub struct ReviewedFileRemoval {
    relative: String,
    class: RemovalClass,
    native: ReviewedNative,
    #[cfg(unix)]
    append: Option<solstone_core_journal_io::append::BoundAppendReceipt>,
    #[cfg(unix)]
    marker: Option<
        Result<
            solstone_core_journal_io::health_marker::BoundStreamMarkerPublication,
            solstone_core_journal_io::health_marker::BoundStreamMarkerError,
        >,
    >,
    binding: Option<std::io::Error>,
    #[cfg(any(unix, windows))]
    settled: bool,
}

impl ReviewedFileRemoval {
    pub fn relative(&self) -> &str {
        &self.relative
    }
    pub fn class(&self) -> RemovalClass {
        self.class
    }
    pub fn native(&self) -> &ReviewedNative {
        &self.native
    }
    #[cfg(unix)]
    pub fn append(&self) -> Option<&solstone_core_journal_io::append::BoundAppendReceipt> {
        self.append.as_ref()
    }
    #[cfg(unix)]
    pub fn marker(
        &self,
    ) -> Option<
        &Result<
            solstone_core_journal_io::health_marker::BoundStreamMarkerPublication,
            solstone_core_journal_io::health_marker::BoundStreamMarkerError,
        >,
    > {
        self.marker.as_ref()
    }
    pub fn binding_error(&self) -> Option<&std::io::Error> {
        self.binding.as_ref()
    }
}

struct ReviewedExecution {
    outcome: Outcome,
    /// The selected originals that were already gone, by their journal path.
    already_gone: Vec<String>,
    refusal: Option<ReviewedRemovalRefusal>,
    carrier: Option<solstone_core_journal_io::media::RootActivityCarrier>,
    carrier_failure: Option<solstone_core_journal_io::media::ActivityCarrierPreparationFailure>,
    attempts: Vec<ReviewedFileRemoval>,
    stage_failures: Vec<
        solstone_core_journal_io::media::OwnedMediaFailure<
            Option<solstone_core_journal_io::media::MediaStage>,
        >,
    >,
    mutation: Option<
        Result<
            crate::mark_mutation::BoundMutationOutcome,
            crate::mark_mutation::BoundMutationRefusal,
        >,
    >,
}

impl ReviewedExecution {
    fn new() -> Self {
        Self {
            outcome: Outcome {
                targets: Vec::new(),
                halted: None,
            },
            already_gone: Vec::new(),
            refusal: None,
            carrier: None,
            carrier_failure: None,
            attempts: Vec::new(),
            stage_failures: Vec::new(),
            mutation: None,
        }
    }
}

/// Owns the original review and every local effect through the caller's settlement.
/// Its consuming finish retains uncertainty and reports actual local retirement.
#[must_use]
pub struct ReviewedRemoval {
    checked: crate::review_context::CheckedReviewContext,
    execution: ReviewedExecution,
}

impl ReviewedRemoval {
    pub fn outcome(&self) -> &Outcome {
        &self.execution.outcome
    }
    pub fn refusal(&self) -> Option<&ReviewedRemovalRefusal> {
        self.execution.refusal.as_ref()
    }
    pub fn attempts(&self) -> &[ReviewedFileRemoval] {
        &self.execution.attempts
    }
    pub fn stage_failures(
        &self,
    ) -> &[solstone_core_journal_io::media::OwnedMediaFailure<
        Option<solstone_core_journal_io::media::MediaStage>,
    >] {
        &self.execution.stage_failures
    }
    pub fn mutation(
        &self,
    ) -> Option<
        &Result<
            crate::mark_mutation::BoundMutationOutcome,
            crate::mark_mutation::BoundMutationRefusal,
        >,
    > {
        self.execution.mutation.as_ref()
    }
    pub fn carrier_failure(
        &self,
    ) -> Option<&solstone_core_journal_io::media::ActivityCarrierPreparationFailure> {
        self.execution.carrier_failure.as_ref()
    }
    pub fn carrier_preparation(
        &self,
    ) -> Option<&solstone_core_journal_io::media::ActivityCarrierPreparationReceipt> {
        self.execution.carrier.as_ref().map(|c| c.preparation())
    }
    pub fn journal_root(&self) -> &solstone_core_journal_io::JournalRoot {
        self.checked.root()
    }
    pub fn selected_marks(&self) -> &[Mark] {
        self.checked.marks()
    }
}

/// Consume rendered ordinary actions beneath their original retained root.
/// Typed writers and platform/carrier settlement activation remain held.
pub fn remove_reviewed(
    checked: crate::review_context::CheckedReviewContext,
    today: Date,
    now: Timestamp,
) -> ReviewedRemoval {
    let mut execution = ReviewedExecution::new();
    #[cfg(any(unix, windows))]
    let result = execute_reviewed(&checked, today, now, &mut execution);
    #[cfg(not(any(unix, windows)))]
    let result: Result<(), ReviewedRemovalRefusal> = {
        let _parameters = (today, now);
        Err(ReviewedRemovalRefusal::Unsupported)
    };
    if let Err(error) = result {
        execution.refusal = Some(error);
        reviewed_mark_unsaved_deletions(&mut execution.outcome);
        execution.outcome.halted = Some(RunHalt {
            reason: if execution.attempts.is_empty() {
                REVIEW_REFUSED
            } else {
                REVIEW_HALTED
            }
            .to_owned(),
        });
    }
    ReviewedRemoval { checked, execution }
}

mod archive_finish;
#[cfg(all(
    test,
    any(target_os = "linux", target_os = "macos"),
    feature = "full-tests"
))]
pub(crate) use archive_finish::remove_reviewed_with_owned_archive_at;
pub use archive_finish::{
    CompletedRemoval, OwnedReviewedArchiveFinish, OwnedReviewedArchiveRemoval,
    OwnedReviewedArchiveRun, OwnedSettledReviewedArchiveRemoval, ReviewedArchiveFinishRefusal,
    ReviewedArchiveReadReport, ReviewedArchiveReport, ReviewedRemovalFileReport,
    remove_reviewed_with_owned_archive,
};
mod interrupted;
pub use interrupted::InterruptedRemoval;
pub(crate) use interrupted::recover_interrupted_removals;
mod ordinary_finish;
pub use ordinary_finish::{
    OwnedReviewedRemoval, ReviewedRemovalFinish, ReviewedRemovalFinishRefusal,
    ReviewedRemovalReport,
};

/// Borrowed retained resources and observed facts, without cleanup authority.
pub enum ArchiveReadState<'a> {
    Stage(Option<&'a solstone_core_journal_io::media::MediaStage>),
    Target(&'a solstone_core_journal_io::media::OwnedMediaTarget),
    Prepared {
        file: &'a solstone_core_backup::archive_readback::ExactArchiveFile,
        target_identity: &'a solstone_core_journal_io::media::MediaIdentity,
        digest: &'a solstone_core_journal_io::media::MediaDigest,
        cleanup: Option<solstone_core_journal_io::media::Cleanup>,
    },
    Readback {
        file: &'a solstone_core_backup::archive_readback::ExactArchiveFile,
        target_identity: &'a solstone_core_journal_io::media::MediaIdentity,
        failure: &'a solstone_core_backup::archive_readback::ReadbackFailure,
        cleanup: solstone_core_journal_io::media::Cleanup,
    },
}

#[cfg(any(unix, windows))]
fn preflight_archive_review(
    checked: &crate::review_context::CheckedReviewContext,
    read: &solstone_core_backup::archive_readback::ReadOperation,
) -> Result<Vec<Mark>, ReviewedRemovalRefusal> {
    use crate::review_context::{check_marks, read_at_health, revalidate_health};
    use solstone_core_journal_io::media::MediaDirectory;
    if !valid_reviewed_coordinates(checked.marks())
        || !std::sync::Arc::ptr_eq(checked.root_arc(), read.journal_root())
    {
        return Err(ReviewedRemovalRefusal::InvalidSelection);
    }
    read.revalidate_admission()
        .map_err(ReviewedRemovalRefusal::Readback)?;
    revalidate_health(checked.root(), checked.health())
        .map_err(crate::mark_mutation::BoundMutationRefusal::from)?;
    let current = read_at_health(checked.health())
        .map_err(crate::mark_mutation::BoundMutationRefusal::from)?
        .ok_or(ReviewedRemovalRefusal::Changed)?;
    check_marks(
        &current,
        checked.marks(),
        &checked.root().identity().observation_id(),
    )
    .map_err(crate::mark_mutation::BoundMutationRefusal::from)?;
    let selected = checked
        .marks()
        .iter()
        .filter(|mark| mark.offload.is_some())
        .cloned()
        .collect::<Vec<_>>();
    if selected.is_empty()
        || selected.iter().any(|mark| {
            mark.class != RemovalClass::OffloadRawRelease
                || mark.offload.as_ref().is_none_or(|offer| {
                    offer.proof.repository_id != read.repository_id()
                        || offer.proof.target != mark.target
                        || offer.proof.validate().is_err()
                })
        })
    {
        return Err(ReviewedRemovalRefusal::InvalidSelection);
    }
    let maximum = selected
        .iter()
        .filter_map(|mark| mark.offload.as_ref())
        .flat_map(|offer| &offer.proof.files)
        .map(|file| file.bytes)
        .max()
        .ok_or(ReviewedRemovalRefusal::InvalidSelection)?;
    let config_directory = MediaDirectory::open(
        std::sync::Arc::clone(read.journal_root()),
        Path::new("config"),
    )?;
    let (config, entry) = solstone_core_journal_config::read_journal_config_observed_in_directory(
        &config_directory,
        REVIEW_MAX_CONFIG,
    )
    .map_err(ReviewedRemovalRefusal::Configuration)?;
    let metadata = (crate::review_context::MAX_REGISTER_BYTES as u64)
        .checked_add(REVIEW_MAX_CONFIG as u64)
        .ok_or(ReviewedRemovalRefusal::OffloadFloorRequired)?;
    let required = read
        .offload_required_bytes(maximum, metadata)
        .map_err(|error| match error {
            solstone_core_backup::archive_readback::ReadbackError::Admission(
                solstone_core_backup::archive_admission::AdmissionError::ConfigurationUnavailable,
            ) => ReviewedRemovalRefusal::OffloadFloorRequired,
            other => ReviewedRemovalRefusal::Readback(other),
        })?;
    let parent = MediaDirectory::open(std::sync::Arc::clone(read.journal_root()), Path::new(""))?;
    let available = parent.available_bytes()?;
    if available < required {
        return Err(ReviewedRemovalRefusal::InsufficientSpace {
            available,
            required,
        });
    }
    let (current_config, current_entry) =
        solstone_core_journal_config::read_journal_config_observed_in_directory(
            &config_directory,
            REVIEW_MAX_CONFIG,
        )
        .map_err(ReviewedRemovalRefusal::Configuration)?;
    if current_config != config || current_entry != entry {
        return Err(ReviewedRemovalRefusal::Changed);
    }
    parent.revalidate()?;
    read.revalidate_admission()
        .map_err(ReviewedRemovalRefusal::Readback)?;
    revalidate_health(checked.root(), checked.health())
        .map_err(crate::mark_mutation::BoundMutationRefusal::from)?;
    Ok(selected)
}

fn finish_archive_execution(
    execution: &mut ReviewedExecution,
    result: Result<(), ReviewedRemovalRefusal>,
) {
    if let Err(error) = result {
        execution.refusal = Some(error);
        reviewed_mark_unsaved_deletions(&mut execution.outcome);
        execution.outcome.halted = Some(RunHalt {
            reason: if execution.attempts.is_empty() {
                REVIEW_REFUSED
            } else {
                REVIEW_HALTED
            }
            .to_owned(),
        });
    }
}

fn reviewed_mark_unsaved_deletions(outcome: &mut Outcome) {
    for row in &mut outcome.targets {
        reviewed_mark_unsaved(row);
    }
}

fn reviewed_mark_unsaved(row: &mut TargetOutcome) {
    if let Some(removed) = row.removed.first() {
        row.post_commit_failure = Some(crate::receipt::PostCommitFailure {
            entry: removed.as_str().to_owned(),
            reason: REVIEW_POST_COMMIT.to_owned(),
        });
    }
}

#[cfg(windows)]
fn open_windows_directory_path(
    root: &std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    relative: &Path,
) -> Result<solstone_core_journal_io::WindowsFlatDirectory, ReviewedRemovalRefusal> {
    use solstone_core_journal_io::open_windows_flat_directory_bound;
    let mut opened: Option<solstone_core_journal_io::WindowsFlatDirectory> = None;
    let mut diagnostic = root.canonical_path().to_path_buf();
    for component in relative.components() {
        let next = match &opened {
            Some(directory) => {
                open_windows_flat_directory_bound(directory, component.as_os_str(), &diagnostic)
            }
            None => {
                open_windows_flat_directory_bound(root.as_ref(), component.as_os_str(), &diagnostic)
            }
        }
        .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?
        .ok_or(ReviewedRemovalRefusal::Changed)?;
        opened = Some(next);
        diagnostic.push(component);
    }
    opened.ok_or(ReviewedRemovalRefusal::Changed)
}

#[cfg(any(unix, windows))]
const REVIEW_MAX_ENTRIES: usize = 65_536;
#[cfg(any(unix, windows))]
const REVIEW_MAX_CONFIG: usize = 1024 * 1024;
/// Other writers touch the day's marker for a moment at a time.
#[cfg(any(unix, windows))]
const REVIEW_MARKER_WAIT: std::time::Duration = std::time::Duration::from_secs(1);

#[cfg(any(unix, windows))]
pub(crate) struct ReviewedPolicy {
    root: std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    directory: std::sync::Arc<solstone_core_journal_io::media::MediaDirectory>,
    #[cfg(unix)]
    parent: solstone_core_journal_io::FlatDirectory,
    #[cfg(windows)]
    parent: solstone_core_journal_io::WindowsFlatDirectory,
    lock: solstone_core_journal_io::BoundParentLock,
    read: solstone_core_journal_config::JournalConfigRead,
    entry: Option<solstone_core_journal_io::media::MediaEntry>,
    policy: Policy,
}

#[cfg(any(unix, windows))]
impl ReviewedPolicy {
    pub(crate) fn capture(
        root: &std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    ) -> Result<Self, ReviewedRemovalRefusal> {
        use solstone_core_journal_io::media::MediaDirectory;
        use solstone_core_journal_io::{
            acquire_existing_parent_lock_bound, open_existing_parent_lock_bound,
        };
        use std::ffi::OsStr;
        use std::time::Duration;
        let directory = MediaDirectory::open(std::sync::Arc::clone(root), Path::new("config"))?;
        #[cfg(unix)]
        let parent = {
            let parent = solstone_core_journal_io::FlatDirectory::open(root, Path::new("config"))?;
            if parent.identity() != directory.object_identity() {
                return Err(ReviewedRemovalRefusal::Changed);
            }
            parent
        };
        #[cfg(windows)]
        let parent = {
            let parent = open_windows_directory_path(root, Path::new("config"))?;
            if parent.object_identity() != directory.object_identity() {
                return Err(ReviewedRemovalRefusal::Changed);
            }
            parent
        };
        let name = OsStr::new("journal.json.lock");
        let lock =
            match open_existing_parent_lock_bound(&parent, name, Duration::ZERO, Duration::ZERO)
                .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?
            {
                Some(lock) => lock,
                None => acquire_existing_parent_lock_bound(
                    &parent,
                    name,
                    Duration::ZERO,
                    Duration::ZERO,
                )
                .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?,
            };
        lock.revalidate_bound(&parent, name)
            .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?;
        let (read, entry) =
            solstone_core_journal_config::read_journal_config_observed_in_directory(
                &directory,
                REVIEW_MAX_CONFIG,
            )
            .map_err(ReviewedRemovalRefusal::Configuration)?;
        let config = read
            .config
            .as_ref()
            .ok_or(ReviewedRemovalRefusal::Changed)?;
        let policy = crate::policy::policy_from_journal_config(config);
        let admitted = Self {
            root: std::sync::Arc::clone(root),
            directory,
            parent,
            lock,
            read,
            entry,
            policy,
        };
        admitted.revalidate()?;
        Ok(admitted)
    }
    pub(crate) fn policy(&self) -> &Policy {
        &self.policy
    }

    pub(crate) fn observation(
        &self,
    ) -> (
        &solstone_core_journal_config::JournalConfigRead,
        &Option<solstone_core_journal_io::media::MediaEntry>,
    ) {
        (&self.read, &self.entry)
    }

    pub(crate) fn revalidate(&self) -> Result<(), ReviewedRemovalRefusal> {
        self.root
            .revalidate_canonical_binding()
            .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?;
        self.directory.revalidate()?;
        #[cfg(unix)]
        {
            self.parent.revalidate()?;
            let current_parent =
                solstone_core_journal_io::FlatDirectory::open(&self.root, Path::new("config"))?;
            if current_parent.identity() != self.parent.identity() {
                return Err(ReviewedRemovalRefusal::Changed);
            }
        }
        #[cfg(windows)]
        {
            self.parent
                .revalidate_bound()
                .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?;
            let current_parent = open_windows_directory_path(&self.root, Path::new("config"))?;
            if current_parent.object_identity() != self.directory.object_identity() {
                return Err(ReviewedRemovalRefusal::Changed);
            }
        }
        self.lock
            .revalidate_bound(&self.parent, std::ffi::OsStr::new("journal.json.lock"))
            .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?;
        let (read, entry) =
            solstone_core_journal_config::read_journal_config_observed_in_directory(
                &self.directory,
                REVIEW_MAX_CONFIG,
            )
            .map_err(ReviewedRemovalRefusal::Configuration)?;
        if read != self.read || entry != self.entry {
            return Err(ReviewedRemovalRefusal::Changed);
        }
        self.directory.revalidate()?;
        Ok(())
    }
}

/// One recording as it was checked: what was found, with nothing open. It must
/// still be exactly this when its turn comes.
#[cfg(any(unix, windows))]
struct ReviewedGroup {
    target: crate::Target,
    layout: solstone_core_journal_io::paths::SegmentLayout,
    folders: [solstone_core_journal_io::ObjectIdentity; 3],
    scan: crate::scan::CheckedSegment,
    files: BTreeMap<String, (ProvenRaw, solstone_core_journal_io::media::MediaObservation)>,
    refusals: BTreeMap<String, String>,
    archive_refusals: BTreeMap<String, String>,
    policy_names: BTreeSet<String>,
    deleted: BTreeSet<String>,
}

#[cfg(any(unix, windows))]
impl ReviewedGroup {
    fn relative(&self) -> String {
        crate::layout::segment_rel_with_layout(
            &self.target.day,
            &self.target.stream,
            &self.target.dir,
            self.layout,
        )
    }

    fn holds(&self, mark: &Mark) -> bool {
        self.target == mark.target && self.layout == reviewed_layout(mark)
    }

    fn found(&self, name: &str) -> bool {
        self.scan
            .files()
            .iter()
            .any(|file| file.name.as_str() == name)
    }

    /// The original `mark` may remove under `name`, or why it stays.
    fn removable(
        &self,
        mark: &Mark,
        name: &str,
    ) -> Result<&(ProvenRaw, solstone_core_journal_io::media::MediaObservation), &str> {
        if !self.found(name) {
            return Err(NO_LONGER_PRESENT);
        }
        let refusals = if mark.offload.is_some() {
            &self.archive_refusals
        } else {
            &self.refusals
        };
        if (mark.offload.is_none() && !self.policy_names.contains(name))
            || refusals.contains_key(name)
        {
            return Err(refusals.get(name).map_or(REVIEW_REFUSED, String::as_str));
        }
        self.files.get(name).ok_or_else(|| {
            self.refusals
                .get(name)
                .map_or(REVIEW_REFUSED, String::as_str)
        })
    }
}

/// The folders of the one recording that's being checked or worked on. The
/// others are closed, so approving many opens no more files than approving one.
#[cfg(any(unix, windows))]
struct OpenRecording {
    directory: std::sync::Arc<solstone_core_journal_io::media::MediaDirectory>,
    parent: std::sync::Arc<solstone_core_journal_io::media::MediaDirectory>,
    #[cfg(unix)]
    events: solstone_core_journal_io::FlatDirectory,
    #[cfg(unix)]
    health: solstone_core_journal_io::FlatDirectory,
    #[cfg(windows)]
    events: solstone_core_journal_io::WindowsFlatDirectory,
    #[cfg(windows)]
    health: solstone_core_journal_io::WindowsFlatDirectory,
    owner_deletion: solstone_core_segment::RetainedOwnerDeletion,
}

#[cfg(any(unix, windows))]
impl OpenRecording {
    fn open(
        root: &std::sync::Arc<solstone_core_journal_io::JournalRoot>,
        target: &crate::Target,
        layout: solstone_core_journal_io::paths::SegmentLayout,
    ) -> Result<Self, ReviewedRemovalRefusal> {
        use solstone_core_journal_io::media::MediaDirectory;
        let relative = crate::layout::segment_rel_with_layout(
            &target.day,
            &target.stream,
            &target.dir,
            layout,
        );
        let relative = Path::new(&relative);
        let health = crate::layout::day_health_rel(&target.day);
        let health = Path::new(&health);
        let directory = MediaDirectory::open(std::sync::Arc::clone(root), relative)?;
        let parent = MediaDirectory::open(
            std::sync::Arc::clone(root),
            Path::new(&crate::layout::stream_rel_with_layout(
                &target.day,
                &target.stream,
                layout,
            )),
        )?;
        #[cfg(unix)]
        let (events, health) = (
            solstone_core_journal_io::FlatDirectory::open(root, relative)?,
            solstone_core_journal_io::FlatDirectory::open(root, health)?,
        );
        #[cfg(windows)]
        let (events, health) = (
            open_windows_directory_path(root, relative)?,
            open_windows_directory_path(root, health)?,
        );
        // Every release, policy or archive, refuses a segment the owner deleted.
        let owner_deletion = solstone_core_segment::RetainedOwnerDeletion::open(
            std::sync::Arc::clone(&parent),
            std::ffi::OsStr::new(&target.dir),
            Some(&directory),
            REVIEW_MAX_ENTRIES,
        )
        .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?;
        let open = Self {
            directory,
            parent,
            events,
            health,
            owner_deletion,
        };
        if open.events_identity() != open.directory.object_identity() {
            return Err(ReviewedRemovalRefusal::Changed);
        }
        Ok(open)
    }

    #[cfg(unix)]
    fn events_identity(&self) -> solstone_core_journal_io::ObjectIdentity {
        self.events.identity()
    }

    #[cfg(windows)]
    fn events_identity(&self) -> solstone_core_journal_io::ObjectIdentity {
        self.events.object_identity()
    }

    fn folders(&self) -> [solstone_core_journal_io::ObjectIdentity; 3] {
        #[cfg(unix)]
        let health = self.health.identity();
        #[cfg(windows)]
        let health = self.health.object_identity();
        [
            self.directory.object_identity(),
            self.parent.object_identity(),
            health,
        ]
    }
}

/// Claim one recording, open it for `work` and close it again.
#[cfg(any(unix, windows))]
fn with_recording<T>(
    root: &std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    target: &crate::Target,
    layout: solstone_core_journal_io::paths::SegmentLayout,
    work: impl FnOnce(
        &OpenRecording,
        &solstone_core_segment::output_attempt::SegmentCommit<'_>,
    ) -> Result<T, ReviewedRemovalRefusal>,
) -> Result<T, ReviewedRemovalRefusal> {
    let path = root
        .canonical_path()
        .join(crate::layout::segment_rel_with_layout(
            &target.day,
            &target.stream,
            &target.dir,
            layout,
        ))
        .components()
        .collect::<std::path::PathBuf>();
    let claims = solstone_core_segment::output_attempt::OutputClaims::discover(
        &path,
        // Never waits: the register's lock may be held already, and others
        // take that one second.
        LockOptions {
            timeout: std::time::Duration::ZERO,
            ..LockOptions::default()
        },
    )?;
    let commit = claims.commit(&path)?;
    let open = OpenRecording::open(root, target, layout)?;
    if claims.segment_identity(&path)? != open.directory.object_identity() {
        return Err(ReviewedRemovalRefusal::Changed);
    }
    work(&open, &commit)
}

/// The journal-relative path of each file `mark` names, in its own order: what
/// a removal's report calls it.
#[cfg(any(unix, windows))]
#[must_use]
pub fn reviewed_files(mark: &Mark) -> Vec<String> {
    mark.proposal
        .names
        .iter()
        .map(|name| reviewed_relative(mark, name))
        .collect()
}

#[cfg(any(unix, windows))]
fn reviewed_layout(mark: &Mark) -> solstone_core_journal_io::paths::SegmentLayout {
    use solstone_core_journal_io::paths::{DEFAULT_STREAM, SegmentLayout};
    mark.offload.as_ref().map_or_else(
        || {
            if mark.target.stream == DEFAULT_STREAM {
                SegmentLayout::Direct
            } else {
                SegmentLayout::Named
            }
        },
        |offer| offer.proof.layout,
    )
}

#[cfg(any(unix, windows))]
fn reviewed_relative(mark: &Mark, name: &str) -> String {
    crate::layout::content_rel_with_layout(
        &mark.target.day,
        &mark.target.stream,
        &mark.target.dir,
        name,
        reviewed_layout(mark),
    )
}

#[cfg(any(unix, windows))]
fn reviewed_scan(
    directory: &solstone_core_journal_io::media::MediaDirectory,
) -> std::io::Result<crate::scan::CheckedSegment> {
    crate::scan::scan_segment_bound(
        directory,
        &ClosedHandlerSet,
        &JournalMedia,
        REVIEW_MAX_ENTRIES,
    )
}

#[cfg(any(unix, windows))]
fn revalidate_reviewed_group(
    group: &ReviewedGroup,
    open: &OpenRecording,
) -> Result<(), ReviewedRemovalRefusal> {
    open.directory.revalidate()?;
    open.parent.revalidate()?;
    if open
        .owner_deletion
        .state()
        .map_err(|e| ReviewedRemovalRefusal::Io(std::io::Error::other(e)))?
        != solstone_core_segment::OwnerDeletionState::Live
    {
        return Err(ReviewedRemovalRefusal::Changed);
    }
    let current = reviewed_scan(&open.directory)?;
    let expected = group
        .scan
        .files()
        .iter()
        .filter(|file| !group.deleted.contains(file.name.as_str()))
        .collect::<Vec<_>>();
    if expected.len() != current.files().len()
        || expected.iter().zip(current.files()).any(|(a, b)| {
            a.name != b.name
                || a.size != b.size
                || a.sidecar.record != b.sidecar.record
                || a.sidecar.has_analysis_row != b.sidecar.has_analysis_row
                || group.scan.bound_entry(&a.name) != current.bound_entry(&b.name)
        })
    {
        return Err(ReviewedRemovalRefusal::Changed);
    }
    Ok(())
}

#[cfg(any(unix, windows))]
fn reviewed_candidates(
    scan: &crate::scan::CheckedSegment,
    policy: &Policy,
    target: &crate::Target,
    today: Date,
    now: Timestamp,
    purpose: DecisionPurpose,
) -> (Vec<ProvenRaw>, BTreeMap<String, String>) {
    let (empty, ordinary) = partition_empty_audio(scan.files().to_vec(), &ClosedHandlerSet);
    let decide = |side: &[FoundContent]| match crate::grouped::decide_side(
        side,
        &ClosedHandlerSet,
        &JournalMedia,
        policy,
        target,
        today,
        now,
        purpose,
    ) {
        SideDecision::NoMedia => SideOutcome::None,
        SideDecision::Kept(verdict) => SideOutcome::Policy(verdict),
        SideDecision::Unproven(blockers) => SideOutcome::Held(blockers),
        SideDecision::Eligible { proven, .. } => SideOutcome::Proved(proven),
    };
    let empty_decision = decide(&empty);
    let ordinary_decision = decide(&ordinary);
    let mut refusals = BTreeMap::new();
    record_side_refusal(&empty, &empty_decision, &mut refusals);
    record_side_refusal(&ordinary, &ordinary_decision, &mut refusals);
    (ready_union(empty_decision, ordinary_decision), refusals)
}

#[cfg(any(unix, windows))]
fn valid_reviewed_coordinates(marks: &[Mark]) -> bool {
    use crate::content::{ContentName, MediaClassifier};
    let plain = |s: &str| {
        !s.is_empty()
            && s != "."
            && s != ".."
            && !s.chars().any(|c| c.is_control() || c == '/' || c == '\\')
    };
    !marks.is_empty()
        && marks.iter().all(|mark| {
            // An offload mark without its archive offer has no backup proof
            // behind it; it must never fall through to the policy decision.
            (mark.class == RemovalClass::PolicyRawRelease
                || (mark.class == RemovalClass::OffloadRawRelease && mark.offload.is_some()))
                && mark.target.day.len() == 8
                && mark.target.day.bytes().all(|b| b.is_ascii_digit())
                && solstone_core_time::parse_day(&mark.target.day).is_some()
                && plain(&mark.target.stream)
                && plain(&mark.target.dir)
                && mark.proposal.names.iter().all(|name| {
                    plain(name)
                        && ContentName::new(name)
                            .is_some_and(|name| JournalMedia.is_owner_media(&name))
                })
        })
}

#[cfg(any(unix, windows))]
fn valid_reviewed_selection(marks: &[Mark]) -> bool {
    valid_reviewed_coordinates(marks) && marks.iter().all(|mark| mark.offload.is_none())
}

#[cfg(any(unix, windows))]
fn reviewed_admission(
    archive: Option<&crate::archive_approval::OwnedArchiveApprovalBatch>,
    execution: &ReviewedExecution,
) -> Result<(), ReviewedRemovalRefusal> {
    if let Some(archive) = archive {
        archive
            .revalidate_admission()
            .map_err(|_| ReviewedRemovalRefusal::ArchiveApproval)
    } else {
        execution
            .carrier
            .as_ref()
            .ok_or(ReviewedRemovalRefusal::Changed)?
            .revalidate()
            .map_err(ReviewedRemovalRefusal::Io)
    }
}

/// The same after something was removed, when only its books are left to write:
/// a stop or the time limit no longer refuses.
#[cfg(any(unix, windows))]
fn reviewed_custody(
    archive: Option<&crate::archive_approval::OwnedArchiveApprovalBatch>,
    execution: &ReviewedExecution,
) -> Result<(), ReviewedRemovalRefusal> {
    match archive {
        Some(archive) => archive
            .revalidate_custody()
            .map_err(|_| ReviewedRemovalRefusal::ArchiveApproval),
        None => reviewed_admission(None, execution),
    }
}

#[cfg(any(unix, windows))]
fn reviewed_archive_processing<'a>(
    archive: &crate::archive_approval::OwnedArchiveApprovalBatch,
    mark: &'a Mark,
    group: &ReviewedGroup,
    open: &OpenRecording,
    name: &str,
) -> Result<&'a crate::archive_proof::ArchiveFileProof, ReviewedRemovalRefusal> {
    if !archive.expected_marks().contains(mark) {
        return Err(ReviewedRemovalRefusal::InvalidSelection);
    }
    archive
        .revalidate_admission()
        .map_err(|_| ReviewedRemovalRefusal::ArchiveApproval)?;
    revalidate_reviewed_group(group, open)?;
    let offer = mark
        .offload
        .as_ref()
        .ok_or(ReviewedRemovalRefusal::InvalidSelection)?;
    let file = offer
        .proof
        .files
        .iter()
        .find(|file| file.name == name)
        .ok_or(ReviewedRemovalRefusal::InvalidSelection)?;
    let found = group
        .scan
        .files()
        .iter()
        .find(|file| file.name.as_str() == name)
        .ok_or(ReviewedRemovalRefusal::Changed)?;
    let processing = crate::archive_proof::AcceptedProcessingObservation::capture(
        &ClosedHandlerSet,
        &mark.target,
        &found.name,
        found.size,
        &found.sidecar,
    )
    .map_err(|_| ReviewedRemovalRefusal::Changed)?;
    if offer.proof.target != group.target
        || offer.proof.layout != group.layout
        || offer.proof.journal_id != archive.journal_root().identity().observation_id()
        || file.bytes != found.size
        || file.processing != processing
    {
        return Err(ReviewedRemovalRefusal::Changed);
    }
    Ok(file)
}

#[cfg(any(unix, windows))]
fn reviewed_archive_file(
    archive: &crate::archive_approval::OwnedArchiveApprovalBatch,
    mark: &Mark,
    group: &ReviewedGroup,
    open: &OpenRecording,
    name: &str,
) -> Result<(), ReviewedRemovalRefusal> {
    let file = reviewed_archive_processing(archive, mark, group, open, name)?;
    let (proven, observed) = group
        .files
        .get(name)
        .ok_or(ReviewedRemovalRefusal::Changed)?;
    if file.bytes != proven.size()
        || file.bytes != observed.digest.size
        || file.sha256 != observed.digest.sha256
    {
        return Err(ReviewedRemovalRefusal::Changed);
    }
    let offer = mark
        .offload
        .as_ref()
        .ok_or(ReviewedRemovalRefusal::InvalidSelection)?;
    let catalog = crate::archive_catalog::read_complete_catalog(archive.journal_root())
        .map_err(ReviewedRemovalRefusal::Catalog)?;
    if catalog.active_witness(&offer.proof, file).is_none() {
        return Err(ReviewedRemovalRefusal::Changed);
    }
    Ok(())
}

/// Only the retained current verifier can mint the ordinary-age exception.
#[cfg(any(unix, windows))]
pub(crate) struct ArchiveRelease<'a> {
    archive: &'a crate::archive_approval::OwnedArchiveApprovalBatch,
    register: &'a crate::mark_mutation::CheckedMarkGuard<'a>,
    policy: &'a ReviewedPolicy,
    group: &'a ReviewedGroup,
    open: &'a OpenRecording,
    mark: &'a Mark,
    name: &'a str,
    today: Date,
    now: Timestamp,
}

#[cfg(any(unix, windows))]
impl ArchiveRelease<'_> {
    pub(crate) fn revalidate(&self) -> Result<(), ReviewedRemovalRefusal> {
        self.register.revalidate()?;
        self.policy.revalidate()?;
        reviewed_archive_file(self.archive, self.mark, self.group, self.open, self.name)?;
        let current = reviewed_scan(&self.open.directory)?;
        let (ready, _) = reviewed_candidates(
            &current,
            &self.policy.policy,
            &self.group.target,
            self.today,
            self.now,
            DecisionPurpose::OffloadProposal,
        );
        if !ready.iter().any(|file| file.name() == self.name) {
            return Err(ReviewedRemovalRefusal::Changed);
        }
        Ok(())
    }
    pub(crate) fn into_parts(
        self,
    ) -> Result<
        (
            std::sync::Arc<solstone_core_journal_io::media::MediaDirectory>,
            ProvenRaw,
            solstone_core_journal_io::media::MediaObservation,
            String,
        ),
        ReviewedRemovalRefusal,
    > {
        let (proven, observed) = self
            .group
            .files
            .get(self.name)
            .cloned()
            .ok_or(ReviewedRemovalRefusal::Changed)?;
        Ok((
            self.open.directory.clone(),
            proven,
            observed,
            reviewed_relative(self.mark, self.name),
        ))
    }
}

/// Minted only by the current ordinary executor after its full retained checks.
#[cfg(any(unix, windows))]
pub(crate) struct OrdinaryRelease {
    source: std::sync::Arc<solstone_core_journal_io::media::MediaDirectory>,
    proven: ProvenRaw,
    observation: solstone_core_journal_io::media::MediaObservation,
}

#[cfg(any(unix, windows))]
impl OrdinaryRelease {
    pub(crate) fn into_parts(
        self,
    ) -> (
        std::sync::Arc<solstone_core_journal_io::media::MediaDirectory>,
        ProvenRaw,
        solstone_core_journal_io::media::MediaObservation,
    ) {
        (self.source, self.proven, self.observation)
    }
}

#[cfg(any(unix, windows))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReviewedCheckpoint {
    Hashed,
    BeforeRaw,
    BeforeNote,
    AfterRaw,
    BeforeBookkeeping,
    BeforeFinalCas,
}

#[cfg(any(unix, windows))]
fn execute_reviewed(
    checked: &crate::review_context::CheckedReviewContext,
    today: Date,
    now: Timestamp,
    execution: &mut ReviewedExecution,
) -> Result<(), ReviewedRemovalRefusal> {
    execute_reviewed_with(checked, today, now, execution, |_, _| {})
}

#[cfg(any(unix, windows))]
fn execute_reviewed_with(
    checked: &crate::review_context::CheckedReviewContext,
    today: Date,
    now: Timestamp,
    execution: &mut ReviewedExecution,
    checkpoint: impl FnMut(ReviewedCheckpoint, &Path),
) -> Result<(), ReviewedRemovalRefusal> {
    execute_reviewed_mode(checked, today, now, execution, None, checkpoint)
}

#[cfg(any(unix, windows))]
fn execute_reviewed_mode(
    checked: &crate::review_context::CheckedReviewContext,
    today: Date,
    now: Timestamp,
    execution: &mut ReviewedExecution,
    archive: Option<&crate::archive_approval::OwnedArchiveApprovalBatch>,
    mut checkpoint: impl FnMut(ReviewedCheckpoint, &Path),
) -> Result<(), ReviewedRemovalRefusal> {
    use crate::mark_mutation::CheckedMarkGuard;
    use solstone_core_journal_io::activity::ActivityLease;
    use solstone_core_journal_io::activity_obligations::{observe_obligations, observe_settled};
    use solstone_core_journal_io::media::{
        Cleanup, Confirmation, MediaStage, OriginalName, RemovalEffect, RootActivityCarrier,
    };
    use std::ffi::OsStr;
    use std::sync::Arc;

    if !valid_reviewed_coordinates(checked.marks())
        || (archive.is_none() && !valid_reviewed_selection(checked.marks()))
    {
        return Err(ReviewedRemovalRefusal::InvalidSelection);
    }
    let root = Arc::clone(checked.root_arc());
    let activity = if let Some(archive) = archive {
        if !Arc::ptr_eq(&root, archive.journal_root())
            || checked
                .marks()
                .iter()
                .filter(|m| m.offload.is_some())
                .ne(archive.expected_marks())
        {
            return Err(ReviewedRemovalRefusal::InvalidSelection);
        }
        archive
            .revalidate_admission()
            .map_err(|_| ReviewedRemovalRefusal::ArchiveApproval)?;
        Arc::clone(archive.activity())
    } else {
        let activity = ActivityLease::try_acquire(Arc::clone(&root))
            .map_err(ReviewedRemovalRefusal::Activity)?;
        // As at archive admission: first recover what an ended owner left
        // behind, then let the fresh census decide.
        crate::leftovers::clear_leftovers(&activity, &|| true)?;
        let obligations = observe_settled(|| observe_obligations(&root))
            .map_err(ReviewedRemovalRefusal::Census)?;
        if !obligations.entries().is_empty() {
            return Err(ReviewedRemovalRefusal::Obligations(obligations));
        }
        match RootActivityCarrier::prepare(Arc::clone(&activity)) {
            Ok(carrier) => execution.carrier = Some(carrier),
            Err(failure) => {
                execution.carrier_failure = Some(failure);
                return Err(ReviewedRemovalRefusal::CarrierPreparation);
            }
        }
        activity
    };
    let mut targets = Vec::new();
    for mark in checked.marks() {
        let target = (mark.target.clone(), reviewed_layout(mark));
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    let policy = ReviewedPolicy::capture(&root)?;
    // First every recording is checked, before anything is removed. Then each
    // is worked on by itself, and has to be what was checked.
    let mut groups = Vec::new();
    for (target, layout) in targets {
        groups.push(with_recording(&root, &target, layout, |open, commit| {
            let scan = reviewed_scan(&open.directory)?;
            let (mut ready, refusals) = reviewed_candidates(
                &scan,
                &policy.policy,
                &target,
                today,
                now,
                DecisionPurpose::PolicyRelease,
            );
            let policy_names = ready
                .iter()
                .map(|file| file.name().to_owned())
                .collect::<BTreeSet<_>>();
            let typed_names = checked
                .marks()
                .iter()
                .filter(|m| {
                    m.target == target && reviewed_layout(m) == layout && m.offload.is_some()
                })
                .flat_map(|m| m.proposal.names.iter().cloned())
                .collect::<BTreeSet<_>>();
            let (archive_ready, archive_refusals) = if archive.is_some() {
                reviewed_candidates(
                    &scan,
                    &policy.policy,
                    &target,
                    today,
                    now,
                    DecisionPurpose::OffloadProposal,
                )
            } else {
                (Vec::new(), BTreeMap::new())
            };
            for file in archive_ready
                .into_iter()
                .filter(|file| typed_names.contains(file.name()))
            {
                if !ready.iter().any(|prior| prior.name() == file.name()) {
                    ready.push(file);
                }
            }
            let desired = checked
                .marks()
                .iter()
                .filter(|m| m.target == target && reviewed_layout(m) == layout)
                .flat_map(|m| m.proposal.names.iter().cloned())
                .collect::<BTreeSet<_>>();
            let mut files = BTreeMap::new();
            for proven in ready.into_iter().filter(|p| desired.contains(p.name())) {
                let name = crate::content::ContentName::new(proven.name())
                    .ok_or(ReviewedRemovalRefusal::InvalidSelection)?;
                let entry = scan
                    .bound_entry(&name)
                    .ok_or(ReviewedRemovalRefusal::Changed)?;
                let before = open
                    .directory
                    .read_prefix(OsStr::new(proven.name()), 0)?
                    .ok_or(ReviewedRemovalRefusal::Changed)?;
                if before.entry != *entry {
                    return Err(ReviewedRemovalRefusal::Changed);
                }
                let observed = open
                    .directory
                    .observe_file(OsStr::new(proven.name()))?
                    .ok_or(ReviewedRemovalRefusal::Changed)?;
                let after = open
                    .directory
                    .read_prefix(OsStr::new(proven.name()), 0)?
                    .ok_or(ReviewedRemovalRefusal::Changed)?;
                if after.entry != *entry
                    || observed.identity != entry.identity
                    || observed.digest.size != proven.size()
                {
                    return Err(ReviewedRemovalRefusal::Changed);
                }
                checkpoint(
                    ReviewedCheckpoint::Hashed,
                    &open.directory.diagnostic_path().join(proven.name()),
                );
                files.insert(proven.name().to_owned(), (proven, observed));
            }
            let group = ReviewedGroup {
                target: target.clone(),
                layout,
                folders: open.folders(),
                scan,
                files,
                refusals,
                archive_refusals,
                policy_names,
                deleted: BTreeSet::new(),
            };
            revalidate_reviewed_group(&group, open)?;
            if let Some(archive) = archive {
                for mark in checked
                    .marks()
                    .iter()
                    .filter(|m| m.offload.is_some() && group.holds(m))
                {
                    for name in &mark.proposal.names {
                        if group.found(name) {
                            reviewed_archive_processing(archive, mark, &group, open, name)?;
                        }
                        if group.files.contains_key(name)
                            && !group.archive_refusals.contains_key(name)
                        {
                            reviewed_archive_file(archive, mark, &group, open, name)?;
                        }
                    }
                }
            }
            commit.revalidate()?;
            Ok(group)
        })?);
    }
    policy.revalidate()?;
    reviewed_admission(archive, execution)?;
    // The register's lock is held from here to the final write, so no answer
    // of the owner's lands between two recordings, or before what was removed
    // is off the list. Nothing waits for another lock meanwhile, except
    // shortly for a day's marker.
    let register = if let Some(archive) = archive {
        CheckedMarkGuard::acquire_archive(checked, archive)
    } else {
        CheckedMarkGuard::acquire(checked)
    }?;
    // From here on nothing leaves early: what was removed is always recorded.
    let mut rows = checked
        .marks()
        .iter()
        .map(|mark| TargetOutcome {
            target: mark.target.clone(),
            removed: Vec::new(),
            not_removed: Vec::new(),
            post_commit_failure: None,
        })
        .collect::<Vec<_>>();
    let mut tried: BTreeMap<(usize, String), Tried> = BTreeMap::new();
    let mut stop = false;
    // It stopped at one that's known to be gone or kept, so it only counts as
    // cut short when something was left behind it.
    let mut only_unrecorded = false;
    for (at, group) in groups.iter_mut().enumerate() {
        let asked = checked
            .marks()
            .iter()
            .enumerate()
            .filter(|(_, mark)| group.holds(mark))
            .collect::<Vec<_>>();
        let mut refused = false;
        // Its log can't take a line, so nothing of it that an offload names is
        // removed. The other recordings are.
        let mut unnoted = false;
        if !stop
            && asked.iter().any(|(_, mark)| {
                mark.proposal
                    .names
                    .iter()
                    .any(|name| group.removable(mark, name).is_ok())
            })
        {
            let (target, layout) = (group.target.clone(), group.layout);
            let worked = with_recording(&root, &target, layout, |open, _commit| {
                if open.folders() != group.folders {
                    return Err(ReviewedRemovalRefusal::Changed);
                }
                for (row, mark) in &asked {
                    for name in &mark.proposal.names {
                        let key = (at, name.clone());
                        if tried.contains_key(&key) {
                            continue;
                        }
                        let Ok((proven, observed)) = group.removable(mark, name) else {
                            continue;
                        };
                        let path = open.directory.diagnostic_path().join(name);
                        checkpoint(ReviewedCheckpoint::BeforeRaw, &path);
                        register.revalidate()?;
                        policy.revalidate()?;
                        reviewed_admission(archive, execution)?;
                        revalidate_reviewed_group(group, open)?;
                        let release = if mark.offload.is_some() {
                            let release = ArchiveRelease {
                                archive: archive.ok_or(ReviewedRemovalRefusal::InvalidSelection)?,
                                register: &register,
                                policy: &policy,
                                group,
                                open,
                                mark,
                                name,
                                today,
                                now,
                            };
                            release.revalidate()?;
                            Some(release)
                        } else {
                            None
                        };
                        checkpoint(ReviewedCheckpoint::BeforeNote, &path);
                        match note_offloading(&root, open, &group.relative(), &asked, name, now) {
                            Ok(()) => {}
                            Err(unsaved) if unsaved.began => {
                                return Err(ReviewedRemovalRefusal::Io(unsaved.error));
                            }
                            Err(unsaved) => {
                                log::warn!("{}: {}", path.display(), unsaved.error);
                                unnoted = true;
                                return Ok(());
                            }
                        }
                        let stage = match MediaStage::create(
                            Arc::clone(&open.parent),
                            Arc::clone(&activity),
                        ) {
                            Ok(stage) => stage,
                            Err(failure) => {
                                let staged = failure
                                    .owned
                                    .as_ref()
                                    .map(|stage| reviewed_stage_rel(&root, stage));
                                tried.insert(
                                    key,
                                    Tried {
                                        row: *row,
                                        attempt: Attempt::Folder(execution.stage_failures.len()),
                                        outcome: Some(Err(reviewed_not_removed(
                                            mark,
                                            name,
                                            &review_uncertain(),
                                            staged,
                                        ))),
                                    },
                                );
                                execution.stage_failures.push(failure);
                                stop = true;
                                return Ok(());
                            }
                        };
                        let released = match release {
                            Some(release) => {
                                match crate::door::release_reviewed_archive(release, stage) {
                                    Ok(released) => released,
                                    Err(failure) => {
                                        tried.insert(
                                            key,
                                            Tried {
                                                row: *row,
                                                attempt: Attempt::Folder(
                                                    execution.stage_failures.len(),
                                                ),
                                                outcome: Some(Err(reviewed_not_removed(
                                                    mark,
                                                    name,
                                                    REVIEW_REFUSED,
                                                    None,
                                                ))),
                                            },
                                        );
                                        execution.refusal = Some(failure.reason);
                                        execution.stage_failures.push(
                                            solstone_core_journal_io::media::OwnedMediaFailure {
                                                error: std::io::Error::other(REVIEW_REFUSED),
                                                owned: Some(failure.stage),
                                            },
                                        );
                                        stop = true;
                                        return Ok(());
                                    }
                                }
                            }
                            None => crate::door::release_reviewed_ordinary(
                                OrdinaryRelease {
                                    source: Arc::clone(&open.directory),
                                    proven: proven.clone(),
                                    observation: observed.clone(),
                                },
                                stage,
                            ),
                        };
                        let mut attempt = ReviewedFileRemoval {
                            relative: reviewed_relative(mark, name),
                            class: mark.class,
                            native: ReviewedNative::Open(Box::new(released.native)),
                            #[cfg(unix)]
                            append: None,
                            #[cfg(unix)]
                            marker: None,
                            binding: None,
                            settled: false,
                        };
                        if released.removed.is_some() {
                            group.deleted.insert(name.clone());
                        }
                        let receipt = attempt.native.receipt();
                        let staged = (receipt.cleanup != Cleanup::Complete)
                            .then(|| reviewed_stage_path(&attempt.native))
                            .flatten();
                        checkpoint(ReviewedCheckpoint::AfterRaw, &path);
                        checkpoint(ReviewedCheckpoint::BeforeBookkeeping, root.canonical_path());
                        if receipt.effect == RemovalEffect::Deleted
                            && receipt.original_name == OriginalName::Absent
                            && receipt.claim_confirmation == Confirmation::Confirmed
                        {
                            reviewed_bookkeeping(&root, group, open, name, now, &mut attempt);
                        }
                        // One that's over keeps its receipt only. Anything
                        // else keeps all it owns, and is the last one tried.
                        if attempt.settled && attempt.native.receipt().cleanup == Cleanup::Complete
                        {
                            attempt.native =
                                ReviewedNative::Settled(Box::new(attempt.native.into_receipt()));
                        } else {
                            let receipt = attempt.native.receipt();
                            only_unrecorded = receipt.cleanup == Cleanup::Complete
                                && match receipt.effect {
                                    RemovalEffect::NotClaimed => {
                                        receipt.original_name != OriginalName::Unverified
                                    }
                                    RemovalEffect::Deleted => released.removed.is_some(),
                                    _ => false,
                                };
                            stop = true;
                        }
                        tried.insert(
                            key,
                            Tried {
                                row: *row,
                                attempt: Attempt::Removal(execution.attempts.len()),
                                outcome: Some(released.removed.ok_or_else(|| {
                                    reviewed_not_removed(mark, name, &review_uncertain(), staged)
                                })),
                            },
                        );
                        execution.attempts.push(attempt);
                        if stop {
                            return Ok(());
                        }
                    }
                }
                Ok(())
            });
            if let Err(error) = worked {
                execution.refusal = Some(error);
                refused = true;
                stop = true;
            }
        }
        // Rows that share a recording share its one removal, and each still
        // says what became of every file it names.
        for (index, mark) in &asked {
            let Some(row) = rows.get_mut(*index) else {
                continue;
            };
            for name in &mark.proposal.names {
                if let Some(tried) = tried.get_mut(&(at, name.clone())) {
                    if tried.row == *index {
                        match tried.outcome.take() {
                            Some(Ok(removed)) => row.removed.push(removed),
                            Some(Err(left)) => row.not_removed.push(left),
                            None => {}
                        }
                    }
                    continue;
                }
                if !group.found(name) {
                    execution.already_gone.push(reviewed_relative(mark, name));
                }
                let reason = match group.removable(mark, name) {
                    Err(reason) => reason,
                    Ok(_) if unnoted => REVIEW_REFUSED,
                    // The one the run stopped at, then the ones after it.
                    Ok(_) if std::mem::take(&mut refused) => REVIEW_REFUSED,
                    Ok(_) => {
                        only_unrecorded = false;
                        REVIEW_HALTED
                    }
                };
                row.not_removed
                    .push(reviewed_not_removed(mark, name, reason, None));
            }
        }
    }
    // All overlapping rows share the single physical operation's settlement facts.
    let mut plans = Vec::new();
    for (mark, row) in checked.marks().iter().zip(&mut rows) {
        let Some((at, group)) = groups
            .iter()
            .enumerate()
            .find(|(_, group)| group.holds(mark))
        else {
            continue;
        };
        let mut complete = true;
        let mut failed = false;
        let mut staged = None;
        let mut remaining = Vec::new();
        for name in &mark.proposal.names {
            let attempt = match tried.get(&(at, name.clone())).map(|tried| tried.attempt) {
                Some(Attempt::Removal(index)) => execution.attempts.get(index),
                Some(Attempt::Folder(index)) => {
                    complete = false;
                    remaining.push(name.clone());
                    failed = true;
                    staged = execution
                        .stage_failures
                        .get(index)
                        .and_then(|f| f.owned.as_ref())
                        .map(|stage| reviewed_stage_rel(&root, stage));
                    continue;
                }
                None => {
                    if group.found(name) {
                        complete = false;
                        remaining.push(name.clone());
                    }
                    continue;
                }
            };
            if let Some(attempt) = attempt
                && attempt.settled
                && attempt.native.receipt().cleanup == Cleanup::Complete
            {
                continue;
            }
            complete = false;
            remaining.push(name.clone());
            let Some(attempt) = attempt else {
                continue;
            };
            let receipt = attempt.native.receipt();
            if receipt.cleanup != Cleanup::Complete {
                failed = true;
                if staged.is_none() {
                    staged = reviewed_stage_path(&attempt.native);
                }
            }
            if !attempt.settled {
                if receipt.effect != RemovalEffect::NotClaimed {
                    failed = true;
                }
                if receipt.effect == RemovalEffect::Deleted {
                    row.post_commit_failure = Some(crate::receipt::PostCommitFailure {
                        entry: attempt.relative.clone(),
                        reason: REVIEW_POST_COMMIT.to_owned(),
                    });
                } else if !row
                    .not_removed
                    .iter()
                    .any(|item| item.entry == attempt.relative)
                {
                    row.not_removed.push(reviewed_not_removed(
                        mark,
                        name,
                        &review_uncertain(),
                        reviewed_stage_path(&attempt.native),
                    ));
                }
            }
        }
        let plan = if failed {
            Some(PlannedMarkMutation::failure(
                mark,
                Failure {
                    at: solstone_core_time::utc_z(now, solstone_core_time::Precision::Secs),
                    reason: review_uncertain(),
                    staged,
                },
            ))
        } else if complete {
            Some(PlannedMarkMutation::resolve(mark))
        } else if mark.offload.is_some() && remaining != mark.proposal.names {
            Some(PlannedMarkMutation::remainder(mark, &remaining))
        } else {
            None
        };
        match plan {
            Some(Ok(plan)) => plans.push(plan),
            // Its row stays on the list, and the others are still written.
            Some(Err(error)) => {
                reviewed_mark_unsaved(row);
                execution.refusal = Some(ReviewedRemovalRefusal::Mutation(
                    crate::mark_mutation::BoundMutationRefusal::Review(
                        crate::review_context::ReviewRefusal::Register(error),
                    ),
                ));
            }
            None => {}
        }
    }
    execution.outcome.targets = rows;
    checkpoint(ReviewedCheckpoint::BeforeFinalCas, root.canonical_path());
    let final_check = policy.revalidate().and_then(|()| {
        if tried.is_empty() {
            reviewed_admission(archive, execution)
        } else {
            reviewed_custody(archive, execution)
        }
    });
    if let Err(error) = final_check {
        reviewed_mark_unsaved_deletions(&mut execution.outcome);
        return Err(error);
    }
    execution.mutation = Some(if tried.is_empty() {
        register.publish(&plans)
    } else {
        register.publish_removed(&plans)
    });
    if !matches!(
        execution.mutation.as_ref(),
        Some(Ok(crate::mark_mutation::BoundMutationOutcome::Published(_)
            | crate::mark_mutation::BoundMutationOutcome::Unchanged(_)))
    ) {
        reviewed_mark_unsaved_deletions(&mut execution.outcome);
    }
    if stop && !only_unrecorded {
        execution.outcome.halted = Some(RunHalt {
            reason: REVIEW_HALTED.to_owned(),
        });
    }
    Ok(())
}

/// An original the run tried to remove: for which row, and what came of it.
#[cfg(any(unix, windows))]
struct Tried {
    row: usize,
    attempt: Attempt,
    outcome: Option<Result<crate::receipt::RemovedPath, NotRemoved>>,
}

/// Where the run keeps what it knows about one: among its attempts, or among
/// the folders that failed before one.
#[cfg(any(unix, windows))]
#[derive(Clone, Copy)]
enum Attempt {
    Removal(usize),
    Folder(usize),
}

#[cfg(any(unix, windows))]
fn reviewed_stage_rel(
    root: &solstone_core_journal_io::JournalRoot,
    stage: &solstone_core_journal_io::media::MediaStage,
) -> String {
    journal_rel(
        stage
            .diagnostic_path()
            .strip_prefix(root.canonical_path())
            .unwrap_or_else(|_| Path::new("")),
    )
}

#[cfg(any(unix, windows))]
fn reviewed_not_removed(
    mark: &Mark,
    name: &str,
    reason: &str,
    staged: Option<String>,
) -> NotRemoved {
    NotRemoved {
        entry: reviewed_relative(mark, name),
        reason: reason.to_owned(),
        staged,
    }
}

#[cfg(any(unix, windows))]
fn reviewed_stage_path(removal: &ReviewedNative) -> Option<String> {
    let stage = removal.stage_observation()?;
    let mut parts = stage.parent_relative.clone();
    parts.push(stage.directory_name.clone());
    Some(parts.join("/"))
}

// A staged path is a journal coordinate, `/`-separated on every platform as
// the rest of the retention door writes it; Windows would otherwise spell it
// with backslashes.
#[cfg(any(unix, windows))]
fn journal_rel(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(unix)]
fn reviewed_bookkeeping(
    root: &std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    group: &ReviewedGroup,
    open: &OpenRecording,
    name: &str,
    now: Timestamp,
    attempt: &mut ReviewedFileRemoval,
) {
    use solstone_core_journal_io::media::Durability;
    use std::ffi::OsStr;
    let relative = group.relative();
    let bindings = || -> std::io::Result<()> {
        root.revalidate_canonical_binding()
            .map_err(std::io::Error::other)?;
        open.directory.revalidate()?;
        open.events.revalidate().map_err(std::io::Error::other)?;
        open.health.revalidate().map_err(std::io::Error::other)?;
        let events = solstone_core_journal_io::FlatDirectory::open(root, Path::new(&relative))
            .map_err(std::io::Error::other)?;
        let health = solstone_core_journal_io::FlatDirectory::open(
            root,
            Path::new(&crate::layout::day_health_rel(&group.target.day)),
        )
        .map_err(std::io::Error::other)?;
        if events.identity() != open.events.identity()
            || health.identity() != open.health.identity()
        {
            return Err(std::io::Error::other("removal bookkeeping binding changed"));
        }
        Ok(())
    };
    if let Err(error) = bindings() {
        attempt.binding = Some(error);
        return;
    }
    let class = match attempt.class {
        RemovalClass::PolicyRawRelease => RawReleaseClass::Policy,
        _ => RawReleaseClass::Offload,
    };
    let mut extra = serde_json::Map::new();
    extra.insert(
        "name".to_owned(),
        serde_json::Value::String(name.to_owned()),
    );
    extra.insert(
        "class".to_owned(),
        serde_json::Value::String(class.tag().to_owned()),
    );
    let event = solstone_core_callosum::CallosumEnvelope {
        tract: "retention".to_owned(),
        event: "original_deleted".to_owned(),
        ts: Some(now.as_millisecond()),
        extra,
    };
    attempt.append = Some(solstone_core_journal_io::append::append_jsonl_bound(
        &open.events,
        OsStr::new("events.jsonl"),
        &event,
    ));
    attempt.marker = Some(
        solstone_core_journal_io::health_marker::bump_stream_marker_bound(
            &open.health,
            LockOptions {
                timeout: REVIEW_MARKER_WAIT,
                ..LockOptions::default()
            },
        ),
    );
    attempt.binding = bindings().err();
    let native = attempt.native.receipt();
    let native_settled = native.source_durability == Durability::Synced
        && native.claim_durability == Durability::Synced;
    let append_settled = attempt.append.as_ref().is_some_and(append_settled);
    let marker_settled = attempt.marker.as_ref().is_some_and(|m| match m {
        Ok(m) => {
            matches!(
                m.publication(),
                solstone_core_journal_io::BoundAtomicOutcome::Published { .. }
            ) && m.binding_error().is_none()
                && m.lock_error().is_none()
        }
        Err(_) => false,
    });
    attempt.settled =
        native_settled && append_settled && marker_settled && attempt.binding.is_none();
}

/// A line that a recording's log didn't take.
#[cfg(any(unix, windows))]
struct Unsaved {
    /// Whether writing had begun. When it hadn't, the log is as it was.
    began: bool,
    error: std::io::Error,
}

/// Before the original `name` is removed, say in its recording's log which
/// uploads of it an approved offload is about to depend on. From then on each
/// may be the only copy, whatever stops the removal or its own record: a mark
/// of any other kind may be the one that does the removing.
///
/// An offer can outlive the recording it was made for, and another can be in
/// its place by now. The upload is then not of this one, so the file stays.
#[cfg(any(unix, windows))]
fn note_offloading(
    root: &std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    open: &OpenRecording,
    relative: &str,
    approved: &[(usize, &Mark)],
    name: &str,
    now: Timestamp,
) -> Result<(), Unsaved> {
    let uploads = approved
        .iter()
        .filter_map(|(_, mark)| mark.offload.as_ref())
        .flat_map(|offer| {
            let files = offer.proof.files.iter().filter(|file| file.name == name);
            files.map(|file| (offer.proof.manifest_id.clone(), file.witness_id.clone()))
        })
        .collect::<BTreeSet<_>>();
    let log = crate::let_go::RecordingLog::read(root, relative);
    if !uploads
        .iter()
        .all(|(manifest_id, witness_id)| log.may_serve(name, manifest_id, witness_id))
    {
        return Err(Unsaved {
            began: false,
            error: std::io::Error::other("its offered upload isn't one of this recording"),
        });
    }
    for (manifest_id, witness_id) in uploads {
        let mut extra = serde_json::Map::new();
        for (field, value) in [
            ("name", name.to_owned()),
            ("manifest_id", manifest_id),
            ("witness_id", witness_id),
        ] {
            extra.insert(field.to_owned(), serde_json::Value::String(value));
        }
        let event = solstone_core_callosum::CallosumEnvelope {
            tract: "retention".to_owned(),
            event: crate::original_deletion::ORIGINAL_OFFLOADING_EVENT.to_owned(),
            ts: Some(now.as_millisecond()),
            extra,
        };
        append_before_removal(open, relative, &event)?;
    }
    Ok(())
}

/// Append `event` as the line about a removal is, before one.
#[cfg(unix)]
fn append_before_removal(
    open: &OpenRecording,
    relative: &str,
    event: &solstone_core_callosum::CallosumEnvelope,
) -> Result<(), Unsaved> {
    let receipt = solstone_core_journal_io::append::append_jsonl_bound(
        &open.events,
        std::ffi::OsStr::new("events.jsonl"),
        event,
    );
    if append_settled(&receipt) {
        return Ok(());
    }
    let cause = receipt
        .failures()
        .first()
        .map_or_else(|| "not confirmed".to_owned(), ToString::to_string);
    Err(Unsaved {
        began: receipt.effect()
            != solstone_core_journal_io::append::BoundAppendEffect::NotAttempted,
        error: std::io::Error::other(format!("{relative}: events.jsonl: {cause}")),
    })
}

#[cfg(unix)]
fn append_settled(receipt: &solstone_core_journal_io::append::BoundAppendReceipt) -> bool {
    use solstone_core_journal_io::append::{BoundAppendConfirmation, BoundAppendDurability};
    receipt.confirmation() == BoundAppendConfirmation::Confirmed
        && receipt.file_durability() == BoundAppendDurability::Synced
        && receipt.parent_durability() == BoundAppendDurability::Synced
        && receipt.failures().is_empty()
}

/// Append `event` as the line about a removal is, before one.
#[cfg(windows)]
fn append_before_removal(
    open: &OpenRecording,
    relative: &str,
    event: &solstone_core_callosum::CallosumEnvelope,
) -> Result<(), Unsaved> {
    append_windows_removal_event(&open.events, open.directory.diagnostic_path(), event).map_err(
        |unsaved| Unsaved {
            error: std::io::Error::other(format!("{relative}: events.jsonl: {}", unsaved.error)),
            ..unsaved
        },
    )
}

#[cfg(windows)]
fn append_windows_removal_event(
    parent: &solstone_core_journal_io::WindowsFlatDirectory,
    diagnostic: &Path,
    event: &solstone_core_callosum::CallosumEnvelope,
) -> Result<(), Unsaved> {
    use std::io::{Read, Seek, SeekFrom, Write};

    let opened = || -> std::io::Result<(std::fs::File, Vec<u8>)> {
        let mut contents = serde_json::to_vec(event).map_err(std::io::Error::other)?;
        contents.push(b'\n');
        parent.revalidate_bound().map_err(std::io::Error::other)?;
        let mut file =
            solstone_core_journal_io::windows_sync_dir::create_or_open_windows_append_file_bound(
                parent,
                std::ffi::OsStr::new("events.jsonl"),
                diagnostic,
            )
            .map_err(std::io::Error::other)?;
        if file.seek(SeekFrom::End(0))? != 0 {
            file.seek(SeekFrom::End(-1))?;
            let mut tail = [0];
            file.read_exact(&mut tail)?;
            if tail != *b"\n" {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "removal event log has an unfinished record",
                ));
            }
        }
        parent.revalidate_bound().map_err(std::io::Error::other)?;
        Ok((file, contents))
    };
    let (mut file, contents) = opened().map_err(|error| Unsaved {
        began: false,
        error,
    })?;
    file.write_all(&contents)
        .and_then(|()| file.sync_all())
        .and_then(|()| parent.revalidate_bound().map_err(std::io::Error::other))
        .map_err(|error| Unsaved { began: true, error })
}

#[cfg(windows)]
fn reviewed_bookkeeping(
    root: &std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    group: &ReviewedGroup,
    open: &OpenRecording,
    name: &str,
    now: Timestamp,
    attempt: &mut ReviewedFileRemoval,
) {
    use solstone_core_journal_io::media::{
        Confirmation, Durability, OriginalName, RemovalEffect, RemovalPhase,
    };
    use solstone_core_journal_io::{
        DetailedAtomicOutcome, HealthMarker, acquire_existing_parent_lock_bound,
        atomic_replace_detailed_bound, read_windows_observed_file_bounded,
    };
    use std::ffi::OsStr;

    let relative = group.relative();
    let bindings = || -> std::io::Result<()> {
        root.revalidate_canonical_binding()
            .map_err(std::io::Error::other)?;
        open.directory.revalidate()?;
        open.events
            .revalidate_bound()
            .map_err(std::io::Error::other)?;
        open.health
            .revalidate_bound()
            .map_err(std::io::Error::other)?;
        let events = open_windows_directory_path(root, Path::new(&relative))
            .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
        let health = open_windows_directory_path(
            root,
            Path::new(&crate::layout::day_health_rel(&group.target.day)),
        )
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
        if events.object_identity() != open.events.object_identity()
            || health.object_identity() != open.health.object_identity()
        {
            return Err(std::io::Error::other("removal bookkeeping binding changed"));
        }
        Ok(())
    };

    if let Err(error) = bindings() {
        attempt.binding = Some(error);
        return;
    }

    let class = match attempt.class {
        RemovalClass::PolicyRawRelease => RawReleaseClass::Policy,
        _ => RawReleaseClass::Offload,
    };
    let mut extra = serde_json::Map::new();
    extra.insert(
        "name".to_owned(),
        serde_json::Value::String(name.to_owned()),
    );
    extra.insert(
        "class".to_owned(),
        serde_json::Value::String(class.tag().to_owned()),
    );
    let event = solstone_core_callosum::CallosumEnvelope {
        tract: "retention".to_owned(),
        event: "original_deleted".to_owned(),
        ts: Some(now.as_millisecond()),
        extra,
    };

    let append_result =
        append_windows_removal_event(&open.events, &root.canonical_path().join(&relative), &event);

    let bump_marker = || -> Result<bool, std::io::Error> {
        let lock_name = OsStr::new("stream.updated.lock");
        let lock = acquire_existing_parent_lock_bound(
            &open.health,
            lock_name,
            REVIEW_MARKER_WAIT,
            LockOptions::default().poll_interval,
        )
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
        open.health
            .revalidate_bound()
            .map_err(std::io::Error::other)?;
        lock.revalidate_bound(&open.health, lock_name)
            .map_err(|e| std::io::Error::other(format!("{e:?}")))?;

        let observed = read_windows_observed_file_bounded(
            &open.health,
            OsStr::new("stream.updated"),
            1024 * 1024,
        )
        .map_err(std::io::Error::other)?;
        let (generation, fingerprint) = match observed {
            None => (0, None),
            Some(observed) if observed.bytes.is_empty() => (0, None),
            Some(observed) => {
                let marker = serde_json::from_slice::<HealthMarker>(&observed.bytes)
                    .map_err(std::io::Error::other)?;
                if marker.version != 1 {
                    return Err(std::io::Error::other("unexpected marker version"));
                }
                (marker.generation, marker.fingerprint)
            }
        };
        let generation = generation
            .checked_add(1)
            .ok_or_else(|| std::io::Error::other("marker generation overflow"))?;
        let marker = HealthMarker {
            version: 1,
            generation,
            fingerprint,
        };
        let contents = serde_json::to_vec(&marker).map_err(std::io::Error::other)?;
        open.health
            .revalidate_bound()
            .map_err(std::io::Error::other)?;
        lock.revalidate_bound(&open.health, lock_name)
            .map_err(|e| std::io::Error::other(format!("{e:?}")))?;

        let publication = atomic_replace_detailed_bound(
            &open.health,
            &lock,
            OsStr::new("stream.updated"),
            &contents,
            0o600,
        );
        let confirmed = matches!(publication, Ok(DetailedAtomicOutcome::Published));
        let bound = open.health.revalidate_bound().is_ok()
            && lock.revalidate_bound(&open.health, lock_name).is_ok();
        Ok(confirmed && bound)
    };

    let marker_published = bump_marker().unwrap_or(false);

    attempt.binding = bindings().err();
    let native = attempt.native.receipt();
    attempt.settled = native.effect == RemovalEffect::Deleted
        && native.original_name == OriginalName::Absent
        && native.claim_confirmation == Confirmation::Confirmed
        && (native.source_durability == Durability::Synced
            || native.source_durability == Durability::Unproven)
        && (native.claim_durability == Durability::Synced
            || native.claim_durability == Durability::Unproven)
        && native
            .failures
            .iter()
            .all(|failure| failure.phase == RemovalPhase::Cleanup)
        && append_result.is_ok()
        && marker_published
        && attempt.binding.is_none();
}

#[cfg(all(test, unix, feature = "full-tests"))]
#[path = "../tests/support/reviewed_removal.rs"]
pub(crate) mod reviewed_tests;

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test setup and assertions use concise infallible helpers"
)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;
    use crate::marks::{Proposal, RemovalClass, decline, preflight, reconcile};
    use crate::policy::policy_from_retention;
    use serde_json::json;

    #[test]
    #[cfg(any(unix, windows))]
    fn staged_paths_are_slash_separated_on_every_platform() {
        let native = Path::new("20260805")
            .join("field.audio")
            .join(".070000_17.removing");
        assert_eq!(
            journal_rel(&native),
            "20260805/field.audio/.070000_17.removing"
        );
    }

    #[test]
    #[cfg(windows)]
    fn removal_events_preserve_linked_and_unfinished_files() {
        use solstone_core_journal_io::{JournalRoot, open_windows_flat_directory_bound};
        use std::{ffi::OsStr, sync::Arc};

        let event = solstone_core_callosum::CallosumEnvelope {
            tract: "retention".to_owned(),
            event: "original_deleted".to_owned(),
            ts: Some(1),
            extra: serde_json::Map::new(),
        };
        for (initial, linked, allowed) in [
            (b"".as_slice(), false, true),
            (b"{}\n".as_slice(), false, true),
            (b"{unfinished".as_slice(), false, false),
            (b"owner's other file\n".as_slice(), true, false),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let directory = journal.path().join("segment");
            fs::create_dir(&directory).unwrap();
            let path = directory.join("events.jsonl");
            let other = journal.path().join("other");
            fs::write(&path, initial).unwrap();
            if linked {
                fs::hard_link(&path, &other).unwrap();
            }
            let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
            let parent = open_windows_flat_directory_bound(
                root.as_ref(),
                OsStr::new("segment"),
                root.canonical_path(),
            )
            .unwrap()
            .unwrap();
            let result = append_windows_removal_event(&parent, &directory, &event);
            assert_eq!(
                result.is_ok(),
                allowed,
                "linked={linked} initial={initial:?}"
            );
            let bytes = fs::read(&path).unwrap();
            if allowed {
                assert!(bytes.starts_with(initial));
                let appended: solstone_core_callosum::CallosumEnvelope =
                    serde_json::from_slice(&bytes[initial.len()..]).unwrap();
                assert_eq!(appended.event, event.event);
            } else {
                assert_eq!(bytes, initial);
            }
            if linked {
                assert_eq!(fs::read(other).unwrap(), initial);
            }
        }
    }

    #[test]
    fn a_mark_declined_after_preflight_is_not_unlinked() {
        let journal = tempfile::tempdir().unwrap();
        let target = crate::Target {
            day: "20260701".to_owned(),
            stream: "field.audio".to_owned(),
            dir: "070000_17".to_owned(),
        };
        let segment = journal.path().join(crate::layout::segment_rel(
            &target.day,
            &target.stream,
            &target.dir,
        ));
        fs::create_dir_all(&segment).unwrap();
        let raw = segment.join("audio.flac");
        fs::write(&raw, b"the owner's originals").unwrap();
        let proposal = Proposal {
            bytes: 1,
            reason: "test approval".to_owned(),
            names: vec!["audio.flac".to_owned()],
        };
        let register = reconcile(
            journal.path(),
            RemovalClass::PolicyRawRelease,
            &[(target.clone(), proposal.clone())],
            crate::marks::mark_at("first"),
        )
        .unwrap();
        let id = register.marks.keys().next().unwrap().clone();
        let marks = preflight(journal.path(), std::slice::from_ref(&id)).unwrap();
        decline(journal.path(), &id).unwrap();
        let policy = Policy {
            default_rule: crate::Rule {
                anchor: crate::Anchor::Captured,
                period: Some(crate::Days(1)),
                priority: 0,
            },
            enabled: true,
            ..Policy::default()
        };
        let today = jiff::civil::date(2026, 8, 6);
        let now = "2026-08-06T00:00:00Z".parse::<Timestamp>().unwrap();
        let mut register_errors = Vec::new();
        let outcome = remove_marked(
            journal.path(),
            &marks,
            &policy,
            today,
            now,
            &mut register_errors,
        );

        assert!(raw.exists());
        assert!(register_errors.is_empty());
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed, Vec::new());
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert_eq!(
            outcome.targets[0].not_removed[0].reason,
            NO_LONGER_ON_REMOVAL_LIST
        );
    }

    fn target() -> crate::Target {
        crate::Target {
            day: "20260701".to_owned(),
            stream: "field.audio".to_owned(),
            dir: "070000_17".to_owned(),
        }
    }

    fn keep_journal_product_policy() -> Policy {
        policy_from_retention(json!({"raw_media": "keep"}).as_object().unwrap())
    }

    fn seed_empty_audio(journal: &Path, target: &crate::Target) -> std::path::PathBuf {
        let segment = journal.join(crate::layout::segment_rel(
            &target.day,
            &target.stream,
            &target.dir,
        ));
        fs::create_dir_all(&segment).unwrap();
        let raw = b"raw";
        fs::write(segment.join("audio.flac"), raw).unwrap();
        let header = json!({
            "segment": &target.dir,
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "empty",
                "reason_code": "no_decodable_audio",
                "handler": "transcribe",
                "attempted_at": "2026-07-01T00:00:00Z",
                "input_size": raw.len(),
            }
        });
        fs::write(segment.join("audio.jsonl"), format!("{header}\n")).unwrap();
        segment
    }

    fn seed_analyzed_sibling(segment: &Path, name: &str) {
        let raw = b"sibling";
        fs::write(segment.join(name), raw).unwrap();
        let stem = name.rsplit_once('.').unwrap().0;
        let header = json!({
            "segment": "070000_17",
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "analyzed",
                "reason_code": "ok",
                "handler": "transcribe",
                "attempted_at": "2026-07-01T00:00:00Z",
                "input_size": raw.len(),
            }
        });
        fs::write(
            segment.join(format!("{stem}.jsonl")),
            format!("{header}\n{{\"start\":0.0,\"text\":\"x\"}}\n"),
        )
        .unwrap();
    }

    fn approve(
        journal: &Path,
        names: Vec<String>,
        policy: &Policy,
    ) -> (crate::Outcome, Vec<String>) {
        let target = target();
        let proposal = Proposal {
            bytes: 1,
            reason: "test approval".to_owned(),
            names,
        };
        let register = reconcile(
            journal,
            RemovalClass::PolicyRawRelease,
            &[(target, proposal)],
            crate::marks::mark_at("first"),
        )
        .unwrap();
        let id = register.marks.keys().next().unwrap().clone();
        let marks = preflight(journal, std::slice::from_ref(&id)).unwrap();
        let today = jiff::civil::date(2026, 8, 6);
        let now = "2026-08-06T00:00:00Z".parse::<Timestamp>().unwrap();
        let mut register_errors = Vec::new();
        let outcome = remove_marked(journal, &marks, policy, today, now, &mut register_errors);
        (outcome, register_errors)
    }

    #[test]
    fn an_unnamed_ordinary_sibling_does_not_block_or_appear_on_an_empty_audio_mark() {
        let journal = tempfile::tempdir().unwrap();
        let target = target();
        let segment = seed_empty_audio(journal.path(), &target);
        seed_analyzed_sibling(&segment, "extra.flac");
        let audio = segment.join("audio.flac");
        let extra = segment.join("extra.flac");
        let policy = keep_journal_product_policy();
        let (outcome, register_errors) =
            approve(journal.path(), vec!["audio.flac".to_owned()], &policy);

        assert!(!audio.exists());
        assert!(extra.exists());
        assert!(register_errors.is_empty());
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert!(
            outcome.targets[0].removed[0]
                .as_str()
                .ends_with("audio.flac")
        );
        assert_eq!(outcome.targets[0].not_removed, Vec::new());
    }

    #[test]
    fn a_mark_naming_both_sides_releases_only_the_eligible_file() {
        let journal = tempfile::tempdir().unwrap();
        let target = target();
        let segment = seed_empty_audio(journal.path(), &target);
        seed_analyzed_sibling(&segment, "extra.flac");
        let audio = segment.join("audio.flac");
        let extra = segment.join("extra.flac");
        let policy = keep_journal_product_policy();
        let (outcome, register_errors) = approve(
            journal.path(),
            vec!["audio.flac".to_owned(), "extra.flac".to_owned()],
            &policy,
        );

        assert!(!audio.exists());
        assert!(extra.exists());
        assert!(register_errors.is_empty());
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert!(
            outcome.targets[0].removed[0]
                .as_str()
                .ends_with("audio.flac")
        );
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert!(
            outcome.targets[0].not_removed[0]
                .entry
                .ends_with("extra.flac")
        );
        assert_eq!(outcome.targets[0].not_removed[0].reason, KEPT_FOREVER);
    }

    #[test]
    fn a_named_file_that_is_no_longer_empty_terminal_is_refused_per_file() {
        let journal = tempfile::tempdir().unwrap();
        let target = target();
        let segment = seed_empty_audio(journal.path(), &target);
        let audio = segment.join("audio.flac");
        seed_analyzed_sibling(&segment, "audio.flac");
        let policy = keep_journal_product_policy();
        let (outcome, register_errors) =
            approve(journal.path(), vec!["audio.flac".to_owned()], &policy);

        assert!(audio.exists());
        assert!(register_errors.is_empty());
        assert_eq!(outcome.targets[0].removed, Vec::new());
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert!(
            outcome.targets[0].not_removed[0]
                .entry
                .ends_with("audio.flac")
        );
        assert_eq!(outcome.targets[0].not_removed[0].reason, KEPT_FOREVER);
    }

    #[test]
    fn ac3_a_policy_approval_writes_policy_record_in_events_jsonl() {
        let journal = tempfile::tempdir().unwrap();
        let target = target();
        let segment = seed_empty_audio(journal.path(), &target);
        let audio = segment.join("audio.flac");
        let policy = keep_journal_product_policy();
        let (outcome, register_errors) =
            approve(journal.path(), vec!["audio.flac".to_owned()], &policy);

        assert!(!audio.exists());
        assert!(register_errors.is_empty());
        assert_eq!(outcome.targets[0].removed.len(), 1);

        let events_path = segment.join("events.jsonl");
        assert!(events_path.is_file());
        let lines: Vec<String> = fs::read_to_string(&events_path)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        assert_eq!(lines.len(), 1);
        let row: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
        assert_eq!(row["tract"], "retention");
        assert_eq!(row["event"], "original_deleted");
        assert_eq!(row["name"], "audio.flac");
        assert_eq!(row["class"], "policy_raw_release");
    }

    #[test]
    fn ac3_b_unbound_offload_marks_never_fall_through_to_the_policy() {
        let journal = tempfile::tempdir().unwrap();
        let target = target();
        let segment = seed_empty_audio(journal.path(), &target);
        let now = "2026-08-06T00:00:00Z".parse::<Timestamp>().unwrap();
        let register = crate::marks::upsert(
            journal.path(),
            RemovalClass::OffloadRawRelease,
            &target,
            crate::marks::Proposal {
                bytes: 100,
                reason: "backup offloaded".to_owned(),
                names: vec!["audio.flac".to_owned()],
            },
            now,
        )
        .unwrap();

        let id = MarkId::derive(
            RemovalClass::OffloadRawRelease,
            &target,
            &["audio.flac".to_owned()],
        );
        let mark = register.marks.get(&id).unwrap().clone();
        let preflight = PreflightMarks::new_for_test(vec![(id, mark)]);
        let policy = keep_journal_product_policy();
        let today = jiff::civil::date(2026, 8, 6);
        let mut register_errors = Vec::new();
        let outcome = remove_marked(
            journal.path(),
            &preflight,
            &policy,
            today,
            now,
            &mut register_errors,
        );

        assert_eq!(outcome.targets.len(), 1);
        assert!(outcome.targets[0].removed.is_empty());
        assert_eq!(outcome.targets[0].not_removed[0].reason, UNBOUND_OFFLOAD);
        assert!(segment.join("audio.flac").exists());
        assert!(!segment.join("events.jsonl").exists());
    }

    #[test]
    fn ac3_e_non_raw_release_mark_is_refused_with_exact_copy_and_does_not_unlink() {
        let journal = tempfile::tempdir().unwrap();
        let target = target();
        let segment = seed_empty_audio(journal.path(), &target);
        let audio = segment.join("audio.flac");
        let proposal = Proposal {
            bytes: 1,
            reason: "non raw mark".to_owned(),
            names: vec!["audio.flac".to_owned()],
        };
        let id = MarkId::derive(RemovalClass::OwnerRawRelease, &target, &proposal.names);
        let mark = Mark {
            id: id.clone(),
            class: RemovalClass::OwnerRawRelease,
            target: target.clone(),
            marked_at: "2026-08-06T00:00:00Z".to_owned(),
            proposal: proposal.clone(),
            state: crate::marks::MarkState::Marked,
            offload: None,
        };
        let mut reg = crate::marks::Register::empty();
        reg.marks.insert(id.clone(), mark.clone());
        let reg_path = journal.path().join("health/retention-marks.json");
        fs::create_dir_all(reg_path.parent().unwrap()).unwrap();
        fs::write(&reg_path, serde_json::to_string(&reg).unwrap()).unwrap();

        let preflight = PreflightMarks::new_for_test(vec![(id, mark)]);
        let policy = keep_journal_product_policy();
        let today = jiff::civil::date(2026, 8, 6);
        let now = "2026-08-06T00:00:00Z".parse::<Timestamp>().unwrap();
        let mut register_errors = Vec::new();
        let outcome = remove_marked(
            journal.path(),
            &preflight,
            &policy,
            today,
            now,
            &mut register_errors,
        );

        assert!(audio.exists());
        assert!(register_errors.is_empty());
        assert_eq!(outcome.targets[0].removed, Vec::new());
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert_eq!(
            outcome.targets[0].not_removed[0].reason,
            "this mark is not an original-media deletion that can be approved from the removal list"
        );
        assert!(!segment.join("events.jsonl").exists());
    }
}
