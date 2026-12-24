// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One installed CLI operation, retained through its actual print/exit boundary.

use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;

use jiff::Timestamp;
use jiff::tz::Offset;
use solstone_core_backup::archive_activity::{
    ArchivePreparationCustody, OwnedArchivePreparationFailure, OwnedArchivePreparationInput,
    OwnedPreparedArchiveHold, OwnedPreparedArchiveOperation,
};
use solstone_core_backup::archive_admission::{
    AdmissionError, ArchiveBudget, ArchiveConfiguration, Clock,
};
use solstone_core_backup::archive_readback::ReadbackError;
use solstone_core_backup_runtime::{
    ArchiveError, ClosedToolError, DirectReadFinishOwner, DirectReadFinishState,
    OwnedArchiveAdmissionFailure, OwnedDirectReadFinish, UreqHttpTransport,
    admit_prepared_archive_owned_creator_installed, resolve_rclone_member, resolve_restic_member,
};
use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::{JournalRoot, JournalRootError};
use solstone_core_retention::remove_marked::recover_interrupted_removals;
use solstone_core_retention::restore_intent::recover_abandoned_restores;

use crate::run::{
    OFFLOAD_STALL_ARCHIVE_FAILED, OFFLOAD_STALL_LOCKED, OFFLOAD_STALL_UNEXPECTED_ERROR,
    OwnedOffloadPlanFinish, OwnedOffloadPlanHold, OwnedOffloadPlanInputFailure,
    OwnedOffloadPlanInputs, SettledOffloadPlanReport, create_owned_planned_offload_offers,
    prepare_owned_offload_plan,
};
use crate::run_record::{
    RunEnd, RunRecord, held_plan, record_earlier_runs, refused_admission, refused_by_archive,
    refused_plan,
};

mod report;
mod stopped;
pub use report::{
    CliArchiveFact, CliCopyFact, CliCreationFacts, CliLedgerFact, CliMutationFact,
    CliObservedEffects, CliReconciliationFact,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CliUnwindPhase {
    Preparation,
    Preflight,
    Admission,
    Actor,
    PlanFinish,
    RuntimeFinish,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CliRunPhase {
    Prelaunch,
    Skipped,
    PreparationRefused,
    PreparedHeld,
    AdmissionRefused,
    PlanHeld,
    Finished,
    Unknown(CliUnwindPhase),
}

pub enum CliPrelaunchRefusal {
    DryRun,
    UnsupportedPlatform,
    NamespaceCooperationHeld,
    Root(JournalRootError),
    Budget(AdmissionError),
    Recovery(std::io::Error),
}

pub enum CliPreparedRefusal {
    Timestamp,
    Operation(AdmissionError),
    Custody(io::Error),
    Planning(Box<OwnedOffloadPlanInputFailure>),
    Executable(io::Error),
    Member(ClosedToolError),
}

enum Custody {
    Prelaunch {
        refusal: CliPrelaunchRefusal,
        _root: Option<Arc<JournalRoot>>,
        _clock: Arc<dyn Clock + Send + Sync>,
    },
    /// Offload is off in this journal's configuration, or the owner paused
    /// backup, so nothing was prepared.
    Skipped {
        paused: bool,
        _root: Arc<JournalRoot>,
        _clock: Arc<dyn Clock + Send + Sync>,
    },
    PreparationFailure {
        failure: Box<OwnedArchivePreparationFailure>,
        custody: Option<ArchivePreparationCustody>,
    },
    PreparedHold {
        prepared: Box<OwnedPreparedArchiveHold>,
        refusal: CliPreparedRefusal,
        readiness: Option<Box<OwnedOffloadPlanInputs>>,
        custody: ArchivePreparationCustody,
    },
    AdmissionFailure {
        failure: Box<OwnedArchiveAdmissionFailure>,
        readiness: Box<OwnedOffloadPlanInputs>,
        custody: ArchivePreparationCustody,
    },
    PlanHold {
        plan: Box<OwnedOffloadPlanHold>,
        outside: DirectReadFinishOwner,
        custody: ArchivePreparationCustody,
    },
    Finished {
        report: Box<SettledOffloadPlanReport>,
        runtime: OwnedDirectReadFinish,
        custody: ArchivePreparationCustody,
    },
    Unknown {
        phase: CliUnwindPhase,
        prepared: Option<Box<OwnedPreparedArchiveHold>>,
        readiness: Option<Box<OwnedOffloadPlanInputs>>,
        runtime: Option<OwnedDirectReadFinish>,
        report: Option<Box<SettledOffloadPlanReport>>,
        custody: ArchivePreparationCustody,
    },
}

/// Borrow output while retaining this complete concrete result through exit.
#[must_use = "Retain the whole offload result through the command receiving boundary"]
pub struct OwnedOffloadCliRun {
    custody: Custody,
    observed: CliObservedEffects,
    binding_errors: Vec<io::Error>,
    stdout: String,
    stderr: String,
    exit_code: i32,
}

impl std::fmt::Debug for OwnedOffloadCliRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedOffloadCliRun")
            .field("phase", &self.phase())
            .field("exit_code", &self.exit_code)
            .finish_non_exhaustive()
    }
}

