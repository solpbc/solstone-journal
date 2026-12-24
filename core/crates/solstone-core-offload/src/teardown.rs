// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Fresh coverage evidence for the retained teardown admission.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{Map, Value};

use solstone_core_backup::teardown_configuration::TeardownConfiguration;
use solstone_core_backup_runtime::TeardownReaderRefusal;
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::activity_obligations::{observe_obligations, observe_with_carrier};
use solstone_core_journal_io::media::RootCarrierObservation;
use solstone_core_journal_io::paths::{Segment, SegmentLayout};
use solstone_core_retention::archive_catalog::{JournalCatalog, read_complete_catalog};
use solstone_core_retention::brought_back::discover;
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};

use crate::ledger::set_aside;
use crate::measurement::{RawMediaPopulation, measure_local_media};
use crate::status::{CatalogLocalPresence, CatalogMediaObservation, observe_catalog_media};

mod owned;
#[cfg(not(target_os = "ios"))]
mod question;
#[cfg(target_os = "ios")]
pub use owned::run_owned_teardown_with_root;
#[cfg(feature = "test-hooks")]
pub use owned::{
    OwnedTeardownInterrupt, OwnedTeardownInterruptArm, OwnedTeardownInterruptObservation,
    arm_owned_teardown_interrupt, owned_teardown_interrupt_observation,
};
pub use owned::{
    OwnedTeardownOutcome, SettledTeardownReport, TeardownAttemptJournal, TeardownRunPhase,
    TeardownRunRefusal, run_owned_teardown,
};

/// What a turn-off asks before it deletes something that may be only in the
/// backup. An owner says yes by passing the `code` to the next one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeardownQuestion {
    /// Stands for exactly what this covers, so a yes never covers more.
    pub code: String,
    /// This turn-off came with a yes, and it wasn't to this.
    pub changed: bool,
    /// Whether the journal could look into the backup. When it couldn't, there may
    /// be more than `copies` says.
    pub looked: bool,
    pub copies: Amount,
    /// Backups in there that aren't a journal's.
    pub others: Amount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amount {
    pub count: u64,
    /// `None` when the size of some isn't known.
    pub bytes: Option<u64>,
    /// When the first and the last were uploaded, in Unix seconds.
    pub uploaded: Option<(i64, i64)>,
}

impl Default for Amount {
    fn default() -> Self {
        Self {
            count: 0,
            bytes: Some(0),
            uploaded: None,
        }
    }
}

#[cfg(not(target_os = "ios"))]
impl Amount {
    fn add(&mut self, count: u64, bytes: Option<u64>, uploaded: Option<i64>) {
        self.count += count;
        self.bytes = self.bytes.zip(bytes).map(|(all, more)| all + more);
        self.uploaded = match (self.uploaded, uploaded) {
            (Some((first, last)), Some(at)) => Some((first.min(at), last.max(at))),
            (known, at) => known.or(at.map(|at| (at, at))),
        };
    }
}

/// Whether a finished turn-off deleted nothing, because another copy of this
/// journal had taken the hosted backup over. This journal's own settings for it
/// are still cleared: it had no backup left to delete.
pub fn superseded(outcome: &OwnedTeardownOutcome) -> bool {
    outcome.settled().is_some_and(|settled| {
        settled.remote().phase()
            == solstone_core_backup_runtime::teardown::owned::RemoteTeardownPhase::BindingSuperseded
    })
}

