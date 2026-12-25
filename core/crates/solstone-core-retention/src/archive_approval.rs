// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private, operation-owned exact archive confirmation. This supplies no release
//! authority. Its consumer must establish actual namespace cooperation and
//! child/HTTP settlement before success-only disposal; a lease cannot certify
//! those runtime facts. Unqualified cooperation holds production invocation.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::sync::Arc;

use solstone_core_backup::archive_readback::{
    ExactArchiveFile, OwnedReadOperation, OwnedSettledDirectRead, ReadOperation, ReadbackError,
    ReadbackFailure, RefusedDirectRead,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::media::{
    Cleanup, MediaDirectory, MediaIdentity, MediaStage, OwnedMediaTarget, PreparedMedia,
    RootActivityCarrier,
};

use crate::archive_moves::{archive_moves, moved};
use crate::marks::{Mark, MarkState, Register, RemovalClass, validate};
use crate::remove_marked::ReviewedArchiveReadReport;

/// The leaf of an approval or offer readback stage at the journal root, which
/// holds only bytes read back from the backup. No other producer creates it,
/// and with no extension it can never be an archived media name.
pub(crate) const READBACK_DOWNLOAD_LEAF: &str = "readback-download";

#[derive(Debug)]
pub(crate) enum ArchiveApprovalError {
    InvalidSelection,
    SourceRootChanged,
    RepositoryChanged,
    RootChanged,
    Native(io::Error),
    Readback(ReadbackError),
    Cleanup(Cleanup),
}

/// One whose copy couldn't be removed again, with all it owns. The others
/// become a [`ReviewedArchiveReadReport`] right after their read, so reading
/// many files back opens no more than reading one.
struct PreparedRead {
    file: ExactArchiveFile,
    target_identity: MediaIdentity,
    media: PreparedMedia,
    cleanup: Option<Cleanup>,
}

struct FailedRead {
    file: ExactArchiveFile,
    target_identity: MediaIdentity,
    failure: ReadbackFailure,
    cleanup: Cleanup,
}

enum HeldResource {
    Stage(Option<MediaStage>),
    Target(OwnedMediaTarget),
    Prepared(Box<PreparedRead>),
    Read(ReviewedArchiveReadReport),
    Readback(Box<FailedRead>),
}

pub(crate) struct ArchiveReadStates<'a> {
    held: std::slice::Iter<'a, HeldResource>,
}

impl ArchiveReadStates<'_> {
    pub(crate) fn empty() -> Self {
        Self { held: [].iter() }
    }
}

impl<'a> Iterator for ArchiveReadStates<'a> {
    type Item = crate::remove_marked::ArchiveReadState<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        use crate::remove_marked::ArchiveReadState;
        self.held.next().map(|held| match held {
            HeldResource::Stage(stage) => ArchiveReadState::Stage(stage.as_ref()),
            HeldResource::Target(target) => ArchiveReadState::Target(target),
            HeldResource::Prepared(prepared) => ArchiveReadState::Prepared {
                file: &prepared.file,
                target_identity: &prepared.target_identity,
                digest: prepared.media.digest(),
                cleanup: prepared.cleanup,
            },
            HeldResource::Read(read) => ArchiveReadState::Prepared {
                file: read.file(),
                target_identity: read.target_identity(),
                digest: read.digest(),
                cleanup: read.cleanup(),
            },
            HeldResource::Readback(failed) => ArchiveReadState::Readback {
                file: &failed.file,
                target_identity: &failed.target_identity,
                failure: &failed.failure,
                cleanup: failed.cleanup,
            },
        })
    }
}

struct ApprovalResources {
    carrier: Arc<RootActivityCarrier>,
    expected: Vec<Mark>,
    held: Vec<HeldResource>,
}

struct ApprovalOwner {
    read: OwnedReadOperation,
    resources: ApprovalResources,
}

impl ApprovalResources {
    fn revalidate_admission(&self, read: &ReadOperation) -> Result<(), ArchiveApprovalError> {
        if !Arc::ptr_eq(read.carrier(), &self.carrier)
            || !Arc::ptr_eq(read.journal_root(), self.carrier.journal_root())
        {
            return Err(ArchiveApprovalError::RootChanged);
        }
        read.revalidate_admission()
            .map_err(ArchiveApprovalError::Readback)?;
        self.revalidate_custody()
    }

    fn revalidate_custody(&self) -> Result<(), ArchiveApprovalError> {
        self.carrier
            .journal_root()
            .revalidate_canonical_binding()
            .map_err(|error| ArchiveApprovalError::Native(io::Error::other(error)))?;
        self.carrier
            .activity()
            .revalidate()
            .map_err(|error| ArchiveApprovalError::Native(io::Error::other(error)))?;
        self.carrier
            .revalidate()
            .map_err(ArchiveApprovalError::Native)
    }
    fn ready_for_finish(&self) -> bool {
        !self.held.is_empty()
            && self
                .held
                .iter()
                .all(|held| matches!(held, HeldResource::Read(_)))
    }
}