impl OwnedOffloadCliRun {
    pub fn output(&self) -> (&str, &str, i32) {
        (&self.stdout, &self.stderr, self.exit_code)
    }
    pub fn observed(&self) -> &CliObservedEffects {
        &self.observed
    }
    pub fn binding_errors(&self) -> &[io::Error] {
        &self.binding_errors
    }
    pub fn phase(&self) -> CliRunPhase {
        match &self.custody {
            Custody::Prelaunch { .. } => CliRunPhase::Prelaunch,
            Custody::Skipped { .. } => CliRunPhase::Skipped,
            Custody::PreparationFailure { .. } => CliRunPhase::PreparationRefused,
            Custody::PreparedHold { .. } => CliRunPhase::PreparedHeld,
            Custody::AdmissionFailure { .. } => CliRunPhase::AdmissionRefused,
            Custody::PlanHold { .. } => CliRunPhase::PlanHeld,
            Custody::Finished { .. } => CliRunPhase::Finished,
            Custody::Unknown { phase, .. } => CliRunPhase::Unknown(*phase),
        }
    }
    pub fn preparation_custody(&self) -> Option<&ArchivePreparationCustody> {
        match &self.custody {
            Custody::Prelaunch { .. } | Custody::Skipped { .. } => None,
            Custody::PreparationFailure { custody, .. } => custody.as_ref(),
            Custody::PreparedHold { custody, .. }
            | Custody::AdmissionFailure { custody, .. }
            | Custody::PlanHold { custody, .. }
            | Custody::Finished { custody, .. }
            | Custody::Unknown { custody, .. } => Some(custody),
        }
    }
    pub fn prelaunch_refusal(&self) -> Option<&CliPrelaunchRefusal> {
        match &self.custody {
            Custody::Prelaunch { refusal, .. } => Some(refusal),
            _ => None,
        }
    }
    pub fn preparation_failure(&self) -> Option<&OwnedArchivePreparationFailure> {
        match &self.custody {
            Custody::PreparationFailure { failure, .. } => Some(failure),
            _ => None,
        }
    }
    pub fn prepared_hold(&self) -> Option<&OwnedPreparedArchiveHold> {
        match &self.custody {
            Custody::PreparedHold { prepared, .. } => Some(prepared),
            Custody::Unknown { prepared, .. } => prepared.as_deref(),
            _ => None,
        }
    }
    pub fn prepared_refusal(&self) -> Option<&CliPreparedRefusal> {
        match &self.custody {
            Custody::PreparedHold { refusal, .. } => Some(refusal),
            _ => None,
        }
    }
    pub fn ready_inputs(&self) -> Option<&OwnedOffloadPlanInputs> {
        match &self.custody {
            Custody::PreparedHold { readiness, .. } | Custody::Unknown { readiness, .. } => {
                readiness.as_deref()
            }
            Custody::AdmissionFailure { readiness, .. } => Some(readiness),
            _ => None,
        }
    }
    pub fn admission_failure(&self) -> Option<&OwnedArchiveAdmissionFailure> {
        match &self.custody {
            Custody::AdmissionFailure { failure, .. } => Some(failure),
            _ => None,
        }
    }
    pub fn plan_hold(&self) -> Option<&OwnedOffloadPlanHold> {
        match &self.custody {
            Custody::PlanHold { plan, .. } => Some(plan),
            _ => None,
        }
    }
    pub fn outside_owner(&self) -> Option<&DirectReadFinishOwner> {
        match &self.custody {
            Custody::PlanHold { outside, .. } => Some(outside),
            _ => None,
        }
    }
    pub fn settled_report(&self) -> Option<&SettledOffloadPlanReport> {
        match &self.custody {
            Custody::Finished { report, .. } => Some(report),
            Custody::Unknown { report, .. } => report.as_deref(),
            _ => None,
        }
    }
    pub fn runtime(&self) -> Option<&OwnedDirectReadFinish> {
        match &self.custody {
            Custody::Finished { runtime, .. } => Some(runtime),
            Custody::Unknown { runtime, .. } => runtime.as_ref(),
            _ => None,
        }
    }

