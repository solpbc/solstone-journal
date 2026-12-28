// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Diagnostic observations only. These copies supply no settlement authority.

use std::fmt::Write;
use std::io;

use solstone_core_backup_runtime::{ArchiveError, ArchiveRemoteEffects, ArchiveSnapshot};
use solstone_core_journal_io::media::{Cleanup, MediaDigest, MediaIdentity};
use solstone_core_retention::archive_offer::{
    OffloadOfferRefusal, OffloadReconciliationDisposition, OffloadReconciliationGroup,
};
use solstone_core_retention::mark_mutation::{BoundMutationOutcome, MutationStatus};

use super::stopped::{stopped_archive, stopped_readback};
use super::*;
use crate::measurement::ProposedRelief;
use crate::run::{
    OffloadCreationRefusal, OffloadLedgerEffect, OffloadLedgerSync, OffloadLedgerWrite,
    OffloadPlanning, OffloadPlanningPhase, OwnedOffloadCreation, OwnedOffloadCreationHold,
    OwnedOffloadCreationOwner, OwnedOffloadPlan, OwnedOffloadPlanOwner,
    SettledOffloadCreationReport,
};
use solstone_core_cli_copy as copy;

#[derive(Clone, Debug)]
pub struct CliMutationFact {
    pub status: MutationStatus,
    pub published: bool,
    pub durability_uncertain: bool,
    pub observation_uncertain: bool,
    pub binding_refusals: usize,
    pub lock_uncertain: bool,
}
#[derive(Clone, Debug)]
pub struct CliReconciliationFact {
    pub disposition: &'static str,
    pub mutation: Option<CliMutationFact>,
    pub followup_refusal: bool,
}
#[derive(Clone, Debug)]
pub enum CliLedgerFact {
    Recorded {
        effect: OffloadLedgerEffect,
        durability: [OffloadLedgerSync; 4],
        confirmation: OffloadLedgerSync,
        failure_count: usize,
    },
    Refused {
        reason: &'static str,
        detail_available: bool,
    },
}
#[derive(Clone, Debug)]
pub enum CliArchiveFact {
    Returned(ArchiveSnapshot),
    Refused {
        error: ArchiveError,
        effects: ArchiveRemoteEffects,
    },
}
#[derive(Clone, Debug)]
pub struct CliCopyFact {
    pub digest: MediaDigest,
    pub identity: MediaIdentity,
    pub cleanup: Option<Cleanup>,
}
#[derive(Clone, Debug, Default)]
pub struct CliCreationFacts {
    pub publication: Option<CliMutationFact>,
    pub publication_refused: bool,
    pub archives: Vec<CliArchiveFact>,
    pub ledger: Vec<CliLedgerFact>,
    pub source_copies: Vec<CliCopyFact>,
    pub source_cleanups: Vec<crate::run::OffloadSourceCleanup>,
    pub partial_copy: bool,
    pub native_error: Option<io::ErrorKind>,
}

/// Last actually borrowed facts, also retained when a consuming callee unwinds.
#[derive(Clone, Debug, Default)]
pub struct CliObservedEffects {
    pub planning_phase: Option<OffloadPlanningPhase>,
    pub budget_bytes: Option<u64>,
    pub initial_projection: Option<ProposedRelief>,
    pub batch_limited: bool,
    pub reconciliation: Vec<CliReconciliationFact>,
    pub creation: Option<CliCreationFacts>,
}

pub(super) fn mutation(outcome: &BoundMutationOutcome) -> CliMutationFact {
    let (result, published, uncertainty) = match outcome {
        BoundMutationOutcome::Unchanged(result) => (result, false, None),
        BoundMutationOutcome::Published(result) => (result, true, None),
        BoundMutationOutcome::PublishedUncertain {
            candidate,
            uncertainty,
        } => (candidate, true, Some(uncertainty)),
    };
    CliMutationFact {
        status: result.status,
        published,
        durability_uncertain: uncertainty.is_some_and(|u| u.durability.is_some()),
        observation_uncertain: uncertainty.is_some_and(|u| u.observation.is_some()),
        binding_refusals: uncertainty.map_or(0, |u| u.bindings.len()),
        lock_uncertain: uncertainty.is_some_and(|u| u.lock.is_some()),
    }
}