pub(crate) struct OwnedArchiveApproval {
    read: ClosedApprovalRead,
    _carrier: Arc<RootActivityCarrier>,
    expected: Vec<Mark>,
    held: Vec<HeldResource>,
    reason: Option<ArchiveApprovalError>,
}

enum ClosedApprovalRead {
    Read(Box<solstone_core_backup::archive_readback::OwnedDirectReadHold>),
    Held(solstone_core_backup::archive_readback::OwnedHeldDirectRead),
}

impl OwnedArchiveApproval {
    pub(crate) fn carrier(&self) -> &Arc<RootActivityCarrier> {
        match &self.read {
            ClosedApprovalRead::Read(read) => read.carrier(),
            ClosedApprovalRead::Held(read) => read.carrier(),
        }
    }
    pub(crate) fn read_states(&self) -> ArchiveReadStates<'_> {
        ArchiveReadStates {
            held: self.held.iter(),
        }
    }
    pub(crate) fn journal_root(&self) -> &Arc<JournalRoot> {
        match &self.read {
            ClosedApprovalRead::Read(read) => read.carrier().journal_root(),
            ClosedApprovalRead::Held(read) => read.carrier().journal_root(),
        }
    }
    pub(crate) fn reason(&self) -> Option<&ArchiveApprovalError> {
        self.reason.as_ref()
    }
    pub(crate) fn last_words(&self) -> Option<&str> {
        match &self.read {
            ClosedApprovalRead::Read(read) => read.last_words(),
            ClosedApprovalRead::Held(read) => read.last_words(),
        }
    }
    pub(crate) fn expected_marks(&self) -> &[Mark] {
        &self.expected
    }
    pub(crate) fn quiescent(&self) -> bool {
        match &self.read {
            ClosedApprovalRead::Read(read) => read.quiescent(),
            ClosedApprovalRead::Held(read) => read.quiescent(),
        }
    }
    pub(crate) fn readback_error(&self) -> Option<ReadbackError> {
        match &self.read {
            ClosedApprovalRead::Read(_) => None,
            ClosedApprovalRead::Held(read) => Some(read.reason()),
        }
    }
    /// End a refused approval whose every stage is already removed and whose
    /// read launched no child still unreaped. Nothing here grants removal.
    pub(crate) fn release_refused(self) -> Result<RefusedDirectRead, Box<Self>> {
        let removed = self.held.iter().all(|held| match held {
            HeldResource::Stage(stage) => stage.is_none(),
            HeldResource::Target(_) | HeldResource::Prepared(_) => false,
            HeldResource::Read(_) => true,
            HeldResource::Readback(read) => read.cleanup == Cleanup::Complete,
        });
        if !removed {
            return Err(Box::new(self));
        }
        let Self {
            read,
            _carrier,
            expected,
            held,
            reason,
        } = self;
        let released = match read {
            ClosedApprovalRead::Read(read) => {
                (*read).release_refused().map_err(ClosedApprovalRead::Read)
            }
            ClosedApprovalRead::Held(read) => read
                .release_refused()
                .map_err(|read| ClosedApprovalRead::Held(*read)),
        };
        released.map_err(|read| {
            Box::new(Self {
                read,
                _carrier,
                expected,
                held,
                reason,
            })
        })
    }
}

fn selected_files(
    expected: &[Mark],
    source_observation: &str,
    repository_id: &str,
) -> Result<Vec<ExactArchiveFile>, ArchiveApprovalError> {
    if expected.is_empty() {
        return Err(ArchiveApprovalError::InvalidSelection);
    }
    let mut register = Register {
        version: 2,
        marks: BTreeMap::new(),
    };
    for mark in expected {
        if mark.class != RemovalClass::OffloadRawRelease
            || !matches!(&mark.state, MarkState::Marked)
            || mark.offload.is_none()
        {
            return Err(ArchiveApprovalError::InvalidSelection);
        }
        match register.marks.entry(mark.id.clone()) {
            Entry::Occupied(_) => return Err(ArchiveApprovalError::InvalidSelection),
            Entry::Vacant(entry) => {
                entry.insert(mark.clone());
            }
        }
    }
    validate(&register).map_err(|_| ArchiveApprovalError::InvalidSelection)?;
    let mut files = Vec::new();
    for mark in expected {
        let offer = mark
            .offload
            .as_ref()
            .ok_or(ArchiveApprovalError::InvalidSelection)?;
        if offer.proof.journal_id != source_observation {
            return Err(ArchiveApprovalError::SourceRootChanged);
        }
        if offer.proof.repository_id != repository_id {
            return Err(ArchiveApprovalError::RepositoryChanged);
        }
        for offered in &offer.proof.files {
            let file = ExactArchiveFile {
                repository_id: offer.proof.repository_id.clone(),
                snapshot_id: offer.proof.snapshot_id.clone(),
                name: offered.name.clone(),
                archive_path: offered.archive_path.clone(),
                bytes: offered.bytes,
                sha256: offered.sha256.clone(),
            };
            file.validate()
                .map_err(|_| ArchiveApprovalError::InvalidSelection)?;
            files.push(file);
        }
    }
    Ok(files)
}

