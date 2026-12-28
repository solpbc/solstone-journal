// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Explicit restore-only review of an entire historical manifest in the current repository.

use super::*;
use crate::ledger::writer::{
    LedgerConfirmation, LedgerSync, LedgerWriteEffect, LedgerWriteReceipt, LedgerWriteRefusal,
    append_legacy_restore_binding,
};
use solstone_core_backup::archive_readback::{HistoricalArchiveFile, ReadbackFailure};
use solstone_core_journal_io::activity_obligations::{observe_settled, observe_with_carrier};
use solstone_core_journal_io::media::{
    MediaDigest, MediaStage, OwnedMediaFailure, OwnedMediaTarget, PreparedMedia,
};
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_retention::archive_catalog::{
    ArchiveManifest, JournalCatalog, LegacyRestoreBinding, LegacyRestoreFileBinding,
};
use solstone_core_retention::{Mark, RemovalClass, Target, review_context};
use std::collections::BTreeSet;
use std::io;

mod combined;
mod preview;
pub(super) use combined::continue_with_legacy;

/// Selectors only; fresh catalog and native admission determine the selected values.
struct LegacyRestoreSelection {
    target: Target,
    layout: SegmentLayout,
    manifest_id: String,
    names: Vec<String>,
}

struct LegacyRestoreRefusal {
    reason: &'static str,
    readback: Option<ReadbackError>,
    /// That may be about this upload alone.
    only_this_upload: bool,
    /// The file of it that was being read.
    file: Option<String>,
    /// What the system said about the folder it's checked in.
    said: Option<String>,
}
fn refuse(reason: &'static str) -> LegacyRestoreRefusal {
    LegacyRestoreRefusal {
        reason,
        readback: None,
        only_this_upload: false,
        file: None,
        said: None,
    }
}
fn read_refusal(error: ReadbackError) -> LegacyRestoreRefusal {
    LegacyRestoreRefusal {
        reason: "legacy_read_refused",
        readback: Some(error),
        only_this_upload: error.only_what_was_asked(),
        file: None,
        said: None,
    }
}

struct ProbeRecord {
    name: String,
    capacity: Option<io::Result<u64>>,
    digest: Option<MediaDigest>,
    cleanup: Option<Cleanup>,
}
pub struct LegacyProbeFacts<'a> {
    pub name: &'a str,
    pub capacity: Option<&'a io::Result<u64>>,
    pub digest: Option<&'a MediaDigest>,
    pub cleanup: Option<Cleanup>,
}
fn probe_facts(record: &ProbeRecord) -> LegacyProbeFacts<'_> {
    LegacyProbeFacts {
        name: &record.name,
        capacity: record.capacity.as_ref(),
        digest: record.digest.as_ref(),
        cleanup: record.cleanup,
    }
}
enum ProbeOwner {
    Creation(OwnedMediaFailure<Option<MediaStage>>),
    Stage(MediaStage),
    Target(OwnedMediaFailure<MediaStage>),
    Readback(ReadbackFailure),
    Prepared(PreparedMedia),
    ReadyTarget(OwnedMediaTarget),
}
impl ProbeOwner {
    /// Why its folder is still there, or was never made.
    fn error(&self) -> Option<&io::Error> {
        match self {
            Self::Creation(failure) => Some(&failure.error),
            Self::Target(failure) => Some(&failure.error),
            Self::Stage(stage) => stage.cleanup_error(),
            Self::Prepared(media) => media.cleanup_error(),
            Self::Readback(_) | Self::ReadyTarget(_) => None,
        }
    }
}
/// A refused review removes its own scratch probe by identity once no writer can
/// still be using it: never launched, or a qualified dump that simply did not
/// match the record. The probe is an unpublished copy of backup bytes, never
/// owner media. An uncertain writer or a refused cleanup keeps it owned.
fn release_probe(owner: &mut Option<ProbeOwner>, probes: &mut [ProbeRecord]) {
    let Some(mut probe) = owner.take() else {
        return;
    };
    let cleanup = match &mut probe {
        ProbeOwner::Creation(failure) => match failure.owned.as_mut() {
            Some(stage) => stage.cleanup(),
            None => Cleanup::Refused,
        },
        ProbeOwner::Stage(stage) => stage.cleanup(),
        ProbeOwner::Target(failure) => failure.owned.cleanup(),
        ProbeOwner::ReadyTarget(target) if !target.helper_transport_issued() => {
            target.cleanup_after_helper_quiescence()
        }
        ProbeOwner::ReadyTarget(_) => Cleanup::Refused,
        ProbeOwner::Readback(failure) => failure.cleanup(),
        ProbeOwner::Prepared(media) => media.cleanup(),
    };
    let record = probes.last_mut();
    if cleanup != Cleanup::Complete {
        if let Some(record) = record {
            record.cleanup = Some(cleanup);
        }
        *owner = Some(probe);
        return;
    }
    if let Some(record) = record {
        record.cleanup = Some(cleanup);
    }
}