fn reconciliation(groups: &[OffloadReconciliationGroup]) -> Vec<CliReconciliationFact> {
    groups
        .iter()
        .map(|group| {
            let (disposition, mutation, followup_refusal) = match group.disposition() {
                OffloadReconciliationDisposition::Unchanged => ("unchanged", None, false),
                OffloadReconciliationDisposition::Busy => ("busy", None, false),
                OffloadReconciliationDisposition::Refused(_) => ("refused", None, false),
                OffloadReconciliationDisposition::WriteRefused(_) => ("write_refused", None, false),
                OffloadReconciliationDisposition::Publication {
                    outcome,
                    observation,
                } => (
                    "publication",
                    Some(mutation(outcome)),
                    observation.is_some(),
                ),
            };
            CliReconciliationFact {
                disposition,
                mutation,
                followup_refusal,
            }
        })
        .collect()
}

fn ledger<'a>(writes: impl Iterator<Item = OffloadLedgerWrite<'a>>) -> Vec<CliLedgerFact> {
    writes
        .map(|write| match write {
            OffloadLedgerWrite::Recorded {
                effect,
                durability,
                confirmation,
                failures,
            } => CliLedgerFact::Recorded {
                effect,
                durability,
                confirmation,
                failure_count: failures.len(),
            },
            OffloadLedgerWrite::Refused { reason, detail } => CliLedgerFact::Refused {
                reason,
                detail_available: detail.is_some(),
            },
        })
        .collect()
}

fn archives(
    values: &[Result<ArchiveSnapshot, solstone_core_backup_runtime::ArchiveFailure>],
) -> Vec<CliArchiveFact> {
    values
        .iter()
        .map(|value| match value {
            Ok(snapshot) => CliArchiveFact::Returned(snapshot.clone()),
            Err(failure) => CliArchiveFact::Refused {
                error: failure.error,
                effects: failure.remote_effects.clone(),
            },
        })
        .collect()
}

fn active_creation(creation: &OwnedOffloadCreation) -> CliCreationFacts {
    let (publication, publication_refused) = match creation.owner() {
        OwnedOffloadCreationOwner::Published(outcome) => match outcome.publication() {
            Ok(outcome) => (Some(mutation(outcome)), false),
            Err(_) => (None, true),
        },
        _ => (None, false),
    };
    CliCreationFacts {
        publication,
        publication_refused,
        archives: archives(creation.archives()),
        ledger: ledger(creation.ledger_writes()),
        source_copies: creation
            .source_copies()
            .map(|copy| CliCopyFact {
                digest: copy.digest().clone(),
                identity: copy.identity(),
                cleanup: None,
            })
            .collect(),
        source_cleanups: Vec::new(),
        partial_copy: creation.partial_copy().is_some(),
        native_error: creation.native_error().map(io::Error::kind),
    }
}

fn held_creation(creation: &OwnedOffloadCreationHold) -> CliCreationFacts {
    let publication = creation
        .offers()
        .and_then(|offers| offers.publication())
        .or_else(|| creation.settled_offers().map(|offers| offers.publication()));
    CliCreationFacts {
        publication: publication.and_then(|p| p.as_ref().ok()).map(mutation),
        publication_refused: publication.is_some_and(Result::is_err),
        archives: archives(creation.archives()),
        ledger: ledger(creation.ledger_writes()),
        source_copies: creation
            .source_copies()
            .map(|copy| CliCopyFact {
                digest: copy.digest().clone(),
                identity: copy.identity(),
                cleanup: None,
            })
            .collect(),
        source_cleanups: creation.source_cleanups().to_vec(),
        partial_copy: creation.partial_copy().is_some(),
        native_error: creation.native_error().map(io::Error::kind),
    }
}