/// The one thing an owner is told about a turn-off that was held, as the page's
/// reason word. `None` when it never started and nothing more is known.
pub fn held_reason(outcome: &OwnedTeardownOutcome) -> Option<&'static str> {
    use solstone_core_backup_runtime::teardown::owned::TeardownRemoteRefusal;
    use solstone_core_backup_runtime::{TeardownAdmissionRefusal, TeardownCarrierRefusal};
    let refusal = outcome.refusal()?;
    let reader = outcome
        .preparation_failure()
        .and_then(|failure| match failure.refusal() {
            TeardownCarrierRefusal::Admission(TeardownAdmissionRefusal::Reader(reader)) => {
                Some(reader)
            }
            _ => None,
        });
    if outcome.refused_before_effects() {
        return match (reader, refusal) {
            (Some(TeardownReaderRefusal::BackupOnlyHeld), _) => Some("backup_only_held"),
            (Some(TeardownReaderRefusal::BackupOnlyUnplaced), _) => Some("backup_only_unplaced"),
            (Some(TeardownReaderRefusal::CatalogUnavailable), _) => {
                Some("offload_record_unavailable")
            }
            (Some(TeardownReaderRefusal::Changed), _) => Some("backup_changed"),
            (_, TeardownRunRefusal::Question(_)) => Some("backup_unaccounted"),
            (_, TeardownRunRefusal::Remote(TeardownRemoteRefusal::Restic("locked"))) => {
                Some("locked")
            }
            (_, TeardownRunRefusal::Remote(_)) => Some("storage_unreached"),
            (_, TeardownRunRefusal::BackupRunning) => Some("backup_running"),
            (_, TeardownRunRefusal::Admission(TeardownAdmissionRefusal::ActivityBusy)) => {
                Some("backup_busy")
            }
            (_, TeardownRunRefusal::UnsupportedDestination) => Some("destination_unsupported"),
            (_, TeardownRunRefusal::ToolUnavailable) => Some("teardown_tool_unavailable"),
            _ => None,
        };
    }
    let attempts = outcome.attempts();
    // A try that takes up an earlier one's finished delete has nothing left to
    // delete, which isn't the same as a backup that is still whole.
    let nothing_deleted = outcome.remote().is_some_and(|remote| {
        remote.delete_attempts() == 0 && remote.abort_attempts() == 0 && remote.previous().is_none()
    }) && !attempts.clear()
        && !attempts.binding()
        && !attempts.retirement();
    Some(match refusal {
        TeardownRunRefusal::Remote(TeardownRemoteRefusal::Restic("locked")) if nothing_deleted => {
            "locked"
        }
        TeardownRunRefusal::Remote(
            TeardownRemoteRefusal::Changed
            // The reader let it start, so this came up since.
            | TeardownRemoteRefusal::Admission(TeardownAdmissionRefusal::Reader(_)),
        ) if nothing_deleted => "backup_changed",
        // On an iPhone this is the first time the record is read.
        #[cfg(not(target_os = "ios"))]
        _ if nothing_deleted && reader.is_some() => "backup_changed",
        _ if nothing_deleted => "storage_unreached",
        _ => "teardown_partial",
    })
}

/// Add a finished "turn off & delete backup" to the journal's deletion record:
/// the copies its destination held are gone. A teardown that was held, refused
/// or ended unknown records nothing, and neither does one that found the backup
/// taken over by another copy of the journal.
pub fn record_backup_off(
    journal: &std::path::Path,
    outcome: &OwnedTeardownOutcome,
    surface: solstone_core_removals::Surface,
) {
    let OwnedTeardownOutcome::Finished(settled) = outcome else {
        return;
    };
    if superseded(outcome) {
        return;
    }
    // Only own storage reports whether its bucket keeps what was deleted.
    let storage = if settled.remote().storage_retention().is_some() {
        "own"
    } else {
        "operated"
    };
    solstone_core_removals::Removal::begin(
        journal,
        solstone_core_removals::Action::BackupOff,
        surface,
    )
    .record(solstone_core_removals::Unit::Backup {
        storage: storage.to_owned(),
    });
}

/// The plain sentence an owner gets after their own storage was emptied, when
/// that storage may still keep what was deleted.
pub fn storage_retention_message_id(
    retention: solstone_core_backup_runtime::teardown::owned::StorageRetention,
) -> Option<&'static str> {
    use solstone_core_backup_runtime::teardown::owned::{StorageKeeps, StorageRetention};
    match retention {
        StorageRetention::Removes => None,
        StorageRetention::Keeps(StorageKeeps::Versions) => Some(
            "journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of",
        ),
        StorageRetention::Keeps(StorageKeeps::ObjectLock | StorageKeeps::FileLock) => Some(
            "journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against",
        ),
        StorageRetention::Keeps(StorageKeeps::HiddenFiles) => Some(
            "journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted",
        ),
        StorageRetention::Unknown => Some(
            "journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether",
        ),
    }
}