fn ledger_facts(write: &LedgerWriteReceipt) -> LedgerFacts {
    LedgerFacts {
        effect: Some(match write.effect() {
            LedgerWriteEffect::AlreadyRecorded => LedgerEffect::AlreadyRecorded,
            LedgerWriteEffect::Appended { bytes } => LedgerEffect::Appended { bytes },
            LedgerWriteEffect::Attempted { written } => LedgerEffect::Attempted { written },
        }),
        durability: write.durability().map(|sync| sync == LedgerSync::Confirmed),
        confirmed: write.confirmation() == LedgerConfirmation::Confirmed,
        failures: write.failures().to_vec(),
    }
}
fn confirmed(write: &LedgerWriteReceipt) -> bool {
    write.settles()
}

#[must_use = "retain the original read, immutable review and all uncertain probe/write owners"]
struct LegacyRestoreReview {
    operation: OwnedReadOperation,
    selection: LegacyRestoreSelection,
    destination: Option<PreparedRestore>,
    manifest: Option<ArchiveManifest>,
    selected: Vec<ArchiveWitness>,
    expected_marks: Vec<Option<Mark>>,
    required_capacity: u64,
    candidate: Option<LegacyRestoreBinding>,
    probes: Vec<ProbeRecord>,
    probe_owner: Option<ProbeOwner>,
    binding_write: Option<Result<LedgerWriteReceipt, LedgerWriteRefusal>>,
    refusal: Option<LegacyRestoreRefusal>,
}

impl LegacyRestoreReview {
    fn candidate(&self) -> Option<&LegacyRestoreBinding> {
        self.refusal
            .is_none()
            .then_some(self.candidate.as_ref())
            .flatten()
    }
    /// The original subset is immutable; approval cannot supply a replacement selection.
    fn approve_inner(
        mut self,
        adoption_id: &str,
        revision: &str,
        time: u64,
    ) -> Result<LegacyRestoreExecution, Box<Self>> {
        let result = (|| {
            if self.refusal.is_some() {
                return Err(refuse("legacy_review_held"));
            }
            let binding = self
                .candidate
                .as_ref()
                .ok_or_else(|| refuse("legacy_review_incomplete"))?;
            if binding.adoption_id != adoption_id || binding.revision != revision {
                return Err(refuse("legacy_review_changed"));
            }
            self.fresh(&self.selected)?;
            self.qualification()?;
            self.binding_write = Some(append_legacy_restore_binding(
                self.operation.as_read().journal_root(),
                binding,
                time,
            ));
            if !self
                .binding_write
                .as_ref()
                .and_then(|write| write.as_ref().ok())
                .is_some_and(confirmed)
            {
                return Err(refuse("legacy_binding_unconfirmed"));
            }
            self.fresh(&self.selected)?;
            let catalog = self.catalog()?;
            if catalog.restore_binding(adoption_id) != Some(binding) {
                return Err(refuse("legacy_binding_changed"));
            }
            Ok(())
        })();
        if let Err(error) = result {
            self.refusal = Some(error);
            return Err(Box::new(self));
        }
        // Only the confirmed, still-owned review reaches execution. No decoded binding does.
        let segment = match &self.destination {
            Some(destination) => destination.locator().segment.clone(),
            None => {
                self.refusal = Some(refuse("legacy_destination_unavailable"));
                return Err(Box::new(self));
            }
        };
        let Some(binding) = self.candidate.take() else {
            self.refusal = Some(refuse("legacy_review_incomplete"));
            return Err(Box::new(self));
        };
        Ok(self.execute(time, segment, binding))
    }

    fn catalog(&self) -> Result<JournalCatalog, LegacyRestoreRefusal> {
        let catalog = read_complete_catalog(self.operation.as_read().journal_root())
            .map_err(|_| refuse("legacy_catalog_unavailable"))?;
        if catalog.degraded() {
            return Err(refuse("legacy_catalog_degraded"));
        }
        Ok(catalog)
    }

    fn qualification(&self) -> Result<(), LegacyRestoreRefusal> {
        self.operation
            .as_read()
            .revalidate_admission()
            .map_err(read_refusal)
    }