fn settled_creation(creation: &SettledOffloadCreationReport) -> CliCreationFacts {
    CliCreationFacts {
        publication: creation.offers().publication().as_ref().ok().map(mutation),
        publication_refused: creation.offers().publication().is_err(),
        archives: archives(creation.archives()),
        ledger: ledger(creation.ledger_writes()),
        source_copies: creation
            .source_copies()
            .iter()
            .map(|copy| CliCopyFact {
                digest: copy.digest.clone(),
                identity: copy.identity,
                cleanup: Some(copy.cleanup),
            })
            .collect(),
        ..CliCreationFacts::default()
    }
}

impl CliObservedEffects {
    pub(super) fn planning(planning: &OffloadPlanning) -> Self {
        let groups = planning
            .reconciliation()
            .map(|r| match r {
                Ok(r) => r.groups(),
                Err(r) => r.groups(),
            })
            .unwrap_or_default();
        Self {
            planning_phase: Some(planning.phase()),
            budget_bytes: planning.budget_bytes(),
            initial_projection: planning.initial_projection().cloned(),
            batch_limited: planning.batch_limited(),
            reconciliation: reconciliation(groups),
            creation: None,
        }
    }
    pub(super) fn active(plan: &OwnedOffloadPlan) -> Self {
        let mut facts = Self::planning(plan.planning());
        if let OwnedOffloadPlanOwner::Creation(creation) = plan.owner() {
            facts.creation = Some(active_creation(creation));
        }
        facts
    }
    pub(super) fn held(plan: &OwnedOffloadPlanHold) -> Self {
        let mut facts = Self::planning(plan.planning());
        facts.creation = plan
            .creation()
            .map(held_creation)
            .or_else(|| plan.settled_creation().map(settled_creation));
        facts
    }
    pub(super) fn settled(report: &SettledOffloadPlanReport) -> Self {
        let planning = report.planning();
        Self {
            planning_phase: Some(planning.phase()),
            budget_bytes: planning.budget_bytes(),
            initial_projection: planning.initial_projection().cloned(),
            batch_limited: planning.batch_limited(),
            reconciliation: reconciliation(planning.reconciliation().groups()),
            creation: report.creation().map(settled_creation),
        }
    }
    fn render(&self, output: &mut String) {
        if let Some(phase) = self.planning_phase {
            let phase = match phase {
                OffloadPlanningPhase::Held => "held",
                OffloadPlanningPhase::AlreadySatisfied => "already_satisfied",
                OffloadPlanningPhase::Exhausted => "exhausted",
                OffloadPlanningPhase::OffersPublished => "offers_published",
            };
            writeln!(output, "planning_phase={phase}").unwrap();
        }
        if self.batch_limited {
            writeln!(output, "planning_batch_limited=true").unwrap();
        }
        if let Some(projection) = &self.initial_projection {
            writeln!(
                output,
                "initial_local_bytes={} initial_eligible_bytes={} initial_projected_local_bytes={}",
                projection.local.total_bytes,
                projection.eligible_bytes,
                projection.projected_local_bytes
            )
            .unwrap();
        }
        for (index, group) in self.reconciliation.iter().enumerate() {
            writeln!(
                output,
                "reconciliation[{index}]={} followup_refusal={}",
                group.disposition, group.followup_refusal
            )
            .unwrap();
            if let Some(mutation) = &group.mutation {
                writeln!(output, "reconciliation[{index}].publication={mutation:?}").unwrap();
            }
        }
        if let Some(creation) = &self.creation {
            writeln!(
                output,
                "archives={} source_copies={} partial_copy={} native_error={:?}",
                creation.archives.len(),
                creation.source_copies.len(),
                creation.partial_copy,
                creation.native_error
            )
            .unwrap();
            if let Some(publication) = &creation.publication {
                writeln!(output, "offer_publication={publication:?}").unwrap();
            }
            writeln!(
                output,
                "offer_publication_refused={}",
                creation.publication_refused
            )
            .unwrap();
            for (index, archive) in creation.archives.iter().enumerate() {
                match archive {
                    CliArchiveFact::Returned(_) => {
                        writeln!(output, "archive[{index}]=returned").unwrap()
                    }
                    CliArchiveFact::Refused { effects, .. } => writeln!(
                        output,
                        "archive[{index}]=refused remote_effects={effects:?}"
                    )
                    .unwrap(),
                }
            }
            for (index, write) in creation.ledger.iter().enumerate() {
                writeln!(output, "ledger[{index}]={write:?}").unwrap();
            }
            for (index, copy) in creation.source_copies.iter().enumerate() {
                writeln!(
                    output,
                    "source_copy[{index}].bytes={} cleanup={:?}",
                    copy.digest.size, copy.cleanup
                )
                .unwrap();
            }
            for cleanup in &creation.source_cleanups {
                writeln!(
                    output,
                    "source_cleanup[{}]={:?}",
                    cleanup.index, cleanup.cleanup
                )
                .unwrap();
            }
        }
    }
}

