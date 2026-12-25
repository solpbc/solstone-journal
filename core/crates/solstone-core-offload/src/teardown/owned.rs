// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One concrete teardown owner across remote work, local effects and final custody.

use std::path::Path;
use std::sync::Arc;

use solstone_core_backup::archive_admission::{AdmissionError, ArchiveCancellation, Clock};
#[cfg(any(unix, windows))]
use solstone_core_backup::teardown_configuration::BindingRemovalReceipt;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    target_os = "ios",
    windows
))]
use solstone_core_backup_runtime::storage_use::{self, StorageUseRefusal};
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    windows
))]
use solstone_core_backup_runtime::teardown::owned::resolve_restic;
use solstone_core_backup_runtime::teardown::owned::{
    Cause, RemoteTeardownReport, TeardownOperation, TeardownRemoteRefusal,
};
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    windows
))]
use solstone_core_backup_runtime::teardown_admission::admit_teardown;
#[cfg(any(unix, windows))]
use solstone_core_backup_runtime::teardown_admission::{
    BindingTeardownAdmission, BoundTeardownAdmission, TeardownBindingFailure,
    TeardownBindingRefusal, TeardownFinishAdmission,
};
use solstone_core_backup_runtime::teardown_admission::{
    CarrierTeardownAdmission, ClearedTeardownAdmission, TeardownAdmission,
    TeardownAdmissionRefusal, TeardownCarrierFailure, TeardownClearFailure,
};
use solstone_core_journal_config_write::BoundConfigPublication;
use solstone_core_journal_io::activity::TeardownLease;
use solstone_core_journal_io::media::{
    ActivityCarrierRetirement, ActivityCarrierRetirementReceipt, RootTeardownCarrier,
};
use solstone_core_journal_io::{JournalRoot, JournalRootError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TeardownRunPhase {
    Prelaunch,
    Admission,
    Preparation,
    Remote,
    Clear,
    Binding,
    FinishAdmission,
    CarrierTransfer,
    Retirement,
    FinalChecks,
    Finished,
}

pub enum TeardownRunRefusal {
    UnsupportedPlatform,
    UnsupportedDestination,
    /// Own storage only: the package's restic could not be found.
    ToolUnavailable,
    Root(JournalRootError),
    /// A backup, or another job that uses the repository, is running or waiting.
    BackupRunning,
    /// Whether one is running couldn't be told.
    BackupUseUnknown,
    Budget(AdmissionError),
    Admission(TeardownAdmissionRefusal),
    CarrierPreparation,
    Remote(TeardownRemoteRefusal),
    /// The owner is asked first. Nothing was changed.
    Question(Box<super::TeardownQuestion>),
    /// Neither the record nor the backup can say what offload put there.
    BackupUnread(Cause),
    /// What a hosted turn-off passes over couldn't be saved. Nothing was deleted.
    ProofUnsaved(String),
    Clear,
    Binding,
    #[cfg(any(unix, windows))]
    Finish(TeardownBindingRefusal),
    CarrierShared,
    RetirementUncertain,
}

/// Calls submitted to an owning local phase, independent of native effect receipts.
#[derive(Default, Debug)]
pub struct TeardownAttemptJournal {
    clear: bool,
    binding: bool,
    retirement: bool,
}

impl TeardownAttemptJournal {
    pub fn clear(&self) -> bool {
        self.clear
    }
    pub fn binding(&self) -> bool {
        self.binding
    }
    pub fn retirement(&self) -> bool {
        self.retirement
    }
}

/// Actual resource-free observations. Success releases the guards and lease;
/// these receipts cannot construct another admission or authorize any effect.
pub struct SettledTeardownReport {
    remote: RemoteTeardownReport,
    attempts: TeardownAttemptJournal,
    publication: Arc<BoundConfigPublication>,
    /// None for own storage, which has no hosted binding.
    #[cfg(any(unix, windows))]
    binding: Option<Arc<BindingRemovalReceipt>>,
    retirement: Option<ActivityCarrierRetirementReceipt>,
}

impl SettledTeardownReport {
    pub fn remote(&self) -> &RemoteTeardownReport {
        &self.remote
    }
    pub fn attempts(&self) -> &TeardownAttemptJournal {
        &self.attempts
    }
    pub fn publication(&self) -> &BoundConfigPublication {
        &self.publication
    }
    #[cfg(any(unix, windows))]
    pub fn binding(&self) -> Option<&BindingRemovalReceipt> {
        self.binding.as_deref()
    }
    pub fn retirement(&self) -> Option<&ActivityCarrierRetirementReceipt> {
        self.retirement.as_ref()
    }
}

struct Outside {
    _clock: Arc<dyn Clock + Send + Sync>,
    cancellation: ArchiveCancellation,
    operation: Option<TeardownOperation>,
    root: Option<Arc<JournalRoot>>,
    lease: Option<Arc<TeardownLease>>,
    carrier: Option<Arc<RootTeardownCarrier>>,
    attempts: TeardownAttemptJournal,
    publication: Option<Arc<BoundConfigPublication>>,
    #[cfg(any(unix, windows))]
    binding: Option<Arc<BindingRemovalReceipt>>,
    retirement: Option<ActivityCarrierRetirement<RootTeardownCarrier>>,
    #[cfg(target_os = "ios")]
    ios: ios::Custody,
}

impl Outside {
    fn new(clock: Arc<dyn Clock + Send + Sync>, cancellation: ArchiveCancellation) -> Self {
        Self {
            _clock: clock,
            cancellation,
            operation: None,
            root: None,
            lease: None,
            carrier: None,
            attempts: TeardownAttemptJournal::default(),
            publication: None,
            #[cfg(any(unix, windows))]
            binding: None,
            retirement: None,
            #[cfg(target_os = "ios")]
            ios: ios::Custody::default(),
        }
    }
    #[cfg(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "android",
        target_os = "ios",
        windows,
        test
    ))]
    fn remaining(&self) -> Result<(), TeardownRunRefusal> {
        self.operation
            .as_ref()
            .expect("original operation")
            .remaining()
            .map(|_| ())
            .map_err(TeardownRunRefusal::Budget)
    }
}