    fn census(&self) -> Result<(), LegacyRestoreRefusal> {
        self.qualification()?;
        let read = self.operation.as_read();
        let coverage = observe_settled(|| {
            observe_with_carrier(read.journal_root(), read.carrier().observation())
        })
        .map_err(|_| refuse("legacy_obligations_unknown"))?;
        if coverage.unresolved_entries().next().is_some() {
            return Err(refuse("legacy_obligations_held"));
        }
        self.qualification()
    }

    fn fresh(&self, remaining: &[ArchiveWitness]) -> Result<(), LegacyRestoreRefusal> {
        self.census()?;
        let destination = self
            .destination
            .as_ref()
            .ok_or_else(|| refuse("legacy_destination_unavailable"))?;
        destination
            .revalidate()
            .map_err(|_| refuse("legacy_destination_changed"))?;
        let catalog = self.catalog()?;
        let manifest = self
            .manifest
            .as_ref()
            .ok_or_else(|| refuse("legacy_manifest_unavailable"))?;
        let segment = exact_manifest(&catalog, &self.selection, manifest)?;
        if remaining
            .iter()
            .any(|witness| !segment.active.contains(witness))
        {
            return Err(refuse("legacy_selection_changed"));
        }
        let register = review_context::load_at_root(self.operation.as_read().journal_root())
            .map_err(|_| refuse("legacy_register_unavailable"))?;
        for (witness, expected) in self.selected.iter().zip(&self.expected_marks) {
            let current = selected_mark(&register, &self.selection.target, witness)?;
            if current != expected.as_ref() {
                return Err(refuse("legacy_mark_changed"));
            }
        }
        self.qualification()?;
        destination
            .revalidate()
            .map_err(|_| refuse("legacy_destination_changed"))
    }

    fn admit_again(&self) -> Result<PreparedRestore, LegacyRestoreRefusal> {
        let segments = discover(
            self.operation.as_read().journal_root(),
            &self.selection.target.day,
        )
        .map_err(|_| refuse("legacy_destination_unavailable"))?;
        let mut matching = segments.iter().filter(|segment| {
            segment.locator_identity().is_ok_and(|id| {
                id.layout == self.selection.layout
                    && id.name == self.selection.target.dir
                    && id.stream == self.selection.target.stream
            })
        });
        let segment = matching
            .next()
            .ok_or_else(|| refuse("legacy_destination_unavailable"))?;
        if matching.next().is_some() {
            return Err(refuse("legacy_destination_ambiguous"));
        }
        let admitted = PreparedRestore::admit(
            Arc::clone(self.operation.as_read().journal_root()),
            &self.selection.target.day,
            segment,
        )
        .map_err(|_| refuse("legacy_destination_changed"))?;
        if self
            .destination
            .as_ref()
            .is_some_and(|old| old.destination() != admitted.destination())
        {
            return Err(refuse("legacy_destination_changed"));
        }
        Ok(admitted)
    }

    fn execute(
        mut self,
        time: u64,
        segment: String,
        binding: LegacyRestoreBinding,
    ) -> LegacyRestoreExecution {
        let mut files: Vec<_> = self
            .selected
            .iter()
            .map(|witness| FileRecord {
                detail: 0,
                day: self.selection.target.day.clone(),
                stream: self.selection.target.stream.clone(),
                segment: segment.clone(),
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
            })
            .collect();
        let mut report = base(
            "refused",
            Some("restore_held"),
            "legacy",
            Some(&self.selection.target.day),
        );
        let bytes = self.selected.iter().map(|witness| witness.file.bytes).sum();
        report.segments_selected = 1;
        report.files_expected = files.len() as u64;
        report.bytes_expected = bytes;
        report.details.push(super::super::RestoreSegmentResult {
            skipped_elsewhere: false,
            status: "refused".into(),
            reason: Some("restore_held".into()),
            day: self.selection.target.day.clone(),
            stream: self.selection.target.stream.clone(),
            segment,
            snapshot_id: Some(binding.snapshot_id.clone()),
            files_expected: report.files_expected,
            files_restored: 0,
            bytes_expected: bytes,
            bytes_restored: 0,
        });
        let mut stopped = false;
        for (index, file) in files.iter_mut().enumerate() {
            if stopped {
                file.reason = Some("restore_held");
                continue;
            }
            let destination = self
                .fresh(&self.selected[index..])
                .and_then(|()| self.admit_again());
            let destination = match destination {
                Ok(destination) => destination,
                Err(error) => {
                    file.reason = Some(error.reason);
                    stopped = true;
                    continue;
                }
            };
            match StagedRestore::read_legacy(
                destination,
                &mut self.operation,
                file.witness.clone(),
                self.required_capacity,
                binding.clone(),
            ) {
                // The same bytes were read a moment ago, so it isn't the upload.
                Err(failure) => {
                    file.reason = Some(failure.stopped_by());
                    file.said = self.operation.last_words().or_else(|| failure.said());
                    file.disposition = failure.disposition();
                    file.owner = FileOwner::Staging(failure);
                    stopped = true;
                }
                Ok(staged) => {
                    stopped = file.accept(
                        staged
                            .commit_preserving_mark(
                                time,
                                options(),
                                self.expected_marks[index].clone(),
                            )
                            .retire_intent(options())
                            .into_owned(),
                        self.operation.carrier(),
                    )
                }
            }
        }
        summarize(&mut report, &files);
        LegacyRestoreExecution {
            inner: OwnedRestoreRunOutcome {
                report,
                _operation: self.operation,
                files,
                legacy: Vec::new(),
            },
            binding,
        }
    }
}

