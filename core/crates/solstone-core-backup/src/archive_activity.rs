// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One original activity reservation and an archive's nonrenewable admission.

use std::fmt;
use std::io;
use std::sync::Arc;

use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::activity::{
    ActivityAdmissionError, ActivityLease, ActivityUnavailable,
};
use solstone_core_journal_io::activity_obligations::{observe_obligations, observe_settled};
use solstone_core_journal_io::media::{
    ActivityCarrierPreparationFailure, ActivityCarrierRetirement, ActivityCarrierRetirementEffect,
    ActivityCarrierRetirementReceipt, Confirmation, Durability, RootActivityCarrier,
    retire_orphan_root_carriers,
};

use crate::archive_admission::{AdmissionError, ArchiveBudget, ArchiveConfiguration, Clock};

/// A retained reservation. Cloning its native Arc never admits another operation.
#[must_use = "Retain the original activity until its actual owning work has ended"]
pub(crate) struct ArchiveActivity {
    carrier: Arc<RootActivityCarrier>,
}

#[must_use = "Preparation failure may retain an original lease and partial reservation"]
pub struct ActivityPreparationFailure {
    inner: Box<ActivityPreparationFailureInner>,
}

struct ActivityPreparationFailureInner {
    reason: AdmissionError,
    error: io::Error,
    root: Arc<JournalRoot>,
    lease: Option<Arc<ActivityLease>>,
    partial: Option<ActivityCarrierPreparationFailure>,
}

impl fmt::Debug for ActivityPreparationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActivityPreparationFailure")
            .field("reason", &self.inner.reason)
            .field("kind", &self.inner.error.kind())
            .finish_non_exhaustive()
    }
}
impl fmt::Display for ActivityPreparationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.error.fmt(f)
    }
}
impl std::error::Error for ActivityPreparationFailure {}

impl ActivityPreparationFailure {
    pub fn reason(&self) -> AdmissionError {
        self.inner.reason
    }
    pub fn error(&self) -> &io::Error {
        &self.inner.error
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        &self.inner.root
    }
    pub fn activity(&self) -> Option<&Arc<ActivityLease>> {
        self.inner.lease.as_ref()
    }
    pub fn partial(&self) -> Option<&ActivityCarrierPreparationFailure> {
        self.inner.partial.as_ref()
    }
}

fn activity_admission_reason(error: &ActivityAdmissionError) -> AdmissionError {
    match error {
        ActivityAdmissionError::Busy => AdmissionError::ActivityBusy,
        ActivityAdmissionError::Unavailable(ActivityUnavailable::Root(_)) => {
            AdmissionError::JournalIdentityChanged
        }
        ActivityAdmissionError::Unavailable(
            ActivityUnavailable::Entry(_) | ActivityUnavailable::Poisoned,
        ) => AdmissionError::ActivityUnavailable,
    }
}

impl ArchiveActivity {
    fn prepare(root: Arc<JournalRoot>) -> Result<Self, ActivityPreparationFailure> {
        let lease = Self::acquire(Arc::clone(&root))?;
        Self::prepare_acquired(root, lease)
    }

    fn acquire(root: Arc<JournalRoot>) -> Result<Arc<ActivityLease>, ActivityPreparationFailure> {
        ActivityLease::try_acquire(Arc::clone(&root)).map_err(|error| ActivityPreparationFailure {
            inner: Box::new(ActivityPreparationFailureInner {
                reason: activity_admission_reason(&error),
                error: io::Error::other(error.to_string()),
                root,
                lease: None,
                partial: None,
            }),
        })
    }