    /// Add what this batch listed to the run's record.
    fn listed(&self, record: &mut RunRecord) {
        if let Some(report) = self.settled_report() {
            record.settled(report);
        } else if let Some(plan) = self.plan_hold() {
            record.held(plan);
        } else {
            match &self.custody {
                Custody::AdmissionFailure { failure, .. } => {
                    record.refused(failure.error(), failure.last_words());
                }
                Custody::PreparationFailure { failure, .. } => {
                    record.refused(failure.reason().into(), None);
                }
                Custody::PreparedHold { refusal, .. } => match refusal {
                    CliPreparedRefusal::Planning(failure) => record.unplanned(failure.reason()),
                    CliPreparedRefusal::Operation(error) => record.refused((*error).into(), None),
                    CliPreparedRefusal::Executable(_) | CliPreparedRefusal::Member(_) => {
                        record.refused(ArchiveError::ToolUnavailable, None);
                    }
                    CliPreparedRefusal::Timestamp | CliPreparedRefusal::Custody(_) => {}
                },
                _ => {}
            }
        }
    }

    /// Whether this run stopped because the backup was locked.
    fn met_a_lock(&self) -> bool {
        let stopped_by = match &self.custody {
            Custody::AdmissionFailure { failure, .. } => match failure.error() {
                ArchiveError::Readback(error) => Some(error),
                _ => None,
            },
            Custody::PlanHold { plan, .. } => plan.readback_error(),
            _ => None,
        };
        stopped_by == Some(ReadbackError::ToolRefused { reason: "locked" })
    }

