// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Existing-only restore admission. Directory handles survive staging; the
//! transaction that consumes this admission acquires claims and segment
//! exclusion afterward.

use std::sync::Arc;

use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::media::MediaDirectory;
use solstone_core_journal_io::paths::Segment;
use solstone_core_segment::{OwnerDeletionState, RetainedOwnerDeletion};

use solstone_core_retention::restore_intent::{DestinationObservation, RepairHold, RestoreLocator};

#[derive(Debug)]
pub(crate) struct PreparedRefusal {
    pub reason: RepairHold,
    pub detail: String,
}

fn refused(reason: RepairHold, error: impl ToString) -> PreparedRefusal {
    PreparedRefusal {
        reason,
        detail: error.to_string(),
    }
}

/// Retained native admission, never reconstructible from intent evidence.
pub(crate) struct PreparedRestore {
    root: Arc<JournalRoot>,
    parent: Arc<MediaDirectory>,
    live: Arc<MediaDirectory>,
    locator: RestoreLocator,
    destination: DestinationObservation,
}

impl PreparedRestore {
    /// Capture the actual existing segment before staging, without allocating
    /// its directory or any chronicle ancestor. No claims are held during reads
    /// from the archive; this core does not launch a helper.
    pub fn admit(
        root: Arc<JournalRoot>,
        day: &str,
        segment: &Segment,
    ) -> Result<Self, PreparedRefusal> {
        root.revalidate_canonical_binding()
            .map_err(|e| refused(RepairHold::DestinationChanged, e))?;
        let locator = RestoreLocator::from_segment(day, segment)
            .map_err(|reason| refused(reason, "invalid restore locator"))?;
        let relative = locator.relative_segment();
        if segment.path() != root.canonical_path().join(&relative) {
            return Err(refused(
                RepairHold::DestinationChanged,
                "discovered segment belongs to another root",
            ));
        }
        let relative_parent = relative
            .parent()
            .ok_or_else(|| refused(RepairHold::InvalidIntent, "segment has no parent"))?;
        let parent = MediaDirectory::open(root.clone(), relative_parent)
            .map_err(|e| refused(RepairHold::DestinationChanged, e))?;
        let live = MediaDirectory::open(root.clone(), &relative)
            .map_err(|e| refused(RepairHold::DestinationChanged, e))?;
        let destination = DestinationObservation {
            root: root.identity().observation_id(),
            parent: parent.identity(),
            segment: live.identity(),
        };
        let prepared = Self {
            root,
            parent,
            live,
            locator,
            destination,
        };
        prepared.revalidate()?;
        Ok(prepared)
    }

    pub fn destination(&self) -> &DestinationObservation {
        &self.destination
    }
    pub fn locator(&self) -> &RestoreLocator {
        &self.locator
    }

    /// The later native adapter creates a stage through this retained parent;
    /// its diagnostic pathname is never sufficient for creation or cleanup.
    pub fn stage_parent(&self) -> Arc<MediaDirectory> {
        self.parent.clone()
    }

    pub(super) fn journal_root(&self) -> &Arc<JournalRoot> {
        &self.root
    }

    pub(super) fn live(&self) -> &Arc<MediaDirectory> {
        &self.live
    }

    pub(super) fn revalidate(&self) -> Result<(), PreparedRefusal> {
        self.root
            .revalidate_canonical_binding()
            .map_err(|e| refused(RepairHold::DestinationChanged, e))?;
        self.parent
            .revalidate()
            .map_err(|e| refused(RepairHold::DestinationChanged, e))?;
        self.live
            .revalidate()
            .map_err(|e| refused(RepairHold::DestinationChanged, e))?;
        let owner = RetainedOwnerDeletion::open(
            Arc::clone(&self.parent),
            std::ffi::OsStr::new(&self.locator.target.dir),
            Some(self.live.as_ref()),
            131_072,
        )
        .map_err(|e| refused(RepairHold::DestinationChanged, e))?;
        if owner.directory().is_none()
            || owner
                .state()
                .map_err(|e| refused(RepairHold::DestinationChanged, e))?
                != OwnerDeletionState::Live
        {
            return Err(refused(
                RepairHold::DestinationChanged,
                "segment is not an existing live destination",
            ));
        }
        if self.root.identity().observation_id() != self.destination.root
            || self.parent.identity() != self.destination.parent
            || self.live.identity() != self.destination.segment
        {
            return Err(refused(
                RepairHold::DestinationChanged,
                "retained restore binding changed",
            ));
        }
        Ok(())
    }
}