pub fn storage_retention_sentence(
    retention: solstone_core_backup_runtime::teardown::owned::StorageRetention,
) -> Option<String> {
    storage_retention_message_id(retention)
        .map(|id| solstone_core_window_catalog::text(solstone_core_window_catalog::ENGLISH, id))
}

/// Read both owning sources afresh inside `TeardownAdmission::check`.
/// A successful observation grants no deletion, cleanup or crash-safety authority.
/// Call again at each destructive boundary; config and lease checks stay in admission.
///
/// Refuses while any active archive witness lacks a same-size local file, so the
/// backup is never deleted while it may hold the only copy of owner media. The one
/// exception is media in a segment the owner deleted: restore never brings it back.
/// A record that a line was cut from can't answer for all it named, so it refuses.
pub fn read_teardown_coverage(
    root: &Arc<JournalRoot>,
    configuration: &TeardownConfiguration,
    carrier: Option<RootCarrierObservation<'_>>,
) -> Result<(), TeardownReaderRefusal> {
    read_coverage(root, configuration, carrier, false).map(|_| ())
}

/// What the coverage check read: the record, and the recordings that are here.
struct Observed {
    catalog: JournalCatalog,
    local: RawMediaPopulation,
}

/// The record of what offload moved can't answer for all of it: a line was cut
/// from it, or the settings say that offload ran, or is on, and it is empty.
#[cfg(not(target_os = "ios"))]
fn record_incomplete(
    root: &Arc<JournalRoot>,
    catalog: &JournalCatalog,
    configuration: &TeardownConfiguration,
) -> bool {
    set_aside::any(root) || catalog.days.is_empty() && offload_recorded(configuration.backup())
}

/// `read_teardown_coverage` for one turn-off, which also checks that what it was
/// decided on is still so.
#[cfg(not(target_os = "ios"))]
fn coverage_reader(
    basis: question::Basis,
) -> impl FnMut(
    &Arc<JournalRoot>,
    &TeardownConfiguration,
    Option<RootCarrierObservation<'_>>,
) -> Result<(), TeardownReaderRefusal> {
    move |root, configuration, carrier| {
        let observed = read_coverage(root, configuration, carrier, basis.only_backups)?;
        if basis.still_holds(root, &observed) {
            Ok(())
        } else {
            Err(TeardownReaderRefusal::Changed)
        }
    }
}