// Refused platforms expose the same closed custody views without constructing
// executing phases.
#[cfg_attr(
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "android",
        target_os = "ios",
        windows,
        test
    )),
    allow(dead_code)
)]
enum PhaseOwner {
    Admission(Box<TeardownAdmission>),
    CarrierFailure(Box<TeardownCarrierFailure>),
    Carrier(Box<CarrierTeardownAdmission>),
    ClearFailure(Box<TeardownClearFailure>),
    Cleared(Box<ClearedTeardownAdmission>),
    #[cfg(any(unix, windows))]
    Guarded(Box<BindingTeardownAdmission>),
    #[cfg(any(unix, windows))]
    Bound(Box<BoundTeardownAdmission>),
    #[cfg(any(unix, windows))]
    BindingFailure(Box<TeardownBindingFailure>),
    #[cfg(any(unix, windows))]
    Finish(Box<TeardownFinishAdmission>),
    #[cfg(all(any(unix, windows), not(target_os = "ios")))]
    CarrierMismatch {
        finish: Box<TeardownFinishAdmission>,
        operational: Arc<RootTeardownCarrier>,
    },
}

pub struct HeldTeardown {
    phase: TeardownRunPhase,
    refusal: Option<TeardownRunRefusal>,
    outside: Outside,
    owner: Option<PhaseOwner>,
}

/// Retain the whole finite value through caller projection and guarded handoff.
/// Unknown never reconstructs an owner consumed before an unwind.
#[must_use]
pub enum OwnedTeardownOutcome {
    Finished(Box<SettledTeardownReport>),
    Held(Box<HeldTeardown>),
    Unknown(Box<HeldTeardown>),
}