    fn prepare_acquired(
        root: Arc<JournalRoot>,
        lease: Arc<ActivityLease>,
    ) -> Result<Self, ActivityPreparationFailure> {
        let mut failure = ActivityPreparationFailureInner {
            reason: AdmissionError::ActivityUnavailable,
            error: io::Error::other("activity preparation failed"),
            root: Arc::clone(&root),
            lease: Some(Arc::clone(&lease)),
            partial: None,
        };
        if !Arc::ptr_eq(lease.journal_root(), &root) {
            failure.reason = AdmissionError::JournalIdentityChanged;
            failure.error = io::Error::other("original activity root changed");
            return Err(ActivityPreparationFailure {
                inner: Box::new(failure),
            });
        }
        if let Err(error) = lease.revalidate() {
            failure.reason = activity_admission_reason(&error);
            failure.error = io::Error::other(error);
            return Err(ActivityPreparationFailure {
                inner: Box::new(failure),
            });
        }
        // Reservations an ended owner left behind would otherwise hold every
        // later operation. The fresh census below still decides admission.
        // Desktop observation failure still reports nothing retired. An
        // unqualified phone container refuses preparation.
        if let Err(error) = retire_orphan_root_carriers(&lease) {
            failure.reason = AdmissionError::ActivityUnavailable;
            failure.error = error;
            return Err(ActivityPreparationFailure {
                inner: Box::new(failure),
            });
        }
        let census = match observe_settled(|| observe_obligations(&root)) {
            Ok(census) => census,
            Err(error) => {
                failure.reason = AdmissionError::ActivityUnavailable;
                failure.error = io::Error::other(error.to_string());
                return Err(ActivityPreparationFailure {
                    inner: Box::new(failure),
                });
            }
        };
        if !census.entries().is_empty() {
            failure.reason = AdmissionError::UnresolvedActivity;
            failure.error = io::Error::other("unresolved journal activity");
            return Err(ActivityPreparationFailure {
                inner: Box::new(failure),
            });
        }
        match RootActivityCarrier::prepare(lease) {
            Ok(carrier) => Ok(Self {
                carrier: Arc::new(carrier),
            }),
            Err(partial) => {
                failure.reason = AdmissionError::ActivityUnavailable;
                failure.error = io::Error::new(partial.error().kind(), partial.error().to_string());
                failure.partial = Some(partial);
                Err(ActivityPreparationFailure {
                    inner: Box::new(failure),
                })
            }
        }
    }

    pub fn carrier(&self) -> &Arc<RootActivityCarrier> {
        &self.carrier
    }
    pub fn activity(&self) -> &Arc<ActivityLease> {
        self.carrier.activity()
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.carrier.journal_root()
    }
    pub fn revalidate(&self) -> io::Result<()> {
        self.journal_root()
            .revalidate_canonical_binding()
            .map_err(io::Error::other)?;
        self.activity().revalidate().map_err(io::Error::other)?;
        self.carrier.revalidate()
    }

    /// End an activity whose operation launched nothing still running and holds
    /// no stage. Its empty carrier retires if no other owner shares it; any
    /// reservation left behind is retired by the next admission.
    pub(crate) fn release_unused(self) {
        if let Ok(carrier) = Arc::try_unwrap(self.carrier) {
            drop(carrier.retire_after_settlement());
        }
    }
}

impl ActivityPreparationFailure {
    fn release_unused(self) {
        if let Some(partial) = self.inner.partial {
            drop(partial.retire_after_settlement());
        }
    }
}

/// Closed original fields; this value admits no further work.
#[must_use]
pub struct OwnedPreparedArchiveHold {
    pub(crate) activity: ArchiveActivity,
    pub(crate) _configuration: ArchiveConfiguration,
    pub(crate) _budget: ArchiveBudget,
    pub(crate) clock: Arc<dyn Clock + Send + Sync>,
}
impl OwnedPreparedArchiveHold {
    pub fn carrier(&self) -> &Arc<RootActivityCarrier> {
        self.activity.carrier()
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.activity.journal_root()
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        &self.clock
    }
    /// End a prepared operation that launched no child and staged nothing.
    pub fn release_unused(self) {
        self.activity.release_unused();
    }

