// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The finite planning worker retains its original admission owners.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
};

use jiff::ZonedDateTime;
use serde_json::json;
use solstone_core_backup::archive_activity::{
    ArchivePreparationCustody, OwnedArchivePreparationInput, OwnedPreparedArchiveHold,
};
use solstone_core_backup_runtime::{
    DirectReadFinishOwner, DirectReadFinishState, OwnedAdmittedArchiveHold,
    OwnedArchiveAdmissionFailure, OwnedDirectReadFinish, UreqHttpTransport,
    admit_prepared_archive_owned_creator_installed, resolve_rclone_member,
};
use solstone_core_offload::run::{
    self, OwnedOffloadPlanFinish, OwnedOffloadPlanHold, OwnedOffloadPlanInputFailure,
    OwnedOffloadPlanInputs, SettledOffloadPlanReport,
};
use solstone_core_offload::run_record::{
    RunEnd, RunRecord, held_plan, refused_admission, refused_by_archive, refused_plan,
};

use super::{
    ArchivePayload, ArchiveTicket, OwnedArchiveBegin, Reservation, entry_current, return_owned,
    runtime_facts, start_owned_worker,
};
use crate::{
    offload_report,
    operation::{SharedOperationSlot, Terminal},
};

enum ReturnState {
    UnusedRetirement(Box<solstone_core_backup::archive_activity::OwnedUnusedArchiveRetirement>),
    AdmissionClosed(OwnedArchiveAdmissionFailure),
    Refused(OwnedDirectReadFinish),
    Preflight {
        prepared: Box<OwnedPreparedArchiveHold>,
        failure: OwnedOffloadPlanInputFailure,
    },
    Admission {
        input: Box<OwnedOffloadPlanInputs>,
        failure: OwnedArchiveAdmissionFailure,
    },
    Entry {
        input: Box<OwnedOffloadPlanInputs>,
        admitted: Box<OwnedAdmittedArchiveHold>,
        outside: DirectReadFinishOwner,
    },
    Held {
        actor: Box<OwnedOffloadPlanHold>,
        outside: DirectReadFinishOwner,
    },
    Finished {
        report: Box<SettledOffloadPlanReport>,
        runtime: OwnedDirectReadFinish,
    },
    ActorUnknown {
        runtime: OwnedDirectReadFinish,
    },
    FinishUnknown {
        report: Box<SettledOffloadPlanReport>,
    },
}

/// Concrete closed custody. Borrowed facts cannot extract or discharge owners.
#[must_use]
pub struct OffloadReturn {
    state: ReturnState,
}

impl OffloadReturn {
    /// End a creation refused before any archive writer, copy or record: the
    /// preflight, admission and entry refusals. Every later state holds.
    pub(super) fn release(self) -> Result<(), Box<Self>> {
        let held = |state| Err(Box::new(Self { state }));
        match self.state {
            ReturnState::Preflight { prepared, failure } => {
                if !Arc::ptr_eq(prepared.carrier(), failure.carrier()) {
                    return held(ReturnState::Preflight { prepared, failure });
                }
                drop(failure);
                prepared.retire_unused().map_err(|retirement| {
                    Box::new(Self {
                        state: ReturnState::UnusedRetirement(Box::new(retirement)),
                    })
                })
            }
            ReturnState::Admission { input, failure } => {
                if !failure
                    .carrier()
                    .is_some_and(|carrier| Arc::ptr_eq(input.carrier(), carrier))
                {
                    return held(ReturnState::Admission { input, failure });
                }
                // Planning inputs hold only a shared carrier. Drop them before
                // the actual admission owner attempts retirement.
                drop(input);
                match failure.release() {
                    Ok(()) => Ok(()),
                    Err(failure) => held(ReturnState::AdmissionClosed(*failure)),
                }
            }
            ReturnState::Entry {
                input,
                admitted,
                outside,
            } => {
                if !Arc::ptr_eq(input.carrier(), admitted.carrier())
                    || !Arc::ptr_eq(admitted.carrier(), outside.carrier())
                    || !Arc::ptr_eq(admitted.owned_clock(), outside.owned_clock())
                {
                    return held(ReturnState::Entry {
                        input,
                        admitted,
                        outside,
                    });
                }
                match (*admitted).release_refused() {
                    Ok(read) => {
                        drop(input);
                        let runtime = outside.finish_refused(read);
                        if runtime.released() {
                            Ok(())
                        } else {
                            held(ReturnState::Refused(runtime))
                        }
                    }
                    Err(admitted) => held(ReturnState::Entry {
                        input,
                        admitted,
                        outside,
                    }),
                }
            }
            ReturnState::AdmissionClosed(failure) => failure.release().map_err(|failure| {
                Box::new(Self {
                    state: ReturnState::AdmissionClosed(*failure),
                })
            }),
            state => held(state),
        }
    }