impl OwnedTeardownOutcome {
    pub fn phase(&self) -> TeardownRunPhase {
        match self {
            Self::Finished(_) => TeardownRunPhase::Finished,
            Self::Held(held) | Self::Unknown(held) => held.phase,
        }
    }
    pub fn settled(&self) -> Option<&SettledTeardownReport> {
        if let Self::Finished(report) = self {
            Some(report)
        } else {
            None
        }
    }
    pub fn refusal(&self) -> Option<&TeardownRunRefusal> {
        self.held().and_then(|held| held.refusal.as_ref())
    }
    pub fn remote(&self) -> Option<&RemoteTeardownReport> {
        match self {
            Self::Finished(report) => Some(report.remote()),
            _ => self
                .held()?
                .outside
                .operation
                .as_ref()
                .map(TeardownOperation::report),
        }
    }
    pub fn attempts(&self) -> &TeardownAttemptJournal {
        match self {
            Self::Finished(report) => report.attempts(),
            Self::Held(held) | Self::Unknown(held) => &held.outside.attempts,
        }
    }
    pub fn publication(&self) -> Option<&BoundConfigPublication> {
        match self {
            Self::Finished(report) => Some(report.publication()),
            _ => self.held()?.outside.publication.as_deref(),
        }
    }
    #[cfg(any(unix, windows))]
    pub fn binding(&self) -> Option<&BindingRemovalReceipt> {
        match self {
            Self::Finished(report) => report.binding(),
            _ => self.held()?.outside.binding.as_deref(),
        }
    }
    pub fn retirement(&self) -> Option<&ActivityCarrierRetirementReceipt> {
        match self {
            Self::Finished(report) => report.retirement(),
            _ => self
                .held()?
                .outside
                .retirement
                .as_ref()
                .map(|retirement| &retirement.receipt),
        }
    }
    pub fn journal_root(&self) -> Option<&Arc<JournalRoot>> {
        self.held()?.outside.root.as_ref()
    }
    pub fn teardown_lease(&self) -> Option<&Arc<TeardownLease>> {
        self.held()?.outside.lease.as_ref()
    }
    pub fn carrier(&self) -> Option<&Arc<RootTeardownCarrier>> {
        self.held()?.outside.carrier.as_ref()
    }
    pub fn cancellation(&self) -> Option<&ArchiveCancellation> {
        Some(&self.held()?.outside.cancellation)
    }
    pub fn preparation_failure(&self) -> Option<&TeardownCarrierFailure> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::CarrierFailure(owner) => Some(owner),
            _ => None,
        }
    }
    pub fn admitted(&self) -> Option<&TeardownAdmission> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::Admission(owner) => Some(owner),
            _ => None,
        }
    }
    pub fn carrier_admission(&self) -> Option<&CarrierTeardownAdmission> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::Carrier(owner) => Some(owner),
            _ => None,
        }
    }
    pub fn cleared(&self) -> Option<&ClearedTeardownAdmission> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::Cleared(owner) => Some(owner),
            _ => None,
        }
    }
    #[cfg(any(unix, windows))]
    pub fn guarded(&self) -> Option<&BindingTeardownAdmission> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::Guarded(owner) => Some(owner),
            _ => None,
        }
    }
    #[cfg(any(unix, windows))]
    pub fn bound(&self) -> Option<&BoundTeardownAdmission> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::Bound(owner) => Some(owner),
            _ => None,
        }
    }
    #[cfg(any(unix, windows))]
    pub fn finish_admission(&self) -> Option<&TeardownFinishAdmission> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::Finish(owner) => Some(owner),
            #[cfg(not(target_os = "ios"))]
            PhaseOwner::CarrierMismatch { finish, .. } => Some(finish),
            _ => None,
        }
    }
    #[cfg(any(unix, windows))]
    pub fn additional_carrier(&self) -> Option<&Arc<RootTeardownCarrier>> {
        match self.held()?.owner.as_ref()? {
            #[cfg(not(target_os = "ios"))]
            PhaseOwner::CarrierMismatch { operational, .. } => Some(operational),
            _ => None,
        }
    }
    pub fn clear_failure(&self) -> Option<&TeardownClearFailure> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::ClearFailure(owner) => Some(owner),
            _ => None,
        }
    }
    #[cfg(any(unix, windows))]
    pub fn binding_failure(&self) -> Option<&TeardownBindingFailure> {
        match self.held()?.owner.as_ref()? {
            PhaseOwner::BindingFailure(owner) => Some(owner),
            _ => None,
        }
    }
    /// Held before any carrier reservation, remote request or local effect.
    /// Dropping such an outcome only releases its admission; nothing needs recovery.
    pub fn refused_before_effects(&self) -> bool {
        use solstone_core_backup_runtime::teardown::owned::RemoteTeardownPhase;
        let Self::Held(held) = self else {
            return false;
        };
        let owner_unreserved = match held.owner.as_ref() {
            None | Some(PhaseOwner::Admission(_)) => true,
            Some(PhaseOwner::CarrierFailure(failure)) => {
                failure.preparation().is_none()
                    && failure.preparation_error().is_none()
                    && failure.reservation_path().is_none()
            }
            Some(_) => false,
        };
        let remote_untouched = self.remote().is_none_or(|remote| {
            remote.phase() == RemoteTeardownPhase::NotStarted && !remote.broker_attempted()
        });
        #[cfg(any(unix, windows))]
        let no_binding = held.outside.binding.is_none();
        #[cfg(not(any(unix, windows)))]
        let no_binding = true;
        owner_unreserved
            && remote_untouched
            && no_binding
            && held.outside.carrier.is_none()
            && held.outside.publication.is_none()
            && held.outside.retirement.is_none()
            && !held.outside.attempts.clear
            && !held.outside.attempts.binding
            && !held.outside.attempts.retirement
    }
    /// The original iOS owner can release only process-local guards at closed
    /// route shutdown. The retained files still require ordinary readmission;
    /// this is never a Finished or retirement receipt.
    #[cfg(target_os = "ios")]
    pub fn confirmed_restart_custody(&self) -> bool {
        let Self::Held(held) = self else {
            return false;
        };
        ios::confirmed_restart_custody(held).is_ok()
    }

    fn held(&self) -> Option<&HeldTeardown> {
        match self {
            Self::Held(held) | Self::Unknown(held) => Some(held),
            _ => None,
        }
    }
}