/// A refused review's uncertain probe and binding-write owners, kept with the
/// first file of its manifest so the whole restore settles as held.
pub(super) struct ReviewRemnant {
    refusal: LegacyRestoreRefusal,
    probes: Vec<ProbeRecord>,
    probe_owner: Option<ProbeOwner>,
    binding_write: Option<Result<LedgerWriteReceipt, LedgerWriteRefusal>>,
    _candidate: Option<LegacyRestoreBinding>,
    _destination: Option<PreparedRestore>,
}

pub struct LegacyReviewFacts<'a> {
    pub reason: &'static str,
    pub readback: Option<ReadbackError>,
    pub retained_probe: bool,
    pub binding_write: Option<LedgerFacts>,
    pub binding_refused: bool,
    pub probes: Vec<LegacyProbeFacts<'a>>,
}

impl ReviewRemnant {
    pub(super) fn facts(&self) -> LegacyReviewFacts<'_> {
        LegacyReviewFacts {
            reason: self.refusal.reason,
            readback: self.refusal.readback,
            retained_probe: self.probe_owner.is_some(),
            binding_write: self
                .binding_write
                .as_ref()
                .and_then(|write| write.as_ref().ok())
                .map(ledger_facts),
            binding_refused: self.binding_write.as_ref().is_some_and(Result::is_err),
            probes: self.probes.iter().map(probe_facts).collect(),
        }
    }
}

fn exact_manifest<'a>(
    catalog: &'a JournalCatalog,
    selection: &LegacyRestoreSelection,
    expected: &ArchiveManifest,
) -> Result<&'a SegmentCatalog, LegacyRestoreRefusal> {
    let mut matching = catalog
        .days
        .iter()
        .flat_map(|day| &day.segments)
        .flat_map(|segment| {
            segment
                .history
                .iter()
                .map(move |manifest| (segment, manifest))
        })
        .filter(|(_, manifest)| manifest.manifest_id == expected.manifest_id);
    let (segment, manifest) = matching
        .next()
        .ok_or_else(|| refuse("legacy_manifest_changed"))?;
    if matching.next().is_some()
        || manifest != expected
        || segment.day != selection.target.day
        || segment.stream != selection.target.stream
        || solstone_core_format::segment::segment_key(&selection.target.dir).as_ref()
            != Some(&segment.segment)
    {
        return Err(refuse("legacy_manifest_changed"));
    }
    for witness in &expected.files {
        let mut matches = catalog
            .days
            .iter()
            .flat_map(|day| &day.segments)
            .flat_map(|segment| &segment.history)
            .flat_map(|manifest| &manifest.files)
            .filter(|file| file.witness_id == witness.witness_id);
        if matches.next() != Some(witness) || matches.next().is_some() {
            return Err(refuse("legacy_witness_ambiguous"));
        }
    }
    Ok(segment)
}

fn selected_mark<'a>(
    register: &'a solstone_core_retention::Register,
    target: &Target,
    witness: &ArchiveWitness,
) -> Result<Option<&'a Mark>, LegacyRestoreRefusal> {
    let mut matches = register.marks.values().filter(|mark| {
        mark.class == RemovalClass::OffloadRawRelease
            && mark.target == *target
            && mark.proposal.names.contains(&witness.file.name)
    });
    let mark = matches.next();
    if matches.next().is_some() {
        return Err(refuse("legacy_mark_ambiguous"));
    }
    Ok(mark)
}

#[must_use = "retain legacy review receipts alongside the complete native outcome"]
struct LegacyRestoreExecution {
    inner: OwnedRestoreRunOutcome,
    binding: LegacyRestoreBinding,
}
#[cfg(all(test, feature = "full-tests", target_os = "linux"))]
mod tests;