    pub fn runtime(&self) -> Option<&OwnedDirectReadFinish> {
        match &self.state {
            ReturnState::Finished { runtime, .. }
            | ReturnState::ActorUnknown { runtime }
            | ReturnState::Refused(runtime) => Some(runtime),
            _ => None,
        }
    }
    pub fn outside(&self) -> Option<&DirectReadFinishOwner> {
        match &self.state {
            ReturnState::Entry { outside, .. } | ReturnState::Held { outside, .. } => Some(outside),
            _ => None,
        }
    }
    pub fn admission_failure(&self) -> Option<&OwnedArchiveAdmissionFailure> {
        match &self.state {
            ReturnState::Admission { failure, .. } | ReturnState::AdmissionClosed(failure) => {
                Some(failure)
            }
            _ => None,
        }
    }
    pub fn planned_input_failure(&self) -> Option<&OwnedOffloadPlanInputFailure> {
        match &self.state {
            ReturnState::Preflight { failure, .. } => Some(failure),
            _ => None,
        }
    }
    pub fn planned_ready(&self) -> Option<&OwnedOffloadPlanInputs> {
        match &self.state {
            ReturnState::Admission { input, .. } | ReturnState::Entry { input, .. } => Some(input),
            _ => None,
        }
    }
    pub fn plan_hold(&self) -> Option<&OwnedOffloadPlanHold> {
        match &self.state {
            ReturnState::Held { actor, .. } => Some(actor),
            _ => None,
        }
    }
    pub fn plan_report(&self) -> Option<&SettledOffloadPlanReport> {
        match &self.state {
            ReturnState::Finished { report, .. } | ReturnState::FinishUnknown { report } => {
                Some(report)
            }
            _ => None,
        }
    }
    pub(super) fn matches(
        &self,
        reservation: &Reservation,
        custody: Option<&ArchivePreparationCustody>,
    ) -> bool {
        let (root, clock) = match &self.state {
            ReturnState::UnusedRetirement(retirement) => {
                (retirement.journal_root(), Some(retirement.owned_clock()))
            }
            ReturnState::AdmissionClosed(failure) => {
                (failure.journal_root(), failure.owned_clock())
            }
            ReturnState::Refused(runtime) => (runtime.journal_root(), Some(runtime.owned_clock())),
            ReturnState::Preflight { prepared, failure } => {
                if !Arc::ptr_eq(prepared.carrier(), failure.carrier()) {
                    return false;
                }
                (prepared.journal_root(), Some(prepared.owned_clock()))
            }
            ReturnState::Admission { input, failure } => {
                if !failure
                    .carrier()
                    .is_some_and(|carrier| Arc::ptr_eq(input.carrier(), carrier))
                {
                    return false;
                }
                (failure.journal_root(), failure.owned_clock())
            }
            ReturnState::Entry {
                input,
                admitted,
                outside,
            } => {
                if !Arc::ptr_eq(input.carrier(), admitted.carrier())
                    || !Arc::ptr_eq(admitted.carrier(), outside.carrier())
                    || !Arc::ptr_eq(admitted.journal_root(), outside.journal_root())
                    || !Arc::ptr_eq(admitted.owned_clock(), outside.owned_clock())
                {
                    return false;
                }
                (outside.journal_root(), Some(outside.owned_clock()))
            }
            ReturnState::Held { actor, outside } => {
                if !Arc::ptr_eq(actor.carrier(), outside.carrier()) {
                    return false;
                }
                (outside.journal_root(), Some(outside.owned_clock()))
            }
            ReturnState::Finished { runtime, .. } | ReturnState::ActorUnknown { runtime } => {
                (runtime.journal_root(), Some(runtime.owned_clock()))
            }
            ReturnState::FinishUnknown { .. } => {
                let Some(custody) = custody else {
                    return false;
                };
                (custody.journal_root(), Some(custody.owned_clock()))
            }
        };
        Arc::ptr_eq(root, &reservation.root)
            && clock.is_some_and(|clock| Arc::ptr_eq(clock, &reservation.clock))
    }
}

/// What a planned run leaves to be recorded, kept apart from its owners.
pub struct PlannedRun {
    pub record: RunRecord,
    pub end: RunEnd,
}