fn held(
    outside: Outside,
    owner: Option<PhaseOwner>,
    phase: TeardownRunPhase,
    refusal: TeardownRunRefusal,
) -> OwnedTeardownOutcome {
    OwnedTeardownOutcome::Held(Box::new(HeldTeardown {
        phase,
        refusal: Some(refusal),
        outside,
        owner,
    }))
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    target_os = "ios",
    windows,
    test
))]
fn unknown(
    outside: Outside,
    owner: Option<PhaseOwner>,
    phase: TeardownRunPhase,
) -> OwnedTeardownOutcome {
    OwnedTeardownOutcome::Unknown(Box::new(HeldTeardown {
        phase,
        refusal: None,
        outside,
        owner,
    }))
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    target_os = "ios",
    windows
))]
fn backup_jobs_excluded(root: &JournalRoot) -> Result<storage_use::StorageUse, TeardownRunRefusal> {
    storage_use::exclude_jobs(root.canonical_path()).map_err(|refusal| match refusal {
        StorageUseRefusal::Held => TeardownRunRefusal::BackupRunning,
        StorageUseRefusal::Unavailable => TeardownRunRefusal::BackupUseUnknown,
    })
}

/// Every journal writer that could change cataloged media takes the same exclusive
/// activity lock this teardown holds, and the coverage reader runs again at each
/// destructive boundary. `answer` is the code of the question the owner said yes
/// to, when an earlier turn-off asked one.
pub fn run_owned_teardown(
    journal: &Path,
    clock: Arc<dyn Clock + Send + Sync>,
    cancellation: ArchiveCancellation,
    version: &str,
    answer: Option<&str>,
) -> OwnedTeardownOutcome {
    let outside = Outside::new(clock, cancellation);
    #[cfg(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "android",
        windows
    ))]
    {
        execute(journal, outside, version, answer)
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "android",
        windows
    )))]
    {
        let _ = (journal, version, answer);
        held(
            outside,
            None,
            TeardownRunPhase::Prelaunch,
            TeardownRunRefusal::UnsupportedPlatform,
        )
    }
}

/// Clear what a cut-off restore or delete left. A turn-off refuses over it, and
/// only another job would clear it. The lock is the ordinary one, let go before
/// the turn-off takes its own, which can't write recordings. If another job has
/// it, the turn-off says so itself.
///
/// A half-finished download goes because the backup still has that recording.
/// That holds after a turn-off that was cut off, too: none deletes anything
/// while a download is left over, so this one was made since, from what the
/// backup still had.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn clear_what_was_cut_off(root: &Arc<JournalRoot>) {
    use solstone_core_journal_io::activity::ActivityLease;
    use solstone_core_retention::leftovers::clear_leftovers;
    if let Ok(activity) = ActivityLease::try_acquire(root.clone())
        && let Err(error) = clear_leftovers(&activity, &|| true)
    {
        log::warn!("nothing cut off was cleared before turning backup off: {error}");
    }
}