    /// How the run ended, if this was its last batch.
    fn end(&self, record: &RunRecord) -> RunEnd {
        if self.met_a_lock() {
            return RunEnd::Stalled(OFFLOAD_STALL_LOCKED);
        }
        match &self.custody {
            Custody::Prelaunch { refusal, .. } => match refusal {
                CliPrelaunchRefusal::DryRun
                | CliPrelaunchRefusal::UnsupportedPlatform
                | CliPrelaunchRefusal::NamespaceCooperationHeld
                | CliPrelaunchRefusal::Root(_) => RunEnd::NotRun,
                CliPrelaunchRefusal::Budget(error) => refused_admission(*error),
                CliPrelaunchRefusal::Recovery(_) => RunEnd::Stalled(OFFLOAD_STALL_UNEXPECTED_ERROR),
            },
            Custody::Skipped { .. } => RunEnd::NotRun,
            Custody::PreparationFailure { failure, .. } => refused_admission(failure.reason()),
            Custody::PreparedHold { refusal, .. } => match refusal {
                CliPreparedRefusal::Planning(failure) => {
                    refused_plan(Some(failure.reason()), failure.planning())
                }
                CliPreparedRefusal::Operation(error) => refused_admission(*error),
                CliPreparedRefusal::Executable(_) | CliPreparedRefusal::Member(_) => {
                    RunEnd::Stalled(OFFLOAD_STALL_ARCHIVE_FAILED)
                }
                CliPreparedRefusal::Timestamp | CliPreparedRefusal::Custody(_) => {
                    RunEnd::Stalled(OFFLOAD_STALL_UNEXPECTED_ERROR)
                }
            },
            Custody::AdmissionFailure { failure, .. } => refused_by_archive(failure.error()),
            Custody::PlanHold { plan, .. } => held_plan(plan),
            Custody::Finished { report, .. } if self.exit_code == 0 => {
                record.done(report.planning())
            }
            Custody::Finished { .. } | Custody::Unknown { .. } => {
                RunEnd::Stalled(OFFLOAD_STALL_UNEXPECTED_ERROR)
            }
        }
    }

    fn receive(custody: Custody, observed: CliObservedEffects, locale: &str) -> Self {
        let mut run = Self {
            custody,
            observed,
            binding_errors: Vec::new(),
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 1,
        };
        if let Some(custody) = run.preparation_custody()
            && let Err(error) = custody.revalidate()
        {
            run.binding_errors.push(error);
        }
        run.render(locale);
        if let Some(custody) = run.preparation_custody()
            && let Err(error) = custody.revalidate()
        {
            run.binding_errors.push(error);
            run.render(locale);
        }
        run
    }
}

/// Whether this host runs the installed offload producer. Elsewhere every
/// non-preview run is refused before it opens the journal.
pub const PRODUCER_SUPPORTED: bool = cfg!(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows"
));

/// Run the installed offload producer while retaining its complete outcome.
///
/// One plan holds every selected segment open until its offers publish, so a
/// plan takes a bounded batch. While a batch settles with relief still needed,
/// plan the next one: each published batch counts toward the next projection.
/// No batch starts after `BATCH_START_WINDOW`, so a scheduled run ends inside
/// its maintenance cap (7 hours) instead of being stopped mid-batch.
pub fn run_cli_offload(
    journal: &Path,
    clock: Arc<dyn Clock + Send + Sync>,
    dry_run: bool,
) -> OwnedOffloadCliRun {
    let locale =
        solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH);
    run_cli_offload_in(journal, clock, dry_run, locale)
}

pub fn run_cli_offload_in(
    journal: &Path,
    clock: Arc<dyn Clock + Send + Sync>,
    dry_run: bool,
    locale: &str,
) -> OwnedOffloadCliRun {
    const BATCH_START_WINDOW: std::time::Duration = std::time::Duration::from_secs(4 * 60 * 60);
    let started = std::time::Instant::now();
    let mut earlier = String::new();
    let mut batch = 1usize;
    let mut projected = u64::MAX;
    let mut record = RunRecord::default();
    // Nothing writes settings from the first batch's reading of them until the
    // last batch has returned.
    let mut record_failures = Vec::new();
    if !dry_run && PRODUCER_SUPPORTED {
        record_failures.extend(record_earlier_runs(journal));
    }
    loop {
        let (custody, observed) = run_cli_offload_batch(journal, Arc::clone(&clock), dry_run);
        let mut run = OwnedOffloadCliRun::receive(custody, observed, locale);
        run.listed(&mut record);
        let next = (run.phase() == CliRunPhase::Finished && run.exit_code == 0)
            .then(|| run.settled_report())
            .flatten()
            .map(SettledOffloadPlanReport::planning)
            .filter(|planning| {
                planning.batch_limited()
                    && planning.phase() == crate::run::OffloadPlanningPhase::OffersPublished
            })
            .and_then(|planning| planning.initial_projection())
            .map(|projection| projection.projected_local_bytes)
            // A batch that did not lower the projection would repeat forever.
            .filter(|next| *next < projected)
            .filter(|_| started.elapsed() < BATCH_START_WINDOW);
        if batch > 1 || next.is_some() {
            run.stdout
                .insert_str(0, &format!("offload_batch={batch}\n"));
        }
        let Some(next) = next else {
            run.stdout.insert_str(0, &earlier);
            record_failures.extend(record.write(journal, || clock.now_unix(), run.end(&record)));
            for failure in record_failures {
                run.stdout.push_str(&format!("record_failed={failure}\n"));
            }
            return run;
        };
        earlier.push_str(&run.stdout);
        // Settled: release this batch's activity before preparing the next.
        drop(run);
        projected = next;
        batch += 1;
    }
}