/// The run stopped because the journal changed under it, before it proposed
/// anything: its configuration, media or proposals moved after this run read
/// them.
fn changed_before_proposal(plan: &OwnedOffloadPlanHold) -> bool {
    let offers = plan.creation().and_then(OwnedOffloadCreationHold::offers);
    plan.settled_creation().is_none()
        && offers.and_then(|offers| offers.publication()).is_none()
        && journal_changed(plan.reason(), offers.and_then(|offers| offers.reason()))
}

fn journal_changed(
    reason: Option<&OffloadCreationRefusal>,
    offers: Option<&OffloadOfferRefusal>,
) -> bool {
    match reason {
        Some(OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Changed)) => true,
        Some(OffloadCreationRefusal::Verification) => {
            matches!(offers, Some(OffloadOfferRefusal::Changed))
        }
        _ => false,
    }
}

impl OwnedOffloadCliRun {
    pub(super) fn render(&mut self, locale: &str) {
        let text = |id| copy::render_for(locale, id, &[]);
        let complete = matches!(self.custody, Custody::Finished { .. })
            && self
                .runtime()
                .is_some_and(|r| r.state() == DirectReadFinishState::Completed)
            && self.binding_errors.is_empty();
        let unknown = matches!(self.custody, Custody::Unknown { .. })
            || self
                .runtime()
                .is_some_and(|r| r.state() == DirectReadFinishState::Unknown);
        let skipped = matches!(self.custody, Custody::Skipped { .. });
        self.exit_code = if complete || skipped { 0 } else { 1 };
        let status = if complete {
            "completed"
        } else if skipped {
            "skipped"
        } else if unknown {
            "unknown"
        } else {
            "held"
        };
        let reason = match &self.custody {
            Custody::Prelaunch { refusal, .. } => match refusal {
                CliPrelaunchRefusal::DryRun => "dry_run_unavailable",
                CliPrelaunchRefusal::UnsupportedPlatform => "platform_unavailable",
                CliPrelaunchRefusal::NamespaceCooperationHeld => "namespace_cooperation_held",
                CliPrelaunchRefusal::Root(_) => "journal_unavailable",
                CliPrelaunchRefusal::Budget(_) => "deadline_unavailable",
                CliPrelaunchRefusal::Recovery(_) => "recovery_unavailable",
            },
            Custody::Skipped { paused: true, .. } => "backup_paused",
            Custody::Skipped { .. } => "offload_off",
            Custody::PreparationFailure { .. } => "preparation_refused",
            Custody::PreparedHold { refusal, .. } => match refusal {
                CliPreparedRefusal::Timestamp => "clock_unavailable",
                CliPreparedRefusal::Operation(_) | CliPreparedRefusal::Custody(_) => {
                    "original_changed"
                }
                CliPreparedRefusal::Planning(_) => "planning_refused",
                CliPreparedRefusal::Executable(_) | CliPreparedRefusal::Member(_) => {
                    "installed_tool_unavailable"
                }
            },
            Custody::AdmissionFailure { .. } => "admission_refused",
            Custody::PlanHold { .. } => "plan_held",
            Custody::Finished { .. } if !self.binding_errors.is_empty() => "original_changed",
            Custody::Finished { .. } if !complete => "runtime_held",
            Custody::Finished { .. } => "settled",
            Custody::Unknown { .. } => "consuming_phase_unknown",
        };
        let journal_changed = self.plan_hold().is_some_and(changed_before_proposal);
        let staged =
            self.observed.creation.as_ref().is_some_and(|creation| {
                !creation.source_copies.is_empty() || creation.partial_copy
            });
        let retry_clears = !staged
            || self.plan_hold().is_some_and(|plan| {
                solstone_core_journal_io::media::exclusive_local_activity(plan.carrier().activity())
                    .unwrap_or(false)
            });
        self.stdout = format!("offload_status={status} reason={reason}\n");
        if journal_changed {
            self.stdout.push_str("hold_reason=journal_changed\n");
        }
        let io_error = match self.plan_hold().and_then(OwnedOffloadPlanHold::reason) {
            Some(OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Io(error))) => {
                Some(error.to_string())
            }
            _ => None,
        };
        if let Some(error) = io_error {
            writeln!(self.stdout, "hold_io_error={error}").unwrap();
        }
        self.observed.render(&mut self.stdout);
        if let Some(runtime) = self.runtime() {
            let state = runtime.state();
            let retirement = runtime.retirement().is_some();
            writeln!(
                self.stdout,
                "runtime={state:?} retirement_receipt_available={retirement}"
            )
            .unwrap();
        }
        self.stderr = if complete || skipped {
            String::new()
        } else {
            let guidance = match reason {
                "dry_run_unavailable" => text("journal.cli.backup.offload.preview.held"),
                "platform_unavailable" => text("journal.cli.offload.guidance.platform"),
                "installed_tool_unavailable" => text("journal.cli.offload.guidance.tool"),
                "journal_unavailable" | "original_changed" => {
                    text("journal.cli.offload.guidance.journal")
                }
                "deadline_unavailable" | "clock_unavailable" => {
                    text("journal.cli.offload.guidance.clock")
                }
                // Planning refuses before admission: no media has left or been removed.
                "preparation_refused" | "planning_refused" => {
                    text("journal.cli.offload.guidance.start")
                }
                // Nothing was proposed. On local storage the next run removes
                // any copies this one staged before it starts, so a plain
                // retry is safe; elsewhere those copies stay for review.
                "plan_held" if journal_changed && retry_clears => {
                    text("journal.cli.offload.guidance.changed.retry")
                }
                "plan_held" if journal_changed => {
                    text("journal.cli.offload.guidance.changed.review")
                }
                _ => text("journal.cli.offload.guidance.unfinished"),
            };
            match &self.custody {
                // Name why preparation or admission refused; the closed message carries no secret.
                Custody::PreparationFailure { failure, .. } => {
                    format!(
                        "{}\n{guidance}\n",
                        stopped_archive(locale, failure.reason().into())
                    )
                }
                Custody::AdmissionFailure { failure, .. } => {
                    format!("{}\n{guidance}\n", stopped_archive(locale, failure.error()))
                }
                Custody::PlanHold { plan, .. } if !journal_changed => {
                    match hold_reason(locale, plan) {
                        Some(message) => format!("{message}\n{guidance}\n"),
                        None => format!("{guidance}\n"),
                    }
                }
                _ => format!("{guidance}\n"),
            }
        };
        // The words for these are the whole cause, and there is nothing to report.
        let whole = matches!(
            reason,
            "dry_run_unavailable" | "platform_unavailable" | "installed_tool_unavailable"
        );
        if !self.stderr.is_empty() && !whole {
            let said = self.last_words();
            let support = text("journal.cli.backup.step.support");
            for line in said.into_iter().chain([support]) {
                self.stderr.push_str(&line);
                self.stderr.push('\n');
            }
        }
    }

    /// What stopped it, in the words of the backup tool or of the system.
    fn last_words(&self) -> Option<String> {
        match &self.custody {
            Custody::AdmissionFailure { failure, .. } => failure.last_words().map(str::to_owned),
            Custody::PlanHold { plan, .. } => plan.last_words(),
            _ => None,
        }
    }
}