/// The parent owns real namespace cooperation and child/HTTP settlement before
/// entering this composition. Only actual readback success permits explicit
/// sequential disposal. A failed read's stage is cleaned only once its writer
/// was reaped. This module never retires a carrier, and both return variants
/// keep the original admission and resources.
fn fill_approval(
    read: &mut OwnedReadOperation,
    resources: &mut ApprovalResources,
) -> Result<(), ArchiveApprovalError> {
    let mut files = selected_files(
        &resources.expected,
        &read.as_read().journal_root().identity().observation_id(),
        read.as_read().repository_id(),
    )?;
    // An offer names its upload as it was recorded. Another file may have been
    // erased from it since, which leaves this one in it under another id.
    let moves = archive_moves(read.as_read().journal_root().canonical_path());
    for file in &mut files {
        if let Some(now) = moved(&moves, &file.snapshot_id) {
            file.snapshot_id = now;
        }
    }
    resources.revalidate_admission(read.as_read())?;
    let parent = MediaDirectory::open(resources.carrier.journal_root().clone(), Path::new(""))
        .map_err(ArchiveApprovalError::Native)?;
    for file in files {
        resources.revalidate_admission(read.as_read())?;
        let stage = match MediaStage::create(parent.clone(), resources.carrier.activity().clone()) {
            Ok(stage) => stage,
            Err(failure) => {
                resources.held.push(HeldResource::Stage(failure.owned));
                return Err(ArchiveApprovalError::Native(failure.error));
            }
        };
        if let Err(reason) = resources.revalidate_admission(read.as_read()) {
            resources.held.push(HeldResource::Stage(Some(stage)));
            return Err(reason);
        }
        let target = match stage.create_named_target(OsStr::new(READBACK_DOWNLOAD_LEAF)) {
            Ok(target) => target,
            Err(failure) => {
                resources
                    .held
                    .push(HeldResource::Stage(Some(failure.owned)));
                return Err(ArchiveApprovalError::Native(failure.error));
            }
        };
        if let Err(reason) = resources.revalidate_admission(read.as_read()) {
            resources.held.push(HeldResource::Target(target));
            return Err(reason);
        }
        let target_identity = target.identity();
        let media = match read.read_exact(&file, target) {
            Ok(media) => media,
            Err(mut failure) => {
                let reason = ArchiveApprovalError::Readback(failure.reason());
                // Nothing was published from this unpublished copy. Its cleanup
                // refuses unless the writer is known to have been reaped.
                let cleanup = failure.cleanup();
                resources
                    .held
                    .push(HeldResource::Readback(Box::new(FailedRead {
                        file,
                        target_identity,
                        failure,
                        cleanup,
                    })));
                return Err(reason);
            }
        };
        let mut prepared = Box::new(PreparedRead {
            file,
            target_identity,
            media,
            cleanup: None,
        });
        if let Err(reason) = resources.revalidate_admission(read.as_read()) {
            resources.held.push(HeldResource::Prepared(prepared));
            return Err(reason);
        }
        let cleanup = prepared.media.cleanup();
        prepared.cleanup = Some(cleanup);
        if cleanup != Cleanup::Complete {
            resources.held.push(HeldResource::Prepared(prepared));
            return Err(ArchiveApprovalError::Cleanup(cleanup));
        }
        let digest = prepared.media.digest().clone();
        resources
            .held
            .push(HeldResource::Read(ReviewedArchiveReadReport::from_actual(
                prepared.file,
                prepared.target_identity,
                digest,
                prepared.cleanup,
            )));
        resources.revalidate_admission(read.as_read())?;
    }
    Ok(())
}

/// Made only by a genuine successful read-back, never from decoded evidence.
pub(crate) struct OwnedArchiveApprovalBatch {
    owner: Box<ApprovalOwner>,
}
pub(crate) struct OwnedArchiveApprovalFailure {
    owner: Box<ApprovalOwner>,
    reason: ArchiveApprovalError,
}