fn run_cli_offload_batch(
    journal: &Path,
    clock: Arc<dyn Clock + Send + Sync>,
    dry_run: bool,
) -> (Custody, CliObservedEffects) {
    let refusal = if dry_run {
        Some(CliPrelaunchRefusal::DryRun)
    } else if !PRODUCER_SUPPORTED {
        Some(CliPrelaunchRefusal::UnsupportedPlatform)
    } else {
        None
    };
    if let Some(refusal) = refusal {
        return (
            Custody::Prelaunch {
                refusal,
                _root: None,
                _clock: clock,
            },
            CliObservedEffects::default(),
        );
    }
    let root = match JournalRoot::open(journal) {
        Ok(root) => Arc::new(root),
        Err(error) => {
            return (
                Custody::Prelaunch {
                    refusal: CliPrelaunchRefusal::Root(error),
                    _root: None,
                    _clock: clock,
                },
                CliObservedEffects::default(),
            );
        }
    };
    crate::ledger::settle_unfinished_lines(&root);
    // A run, removal or restore interrupted by a crash would refuse this
    // admission. Recovery may hash originals, so it runs before the deadline starts.
    if let Ok(activity) = ActivityLease::try_acquire(Arc::clone(&root))
        && let Err(error) = recover_interrupted_removals(&activity)
            .and_then(|_| recover_abandoned_restores(&activity).map(|_| ()))
    {
        return (
            Custody::Prelaunch {
                refusal: CliPrelaunchRefusal::Recovery(error),
                _root: Some(root),
                _clock: clock,
            },
            CliObservedEffects::default(),
        );
    }
    // Offload stays off until the owner turns it on, and a scheduled run then
    // has nothing to do; a paused backup likewise offloads nothing. Configuration
    // that can't be read goes on to preparation, which refuses it.
    let captured = ArchiveConfiguration::capture(&root).ok();
    if let Some(config) = captured.filter(|config| !config.offload_enabled() || config.paused()) {
        return (
            Custody::Skipped {
                paused: config.paused(),
                _root: root,
                _clock: clock,
            },
            CliObservedEffects::default(),
        );
    }
    let budget = match ArchiveBudget::new(clock.as_ref()) {
        Ok(budget) => budget,
        Err(error) => {
            return (
                Custody::Prelaunch {
                    refusal: CliPrelaunchRefusal::Budget(error),
                    _root: Some(root),
                    _clock: clock,
                },
                CliObservedEffects::default(),
            );
        }
    };
    let (input, custody) = match OwnedArchivePreparationInput::capture(root, budget, clock) {
        Ok(pair) => pair,
        Err(failure) => {
            return (
                Custody::PreparationFailure {
                    failure: Box::new(failure),
                    custody: None,
                },
                CliObservedEffects::default(),
            );
        }
    };
    let prepared = match catch_unwind(AssertUnwindSafe(|| {
        test_cut(CliUnwindPhase::Preparation);
        input.prepare()
    })) {
        Ok(Ok(prepared)) => prepared,
        Ok(Err(failure)) => {
            return (
                Custody::PreparationFailure {
                    failure: Box::new(failure),
                    custody: Some(custody),
                },
                CliObservedEffects::default(),
            );
        }
        Err(_) => {
            return unknown(
                CliUnwindPhase::Preparation,
                custody,
                None,
                None,
                None,
                None,
                CliObservedEffects::default(),
            );
        }
    };
    let Ok(at) = Timestamp::new(prepared.owned_clock().now_unix(), 0) else {
        return (
            Custody::PreparedHold {
                prepared: Box::new(prepared.into_owned_hold()),
                refusal: CliPreparedRefusal::Timestamp,
                readiness: None,
                custody,
            },
            CliObservedEffects::default(),
        );
    };
    let readiness = match catch_unwind(AssertUnwindSafe(|| {
        test_cut(CliUnwindPhase::Preflight);
        prepare_owned_offload_plan(&prepared, solstone_core_time::at_offset(at, Offset::UTC))
    })) {
        Ok(Ok(readiness)) => readiness,
        Ok(Err(failure)) => {
            let observed = CliObservedEffects::planning(failure.planning());
            return (
                Custody::PreparedHold {
                    prepared: Box::new(prepared.into_owned_hold()),
                    refusal: CliPreparedRefusal::Planning(Box::new(failure)),
                    readiness: None,
                    custody,
                },
                observed,
            );
        }
        Err(_) => {
            return unknown(
                CliUnwindPhase::Preflight,
                custody,
                Some(Box::new(prepared.into_owned_hold())),
                None,
                None,
                None,
                CliObservedEffects::default(),
            );
        }
    };
    let observed = CliObservedEffects::planning(readiness.planning());
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(error) => {
            return (
                Custody::PreparedHold {
                    prepared: Box::new(prepared.into_owned_hold()),
                    refusal: CliPreparedRefusal::Executable(error),
                    readiness: Some(Box::new(readiness)),
                    custody,
                },
                observed,
            );
        }
    };
    let operated = prepared.configuration().binding().is_some();
    let tools = resolve_restic_member(&executable).and_then(|restic| {
        let rclone = if operated {
            Some(resolve_rclone_member(&executable)?)
        } else {
            None
        };
        Ok((restic, rclone))
    });
    let (restic, rclone) = match tools {
        Ok(tools) => tools,
        Err(error) => {
            return (
                Custody::PreparedHold {
                    prepared: Box::new(prepared.into_owned_hold()),
                    refusal: CliPreparedRefusal::Member(error),
                    readiness: Some(Box::new(readiness)),
                    custody,
                },
                observed,
            );
        }
    };
    let refusal = match custody.revalidate() {
        Err(error) => Some(CliPreparedRefusal::Custody(error)),
        Ok(()) => prepared
            .revalidate()
            .err()
            .map(CliPreparedRefusal::Operation),
    };
    if let Some(refusal) = refusal {
        return (
            Custody::PreparedHold {
                prepared: Box::new(prepared.into_owned_hold()),
                refusal,
                readiness: Some(Box::new(readiness)),
                custody,
            },
            observed,
        );
    }
    run_prepared_batch(
        prepared,
        readiness,
        custody,
        observed,
        &restic,
        rclone.as_deref(),
    )
}

