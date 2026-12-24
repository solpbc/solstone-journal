// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an offload run leaves on record once it has ended: the result the
//! backup page shows, when files were last listed, and one audit row for each
//! recording it listed.
//!
//! Turning backup off pins its settings while it deletes, and afterwards there
//! is no backup to say anything about. So nothing is written here unless the
//! backup's storage can be shared, and the settings still have a backup.

use std::path::Path;

use jiff::{Timestamp, tz::TimeZone};
use serde_json::{Value, json};
use solstone_core_backup::archive_admission::AdmissionError;
use solstone_core_backup::archive_readback::ReadbackError;
use solstone_core_backup::{
    backup_set_up, get_backup_config, record_earlier_offload, record_offload_result,
    record_restore_result,
};
use solstone_core_backup_runtime::ArchiveError;
use solstone_core_backup_runtime::storage_use::{self, StorageUseRefusal};
use solstone_core_format::segment::segment_key;
use solstone_core_retention::archive_offer::OffloadOfferRefusal;
use solstone_core_retention::mark_mutation::BoundMutationOutcome;
use solstone_core_retention::marks::Mark;

use crate::ledger::earlier_offload;
use crate::pruning_audit::{open_prune_audit, write_prune_audit};
use crate::restore::RestoreResult;
use crate::run::{
    CurrentOffloadDecision, CurrentOffloadRefusalReason, OFFLOAD_OK_BUDGET_ALREADY_SATISFIED,
    OFFLOAD_OK_BUDGET_SATISFIED, OFFLOAD_OK_MARKABLE_MEDIA_EXHAUSTED, OFFLOAD_STALL_ARCHIVE_FAILED,
    OFFLOAD_STALL_BACKUP_NOT_READY, OFFLOAD_STALL_CONFIRM_FAILED,
    OFFLOAD_STALL_CONFIRM_TOOL_FAILED, OFFLOAD_STALL_LOCKED, OFFLOAD_STALL_UNEXPECTED_ERROR,
    OffloadCreationRefusal, OffloadPlanning, OffloadPlanningPhase, OffloadPlanningRefusal,
    OffloadPlanningReport, OwnedOffloadCreationHold, OwnedOffloadPlanHold,
    SettledOffloadPlanReport,
};

/// How a run ended, as far as the record goes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunEnd {
    /// It did what it was asked to.
    Done {
        reason: Option<&'static str>,
        ran_out: bool,
    },
    /// It stopped before it could, for one of the page's stall reasons.
    Stalled(&'static str),
    /// It wasn't a run: offload is off or paused, something else was running,
    /// or it was cancelled.
    NotRun,
}

/// One run, over all of its batches.
#[derive(Debug, Default)]
pub struct RunRecord {
    marked: Vec<Marked>,
    /// What stopped it, as the backup tool or the system said it.
    said: Option<String>,
}

#[derive(Debug)]
struct Marked {
    day: String,
    stream: String,
    segment: String,
    files: u64,
    bytes: u64,
}

impl RunRecord {
    pub fn settled(&mut self, report: &SettledOffloadPlanReport) {
        if let Some(creation) = report.creation() {
            self.add(creation.offers().publication(), creation.offers().marks());
        }
    }

    /// A run held after its files were listed did list them.
    pub fn held(&mut self, plan: &OwnedOffloadPlanHold) {
        if let Some(settled) = plan.settled_creation() {
            self.add(settled.offers().publication(), settled.offers().marks());
        } else if let Some(creation) = plan.creation() {
            self.held_creation(creation);
        }
        self.said = plan
            .last_words()
            .or_else(|| plan.readback_error().and_then(readback_words))
            .or_else(|| plan.reason().and_then(own_words));
    }

    /// The backup, or what this computer needs to use it, refused the run.
    pub fn refused(&mut self, error: ArchiveError, said: Option<&str>) {
        self.said = said.map(str::to_owned).or_else(|| archive_words(error));
    }

    /// Nothing was asked of the backup yet.
    pub fn unplanned(&mut self, reason: &OffloadCreationRefusal) {
        self.said = own_words(reason);
    }

    fn held_creation(&mut self, creation: &OwnedOffloadCreationHold) {
        if let Some(offers) = creation.settled_offers() {
            self.add(offers.publication(), offers.marks());
        } else if let Some(offers) = creation.offers()
            && let Some(publication) = offers.publication()
        {
            self.add(publication, offers.marks());
        }
    }