#[cfg(target_os = "android")]
fn clear_what_was_cut_off(_: &Arc<JournalRoot>) {}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    windows
))]
fn execute(
    journal: &Path,
    mut outside: Outside,
    version: &str,
    answer: Option<&str>,
) -> OwnedTeardownOutcome {
    use solstone_core_journal_io::media::{
        ActivityCarrierRetirementEffect, Confirmation, Durability,
    };
    use std::panic::{AssertUnwindSafe, catch_unwind};
    outside.operation =
        match TeardownOperation::new(outside._clock.clone(), outside.cancellation.clone()) {
            Ok(operation) => Some(operation),
            Err(refusal) => {
                return held(
                    outside,
                    None,
                    TeardownRunPhase::Admission,
                    TeardownRunRefusal::Budget(refusal),
                );
            }
        };
    let root = match JournalRoot::open(journal) {
        Ok(root) => Arc::new(root),
        Err(refusal) => {
            return held(
                outside,
                None,
                TeardownRunPhase::Admission,
                TeardownRunRefusal::Root(refusal),
            );
        }
    };
    outside.root = Some(root.clone());
    // Held by this call and by nothing it returns, so no backup job runs before
    // the last effect and a turn-off that failed never keeps them from running.
    let _alone = match backup_jobs_excluded(&root) {
        Ok(alone) => alone,
        Err(refusal) => return held(outside, None, TeardownRunPhase::Admission, refusal),
    };
    clear_what_was_cut_off(&root);
    let admitted = match admit_teardown(root) {
        Ok(admitted) => admitted,
        Err(refusal) => {
            return held(
                outside,
                None,
                TeardownRunPhase::Admission,
                TeardownRunRefusal::Admission(refusal),
            );
        }
    };
    outside.lease = Some(admitted.teardown_lease().clone());
    crate::ledger::settle_unfinished_lines(outside.root.as_ref().expect("admitted root"));
    let operated = admitted
        .configuration()
        .backup()
        .get("mode")
        .and_then(serde_json::Value::as_str)
        == Some("operated");
    // Own storage is addressed by its destination and key; operated storage by its binding.
    let own_storage = if operated {
        if admitted.configuration().binding().is_none() {
            return held(
                outside,
                Some(PhaseOwner::Admission(Box::new(admitted))),
                TeardownRunPhase::Admission,
                TeardownRunRefusal::Binding,
            );
        }
        None
    } else {
        let configuration = admitted.configuration();
        let repository = configuration
            .destination()
            .filter(|_| configuration.binding().is_none() && configuration.keys().is_some())
            .map(|destination| destination.repository.clone());
        let Some(repository) = repository else {
            return held(
                outside,
                Some(PhaseOwner::Admission(Box::new(admitted))),
                TeardownRunPhase::Admission,
                TeardownRunRefusal::UnsupportedDestination,
            );
        };
        match resolve_restic(&repository) {
            Some(restic) => Some(restic),
            None => {
                return held(
                    outside,
                    Some(PhaseOwner::Admission(Box::new(admitted))),
                    TeardownRunPhase::Admission,
                    TeardownRunRefusal::ToolUnavailable,
                );
            }
        }
    };
    // No job of this journal's adds to the backup while this turn-off has the
    // storage, so one look at what is in it lasts until the delete.
    let decided = super::question::decide(
        outside.operation.as_mut().expect("original operation"),
        admitted.journal_root(),
        admitted.configuration(),
        version,
        answer,
    );
    let mut basis = match outside.remaining().and(decided) {
        Ok(basis) => basis,
        Err(refusal) => {
            return held(
                outside,
                Some(PhaseOwner::Admission(Box::new(admitted))),
                TeardownRunPhase::Preparation,
                refusal,
            );
        }
    };
    let proof = basis.proof.take();
    let mut reader = super::coverage_reader(basis);
    let carrier = match catch_unwind(AssertUnwindSafe(|| admitted.prepare_carrier(&mut reader))) {
        Ok(Ok(carrier)) => carrier,
        Ok(Err(failure)) => {
            return held(
                outside,
                Some(PhaseOwner::CarrierFailure(Box::new(failure))),
                TeardownRunPhase::Preparation,
                TeardownRunRefusal::CarrierPreparation,
            );
        }
        Err(_) => return unknown(outside, None, TeardownRunPhase::Preparation),
    };
    outside.carrier = Some(carrier.carrier().clone());
    let root = outside.root.clone().expect("admitted root");
    if let Err(error) = proof.map_or(Ok(()), |proof| proof.keep(&root)) {
        return held(
            outside,
            Some(PhaseOwner::Carrier(Box::new(carrier))),
            TeardownRunPhase::Preparation,
            TeardownRunRefusal::ProofUnsaved(format!("health: {}", error.kind())),
        );
    }
    let remote = catch_unwind(AssertUnwindSafe(|| {
        outside
            .operation
            .as_mut()
            .expect("original operation")
            .run_remote_for(&carrier, &mut reader, version, own_storage.as_deref())
    }));
    match remote {
        Ok(Ok(_)) => {}
        Ok(Err(refusal)) => {
            return held(
                outside,
                Some(PhaseOwner::Carrier(Box::new(carrier))),
                TeardownRunPhase::Remote,
                TeardownRunRefusal::Remote(refusal),
            );
        }
        Err(_) => {
            return unknown(
                outside,
                Some(PhaseOwner::Carrier(Box::new(carrier))),
                TeardownRunPhase::Remote,
            );
        }
    }
    if catch_unwind(AssertUnwindSafe(|| test_cut(TeardownRunPhase::Remote))).is_err() {
        return unknown(
            outside,
            Some(PhaseOwner::Carrier(Box::new(carrier))),
            TeardownRunPhase::Remote,
        );
    }
    if let Err(refusal) = outside.remaining() {
        return held(
            outside,
            Some(PhaseOwner::Carrier(Box::new(carrier))),
            TeardownRunPhase::Clear,
            refusal,
        );
    }
    outside.attempts.clear = true;
    let cleared: ClearedTeardownAdmission = match catch_unwind(AssertUnwindSafe(|| {
        carrier.clear_configuration(&mut reader)
    })) {
        Ok(Ok(cleared)) => cleared,
        Ok(Err(failure)) => {
            outside.publication = failure.publication_receipt().cloned();
            return held(
                outside,
                Some(PhaseOwner::ClearFailure(Box::new(failure))),
                TeardownRunPhase::Clear,
                TeardownRunRefusal::Clear,
            );
        }
        Err(_) => return unknown(outside, None, TeardownRunPhase::Clear),
    };
    outside.publication = Some(cleared.publication_receipt().clone());
    solstone_core_backup::forget_turn_off_proof(root.canonical_path());
    if let Err(refusal) = outside.remaining() {
        return held(
            outside,
            Some(PhaseOwner::Cleared(Box::new(cleared))),
            TeardownRunPhase::Binding,
            refusal,
        );
    }
    let (finish, operational) = if own_storage.is_some() {
        match catch_unwind(AssertUnwindSafe(|| {
            cleared.into_finish_without_binding(&mut reader)
        })) {
            Ok(Ok(pair)) => pair,
            Ok(Err(failure)) => {
                return held(
                    outside,
                    Some(PhaseOwner::BindingFailure(Box::new(failure))),
                    TeardownRunPhase::FinishAdmission,
                    TeardownRunRefusal::Binding,
                );
            }
            Err(_) => return unknown(outside, None, TeardownRunPhase::FinishAdmission),
        }
    } else {
        let guarded = match catch_unwind(AssertUnwindSafe(|| {
            cleared.begin_binding_finalization(&mut reader)
        })) {
            Ok(Ok(guarded)) => guarded,
            Ok(Err(failure)) => {
                return held(
                    outside,
                    Some(PhaseOwner::BindingFailure(Box::new(failure))),
                    TeardownRunPhase::Binding,
                    TeardownRunRefusal::Binding,
                );
            }
            Err(_) => return unknown(outside, None, TeardownRunPhase::Binding),
        };
        if let Err(refusal) = outside.remaining() {
            return held(
                outside,
                Some(PhaseOwner::Guarded(Box::new(guarded))),
                TeardownRunPhase::Binding,
                refusal,
            );
        }
        outside.attempts.binding = true;
        let bound = match catch_unwind(AssertUnwindSafe(|| guarded.remove_binding(&mut reader))) {
            Ok(Ok(bound)) => bound,
            Ok(Err(failure)) => {
                outside.binding = failure.binding_receipt().cloned();
                return held(
                    outside,
                    Some(PhaseOwner::BindingFailure(Box::new(failure))),
                    TeardownRunPhase::Binding,
                    TeardownRunRefusal::Binding,
                );
            }
            Err(_) => return unknown(outside, None, TeardownRunPhase::Binding),
        };
        outside.binding = Some(bound.binding_receipt().clone());
        if let Err(refusal) = outside.remaining() {
            return held(
                outside,
                Some(PhaseOwner::Bound(Box::new(bound))),
                TeardownRunPhase::FinishAdmission,
                refusal,
            );
        }
        match catch_unwind(AssertUnwindSafe(|| bound.into_finish(&mut reader))) {
            Ok(Ok(pair)) => pair,
            Ok(Err(failure)) => {
                return held(
                    outside,
                    Some(PhaseOwner::BindingFailure(Box::new(failure))),
                    TeardownRunPhase::FinishAdmission,
                    TeardownRunRefusal::Binding,
                );
            }
            Err(_) => return unknown(outside, None, TeardownRunPhase::FinishAdmission),
        }
    };
    if !Arc::ptr_eq(
        &operational,
        outside.carrier.as_ref().expect("original carrier"),
    ) {
        return held(
            outside,
            Some(PhaseOwner::CarrierMismatch {
                finish: Box::new(finish),
                operational,
            }),
            TeardownRunPhase::CarrierTransfer,
            TeardownRunRefusal::CarrierShared,
        );
    }
    drop(operational);
    let before = catch_unwind(AssertUnwindSafe(|| {
        finish
            .check_before_retirement(
                outside.carrier.as_ref().expect("original carrier"),
                &mut reader,
            )
            .map_err(TeardownRunRefusal::Finish)?;
        outside.remaining()
    }));
    match before {
        Ok(Ok(())) => {}
        Ok(Err(refusal)) => {
            return held(
                outside,
                Some(PhaseOwner::Finish(Box::new(finish))),
                TeardownRunPhase::CarrierTransfer,
                refusal,
            );
        }
        Err(_) => {
            return unknown(
                outside,
                Some(PhaseOwner::Finish(Box::new(finish))),
                TeardownRunPhase::CarrierTransfer,
            );
        }
    }
    let carrier = outside.carrier.take().expect("original carrier");
    let carrier = match Arc::try_unwrap(carrier) {
        Ok(carrier) => carrier,
        Err(carrier) => {
            outside.carrier = Some(carrier);
            return held(
                outside,
                Some(PhaseOwner::Finish(Box::new(finish))),
                TeardownRunPhase::CarrierTransfer,
                TeardownRunRefusal::CarrierShared,
            );
        }
    };
    outside.attempts.retirement = true;
    match catch_unwind(AssertUnwindSafe(|| {
        test_cut(TeardownRunPhase::CarrierTransfer);
        carrier.retire_after_settlement()
    })) {
        Ok(retirement) => outside.retirement = Some(retirement),
        Err(_) => {
            return unknown(
                outside,
                Some(PhaseOwner::Finish(Box::new(finish))),
                TeardownRunPhase::Retirement,
            );
        }
    }
    let receipt = &outside
        .retirement
        .as_ref()
        .expect("actual retirement")
        .receipt;
    // Windows has no directory flush, so there an exactly removed and
    // confirmed carrier is accepted with its root unflushed.
    if receipt.effect() != ActivityCarrierRetirementEffect::Removed
        || !(receipt.root_durability() == Durability::Synced || cfg!(windows))
        || receipt.confirmation() != Confirmation::Confirmed
        || !receipt.failures().is_empty()
    {
        return held(
            outside,
            Some(PhaseOwner::Finish(Box::new(finish))),
            TeardownRunPhase::Retirement,
            TeardownRunRefusal::RetirementUncertain,
        );
    }
    let final_checks = catch_unwind(AssertUnwindSafe(|| {
        test_cut(TeardownRunPhase::FinalChecks);
        outside.remaining()?;
        finish
            .check_after_retirement(&mut reader)
            .map_err(TeardownRunRefusal::Finish)?;
        outside.remaining()
    }));
    match final_checks {
        Ok(Ok(())) => {}
        Ok(Err(refusal)) => {
            return held(
                outside,
                Some(PhaseOwner::Finish(Box::new(finish))),
                TeardownRunPhase::FinalChecks,
                refusal,
            );
        }
        Err(_) => {
            return unknown(
                outside,
                Some(PhaseOwner::Finish(Box::new(finish))),
                TeardownRunPhase::FinalChecks,
            );
        }
    }
    let retirement = outside.retirement.take().expect("actual retirement");
    let report = SettledTeardownReport {
        remote: outside
            .operation
            .take()
            .expect("original operation")
            .into_report(),
        attempts: std::mem::take(&mut outside.attempts),
        publication: outside.publication.take().expect("actual publication"),
        binding: outside.binding.take(),
        retirement: Some(retirement.receipt),
    };
    drop(retirement.owned);
    drop(finish);
    drop(outside);
    OwnedTeardownOutcome::Finished(Box::new(report))
}