    /// Close an unused operation while retaining any uncertain native retirement.
    pub fn retire_unused(self) -> Result<(), OwnedUnusedArchiveRetirement> {
        let root = Arc::clone(self.journal_root());
        OwnedUnusedArchiveRetirement::retire(root, self.clock, Some(self.activity), None)
    }
    #[cfg(any(unix, windows))]
    pub(crate) fn revalidate(&self) -> Result<(), AdmissionError> {
        revalidate_original(
            &self.activity,
            &self._configuration,
            &self._budget,
            self.clock.as_ref(),
        )
    }
}

#[must_use]
pub struct OwnedArchivePreparationFailure {
    reason: AdmissionError,
    root: Arc<JournalRoot>,
    activity: Option<ArchiveActivity>,
    preparation: Option<ActivityPreparationFailure>,
    configuration: Option<Box<ArchiveConfiguration>>,
    _budget: Box<ArchiveBudget>,
    clock: Arc<dyn Clock + Send + Sync>,
}
impl OwnedArchivePreparationFailure {
    pub fn reason(&self) -> AdmissionError {
        self.reason
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        &self.root
    }
    pub fn carrier(&self) -> Option<&Arc<RootActivityCarrier>> {
        self.activity.as_ref().map(ArchiveActivity::carrier)
    }
    pub fn preparation(&self) -> Option<&ActivityPreparationFailure> {
        self.preparation.as_ref()
    }
    /// What stopped it before it got to the backup, to show the owner.
    pub fn words(&self) -> String {
        let reason = self.reason;
        match self.preparation_detail().and_then(crate::without_a_path) {
            Some(detail) => format!("{reason}: {detail}"),
            None => reason.to_string(),
        }
    }
    /// Underlying local preparation error when refusal came from activity
    /// preparation rather than budget, cancellation, or configuration checks.
    pub fn preparation_detail(&self) -> Option<String> {
        if !matches!(
            self.reason,
            AdmissionError::ActivityBusy
                | AdmissionError::UnresolvedActivity
                | AdmissionError::ActivityUnavailable
                | AdmissionError::JournalIdentityChanged
        ) {
            return None;
        }
        self.preparation
            .as_ref()
            .map(|prep| prep.error().to_string())
    }
    pub fn configuration(&self) -> Option<&ArchiveConfiguration> {
        self.configuration.as_deref()
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        &self.clock
    }
    /// A refused preparation launched no child and staged nothing beyond its
    /// own reservation, so it always ends without leaving an effect.
    pub fn release(self) {
        if let Some(activity) = self.activity {
            activity.release_unused();
        }
        if let Some(preparation) = self.preparation {
            preparation.release_unused();
        }
    }

    /// Close a refused preparation, retaining its actual partial reservation
    /// when removal, synchronization or confirmation was not proved.
    pub fn retire_unused(self) -> Result<(), OwnedUnusedArchiveRetirement> {
        OwnedUnusedArchiveRetirement::retire(self.root, self.clock, self.activity, self.preparation)
    }
}

/// Closed native custody from an unused preparation. It admits no work and
/// preserves the actual retirement receipt; a failed receipt is never retried
/// as though an already removed carrier were a fresh operation.
#[must_use]
pub struct OwnedUnusedArchiveRetirement {
    root: Arc<JournalRoot>,
    clock: Arc<dyn Clock + Send + Sync>,
    owners: Vec<UnusedCarrier>,
}

enum UnusedCarrier {
    Shared(Arc<RootActivityCarrier>),
    Retired(ActivityCarrierRetirement<RootActivityCarrier>),
    Partial(ActivityCarrierRetirement<ActivityCarrierPreparationFailure>),
}

/// A release either keeps its original owner or the actual closed retirement.
#[must_use]
pub enum UnusedArchiveRelease<T> {
    Held(T),
    Retired(OwnedUnusedArchiveRetirement),
}

