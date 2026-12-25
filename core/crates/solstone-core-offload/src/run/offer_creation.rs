// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What archive-offer creation captures, copies, records and publishes.

use jiff::Timestamp;
use jiff::civil::Date;
use solstone_core_backup::archive_activity::PreparedArchiveOperation;
use solstone_core_backup::archive_readback::ReadbackError;
use solstone_core_backup_runtime::{ArchiveError, ArchiveFailure, ArchiveSnapshot};
use solstone_core_journal_io::media::{
    MediaStage, OwnedMediaFailure, OwnedMediaTarget, PreparedMedia,
};
use solstone_core_retention::archive_offer::{
    ObservedOffloadOffers, OffloadOfferRefusal, OffloadOfferSelection,
};

mod owned;
pub(crate) use owned::create_owned_offload_offers;
#[cfg(all(test, unix, feature = "full-tests"))]
pub(crate) use owned::prepare_owned_offload_inputs;
#[cfg(all(test, unix, feature = "full-tests"))]
pub(super) use owned::with_source_cleanup_fault;
pub use owned::{
    OffloadSourceCleanup, OffloadSourceCopyReport, OwnedOffloadCreation,
    OwnedOffloadCreationFinish, OwnedOffloadCreationFinishRefusal, OwnedOffloadCreationHold,
    OwnedOffloadCreationOwner, OwnedOffloadInputFailure, OwnedOffloadInputs,
    SettledOffloadCreation, SettledOffloadCreationReport,
};
mod planner;
pub use planner::{
    OffloadPlanning, OffloadPlanningPhase, OffloadPlanningRefusal, OffloadPlanningReport,
    OwnedOffloadPlan, OwnedOffloadPlanFinish, OwnedOffloadPlanFinishRefusal, OwnedOffloadPlanHold,
    OwnedOffloadPlanInputFailure, OwnedOffloadPlanInputs, OwnedOffloadPlanOwner,
    SettledOffloadPlan, SettledOffloadPlanReport, create_owned_planned_offload_offers,
    prepare_owned_offload_plan,
};
#[cfg(all(test, unix, feature = "full-tests"))]
pub(super) use planner::{with_batch_limits, with_payload_capacity_fault};

use crate::ledger::writer::{
    LedgerConfirmation, LedgerSync, LedgerWriteEffect, LedgerWriteReceipt, LedgerWriteRefusal,
};

#[derive(Debug)]
pub enum OffloadCreationRefusal {
    Inputs(OffloadOfferRefusal),
    Archive(ArchiveError),
    Readback(ReadbackError),
    Native,
    Metadata,
    Entropy,
    Ledger,
    Verification,
    Publication,
    Planning(OffloadPlanningRefusal),
}

enum PartialCopy {
    Stage(OwnedMediaFailure<Option<MediaStage>>),
    Target(OwnedMediaFailure<MediaStage>),
    Copy(OwnedMediaFailure<OwnedMediaTarget>),
}