    fn add(
        &mut self,
        publication: &Result<BoundMutationOutcome, OffloadOfferRefusal>,
        marks: &[Mark],
    ) {
        if !matches!(
            publication,
            Ok(BoundMutationOutcome::Published(_)
                | BoundMutationOutcome::PublishedUncertain { .. })
        ) {
            return;
        }
        self.marked.extend(marks.iter().map(|mark| Marked {
            day: mark.target.day.clone(),
            stream: mark.target.stream.clone(),
            segment: segment_key(&mark.target.dir).unwrap_or_else(|| mark.target.dir.clone()),
            files: mark.proposal.names.len() as u64,
            bytes: mark.proposal.bytes,
        }));
    }

    /// Write the record. A failure is returned to be reported; it never changes
    /// how the run itself ended. The clock is read only once there is something
    /// to write.
    pub fn write(&self, journal: &Path, now: impl FnOnce() -> i64, end: RunEnd) -> Vec<String> {
        let (status, reason, ran_out) = match end {
            RunEnd::NotRun if self.marked.is_empty() => return Vec::new(),
            // It listed files before it was stopped.
            RunEnd::NotRun => ("ok", None, false),
            RunEnd::Done { reason, ran_out } => ("ok", reason, ran_out),
            RunEnd::Stalled(reason) => ("stalled", Some(reason), false),
        };
        let _storage = match storage_use::share(journal) {
            Ok(storage) => storage,
            Err(refusal) => return unshared(refusal).into_iter().collect(),
        };
        let now = now();
        let mut failures = Vec::new();
        let (files, bytes) = self
            .marked
            .iter()
            .fold((0_u64, 0_u64), |(files, bytes), marked| {
                (files + marked.files, bytes.saturating_add(marked.bytes))
            });
        // Only a journal whose settings never said so needs its ledger read.
        let earlier = (files == 0 && !listed(journal))
            .then(|| earlier_offload(journal))
            .flatten();
        if !never_set_up(journal)
            && let Err(error) = record_offload_result(
                journal,
                status,
                json!(now),
                reason.map_or(Value::Null, Value::from),
                json!(files),
                json!(bytes),
                json!(ran_out),
                earlier,
                self.said.as_deref(),
            )
        {
            failures.push(error.to_string());
        }
        failures.extend(self.audit(journal, now));
        for failure in &failures {
            log::warn!("offload: the run wasn't fully recorded: {failure}");
        }
        failures
    }

    fn audit(&self, journal: &Path, now: i64) -> Option<String> {
        if self.marked.is_empty() {
            return None;
        }
        let Ok(at) = Timestamp::new(now, 0) else {
            return Some("failed to create offload audit oplog: local time unavailable".into());
        };
        let mut audit = open_prune_audit(journal, &at.to_zoned_datetime(TimeZone::system()));
        self.marked.iter().find_map(|marked| {
            write_prune_audit(
                &mut audit,
                &json!({
                    "event": "raw_media_offload",
                    "kind": "raw_media_offload",
                    "outcome": "success",
                    "stream": marked.stream,
                    "segment": marked.segment,
                    "bytes_marked": marked.bytes,
                    "ts": now.saturating_mul(1_000),
                }),
                &marked.day,
                &format!(
                    "raw-media offload: archived and marked {} raw media file(s)",
                    marked.files
                ),
            )
            .recording_failure
        })
    }

    /// How a run that settled its plan ended.
    pub fn done(&self, planning: &OffloadPlanningReport) -> RunEnd {
        let done = |reason, ran_out| RunEnd::Done { reason, ran_out };
        match planning.phase() {
            OffloadPlanningPhase::Held => RunEnd::Stalled(OFFLOAD_STALL_UNEXPECTED_ERROR),
            OffloadPlanningPhase::AlreadySatisfied if self.marked.is_empty() => {
                done(Some(OFFLOAD_OK_BUDGET_ALREADY_SATISFIED), false)
            }
            OffloadPlanningPhase::AlreadySatisfied => {
                done(Some(OFFLOAD_OK_BUDGET_SATISFIED), false)
            }
            OffloadPlanningPhase::Exhausted => {
                done(Some(OFFLOAD_OK_MARKABLE_MEDIA_EXHAUSTED), true)
            }
            OffloadPlanningPhase::OffersPublished if planning.covered() => {
                done(Some(OFFLOAD_OK_BUDGET_SATISFIED), false)
            }
            // The next run goes on from here.
            OffloadPlanningPhase::OffersPublished if planning.batch_limited() => done(None, false),
            OffloadPlanningPhase::OffersPublished => {
                done(Some(OFFLOAD_OK_MARKABLE_MEDIA_EXHAUSTED), true)
            }
        }
    }
}