fn read_coverage(
    root: &Arc<JournalRoot>,
    configuration: &TeardownConfiguration,
    carrier: Option<RootCarrierObservation<'_>>,
    only_backups: bool,
) -> Result<Observed, TeardownReaderRefusal> {
    let catalog =
        read_complete_catalog(root).map_err(|_| TeardownReaderRefusal::CatalogUnavailable)?;
    let held = match carrier {
        Some(carrier) => observe_with_carrier(root, carrier)
            .map_err(|_| TeardownReaderRefusal::RecoveryUnavailable)?
            .unresolved_entries()
            .next()
            .is_some(),
        None => !observe_obligations(root)
            .map_err(|_| TeardownReaderRefusal::RecoveryUnavailable)?
            .entries()
            .is_empty(),
    };
    if held {
        return Err(TeardownReaderRefusal::RecoveryHeld);
    }
    // A missing ledger reads as an empty catalog. Once offload has been on, an
    // empty catalog may mean the record was lost rather than that nothing moved.
    // A line cut from it may have named the only copy of a recording, and so may
    // one that was lost behind it.
    // Offload has always tagged what it uploads, so a backup without that is proof.
    let empty = catalog.days.is_empty() && offload_recorded(configuration.backup());
    if (empty || set_aside::any(root)) && !only_backups {
        return Err(TeardownReaderRefusal::CatalogUnavailable);
    }
    let local = measure_local_media(root.canonical_path());
    let observed = observe_catalog_media(&catalog, &local);
    // A degraded catalog may omit witnesses, so its absence of backup-only media proves nothing.
    if observed.catalog_degraded {
        return Err(TeardownReaderRefusal::CatalogUnavailable);
    }
    let mut days = BTreeMap::new();
    let mut restorable = false;
    let mut unplaced = false;
    for file in &observed.files {
        match coverage(root, &mut days, file) {
            Coverage::Covered => {}
            Coverage::Restorable => restorable = true,
            Coverage::Unplaced => unplaced = true,
        }
    }
    // The scan above is by path; it only describes this root if the path still names it.
    root.revalidate_canonical_binding()
        .map_err(|_| TeardownReaderRefusal::CatalogUnavailable)?;
    // Restoring what can be restored comes first; what is left then names itself.
    if restorable {
        Err(TeardownReaderRefusal::BackupOnlyHeld)
    } else if unplaced {
        Err(TeardownReaderRefusal::BackupOnlyUnplaced)
    } else {
        Ok(Observed { catalog, local })
    }
}

/// Local evidence that offload is on, or ever listed files on this journal.
pub fn offload_recorded(backup: &Map<String, Value>) -> bool {
    let enabled = backup
        .get("offload")
        .and_then(|offload| offload.get("enabled"))
        .and_then(Value::as_bool)
        == Some(true);
    enabled || solstone_core_backup::offload_marked(backup)
}

enum Coverage {
    Covered,
    /// Only in the backup, with a local recording a restore can return it to.
    Restorable,
    /// Only in the backup, with no single local recording to return it to.
    Unplaced,
}

/// Unknown presence and every size mismatch stay uncovered.
fn coverage(
    root: &Arc<JournalRoot>,
    days: &mut BTreeMap<String, Result<Vec<Segment>, String>>,
    file: &CatalogMediaObservation,
) -> Coverage {
    match file.presence {
        CatalogLocalPresence::Present { local_bytes } if local_bytes == file.witness.file.bytes => {
            Coverage::Covered
        }
        CatalogLocalPresence::Present { .. } | CatalogLocalPresence::Unknown { .. } => {
            Coverage::Restorable
        }
        CatalogLocalPresence::Absent => {
            let (Some(layout), Some(segment_dir)) =
                (file.witness.layout, &file.witness.segment_dir)
            else {
                return Coverage::Restorable;
            };
            let day = root.canonical_path().join("chronicle").join(&file.day);
            let path = match layout {
                SegmentLayout::Direct => day.join(segment_dir),
                SegmentLayout::Named => day.join(&file.stream).join(segment_dir),
            };
            match owner_deletion_state(&path) {
                Ok(OwnerDeletionState::Deleted) => Coverage::Covered,
                Ok(OwnerDeletionState::Live)
                    if std::fs::symlink_metadata(&path)
                        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) =>
                {
                    Coverage::Unplaced
                }
                _ => Coverage::Restorable,
            }
        }
        // A historical record names only stream and segment key. Resolve it the way
        // legacy restore does: the one directory with that identity on that day.
        CatalogLocalPresence::Unbound => {
            let Ok(segments) = days
                .entry(file.day.clone())
                .or_insert_with(|| discover(root, &file.day))
            else {
                return Coverage::Unplaced;
            };
            let mut matching = segments.iter().filter(|segment| {
                segment.locator_identity().is_ok_and(|identity| {
                    identity.stream == file.stream && identity.key == file.segment
                })
            });
            let (Some(segment), None) = (matching.next(), matching.next()) else {
                return Coverage::Unplaced;
            };
            match owner_deletion_state(segment.path()) {
                Ok(OwnerDeletionState::Deleted) => Coverage::Covered,
                _ => Coverage::Restorable,
            }
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests;