/// Native partial copy ownership remains in the returned creation result.
pub enum OffloadCreationNative<'a> {
    Stage(Option<&'a MediaStage>),
    Target(&'a MediaStage),
    Copy(&'a OwnedMediaTarget),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OffloadLedgerEffect {
    AlreadyRecorded,
    Appended { bytes: usize },
    Attempted { written: Option<usize> },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OffloadLedgerSync {
    Confirmed,
    Uncertain,
}

/// Reporting facts do not authorize publication, cleanup or release.
pub enum OffloadLedgerWrite<'a> {
    Recorded {
        effect: OffloadLedgerEffect,
        durability: [OffloadLedgerSync; 4],
        confirmation: OffloadLedgerSync,
        failures: &'a [String],
    },
    Refused {
        reason: &'static str,
        detail: Option<&'a str>,
    },
}

#[derive(Default)]
struct Resources {
    refused_input_carrier:
        Option<std::sync::Arc<solstone_core_journal_io::media::RootActivityCarrier>>,
    observed: Option<ObservedOffloadOffers>,
    copies: Vec<Vec<PreparedMedia>>,
    partial: Option<PartialCopy>,
    archives: Vec<Result<ArchiveSnapshot, ArchiveFailure>>,
    ledger: Vec<Result<LedgerWriteReceipt, LedgerWriteRefusal>>,
    reason: Option<OffloadCreationRefusal>,
}

fn ledger_writes(
    results: &[Result<LedgerWriteReceipt, LedgerWriteRefusal>],
) -> impl Iterator<Item = OffloadLedgerWrite<'_>> {
    results.iter().map(|result| match result {
        Ok(receipt) => OffloadLedgerWrite::Recorded {
            effect: match receipt.effect() {
                LedgerWriteEffect::AlreadyRecorded => OffloadLedgerEffect::AlreadyRecorded,
                LedgerWriteEffect::Appended { bytes } => OffloadLedgerEffect::Appended { bytes },
                LedgerWriteEffect::Attempted { written } => {
                    OffloadLedgerEffect::Attempted { written }
                }
            },
            durability: receipt.durability().map(|sync| match sync {
                LedgerSync::Confirmed => OffloadLedgerSync::Confirmed,
                LedgerSync::Uncertain => OffloadLedgerSync::Uncertain,
            }),
            confirmation: match receipt.confirmation() {
                LedgerConfirmation::Confirmed => OffloadLedgerSync::Confirmed,
                LedgerConfirmation::Uncertain => OffloadLedgerSync::Uncertain,
            },
            failures: receipt.failures(),
        },
        Err(refusal) => {
            let (reason, detail) = match refusal {
                LedgerWriteRefusal::InvalidInput => ("invalid_input", None),
                LedgerWriteRefusal::RootMismatch => ("root_mismatch", None),
                LedgerWriteRefusal::Busy => ("busy", None),
                LedgerWriteRefusal::HistoryUnavailable(detail) => {
                    ("history_unavailable", Some(detail.as_str()))
                }
                LedgerWriteRefusal::Collision => ("collision", None),
                LedgerWriteRefusal::Changed => ("changed", None),
                LedgerWriteRefusal::Io(detail) => ("io", Some(detail.as_str())),
                #[cfg(not(any(unix, windows)))]
                LedgerWriteRefusal::Unsupported => ("unsupported", None),
            };
            OffloadLedgerWrite::Refused { reason, detail }
        }
    })
}

#[cfg(any(unix, windows))]
mod native {
    use std::collections::{BTreeMap, BTreeSet};
    use std::ffi::OsStr;
    use std::path::Path;
    use std::sync::Arc;

    use solstone_core_backup::archive_readback::OwnedReadOperation;
    use solstone_core_backup_runtime::OwnedAdmittedArchive;
    use solstone_core_journal_io::{JournalRoot, media::MediaDirectory, paths::SegmentLayout};
    use solstone_core_retention::{
        archive_catalog::{ArchiveManifest, ArchiveWitness, JournalCatalog, codec::Event},
        archive_offer::ObservedOffloadGroup,
        archive_proof::{ArchiveFileProof, OffloadProof},
        layout::segment_rel_with_layout,
        let_go::{NOTED, RecordingLog, note_uploaded},
        mark_mutation::BoundMutationOutcome,
        marks::{Register, RemovalClass},
        receipt::Target,
        review_context::{MAX_REGISTER_BYTES, load_at_root},
    };

    use super::*;
    use crate::ledger::writer::{append_archive_witness, confirm_archive_witness};

    pub(super) struct WitnessWrite {
        proof: OffloadProof,
        reused: bool,
    }

    pub(super) fn inputs(error: OffloadOfferRefusal) -> OffloadCreationRefusal {
        OffloadCreationRefusal::Inputs(error)
    }

    pub(super) fn record_publication(
        resources: &mut Resources,
        publication: &Result<BoundMutationOutcome, OffloadOfferRefusal>,
    ) {
        if !matches!(
            publication,
            Ok(BoundMutationOutcome::Published(_) | BoundMutationOutcome::Unchanged(_))
        ) {
            resources.reason = Some(OffloadCreationRefusal::Publication);
        }
    }

    fn located(witness: &ArchiveWitness, selection: &OffloadOfferSelection) -> bool {
        witness.segment_dir.as_deref() == Some(selection.target.dir.as_str())
            && witness.layout == Some(selection.layout)
    }

    fn active<'a>(
        catalog: &'a JournalCatalog,
        selection: &OffloadOfferSelection,
        name: &str,
    ) -> Result<Option<&'a ArchiveWitness>, OffloadCreationRefusal> {
        let key = solstone_core_format::segment::segment_key(&selection.target.dir)
            .ok_or_else(|| inputs(OffloadOfferRefusal::InvalidSelection))?;
        let mut matching = catalog
            .days
            .iter()
            .filter(|day| day.day == selection.target.day)
            .flat_map(|day| &day.segments)
            .filter(|segment| segment.stream == selection.target.stream && segment.segment == key)
            .flat_map(|segment| &segment.active)
            .filter(|witness| witness.file.name == name && located(witness, selection));
        let result = matching.next();
        if matching.next().is_some() {
            return Err(inputs(OffloadOfferRefusal::Changed));
        }
        Ok(result)
    }

    // Partition historical coordinates only. Capture owns all eligibility and
    // expected-row observations after this planning read.
    pub(super) fn partition(
        catalog: &JournalCatalog,
        register: &Register,
        selections: &[OffloadOfferSelection],
    ) -> Result<Vec<OffloadOfferSelection>, OffloadCreationRefusal> {
        let mut result = Vec::new();
        let mut selected = BTreeSet::new();
        for selection in selections {
            if selection.names.is_empty()
                || selection.names.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(inputs(OffloadOfferRefusal::InvalidSelection));
            }
            for name in &selection.names {
                if !selected.insert((
                    &selection.target.day,
                    &selection.target.stream,
                    &selection.target.dir,
                    selection.layout == SegmentLayout::Named,
                    name,
                )) {
                    return Err(inputs(OffloadOfferRefusal::InvalidSelection));
                }
            }
            let mut remaining: BTreeSet<_> = selection.names.iter().cloned().collect();
            for mark in register.marks.values().filter(|mark| {
                mark.class == RemovalClass::OffloadRawRelease && mark.target == selection.target
            }) {
                if !mark
                    .proposal
                    .names
                    .iter()
                    .any(|name| selection.names.contains(name))
                {
                    continue;
                }
                if !mark
                    .proposal
                    .names
                    .iter()
                    .all(|name| remaining.contains(name))
                {
                    return Err(inputs(OffloadOfferRefusal::InvalidSelection));
                }
                for name in &mark.proposal.names {
                    remaining.remove(name);
                }
                result.push(OffloadOfferSelection {
                    names: mark.proposal.names.clone(),
                    ..selection.clone()
                });
            }
            let mut by_manifest: BTreeMap<Option<String>, Vec<String>> = BTreeMap::new();
            for name in remaining {
                let manifest =
                    active(catalog, selection, &name)?.map(|witness| witness.manifest_id.clone());
                by_manifest.entry(manifest).or_default().push(name);
            }
            result.extend(
                by_manifest
                    .into_values()
                    .map(|names| OffloadOfferSelection {
                        names,
                        ..selection.clone()
                    }),
            );
        }
        if result.is_empty() {
            return Err(inputs(OffloadOfferRefusal::InvalidSelection));
        }
        Ok(result)
    }

    pub(super) fn capacity(
        operation: &PreparedArchiveOperation,
        observed: &ObservedOffloadOffers,
    ) -> Result<Arc<MediaDirectory>, OffloadCreationRefusal> {
        let mut total = 0u64;
        let mut maximum = 0;
        for file in observed.groups().iter().flat_map(|group| group.files()) {
            total = total
                .checked_add(file.observation().digest.size)
                .ok_or(OffloadCreationRefusal::Metadata)?;
            maximum = maximum.max(file.observation().digest.size);
        }
        let payload = total
            .checked_add(maximum)
            .ok_or(OffloadCreationRefusal::Metadata)?;
        capacity_for_payload(operation, payload)
    }

    fn required_bytes(
        operation: &PreparedArchiveOperation,
        payload: u64,
    ) -> Result<u64, OffloadCreationRefusal> {
        let metadata = u64::try_from(MAX_REGISTER_BYTES)
            .ok()
            .and_then(|bound| bound.checked_mul(2))
            .and_then(|bound| bound.checked_add(1024 * 1024))
            .ok_or(OffloadCreationRefusal::Metadata)?;
        operation
            .configuration()
            .offload_required_bytes(payload, metadata)
            .map_err(|error| inputs(OffloadOfferRefusal::Admission(error)))
    }

    /// Free space a payload copy needs beyond its own bytes: the floor and metadata.
    pub(super) fn staging_overhead(
        operation: &PreparedArchiveOperation,
    ) -> Result<u64, OffloadCreationRefusal> {
        required_bytes(operation, 0)
    }

    /// Open handles one offload batch may hold: the process limit less a reserve
    /// for everything else it opens, capped so a batch holds its segments for
    /// minutes rather than hours. Windows has no comparable per-process limit.
    pub(super) fn batch_handles() -> u64 {
        const RESERVE: u64 = 512;
        const MAXIMUM: u64 = 8192;
        #[cfg(unix)]
        let limit = nix::sys::resource::getrlimit(nix::sys::resource::Resource::RLIMIT_NOFILE)
            .map_or(1024, |(soft, _)| soft);
        #[cfg(not(unix))]
        let limit = MAXIMUM + RESERVE;
        limit.min(MAXIMUM + RESERVE).saturating_sub(RESERVE)
    }

    pub(super) fn capacity_for_payload(
        operation: &PreparedArchiveOperation,
        payload: u64,
    ) -> Result<Arc<MediaDirectory>, OffloadCreationRefusal> {
        let required = required_bytes(operation, payload)?;
        operation
            .revalidate()
            .map_err(|error| inputs(OffloadOfferRefusal::Admission(error)))?;
        let parent = MediaDirectory::open(Arc::clone(operation.journal_root()), Path::new(""))
            .map_err(|error| inputs(error.into()))?;
        let available = parent
            .available_bytes()
            .map_err(|error| inputs(error.into()))?;
        if available < required {
            return Err(inputs(OffloadOfferRefusal::InsufficientSpace {
                available,
                required,
            }));
        }
        operation
            .revalidate()
            .map_err(|error| inputs(OffloadOfferRefusal::Admission(error)))?;
        Ok(parent)
    }

    pub(super) fn copy_inputs(
        operation: &PreparedArchiveOperation,
        parent: Arc<MediaDirectory>,
        resources: &mut Resources,
    ) -> Result<(), OffloadCreationRefusal> {
        for group in resources
            .observed
            .as_ref()
            .expect("captured inputs")
            .groups()
        {
            resources.copies.push(Vec::new());
            let copies = resources.copies.last_mut().expect("copy group");
            for file in group.files() {
                operation
                    .revalidate()
                    .map_err(|error| inputs(OffloadOfferRefusal::Admission(error)))?;
                let stage =
                    match MediaStage::create(Arc::clone(&parent), Arc::clone(operation.activity()))
                    {
                        Ok(stage) => stage,
                        Err(failure) => {
                            resources.partial = Some(PartialCopy::Stage(failure));
                            return Err(OffloadCreationRefusal::Native);
                        }
                    };
                let target = match stage.create_named_target(OsStr::new(file.name())) {
                    Ok(target) => target,
                    Err(failure) => {
                        resources.partial = Some(PartialCopy::Target(failure));
                        return Err(OffloadCreationRefusal::Native);
                    }
                };
                match target.copy_from(
                    group.directory(),
                    OsStr::new(file.name()),
                    &file.observation().digest,
                ) {
                    Ok(prepared) => copies.push(prepared),
                    Err(failure) => {
                        resources.partial = Some(PartialCopy::Copy(failure));
                        return Err(OffloadCreationRefusal::Native);
                    }
                }
                let current = group
                    .directory()
                    .observe_file(OsStr::new(file.name()))
                    .map_err(|error| inputs(error.into()))?;
                if current.as_ref() != Some(file.observation()) {
                    return Err(inputs(OffloadOfferRefusal::Changed));
                }
            }
        }
        operation
            .revalidate()
            .map_err(|error| inputs(OffloadOfferRefusal::Admission(error)))
    }

    fn manifest_proof(
        target: &Target,
        layout: SegmentLayout,
        manifest: &ArchiveManifest,
    ) -> Option<OffloadProof> {
        let first = manifest.files.first()?;
        let mut files = Vec::new();
        for witness in &manifest.files {
            if witness.journal_id != first.journal_id
                || witness.repository_id != first.repository_id
                || witness.snapshot_id != first.snapshot_id
                || witness.segment_dir.as_deref() != Some(target.dir.as_str())
                || witness.layout != Some(layout)
                || witness.manifest_id != manifest.manifest_id
            {
                return None;
            }
            files.push(ArchiveFileProof {
                witness_id: witness.witness_id.clone(),
                name: witness.file.name.clone(),
                bytes: witness.file.bytes,
                sha256: witness.file.sha256.clone(),
                archive_path: witness.archive_path.clone()?,
                processing: witness.processing.clone()?,
            });
        }
        let proof = OffloadProof {
            target: target.clone(),
            layout,
            journal_id: first.journal_id.clone()?,
            repository_id: first.repository_id.clone()?,
            snapshot_id: first.snapshot_id.clone(),
            manifest_id: manifest.manifest_id.clone(),
            files,
        };
        proof.validate().ok()?;
        Some(proof)
    }

    fn matches_inputs(
        proof: &OffloadProof,
        group: &ObservedOffloadGroup,
        root: &JournalRoot,
        repository: &str,
    ) -> bool {
        proof.target == group.selection().target
            && proof.layout == group.selection().layout
            && proof.journal_id == root.identity().observation_id()
            && proof.repository_id == repository
            && proof.files.len() == group.files().len()
            && proof
                .files
                .iter()
                .zip(group.files())
                .all(|(file, current)| {
                    file.name == current.name()
                        && file.bytes == current.observation().digest.size
                        && file.sha256 == current.observation().digest.sha256
                        && &file.processing == current.processing()
                })
    }

    fn reusable(
        catalog: &JournalCatalog,
        group: &ObservedOffloadGroup,
        root: &Arc<JournalRoot>,
        repository: &str,
    ) -> Result<Option<(OffloadProof, OffloadProof)>, OffloadCreationRefusal> {
        let mut manifests = catalog
            .days
            .iter()
            .filter(|day| day.day == group.selection().target.day)
            .flat_map(|day| &day.segments)
            .filter(|segment| segment.stream == group.selection().target.stream)
            .flat_map(|segment| &segment.history);
        let proposed = group
            .expected_mark()
            .and_then(|mark| mark.offload.as_ref())
            .map(|offer| offer.proof.clone());
        let manifest_id = match proposed
            .as_ref()
            .filter(|proof| matches_inputs(proof, group, root, repository))
        {
            Some(proof) => Some(proof.manifest_id.clone()),
            None => {
                let mut id = None;
                for file in group.files() {
                    let Some(witness) = active(catalog, group.selection(), file.name())? else {
                        return Ok(None);
                    };
                    if id.as_ref().is_some_and(|id| id != &witness.manifest_id) {
                        return Ok(None);
                    }
                    id = Some(witness.manifest_id.clone());
                }
                id
            }
        };
        let Some(manifest) =
            manifests.find(|manifest| Some(&manifest.manifest_id) == manifest_id.as_ref())
        else {
            return Ok(None);
        };
        let Some(complete) = manifest_proof(
            &group.selection().target,
            group.selection().layout,
            manifest,
        ) else {
            return Ok(None);
        };
        let mut proof = complete.clone();
        proof
            .files
            .retain(|file| group.selection().names.contains(&file.name));
        if !matches_inputs(&proof, group, root, repository)
            || proof.validate().is_err()
            || proof
                .files
                .iter()
                .any(|file| catalog.active_witness(&proof, file).is_none())
        {
            return Ok(None);
        }
        // An upload of the recording that was at this place before isn't one to
        // depend on, and neither is one of an original its owner erased: both
        // may be on their way out, whatever bytes are here now.
        let target = &group.selection().target;
        let recording = segment_rel_with_layout(
            &target.day,
            &target.stream,
            &target.dir,
            group.selection().layout,
        );
        let log = RecordingLog::read(root, &recording);
        if !proof
            .files
            .iter()
            .all(|file| log.may_serve(&file.name, &proof.manifest_id, &file.witness_id))
        {
            return Ok(None);
        }
        Ok(Some((proof, complete)))
    }

    /// A new id that starts with `kind`. The whole id is what can't be taken.
    fn identifier(
        kind: &str,
        used: &mut BTreeSet<String>,
    ) -> Result<String, OffloadCreationRefusal> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|_| OffloadCreationRefusal::Entropy)?;
        let hex = bytes.iter().map(|byte| format!("{byte:02x}"));
        let id = std::iter::once(kind.to_owned())
            .chain(hex)
            .collect::<String>();
        if !used.insert(id.clone()) {
            return Err(OffloadCreationRefusal::Entropy);
        }
        Ok(id)
    }

    fn bounded_metadata(
        proofs: &[OffloadProof],
        writes: &[WitnessWrite],
    ) -> Result<(), OffloadCreationRefusal> {
        if serde_json::to_vec(proofs)
            .map_err(|_| OffloadCreationRefusal::Metadata)?
            .len()
            > MAX_REGISTER_BYTES
        {
            return Err(OffloadCreationRefusal::Metadata);
        }
        let total = writes.iter().try_fold(0usize, |total, write| {
            let proof = &write.proof;
            let event = Event::ArchiveV2 {
                schema_version: 2,
                time: u64::MAX,
                day: proof.target.day.clone(),
                stream: proof.target.stream.clone(),
                segment: solstone_core_format::segment::segment_key(&proof.target.dir)
                    .ok_or(OffloadCreationRefusal::Metadata)?,
                segment_dir: proof.target.dir.clone(),
                layout: proof.layout,
                journal_id: proof.journal_id.clone(),
                manifest_id: proof.manifest_id.clone(),
                repository_id: proof.repository_id.clone(),
                snapshot_id: proof.snapshot_id.clone(),
                files: proof.files.clone(),
            };
            total
                .checked_add(
                    serde_json::to_vec(&event)
                        .map_err(|_| OffloadCreationRefusal::Metadata)?
                        .len(),
                )
                .and_then(|total| total.checked_add(1))
                .ok_or(OffloadCreationRefusal::Metadata)
        })?;
        if total > MAX_REGISTER_BYTES {
            return Err(OffloadCreationRefusal::Metadata);
        }
        Ok(())
    }

    fn durable(receipt: &LedgerWriteReceipt, reused: bool) -> bool {
        (if reused {
            receipt.effect() == LedgerWriteEffect::AlreadyRecorded
        } else {
            matches!(
                receipt.effect(),
                LedgerWriteEffect::Appended { .. } | LedgerWriteEffect::AlreadyRecorded
            )
        }) && receipt.settles()
    }

    pub(super) struct ArchivePlan {
        proofs: Vec<Option<OffloadProof>>,
        writes: Vec<Option<WitnessWrite>>,
        snapshots: Vec<Option<ArchiveSnapshot>>,
        used: BTreeSet<String>,
    }

    pub(super) fn archive_groups(
        admitted: &mut OwnedAdmittedArchive,
        resources: &mut Resources,
        catalog: &JournalCatalog,
    ) -> Result<ArchivePlan, OffloadCreationRefusal> {
        let mut proofs = Vec::new();
        let mut writes = Vec::new();
        let mut snapshots = Vec::new();
        let used: BTreeSet<String> = catalog
            .days
            .iter()
            .flat_map(|day| &day.segments)
            .flat_map(|segment| &segment.history)
            .flat_map(|manifest| {
                std::iter::once(manifest.manifest_id.clone())
                    .chain(manifest.files.iter().map(|file| file.witness_id.clone()))
            })
            .collect();
        for (index, group) in resources
            .observed
            .as_ref()
            .expect("captured inputs")
            .groups()
            .iter()
            .enumerate()
        {
            match reusable(
                catalog,
                group,
                admitted.journal_root(),
                admitted.repository_id(),
            ) {
                Ok(Some((proof, complete))) => {
                    proofs.push(Some(proof));
                    writes.push(Some(WitnessWrite {
                        proof: complete,
                        reused: true,
                    }));
                    snapshots.push(None);
                }
                Ok(None) => {
                    let result = (|| {
                        let sources = resources.copies[index]
                            .iter_mut()
                            .map(PreparedMedia::archive_source)
                            .collect::<std::io::Result<Vec<_>>>()
                            .map_err(|error| inputs(error.into()))?;
                        let result = admitted.archive_owned(&sources);
                        let snapshot = result.as_ref().ok().cloned();
                        let error = result.as_ref().err().map(|failure| failure.error);
                        resources.archives.push(result);
                        if let Some(error) = error {
                            return Err(OffloadCreationRefusal::Archive(error));
                        }
                        Ok(snapshot.expect("successful archive"))
                    })();
                    match result {
                        Ok(snapshot) => {
                            snapshots.push(Some(snapshot));
                            writes.push(None);
                            proofs.push(None);
                        }
                        Err(reason) => {
                            return Err(reason);
                        }
                    }
                }
                Err(reason) => return Err(reason),
            }
        }
        Ok(ArchivePlan {
            proofs,
            writes,
            snapshots,
            used,
        })
    }

    pub(super) fn discover_proofs(
        read: &mut OwnedReadOperation,
        resources: &mut Resources,
        plan: ArchivePlan,
    ) -> Result<(Vec<OffloadProof>, Vec<WitnessWrite>), OffloadCreationRefusal> {
        let ArchivePlan {
            mut proofs,
            mut writes,
            snapshots,
            mut used,
        } = plan;
        for (index, snapshot) in snapshots.iter().enumerate() {
            let Some(snapshot) = snapshot else {
                continue;
            };
            let group = &resources
                .observed
                .as_ref()
                .expect("captured inputs")
                .groups()[index];
            let mut files = Vec::new();
            for (file, copy) in group.files().iter().zip(&mut resources.copies[index]) {
                let source = copy
                    .archive_source()
                    .map_err(|error| inputs(error.into()))?;
                let exact = read
                    .discover_owned_snapshot(&snapshot.snapshot_id, &source)
                    .map_err(OffloadCreationRefusal::Readback)?;
                files.push(ArchiveFileProof {
                    witness_id: identifier("", &mut used)?,
                    name: file.name().into(),
                    bytes: file.observation().digest.size,
                    sha256: file.observation().digest.sha256.clone(),
                    archive_path: exact.archive_path,
                    processing: file.processing().clone(),
                });
            }
            let proof = OffloadProof {
                journal_id: read.journal_root().identity().observation_id(),
                manifest_id: identifier(NOTED, &mut used)?,
                target: group.selection().target.clone(),
                layout: group.selection().layout,
                repository_id: snapshot.repository_id.clone(),
                snapshot_id: snapshot.snapshot_id.clone(),
                files,
            };
            proof
                .validate()
                .map_err(|error| inputs(OffloadOfferRefusal::Proof(error)))?;
            writes[index] = Some(WitnessWrite {
                proof: proof.clone(),
                reused: false,
            });
            proofs[index] = Some(proof);
        }
        let writes = writes
            .into_iter()
            .map(|write| write.expect("discovered witness"))
            .collect::<Vec<_>>();
        let proofs = proofs
            .into_iter()
            .map(|proof| proof.expect("discovered proof"))
            .collect::<Vec<_>>();
        bounded_metadata(&proofs, &writes)?;
        Ok((proofs, writes))
    }

    pub(super) fn register_metadata(
        root: &Arc<JournalRoot>,
        marks: &[solstone_core_retention::marks::Mark],
    ) -> Result<(), OffloadCreationRefusal> {
        let mut register =
            load_at_root(root).map_err(|error| inputs(OffloadOfferRefusal::Review(error)))?;
        register.version = 2;
        for mark in marks {
            register.marks.insert(mark.id.clone(), mark.clone());
        }
        if serde_json::to_vec_pretty(&register)
            .map_err(|_| OffloadCreationRefusal::Metadata)?
            .len()
            > MAX_REGISTER_BYTES
        {
            return Err(OffloadCreationRefusal::Metadata);
        }
        Ok(())
    }

    pub(super) fn write_witnesses(
        root: &Arc<JournalRoot>,
        resources: &mut Resources,
        writes: Vec<WitnessWrite>,
        now: Timestamp,
    ) -> Result<(), OffloadCreationRefusal> {
        let time = match u64::try_from(now.as_second()) {
            Ok(time) => time,
            Err(_) => {
                return Err(OffloadCreationRefusal::Metadata);
            }
        };
        for write in writes {
            let result = if write.reused {
                confirm_archive_witness(root, &write.proof, time)
            } else {
                append_archive_witness(root, &write.proof, time)
            };
            let accepted = result
                .as_ref()
                .is_ok_and(|receipt| durable(receipt, write.reused));
            let appended = result.as_ref().is_ok_and(|receipt| {
                matches!(receipt.effect(), LedgerWriteEffect::Appended { .. })
            });
            resources.ledger.push(result);
            if !accepted {
                return Err(OffloadCreationRefusal::Ledger);
            }
            // Only an upload that this run put on record is said to be of this
            // recording, never one that is used again. Without the line it can't
            // be approved, so its offer does no harm, and the next run uploads
            // again.
            if appended && let Err(error) = note_uploaded(root, &write.proof, now.as_millisecond())
            {
                let target = &write.proof.target;
                log::warn!("{}/{}: {error}", target.day, target.dir);
            }
        }
        Ok(())
    }

    #[cfg(test)]
    mod publication_tests {
        use solstone_core_retention::mark_mutation::{
            ConditionalResult, MutationStatus, RegisterUncertainty,
        };

        use super::*;

        #[test]
        fn publication_report_preserves_uncertainty_and_candidate() {
            let outcomes = [
                Ok(BoundMutationOutcome::Published(ConditionalResult {
                    status: MutationStatus::Applied,
                    register: Register::empty(),
                })),
                Ok(BoundMutationOutcome::Unchanged(ConditionalResult {
                    status: MutationStatus::AlreadyApplied,
                    register: Register::empty(),
                })),
                Ok(BoundMutationOutcome::PublishedUncertain {
                    candidate: ConditionalResult {
                        status: MutationStatus::Applied,
                        register: Register::empty(),
                    },
                    uncertainty: RegisterUncertainty {
                        durability: Some(std::io::Error::from_raw_os_error(13)),
                        ..RegisterUncertainty::default()
                    },
                }),
                Err(OffloadOfferRefusal::Unproven),
            ];
            for (index, publication) in outcomes.iter().enumerate() {
                let mut resources = Resources::default();
                record_publication(&mut resources, publication);
                assert_eq!(
                    matches!(resources.reason, Some(OffloadCreationRefusal::Publication)),
                    index >= 2,
                );
                if let Ok(BoundMutationOutcome::PublishedUncertain {
                    candidate,
                    uncertainty,
                }) = publication
                {
                    assert_eq!(candidate.status, MutationStatus::Applied);
                    assert_eq!(candidate.register, Register::empty());
                    assert_eq!(
                        uncertainty
                            .durability
                            .as_ref()
                            .and_then(std::io::Error::raw_os_error),
                        Some(13),
                    );
                }
            }
        }
    }

    #[cfg(all(test, unix, feature = "full-tests"))]
    mod tests;
}