impl Default for PlannedRun {
    fn default() -> Self {
        Self {
            record: RunRecord::default(),
            end: RunEnd::Stalled(run::OFFLOAD_STALL_UNEXPECTED_ERROR),
        }
    }
}

/// Execute planning synchronously; metadata-only settlement uses the same owner.
pub fn create_planned<'a>(
    slot: &SharedOperationSlot,
    begin: OwnedArchiveBegin,
    at: ZonedDateTime,
    restic: impl Into<solstone_core_backup_runtime::ResticInvocation<'a>>,
) -> PlannedRun {
    let mut planned = PlannedRun::default();
    let cancellation = begin.budget.cancellation().cloned();
    execute(slot, begin, at, restic.into(), &mut planned);
    // Not every refusal along the way says that it was a stop that caused it.
    if cancellation.is_some_and(|stop| stop.is_cancelled())
        && matches!(planned.end, RunEnd::Stalled(_))
    {
        planned.end = RunEnd::NotRun;
    }
    planned
}

fn execute(
    slot: &SharedOperationSlot,
    begin: OwnedArchiveBegin,
    at: ZonedDateTime,
    restic: solstone_core_backup_runtime::ResticInvocation<'_>,
    planned: &mut PlannedRun,
) {
    if !start_owned_worker(slot, &begin.ticket) {
        planned.end = RunEnd::NotRun;
        let ticket = ArchiveTicket(Arc::clone(&begin.ticket.0));
        return return_owned(
            slot,
            ticket,
            None,
            ArchivePayload::BeginHeld(Box::new(begin)),
            Terminal::error("failed"),
        );
    }
    let (ticket, root, budget, clock) = begin.into_parts();
    solstone_core_offload::ledger::settle_unfinished_lines(&root);
    let (input, custody) = match OwnedArchivePreparationInput::capture(root, budget, clock) {
        Ok(pair) => pair,
        Err(failure) => {
            planned.end = refused_admission(failure.reason());
            planned.record.refused(failure.reason().into(), None);
            let mut terminal = Terminal::error("failed");
            terminal.report = Some(super::preparation_refused_report(&failure));
            return return_owned(
                slot,
                ticket,
                None,
                ArchivePayload::PreparationFailure(Box::new(failure)),
                terminal,
            );
        }
    };
    let mut terminal = Terminal::error("failed");
    let mut phase = "preparation";
    // Original lease custody stays outside preparation, preflight and admission.
    let admitted = catch_unwind(AssertUnwindSafe(|| {
        let prepared = input.prepare().map_err(|failure| {
            planned.end = refused_admission(failure.reason());
            planned.record.refused(failure.reason().into(), None);
            terminal.report = Some(super::preparation_refused_report(&failure));
            ArchivePayload::PreparationFailure(Box::new(failure))
        })?;
        #[cfg(all(test, feature = "full-tests", target_os = "linux"))]
        tests::prepared();
        phase = "preflight";
        let ready = match run::prepare_owned_offload_plan(&prepared, at) {
            Ok(ready) => Box::new(ready),
            Err(failure) => {
                planned.end = refused_plan(Some(failure.reason()), failure.planning());
                planned.record.unplanned(failure.reason());
                terminal.report = Some(offload_report::planned_input_failure(&failure));
                return Err(ArchivePayload::Offload(Box::new(OffloadReturn {
                    state: ReturnState::Preflight {
                        prepared: Box::new(prepared.into_owned_hold()),
                        failure,
                    },
                })));
            }
        };
        terminal.report = Some(offload_report::planned_inputs(&ready));
        #[cfg(all(test, feature = "full-tests", target_os = "linux"))]
        tests::after_preflight(slot);
        phase = "admission";
        // An operated writer needs the installed rclone; without it admission
        // refuses before any broker session is issued.
        let rclone = restic.executable_path().and_then(|_| {
            prepared
                .configuration()
                .binding()
                .and_then(|_| std::env::current_exe().ok())
                .and_then(|executable| resolve_rclone_member(&executable).ok())
        });
        match admit_prepared_archive_owned_creator_installed(
            prepared,
            restic,
            rclone.as_deref(),
            env!("CARGO_PKG_VERSION"),
            &UreqHttpTransport,
        ) {
            Ok(installed) => Ok((ready, installed)),
            Err(failure) => {
                planned.end = refused_by_archive(failure.error());
                planned
                    .record
                    .refused(failure.error(), failure.last_words());
                if let Some(report) = terminal.report.as_mut() {
                    report["admission"] = offload_report::admission_failure(&failure);
                }
                Err(ArchivePayload::Offload(Box::new(OffloadReturn {
                    state: ReturnState::Admission {
                        input: ready,
                        failure,
                    },
                })))
            }
        }
    }));
    let (ready, installed) = match admitted {
        Ok(Ok(pair)) => pair,
        Ok(Err(payload)) => return return_owned(slot, ticket, Some(custody), payload, terminal),
        Err(_) => {
            terminal.report.get_or_insert_with(|| json!({}))[phase] = json!({"state":"unknown"});
            return return_owned(
                slot,
                ticket,
                Some(custody),
                ArchivePayload::EarlyUnknown,
                terminal,
            );
        }
    };
    let (admitted, outside) = installed.into_parts();
    let entrance = if !Arc::ptr_eq(admitted.journal_root(), &ticket.0.root)
        || !Arc::ptr_eq(admitted.prepared_operation().owned_clock(), &ticket.0.clock)
        || !Arc::ptr_eq(admitted.carrier(), ready.carrier())
        || !Arc::ptr_eq(admitted.carrier(), outside.carrier())
        || !Arc::ptr_eq(admitted.journal_root(), outside.journal_root())
        || !Arc::ptr_eq(
            admitted.prepared_operation().owned_clock(),
            outside.owned_clock(),
        ) {
        Err("failed")
    } else {
        entry_current(slot, &ticket)
    };
    if let Err(reason) = entrance {
        if reason == "cancelled" {
            planned.end = RunEnd::NotRun;
        }
        terminal.reason_code = Some(reason.into());
        return return_owned(
            slot,
            ticket,
            Some(custody),
            ArchivePayload::Offload(Box::new(OffloadReturn {
                state: ReturnState::Entry {
                    input: ready,
                    admitted: Box::new(admitted.into_owned_hold()),
                    outside,
                },
            })),
            terminal,
        );
    }
    #[cfg(all(test, feature = "full-tests", target_os = "linux"))]
    tests::admitted();
    // The outside finish owner survives actor and owning-settlement unwind.
    let actor = catch_unwind(AssertUnwindSafe(|| {
        let actor = run::create_owned_planned_offload_offers(admitted, *ready);
        project(&mut terminal, offload_report::plan(&actor));
        #[cfg(all(test, feature = "full-tests", target_os = "linux"))]
        tests::after_actor();
        match actor.finish() {
            OwnedOffloadPlanFinish::Held(hold) => {
                planned.record.held(&hold);
                planned.end = held_plan(&hold);
                terminal.report = Some(offload_report::plan_hold(&hold));
                Err(hold)
            }
            OwnedOffloadPlanFinish::Settled(settled) => {
                let (read, report) = settled.into_parts();
                planned.record.settled(&report);
                terminal.report = Some(offload_report::plan_settled(&report));
                Ok((read, Box::new(report)))
            }
        }
    }));
    let state = match actor {
        Ok(Err(actor)) => {
            terminal.report.get_or_insert_with(|| json!({}))["settlement"] =
                json!({"state":"held"});
            ReturnState::Held { actor, outside }
        }
        Ok(Ok((read, report))) => {
            terminal.report.get_or_insert_with(|| json!({}))["settlement"] =
                json!({"state":"settled"});
            // Genuine settled report remains outside consuming Runtime finish.
            match catch_unwind(AssertUnwindSafe(|| outside.finish_owned(read))) {
                Ok(runtime) => {
                    terminal.report.as_mut().expect("actual report")["runtime"] =
                        runtime_facts(&runtime);
                    if runtime.state() == DirectReadFinishState::Completed {
                        terminal.phase = "done".into();
                        terminal.reason_code = None;
                        planned.end = planned.record.done(report.planning());
                    }
                    ReturnState::Finished { report, runtime }
                }
                Err(_) => {
                    terminal.report.as_mut().expect("actual report")["runtime"] =
                        json!({"state":"unknown"});
                    ReturnState::FinishUnknown { report }
                }
            }
        }
        Err(_) => {
            let runtime = outside.into_unknown();
            let report = terminal.report.get_or_insert_with(|| json!({}));
            report["settlement"] = json!({"state":"unknown"});
            report["runtime"] = runtime_facts(&runtime);
            ReturnState::ActorUnknown { runtime }
        }
    };
    return_owned(
        slot,
        ticket,
        Some(custody),
        ArchivePayload::Offload(Box::new(OffloadReturn { state })),
        terminal,
    );
}

/// What is known so far, kept should the finish that follows never return.
fn project(terminal: &mut Terminal, report: serde_json::Value) {
    terminal.report = Some(report);
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(target_os = "linux")]
mod tests;