fn size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1e9)
    } else {
        format!("{:.0} MB", bytes as f64 / 1e6)
    }
}

fn space_message(locale: &str, available: u64, required: u64) -> String {
    copy::display_for(
        locale,
        "journal.cli.offload.stopped.inputs.space",
        [
            ("available", &(copy::figure(locale, &size(available)))),
            ("required", &(copy::figure(locale, &size(required)))),
        ],
    )
}

/// Why a plan held, in closed words. The system's own IO text goes to stdout.
fn hold_reason(locale: &str, plan: &OwnedOffloadPlanHold) -> Option<String> {
    let text = |id| copy::render_for(locale, id, &[]);
    use crate::run::OwnedOffloadPlanFinishRefusal as Finish;
    use OffloadOfferRefusal as Offer;
    let Some(reason) = plan.reason() else {
        return plan.finish_refusal().map(|refusal| match refusal {
            Finish::IncompletePlan => text("journal.cli.offload.stopped.plan.incomplete"),
            Finish::Creation => text("journal.cli.offload.stopped.creation"),
            Finish::Readback(_) => text("journal.cli.offload.stopped.readback"),
            Finish::Census(_) | Finish::Obligations(_) => {
                text("journal.cli.offload.stopped.unfinished.work")
            }
        });
    };
    Some(match reason {
        OffloadCreationRefusal::Inputs(Offer::Io(_)) => {
            text("journal.cli.offload.stopped.inputs.io")
        }
        OffloadCreationRefusal::Inputs(Offer::InsufficientSpace {
            available,
            required,
        }) => space_message(locale, *available, *required),
        OffloadCreationRefusal::Inputs(Offer::Admission(error)) => {
            stopped_archive(locale, (*error).into())
        }
        OffloadCreationRefusal::Inputs(Offer::Readback(error))
        | OffloadCreationRefusal::Readback(error) => stopped_readback(locale, *error),
        OffloadCreationRefusal::Archive(error) => stopped_archive(locale, *error),
        OffloadCreationRefusal::Inputs(_) => text("journal.cli.offload.stopped.selection"),
        OffloadCreationRefusal::Planning(_) => text("journal.cli.offload.stopped.planning"),
        OffloadCreationRefusal::Native => text("journal.cli.offload.stopped.temporary.copy"),
        OffloadCreationRefusal::Metadata
        | OffloadCreationRefusal::Entropy
        | OffloadCreationRefusal::Ledger
        | OffloadCreationRefusal::Verification
        | OffloadCreationRefusal::Publication => text("journal.cli.offload.stopped.record"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_space_is_written_with_the_readers_decimal_mark() {
        for (locale, available, required) in
            [("en-US", "1.5 GB", "2.5 GB"), ("de", "1,5 GB", "2,5 GB")]
        {
            let message = space_message(locale, 1_500_000_000, 2_500_000_000);
            assert!(message.contains(available), "{locale}: {message}");
            assert!(message.contains(required), "{locale}: {message}");
        }
    }

    #[test]
    fn only_a_journal_change_before_proposal_reads_as_changed() {
        let changed = OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Changed);
        assert!(journal_changed(Some(&changed), None));
        assert!(journal_changed(
            Some(&OffloadCreationRefusal::Verification),
            Some(&OffloadOfferRefusal::Changed),
        ));
        assert!(!journal_changed(
            Some(&OffloadCreationRefusal::Verification),
            Some(&OffloadOfferRefusal::Approval),
        ));
        assert!(!journal_changed(
            Some(&OffloadCreationRefusal::Verification),
            None
        ));
        for other in [
            OffloadCreationRefusal::Ledger,
            OffloadCreationRefusal::Publication,
            OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Unproven),
        ] {
            assert!(!journal_changed(
                Some(&other),
                Some(&OffloadOfferRefusal::Changed)
            ));
        }
        assert!(!journal_changed(None, Some(&OffloadOfferRefusal::Changed)));
    }

    #[test]
    fn planning_output_keeps_initial_projection_and_distinct_phases() {
        for (phase, label) in [
            (OffloadPlanningPhase::Held, "held"),
            (OffloadPlanningPhase::AlreadySatisfied, "already_satisfied"),
            (OffloadPlanningPhase::Exhausted, "exhausted"),
            (OffloadPlanningPhase::OffersPublished, "offers_published"),
        ] {
            let observed = CliObservedEffects {
                planning_phase: Some(phase),
                budget_bytes: Some(7),
                initial_projection: Some(ProposedRelief {
                    local: crate::measurement::RawMediaUsage {
                        total_bytes: 20,
                        total_files: 2,
                        per_day: Vec::new(),
                    },
                    eligible_bytes: 5,
                    eligible_files: 1,
                    projected_local_bytes: 15,
                }),
                ..CliObservedEffects::default()
            };
            let mut output = String::new();
            observed.render(&mut output);
            assert!(output.contains(&format!("planning_phase={label}\n")));
            assert!(output.contains(
                "initial_local_bytes=20 initial_eligible_bytes=5 initial_projected_local_bytes=15\n"
            ));
            assert!(!output.contains("budget_satisfied"));
            assert!(!output.contains("archives="));
        }
    }

    #[test]
    fn a_run_that_stops_still_prints_what_it_already_did() {
        let mut output = String::new();
        CliObservedEffects {
            creation: Some(CliCreationFacts {
                publication: Some(CliMutationFact {
                    status: MutationStatus::Applied,
                    published: true,
                    durability_uncertain: false,
                    observation_uncertain: false,
                    binding_refusals: 0,
                    lock_uncertain: false,
                }),
                archives: vec![CliArchiveFact::Refused {
                    error: ArchiveError::DeadlineExceeded,
                    effects: ArchiveRemoteEffects::Attempted {
                        returncode: Some(1),
                        observed_snapshot_id: None,
                    },
                }],
                ledger: vec![CliLedgerFact::Recorded {
                    effect: OffloadLedgerEffect::Appended { bytes: 83 },
                    durability: [OffloadLedgerSync::Confirmed; 4],
                    confirmation: OffloadLedgerSync::Uncertain,
                    failure_count: 1,
                }],
                source_copies: vec![CliCopyFact {
                    digest: MediaDigest {
                        size: 47,
                        sha256: "0".repeat(64),
                    },
                    identity: MediaIdentity::Unix {
                        device: 1,
                        inode: 2,
                    },
                    cleanup: Some(Cleanup::Pending),
                }],
                source_cleanups: vec![crate::run::OffloadSourceCleanup {
                    index: 0,
                    cleanup: Cleanup::Pending,
                }],
                ..CliCreationFacts::default()
            }),
            ..CliObservedEffects::default()
        }
        .render(&mut output);
        let printed = |key: &str| {
            output
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .unwrap_or_else(|| panic!("{key} is missing from {output}"))
        };
        assert!(printed("archives=").starts_with("1 source_copies=1 "));
        assert!(printed("offer_publication=").contains("Applied"));
        assert!(printed("archive[0]=refused ").contains("Attempted"));
        assert!(printed("ledger[0]=").contains("83"));
        assert!(printed("source_copy[0].bytes=").starts_with("47 "));
        assert!(printed("source_cleanup[0]=").contains("Pending"));
    }
}