/// Record that an earlier run archived something, if the ledger says so and the
/// settings don't. Journals that offloaded while no run was recorded need it:
/// the ledger may be lost later, and then only this says that a backup holds
/// the only copy of something. For the start of a run, before it reads settings.
pub fn record_earlier_runs(journal: &Path) -> Option<String> {
    if never_set_up(journal) || listed(journal) {
        return None;
    }
    let earlier = earlier_offload(journal)?;
    let _storage = match storage_use::share(journal) {
        Ok(storage) => storage,
        Err(refusal) => return unshared(refusal),
    };
    record_earlier_offload(journal, earlier)
        .inspect_err(|error| log::warn!("offload: an earlier run wasn't recorded: {error}"))
        .err()
        .map(|error| error.to_string())
}

/// A turn-off that has the storage leaves nothing to say. A lock that can't be
/// taken is a failure, already logged where it was tried.
fn unshared(refusal: StorageUseRefusal) -> Option<String> {
    match refusal {
        StorageUseRefusal::Held => None,
        StorageUseRefusal::Unavailable => Some("the backup's lock couldn't be taken".into()),
    }
}

/// Record that recordings were brought back, or that some of them couldn't be.
/// Restoring the whole journal keeps its result in the same place, told apart
/// by its scope. Finding nothing to bring back isn't recorded. `finished` is
/// false for one whose files came back but whose read of the backup didn't end.
pub fn record_bring_back(journal: &Path, now: i64, result: &RestoreResult, finished: bool) {
    if result.segments_selected == 0 {
        return;
    }
    let Ok(_storage) = storage_use::share(journal) else {
        return;
    };
    if !get_backup_config(journal).is_ok_and(|backup| backup_set_up(&backup)) {
        return;
    }
    let (status, reason) = match result.status.as_str() {
        "ok" | "no_op" if !finished => ("error", Some("failed")),
        status => (status, result.reason.as_deref()),
    };
    if let Err(error) = record_restore_result(
        journal,
        status,
        json!(now),
        json!(reason),
        &result.scope,
        json!(result.day),
        json!(result.segments_selected),
        json!(result.segments_restored),
        json!(result.files_expected),
        json!(result.files_restored),
        json!(result.bytes_expected),
        json!(result.bytes_restored),
        result.files_unreadable,
        result.error_text.as_deref(),
    ) {
        log::warn!("offload: bringing recordings back wasn't recorded: {error}");
    }
}

/// Whether the settings can be read and have no backup in them. Changing them
/// would leave a file of defaults in a journal that has none.
fn never_set_up(journal: &Path) -> bool {
    get_backup_config(journal).is_ok_and(|backup| !backup_set_up(&backup))
}

/// Whether the settings already say when files were last listed.
fn listed(journal: &Path) -> bool {
    get_backup_config(journal).is_ok_and(|backup| {
        backup
            .get("last_offload")
            .and_then(|last| last.get("last_marked_time"))
            .is_some_and(|time| !time.is_null())
    })
}

/// How a run refused by the backup, its storage or its tool ended.
pub fn refused_by_archive(error: ArchiveError) -> RunEnd {
    RunEnd::Stalled(match error {
        ArchiveError::Cancelled | ArchiveError::ActivityBusy => return RunEnd::NotRun,
        ArchiveError::NotConfigured => OFFLOAD_STALL_BACKUP_NOT_READY,
        ArchiveError::UnresolvedActivity => OFFLOAD_STALL_LOCKED,
        ArchiveError::Readback(error) => return refused_by_readback(error),
        ArchiveError::ConfigurationUnavailable
        | ArchiveError::ConfigurationChanged
        | ArchiveError::ActivityUnavailable
        | ArchiveError::JournalIdentityChanged
        | ArchiveError::DeadlineExceeded
        | ArchiveError::ClockChanged => OFFLOAD_STALL_UNEXPECTED_ERROR,
        ArchiveError::ToolUnavailable
        | ArchiveError::CredentialsUnavailable { .. }
        | ArchiveError::InvalidCredentialExpiry
        | ArchiveError::CredentialsExpired
        | ArchiveError::RepositoryIdentityInvalid
        | ArchiveError::RepositoryIdentityChanged
        | ArchiveError::ToolFailed { .. }
        | ArchiveError::NativeStart { .. }
        | ArchiveError::InvalidSelection
        | ArchiveError::SourceUnavailable
        | ArchiveError::SnapshotIdentityInvalid => OFFLOAD_STALL_ARCHIVE_FAILED,
    })
}

/// The cause in our own words, when no tool or system said anything. A tool that
/// failed without a word leaves none: that it failed is in the reason already.
fn archive_words(error: ArchiveError) -> Option<String> {
    match error {
        ArchiveError::ToolFailed { .. } => None,
        ArchiveError::Readback(error) => readback_words(error),
        error => Some(error.to_string()),
    }
}

fn readback_words(error: ReadbackError) -> Option<String> {
    match error {
        ReadbackError::ToolFailed | ReadbackError::ToolRefused { .. } => None,
        error => Some(error.to_string()),
    }
}