pub(crate) fn create_owned_archive_approval_batch(
    read: OwnedReadOperation,
    expected: &[Mark],
) -> Result<OwnedArchiveApprovalBatch, OwnedArchiveApprovalFailure> {
    let carrier = Arc::clone(read.carrier());
    let mut owner = Box::new(ApprovalOwner {
        read,
        resources: ApprovalResources {
            carrier,
            expected: expected.to_vec(),
            held: Vec::new(),
        },
    });
    match fill_approval(&mut owner.read, &mut owner.resources) {
        Ok(()) => Ok(OwnedArchiveApprovalBatch { owner }),
        Err(reason) => Err(OwnedArchiveApprovalFailure { owner, reason }),
    }
}

fn close_owned_approval(
    owner: ApprovalOwner,
    reason: Option<ArchiveApprovalError>,
) -> OwnedArchiveApproval {
    OwnedArchiveApproval {
        read: ClosedApprovalRead::Read(Box::new(owner.read.into_owned_hold())),
        _carrier: owner.resources.carrier,
        expected: owner.resources.expected,
        held: owner.resources.held,
        reason,
    }
}
impl OwnedArchiveApprovalBatch {
    pub(crate) fn journal_root(&self) -> &Arc<JournalRoot> {
        self.owner.read.journal_root()
    }
    pub(crate) fn activity(&self) -> &Arc<ActivityLease> {
        self.owner.read.activity()
    }
    pub(crate) fn expected_marks(&self) -> &[Mark] {
        &self.owner.resources.expected
    }
    pub(crate) fn revalidate_admission(&self) -> Result<(), ArchiveApprovalError> {
        self.owner
            .resources
            .revalidate_admission(self.owner.read.as_read())
    }
    /// The journal and its lock are still the ones taken, whether or not the
    /// approval may still go on.
    pub(crate) fn revalidate_custody(&self) -> Result<(), ArchiveApprovalError> {
        self.owner.resources.revalidate_custody()
    }
    pub(crate) fn read_states(&self) -> ArchiveReadStates<'_> {
        ArchiveReadStates {
            held: self.owner.resources.held.iter(),
        }
    }
    pub(crate) fn ready_for_finish(&self) -> bool {
        self.owner.resources.ready_for_finish()
    }
    pub(crate) fn into_owned_hold(self) -> OwnedArchiveApproval {
        close_owned_approval(*self.owner, None)
    }
    pub(crate) fn settle(self) -> OwnedArchiveApprovalFinishing {
        let ApprovalOwner { read, resources } = *self.owner;
        OwnedArchiveApprovalFinishing {
            read: read.settle_direct().map(Box::new),
            resources,
        }
    }
}
impl OwnedArchiveApprovalFailure {
    pub(crate) fn journal_root(&self) -> &Arc<JournalRoot> {
        self.owner.read.journal_root()
    }
    pub(crate) fn activity(&self) -> &Arc<ActivityLease> {
        self.owner.read.activity()
    }
    pub(crate) fn expected_marks(&self) -> &[Mark] {
        &self.owner.resources.expected
    }

    pub(crate) fn read_states(&self) -> ArchiveReadStates<'_> {
        ArchiveReadStates {
            held: self.owner.resources.held.iter(),
        }
    }
    pub(crate) fn reason(&self) -> &ArchiveApprovalError {
        &self.reason
    }
    pub(crate) fn into_owned_hold(self) -> OwnedArchiveApproval {
        close_owned_approval(*self.owner, Some(self.reason))
    }
}

pub(crate) struct OwnedArchiveApprovalFinishing {
    read: Result<
        Box<OwnedSettledDirectRead>,
        solstone_core_backup::archive_readback::OwnedHeldDirectRead,
    >,
    resources: ApprovalResources,
}
impl OwnedArchiveApprovalFinishing {
    pub(crate) fn carrier(&self) -> &Arc<RootActivityCarrier> {
        &self.resources.carrier
    }
    pub(crate) fn readback_error(&self) -> Option<ReadbackError> {
        self.read.as_ref().err().map(|held| held.reason())
    }
    pub(crate) fn into_owned_hold(self) -> OwnedArchiveApproval {
        let read = match self.read {
            Ok(read) => ClosedApprovalRead::Read(Box::new(read.into_owned_hold())),
            Err(read) => ClosedApprovalRead::Held(read),
        };
        OwnedArchiveApproval {
            read,
            _carrier: self.resources.carrier,
            expected: self.resources.expected,
            held: self.resources.held,
            reason: None,
        }
    }
    pub(crate) fn release(
        self,
    ) -> Result<(OwnedSettledDirectRead, Vec<ReviewedArchiveReadReport>), Self> {
        if !self.resources.ready_for_finish() {
            return Err(self);
        }
        let Ok(read) = self.read else {
            return Err(self);
        };
        let reports = self
            .resources
            .held
            .into_iter()
            .filter_map(|resource| match resource {
                HeldResource::Read(read) => Some(read),
                _ => None,
            })
            .collect();
        Ok((*read, reports))
    }
}

#[cfg(test)]
mod tests;