impl OwnedUnusedArchiveRetirement {
    fn retire(
        root: Arc<JournalRoot>,
        clock: Arc<dyn Clock + Send + Sync>,
        activity: Option<ArchiveActivity>,
        preparation: Option<ActivityPreparationFailure>,
    ) -> Result<(), Self> {
        let mut owners = Vec::new();
        if let Some(activity) = activity {
            owners.push(match Arc::try_unwrap(activity.carrier) {
                Ok(carrier) => UnusedCarrier::Retired(carrier.retire_after_settlement()),
                Err(carrier) => UnusedCarrier::Shared(carrier),
            });
        }
        if let Some(preparation) = preparation
            && let Some(partial) = preparation.inner.partial
        {
            owners.push(UnusedCarrier::Partial(partial.retire_after_settlement()));
        }
        let held = Self {
            root,
            clock,
            owners,
        };
        if held.released() { Ok(()) } else { Err(held) }
    }

    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        &self.root
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        &self.clock
    }
    pub fn retirement_receipts(&self) -> impl Iterator<Item = &ActivityCarrierRetirementReceipt> {
        self.owners.iter().filter_map(|owner| match owner {
            UnusedCarrier::Shared(_) => None,
            UnusedCarrier::Retired(retirement) => Some(&retirement.receipt),
            UnusedCarrier::Partial(retirement) => Some(&retirement.receipt),
        })
    }
    pub fn released(&self) -> bool {
        self.owners.iter().all(|owner| {
            let receipt = match owner {
                UnusedCarrier::Shared(carrier) => {
                    // Retain the native allocation, including when another
                    // owner still prevents its original retirement.
                    let _ = carrier;
                    return false;
                }
                UnusedCarrier::Retired(retirement) => &retirement.receipt,
                UnusedCarrier::Partial(retirement) => &retirement.receipt,
            };
            receipt.effect() == ActivityCarrierRetirementEffect::Removed
                && receipt.root_durability()
                    == if cfg!(windows) {
                        Durability::Unproven
                    } else {
                        Durability::Synced
                    }
                && receipt.confirmation() == Confirmation::Confirmed
                && receipt.failures().is_empty()
        })
    }
}

/// One unused archive admission. Its lifetime cannot be extracted or rebound.
#[must_use = "Move the original operation through archive and read admission"]
pub struct PreparedArchiveOperation {
    pub(crate) activity: ArchiveActivity,
    pub(crate) configuration: ArchiveConfiguration,
    pub(crate) budget: ArchiveBudget,
    pub(crate) clock: Arc<dyn Clock + Send + Sync>,
}