/// Everything a batch does with the backup, once the tools are found.
fn run_prepared_batch(
    prepared: OwnedPreparedArchiveOperation,
    readiness: OwnedOffloadPlanInputs,
    custody: ArchivePreparationCustody,
    observed: CliObservedEffects,
    restic: &Path,
    rclone: Option<&Path>,
) -> (Custody, CliObservedEffects) {
    let creator = match catch_unwind(AssertUnwindSafe(|| {
        test_cut(CliUnwindPhase::Admission);
        admit_prepared_archive_owned_creator_installed(
            prepared,
            restic,
            rclone,
            env!("CARGO_PKG_VERSION"),
            &UreqHttpTransport,
        )
    })) {
        Ok(Ok(creator)) => creator,
        Ok(Err(failure)) => {
            return (
                Custody::AdmissionFailure {
                    failure: Box::new(failure),
                    readiness: Box::new(readiness),
                    custody,
                },
                observed,
            );
        }
        Err(_) => {
            return unknown(
                CliUnwindPhase::Admission,
                custody,
                None,
                Some(Box::new(readiness)),
                None,
                None,
                observed,
            );
        }
    };
    let (admitted, outside) = creator.into_parts();
    let plan = match catch_unwind(AssertUnwindSafe(|| {
        test_cut(CliUnwindPhase::Actor);
        create_owned_planned_offload_offers(admitted, readiness)
    })) {
        Ok(plan) => plan,
        Err(_) => {
            return unknown(
                CliUnwindPhase::Actor,
                custody,
                None,
                None,
                Some(outside.into_unknown()),
                None,
                observed,
            );
        }
    };
    let observed = CliObservedEffects::active(&plan);
    let finish = catch_unwind(AssertUnwindSafe(|| {
        test_cut(CliUnwindPhase::PlanFinish);
        plan.finish()
    }));
    match finish {
        Ok(OwnedOffloadPlanFinish::Held(plan)) => {
            let observed = CliObservedEffects::held(&plan);
            (
                Custody::PlanHold {
                    plan,
                    outside,
                    custody,
                },
                observed,
            )
        }
        Ok(OwnedOffloadPlanFinish::Settled(settled)) => {
            let (read, report) = settled.into_parts();
            let observed = CliObservedEffects::settled(&report);
            // The actual report is outside the consuming finish catch.
            let finish = catch_unwind(AssertUnwindSafe(|| {
                test_cut(CliUnwindPhase::RuntimeFinish);
                outside.finish_owned(read)
            }));
            match finish {
                Ok(runtime) => (
                    Custody::Finished {
                        report: Box::new(report),
                        runtime,
                        custody,
                    },
                    observed,
                ),
                Err(_) => unknown(
                    CliUnwindPhase::RuntimeFinish,
                    custody,
                    None,
                    None,
                    None,
                    Some(Box::new(report)),
                    observed,
                ),
            }
        }
        Err(_) => unknown(
            CliUnwindPhase::PlanFinish,
            custody,
            None,
            None,
            Some(outside.into_unknown()),
            None,
            observed,
        ),
    }
}