#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnedTeardownInterrupt {
    AfterClear,
}

#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnedTeardownInterruptArm {
    identity: solstone_core_journal_io::ObjectIdentity,
    boundary: OwnedTeardownInterrupt,
}

#[cfg(feature = "test-hooks")]
impl OwnedTeardownInterruptArm {
    pub fn identity(&self) -> solstone_core_journal_io::ObjectIdentity {
        self.identity
    }
    pub fn boundary(&self) -> OwnedTeardownInterrupt {
        self.boundary
    }
}

#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnedTeardownInterruptObservation {
    pub armed: bool,
    pub fired: bool,
}

#[cfg(feature = "test-hooks")]
impl OwnedTeardownInterruptObservation {
    pub fn armed(&self) -> bool {
        self.armed
    }
    pub fn fired(&self) -> bool {
        self.fired
    }
}

#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, Default)]
struct InterruptState {
    armed: bool,
    fired: bool,
}

#[cfg(feature = "test-hooks")]
static INTERRUPT_SLOTS: std::sync::Mutex<
    Vec<(
        (
            solstone_core_journal_io::ObjectIdentity,
            OwnedTeardownInterrupt,
        ),
        InterruptState,
    )>,
> = std::sync::Mutex::new(Vec::new());

#[cfg(feature = "test-hooks")]
pub fn arm_owned_teardown_interrupt(
    root: &JournalRoot,
    boundary: OwnedTeardownInterrupt,
) -> OwnedTeardownInterruptArm {
    let identity = root.identity();
    let mut guard = INTERRUPT_SLOTS.lock().unwrap();
    if let Some((_, state)) = guard.iter_mut().find(|(k, _)| *k == (identity, boundary)) {
        state.armed = true;
        state.fired = false;
    } else {
        guard.push((
            (identity, boundary),
            InterruptState {
                armed: true,
                fired: false,
            },
        ));
    }
    OwnedTeardownInterruptArm { identity, boundary }
}