fn own_words(reason: &OffloadCreationRefusal) -> Option<String> {
    match reason {
        OffloadCreationRefusal::Archive(error) => archive_words(*error),
        OffloadCreationRefusal::Readback(error)
        | OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Readback(error)) => {
            readback_words(*error)
        }
        OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Admission(error)) => {
            archive_words((*error).into())
        }
        OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Io(error)) => Some(error.to_string()),
        OffloadCreationRefusal::Inputs(OffloadOfferRefusal::InsufficientSpace {
            available,
            required,
        }) => Some(format!(
            "not enough free space: {required} bytes needed, {available} available"
        )),
        OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Catalog(said))
        | OffloadCreationRefusal::Planning(OffloadPlanningRefusal::Local(said)) => {
            Some(said.clone())
        }
        _ => None,
    }
}

pub fn refused_admission(error: AdmissionError) -> RunEnd {
    refused_by_archive(error.into())
}

fn refused_by_readback(error: ReadbackError) -> RunEnd {
    RunEnd::Stalled(match error {
        ReadbackError::Admission(error) => return refused_admission(error),
        ReadbackError::NotConfigured => OFFLOAD_STALL_BACKUP_NOT_READY,
        ReadbackError::Unsupported
        | ReadbackError::ToolUnavailable
        | ReadbackError::ToolChanged
        | ReadbackError::UnsupportedToolVersion
        | ReadbackError::UnsupportedBackend
        | ReadbackError::ToolFailed
        | ReadbackError::ToolRefused { .. } => OFFLOAD_STALL_CONFIRM_TOOL_FAILED,
        // It was read, and it wasn't what was uploaded.
        ReadbackError::NativeFailure
        | ReadbackError::CredentialsUnavailable
        | ReadbackError::InvalidSelection
        | ReadbackError::RepositoryIdentityChanged
        | ReadbackError::InvalidRepositoryIdentity
        | ReadbackError::SnapshotNodeUnavailable
        | ReadbackError::IncompleteDiscovery
        | ReadbackError::IncompleteDiscoveryAt(_)
        | ReadbackError::TargetRootChanged => OFFLOAD_STALL_CONFIRM_FAILED,
    })
}

/// How a run whose plan was held ended. What a read of the backup met is kept
/// with the offers, where the plan's own reason only says that they failed.
pub fn held_plan(plan: &OwnedOffloadPlanHold) -> RunEnd {
    let mut uploads = plan.creation().into_iter().flat_map(|made| made.archives());
    if let Some(failed) = uploads.find_map(|upload| upload.as_ref().err()) {
        return match refused_by_archive(failed.error) {
            RunEnd::Stalled(OFFLOAD_STALL_CONFIRM_TOOL_FAILED) => {
                RunEnd::Stalled(OFFLOAD_STALL_ARCHIVE_FAILED)
            }
            ended => ended,
        };
    }
    match plan.readback_error() {
        Some(error) => refused_by_readback(error),
        None => refused_plan(plan.reason(), plan.planning()),
    }
}

/// How a run whose plan was refused ended.
pub fn refused_plan(reason: Option<&OffloadCreationRefusal>, planning: &OffloadPlanning) -> RunEnd {
    match reason {
        Some(OffloadCreationRefusal::Planning(OffloadPlanningRefusal::Disabled)) => RunEnd::NotRun,
        // The look at what is there already keeps why it couldn't go on.
        Some(OffloadCreationRefusal::Planning(OffloadPlanningRefusal::Unavailable)) => {
            RunEnd::Stalled(
                planning
                    .decision()
                    .into_iter()
                    .flat_map(CurrentOffloadDecision::refusals)
                    .find_map(|refusal| match refusal.reason() {
                        CurrentOffloadRefusalReason::Prerequisite { reason } => Some(*reason),
                        _ => None,
                    })
                    .unwrap_or(OFFLOAD_STALL_UNEXPECTED_ERROR),
            )
        }
        Some(OffloadCreationRefusal::Planning(OffloadPlanningRefusal::Current(
            CurrentOffloadRefusalReason::Prerequisite { reason },
        ))) => RunEnd::Stalled(reason),
        Some(OffloadCreationRefusal::Archive(error)) => refused_by_archive(*error),
        Some(OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Admission(error))) => {
            refused_admission(*error)
        }
        Some(
            OffloadCreationRefusal::Readback(error)
            | OffloadCreationRefusal::Inputs(OffloadOfferRefusal::Readback(error)),
        ) => refused_by_readback(*error),
        _ => RunEnd::Stalled(OFFLOAD_STALL_UNEXPECTED_ERROR),
    }
}

#[cfg(test)]
mod tests;