impl PreparedArchiveOperation {
    /// Fresh admission using the actual clock captured before the original budget.
    fn prepare(
        root: Arc<JournalRoot>,
        budget: ArchiveBudget,
        clock: Arc<dyn Clock + Send + Sync>,
        lease: Option<Arc<ActivityLease>>,
    ) -> Result<Self, OwnedArchivePreparationFailure> {
        let mut failure = OwnedArchivePreparationFailure {
            reason: AdmissionError::JournalIdentityChanged,
            root: Arc::clone(&root),
            activity: None,
            preparation: None,
            configuration: None,
            _budget: Box::new(budget),
            clock,
        };
        if let Err(reason) = failure._budget.remaining(failure.clock.as_ref()) {
            failure.reason = reason;
            if let Some(lease) = lease {
                failure.preparation = Some(ActivityPreparationFailure {
                    inner: Box::new(ActivityPreparationFailureInner {
                        reason,
                        error: io::Error::other(reason),
                        root: Arc::clone(&failure.root),
                        lease: Some(lease),
                        partial: None,
                    }),
                });
            }
            return Err(failure);
        }
        let prepared_activity = match lease {
            Some(lease) => ArchiveActivity::prepare_acquired(root, lease),
            None => ArchiveActivity::prepare(root),
        };
        let activity = match prepared_activity {
            Ok(activity) => activity,
            Err(preparation) => {
                failure.reason = preparation.reason();
                failure.preparation = Some(preparation);
                return Err(failure);
            }
        };
        let configuration = match ArchiveConfiguration::capture(activity.journal_root()) {
            Ok(configuration) => configuration,
            Err(reason) => {
                failure.reason = reason;
                failure.activity = Some(activity);
                return Err(failure);
            }
        };
        Ok(Self {
            activity,
            configuration,
            budget: *failure._budget,
            clock: failure.clock,
        })
    }
    pub fn activity(&self) -> &Arc<ActivityLease> {
        self.activity.activity()
    }
    pub fn carrier(&self) -> &Arc<RootActivityCarrier> {
        self.activity.carrier()
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.activity.journal_root()
    }
    pub fn configuration(&self) -> &ArchiveConfiguration {
        &self.configuration
    }
    pub fn budget(&self) -> &ArchiveBudget {
        &self.budget
    }
    pub fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        &self.clock
    }
    pub(crate) fn into_owned_hold(self) -> OwnedPreparedArchiveHold {
        let Self {
            activity,
            configuration,
            budget,
            clock,
        } = self;
        OwnedPreparedArchiveHold {
            activity,
            _configuration: configuration,
            _budget: budget,
            clock,
        }
    }
    pub fn cap_credential_expiry(&mut self, expiry: i64) {
        self.budget.cap_credential_expiry(expiry);
    }
    pub fn revalidate(&self) -> Result<(), AdmissionError> {
        revalidate_original(
            &self.activity,
            &self.configuration,
            &self.budget,
            self.clock(),
        )
    }
}

fn revalidate_original(
    activity: &ArchiveActivity,
    configuration: &ArchiveConfiguration,
    budget: &ArchiveBudget,
    clock: &dyn Clock,
) -> Result<(), AdmissionError> {
    budget.remaining(clock)?;
    activity
        .revalidate()
        .map_err(|_| AdmissionError::JournalIdentityChanged)?;
    configuration.revalidate(activity.journal_root())
}

/// An original operation whose clock ownership was captured at preparation.
#[must_use = "Move this original operation into admission or closed custody"]
pub struct OwnedPreparedArchiveOperation {
    operation: PreparedArchiveOperation,
}

impl OwnedPreparedArchiveOperation {
    pub fn prepare(
        root: Arc<JournalRoot>,
        budget: ArchiveBudget,
        clock: Arc<dyn Clock + Send + Sync>,
    ) -> Result<Self, OwnedArchivePreparationFailure> {
        PreparedArchiveOperation::prepare(root, budget, clock, None)
            .map(|operation| Self { operation })
    }

    pub fn as_prepared(&self) -> &PreparedArchiveOperation {
        &self.operation
    }
    pub fn carrier(&self) -> &Arc<RootActivityCarrier> {
        self.operation.carrier()
    }
    pub fn activity(&self) -> &Arc<ActivityLease> {
        self.operation.activity()
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.operation.journal_root()
    }
    pub fn configuration(&self) -> &ArchiveConfiguration {
        self.operation.configuration()
    }
    pub fn budget(&self) -> &ArchiveBudget {
        self.operation.budget()
    }
    pub fn clock(&self) -> &dyn Clock {
        self.operation.clock()
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        self.operation.owned_clock()
    }
    pub fn revalidate(&self) -> Result<(), AdmissionError> {
        self.operation.revalidate()
    }
    pub fn cap_credential_expiry(&mut self, expiry: i64) {
        self.operation.cap_credential_expiry(expiry);
    }
    pub fn into_owned_hold(self) -> OwnedPreparedArchiveHold {
        self.operation.into_owned_hold()
    }

    pub(crate) fn into_prepared(self) -> PreparedArchiveOperation {
        self.operation
    }
}