#[cfg(feature = "test-hooks")]
pub fn owned_teardown_interrupt_observation(
    root: &JournalRoot,
    boundary: OwnedTeardownInterrupt,
) -> OwnedTeardownInterruptObservation {
    let identity = root.identity();
    let guard = INTERRUPT_SLOTS.lock().unwrap();
    if let Some((_, state)) = guard.iter().find(|(k, _)| *k == (identity, boundary)) {
        OwnedTeardownInterruptObservation {
            armed: state.armed,
            fired: state.fired,
        }
    } else {
        OwnedTeardownInterruptObservation {
            armed: false,
            fired: false,
        }
    }
}

#[cfg(all(
    feature = "test-hooks",
    any(target_os = "ios", all(test, feature = "full-tests"))
))]
fn consume_interrupt(root: &JournalRoot, boundary: OwnedTeardownInterrupt) -> bool {
    let identity = root.identity();
    let mut guard = INTERRUPT_SLOTS.lock().unwrap();
    if let Some((_, state)) = guard.iter_mut().find(|(k, _)| *k == (identity, boundary))
        && state.armed
    {
        state.armed = false;
        state.fired = true;
        return true;
    }
    false
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(feature = "test-hooks")]
mod interrupt_tests {
    use super::*;

    #[test]
    fn post_clear_interrupt_is_exact_root_scoped_and_one_shot() {
        let original = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let root = JournalRoot::open(original.path()).unwrap();
        let unrelated = JournalRoot::open(other.path()).unwrap();
        let boundary = OwnedTeardownInterrupt::AfterClear;
        let arm = arm_owned_teardown_interrupt(&root, boundary);
        assert_eq!(arm.identity(), root.identity());
        assert_eq!(arm.boundary(), boundary);
        assert!(!consume_interrupt(&unrelated, boundary));
        assert!(owned_teardown_interrupt_observation(&root, boundary).armed());
        assert!(consume_interrupt(&root, boundary));
        assert!(!consume_interrupt(&root, boundary));
        let observed = owned_teardown_interrupt_observation(&root, boundary);
        assert!(!observed.armed() && observed.fired());
        arm_owned_teardown_interrupt(&root, boundary);
        let observed = owned_teardown_interrupt_observation(&root, boundary);
        assert!(observed.armed() && !observed.fired());
        assert!(consume_interrupt(&root, boundary));
        assert!(!owned_teardown_interrupt_observation(&unrelated, boundary).fired());
    }
}