fn unknown(
    phase: CliUnwindPhase,
    custody: ArchivePreparationCustody,
    prepared: Option<Box<OwnedPreparedArchiveHold>>,
    readiness: Option<Box<OwnedOffloadPlanInputs>>,
    runtime: Option<OwnedDirectReadFinish>,
    report: Option<Box<SettledOffloadPlanReport>>,
    observed: CliObservedEffects,
) -> (Custody, CliObservedEffects) {
    (
        Custody::Unknown {
            phase,
            prepared,
            readiness,
            runtime,
            report,
            custody,
        },
        observed,
    )
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    #[cfg(target_os = "android")]
    static PANIC_AT: Box<std::cell::Cell<Option<CliUnwindPhase>>> = Box::new(std::cell::Cell::new(None));
    #[cfg(not(target_os = "android"))]
    static PANIC_AT: std::cell::Cell<Option<CliUnwindPhase>> = const { std::cell::Cell::new(None) };
}

fn test_cut(phase: CliUnwindPhase) {
    #[cfg(all(test, feature = "full-tests", target_os = "linux"))]
    packaged::observe(phase);
    #[cfg(all(test, feature = "full-tests"))]
    PANIC_AT.with(|cut| {
        if cut.get() == Some(phase) {
            cut.set(None);
            panic!("CLI consuming cut: {phase:?}");
        }
    });
    #[cfg(not(all(test, feature = "full-tests")))]
    let _ = phase;
}

#[cfg(test)]
mod tests;

#[cfg(all(test, feature = "full-tests", target_os = "linux"))]
mod packaged;