/// Original native exclusion kept outside consuming preparation and finish calls.
/// This closed owner grants no stage construction, admission or retirement.
#[must_use = "Retain original custody through the actual receiving boundary"]
pub struct ArchivePreparationCustody {
    root: Arc<JournalRoot>,
    lease: Arc<ActivityLease>,
    clock: Arc<dyn Clock + Send + Sync>,
}

impl ArchivePreparationCustody {
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        &self.root
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        &self.clock
    }
    /// Borrow the original allocation without exposing a cloneable capability.
    pub fn activity(&self) -> &ActivityLease {
        self.lease.as_ref()
    }
    pub fn revalidate(&self) -> io::Result<()> {
        self.lease.revalidate().map_err(io::Error::other)
    }
}

/// The original budget and one already acquired lease, before any stage exists.
#[must_use = "Consume the original input or retain it in closed custody"]
pub struct OwnedArchivePreparationInput {
    root: Arc<JournalRoot>,
    lease: Arc<ActivityLease>,
    budget: ArchiveBudget,
    clock: Arc<dyn Clock + Send + Sync>,
}

/// Original unused input with no execution entrance.
#[must_use]
pub struct OwnedArchivePreparationInputHold {
    input: OwnedArchivePreparationInput,
}

impl OwnedArchivePreparationInputHold {
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        &self.input.root
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        &self.input.clock
    }
    pub fn activity(&self) -> &ActivityLease {
        self.input.lease.as_ref()
    }
}

impl OwnedArchivePreparationInput {
    /// Acquire native exclusion before any consuming stage/config/helper work.
    pub fn capture(
        root: Arc<JournalRoot>,
        budget: ArchiveBudget,
        clock: Arc<dyn Clock + Send + Sync>,
    ) -> Result<(Self, ArchivePreparationCustody), OwnedArchivePreparationFailure> {
        let mut failure = OwnedArchivePreparationFailure {
            reason: AdmissionError::JournalIdentityChanged,
            root: Arc::clone(&root),
            activity: None,
            preparation: None,
            configuration: None,
            _budget: Box::new(budget),
            clock: Arc::clone(&clock),
        };
        if let Err(reason) = failure._budget.remaining(clock.as_ref()) {
            failure.reason = reason;
            return Err(failure);
        }
        let lease = match ArchiveActivity::acquire(Arc::clone(&root)) {
            Ok(lease) => lease,
            Err(preparation) => {
                failure.reason = preparation.reason();
                failure.preparation = Some(preparation);
                return Err(failure);
            }
        };
        let custody = ArchivePreparationCustody {
            root: Arc::clone(&root),
            lease: Arc::clone(&lease),
            clock: Arc::clone(&clock),
        };
        Ok((
            Self {
                root,
                lease,
                budget: *failure._budget,
                clock,
            },
            custody,
        ))
    }

    pub fn prepare(self) -> Result<OwnedPreparedArchiveOperation, OwnedArchivePreparationFailure> {
        let Self {
            root,
            lease,
            budget,
            clock,
        } = self;
        let operation = PreparedArchiveOperation::prepare(root, budget, clock, Some(lease))?;
        if let Err(reason) = operation.revalidate() {
            let PreparedArchiveOperation {
                activity,
                configuration,
                budget,
                clock,
            } = operation;
            return Err(OwnedArchivePreparationFailure {
                reason,
                root: Arc::clone(activity.journal_root()),
                activity: Some(activity),
                preparation: None,
                configuration: Some(Box::new(configuration)),
                _budget: Box::new(budget),
                clock,
            });
        }
        Ok(OwnedPreparedArchiveOperation { operation })
    }

    pub fn into_owned_hold(self) -> OwnedArchivePreparationInputHold {
        OwnedArchivePreparationInputHold { input: self }
    }
}

#[cfg(all(test, unix, feature = "full-tests"))]
mod custody_tests;