#[cfg(any(target_os = "ios", all(unix, test, feature = "full-tests")))]
mod restart;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub use ios::run as run_owned_teardown_with_root;

#[cfg(all(
    test,
    feature = "full-tests",
    any(
        target_os = "linux",
        target_os = "macos",
        target_os = "android",
        target_os = "ios",
        windows
    )
))]
thread_local! {
    #[cfg(target_os = "android")]
    static PANIC_AT: Box<std::cell::Cell<Option<TeardownRunPhase>>> = Box::new(std::cell::Cell::new(None));
    #[cfg(not(target_os = "android"))]
    static PANIC_AT: std::cell::Cell<Option<TeardownRunPhase>> = const { std::cell::Cell::new(None) };
}

#[cfg(any(
    target_os = "ios",
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    windows
))]
fn test_cut(phase: TeardownRunPhase) {
    #[cfg(all(test, feature = "full-tests"))]
    PANIC_AT.with(|cut| {
        if cut.get() == Some(phase) {
            cut.set(None);
            panic!("owned teardown cut: {phase:?}");
        }
    });
    let _ = phase;
}

#[cfg(all(
    test,
    any(
        target_os = "linux",
        target_os = "macos",
        target_os = "android",
        windows
    )
))]
mod tests;

#[cfg(all(test, feature = "full-tests"))]
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod own_storage_tests;
