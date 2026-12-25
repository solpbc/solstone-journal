// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Fresh coverage evidence for the retained teardown admission.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde_json::{Map, Value};

use solstone_core_backup::teardown_configuration::TeardownConfiguration;
use solstone_core_backup_runtime::TeardownReaderRefusal;
use solstone_core_backup_runtime::teardown::owned::Cause;
use solstone_core_journal_io::activity_obligations::{observe_obligations, observe_with_carrier};
use solstone_core_journal_io::media::RootCarrierObservation;
use solstone_core_journal_io::paths::{Segment, SegmentLayout};
use solstone_core_journal_io::{JournalRoot, JournalRootError};
use solstone_core_retention::archive_catalog::{JournalCatalog, read_complete_catalog};
use solstone_core_retention::brought_back::discover;
use solstone_core_retention::let_go::{Digests, Evidence, PASSED_OVER};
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
    /// Why the journal couldn't look into the backup, when it couldn't. Then there
    /// may be more than `copies` says.
    pub unread: Option<Cause>,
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
            (Some(TeardownReaderRefusal::Changed(_)), _) => Some("backup_changed"),
            (_, TeardownRunRefusal::Question(_)) => Some("backup_unaccounted"),
            (_, TeardownRunRefusal::BackupUnread(_)) => Some("backup_unread"),
            (
                _,
                TeardownRunRefusal::Remote(TeardownRemoteRefusal::Restic {
                    reason: "locked", ..
                }),
            ) => Some("locked"),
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
        TeardownRunRefusal::Remote(TeardownRemoteRefusal::Restic {
            reason: "locked", ..
        }) if nothing_deleted => "locked",
        TeardownRunRefusal::ProofUnsaved(_) => "teardown_not_started",
        TeardownRunRefusal::Remote(
            TeardownRemoteRefusal::Changed { .. }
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

/// What is behind the sentence a stopped turn-off ends with, for the owner to
/// open: why the backup couldn't be used, what changed, or where it stopped.
/// `None` when that sentence says it all. Support reads it too, so it's in
/// English on every page.
pub fn cause(outcome: &OwnedTeardownOutcome) -> Option<Cause> {
    use solstone_core_backup_runtime::teardown::owned::TeardownRemoteRefusal;
    if let Some(change) = change(outcome) {
        return Some(Cause {
            code: "backup_changed",
            said: Some(change),
        });
    }
    match outcome.refusal()? {
        TeardownRunRefusal::Question(question) => question.unread.clone(),
        TeardownRunRefusal::BackupUnread(cause) => Some(cause.clone()),
        TeardownRunRefusal::ProofUnsaved(said) => Some(Cause {
            code: refusal_code(outcome.refusal()?),
            said: Some(said.clone()),
        }),
        TeardownRunRefusal::Remote(TeardownRemoteRefusal::Admission(_)) => None,
        TeardownRunRefusal::Remote(refusal) => Some(refusal.cause()),
        // Words of their own would name it. These only say how far it got, or send
        // the owner to support.
        refusal
            if matches!(
                held_reason(outcome),
                None | Some("teardown_partial" | "destination_unsupported")
            ) =>
        {
            Some(Cause {
                code: refusal_code(refusal),
                said: stopped_by(refusal).or_else(|| unfinished(outcome)),
            })
        }
        _ => None,
    }
}

/// Where a turn-off stopped, in a word.
pub fn refusal_code(refusal: &TeardownRunRefusal) -> &'static str {
    match refusal {
        TeardownRunRefusal::UnsupportedPlatform => "platform_unavailable",
        TeardownRunRefusal::UnsupportedDestination => "destination_unavailable",
        TeardownRunRefusal::ToolUnavailable => "restic_unavailable",
        TeardownRunRefusal::Root(_) => "journal_unavailable",
        TeardownRunRefusal::BackupRunning => "backup_running",
        TeardownRunRefusal::BackupUseUnknown => "backup_use_unknown",
        TeardownRunRefusal::Budget(_) => "deadline_unavailable",
        TeardownRunRefusal::Admission(_) => "admission_refused",
        TeardownRunRefusal::CarrierPreparation => "preparation_refused",
        TeardownRunRefusal::Remote(_) => "remote_refused",
        TeardownRunRefusal::Question(_) => "backup_unaccounted",
        TeardownRunRefusal::BackupUnread(_) => "backup_unread",
        TeardownRunRefusal::ProofUnsaved(_) => "turn_off_record_unsaved",
        TeardownRunRefusal::Clear => "configuration_refused",
        TeardownRunRefusal::Binding => "binding_refused",
        #[cfg(any(unix, windows))]
        TeardownRunRefusal::Finish(_) => "finish_refused",
        TeardownRunRefusal::CarrierShared => "carrier_shared",
        TeardownRunRefusal::RetirementUncertain => "retirement_uncertain",
    }
}

/// What more is known about it, and never a path.
fn stopped_by(refusal: &TeardownRunRefusal) -> Option<String> {
    Some(match refusal {
        TeardownRunRefusal::Root(JournalRootError::Io {
            operation, source, ..
        }) => format!("{operation}: {}", source.kind()),
        TeardownRunRefusal::Root(
            JournalRootError::Invalid { reason, .. } | JournalRootError::Unsupported { reason, .. },
        ) => (*reason).to_owned(),
        TeardownRunRefusal::Root(JournalRootError::Changed) => {
            "the journal folder changed".to_owned()
        }
        TeardownRunRefusal::Budget(error) => error.to_string(),
        TeardownRunRefusal::Admission(refusal) => format!("{refusal:?}"),
        #[cfg(any(unix, windows))]
        TeardownRunRefusal::Finish(refusal) => format!("{refusal:?}"),
        _ => return None,
    })
}

/// Whether something a job didn't finish kept it from starting.
fn unfinished(outcome: &OwnedTeardownOutcome) -> Option<String> {
    use solstone_core_backup_runtime::{TeardownAdmissionRefusal, TeardownCarrierRefusal};
    let TeardownCarrierRefusal::Admission(TeardownAdmissionRefusal::Reader(reader)) =
        outcome.preparation_failure()?.refusal()
    else {
        return None;
    };
    Some(match reader {
        TeardownReaderRefusal::RecoveryHeld => {
            "the journal still has something from a restore, an offload or a recording's delete that didn't finish"
                .to_owned()
        }
        TeardownReaderRefusal::RecoveryUnavailable => {
            "the journal couldn't be checked for a restore, an offload or a recording's delete that didn't finish"
                .to_owned()
        }
        _ => return None,
    })
}

/// What changed between the look and the delete, for `backup_changed`: which side,
/// and the counts from both. It names no recording.
fn change(outcome: &OwnedTeardownOutcome) -> Option<String> {
    use solstone_core_backup_runtime::teardown::owned::TeardownRemoteRefusal;
    use solstone_core_backup_runtime::{
        JournalChange, TeardownAdmissionRefusal, TeardownCarrierRefusal,
    };
    if held_reason(outcome)? != "backup_changed" {
        return None;
    }
    let count = |many: usize, one: &str, more: &str| {
        format!("{many} {}", if many == 1 { one } else { more })
    };
    let admission = match outcome.refusal()? {
        TeardownRunRefusal::Remote(TeardownRemoteRefusal::Changed { looked, now, new }) => {
            let first = count(*looked, "copy", "copies");
            // The totals alone don't show a copy that took another's place.
            let new = (*now != looked + new).then(|| format!(", {new} of them new"));
            return Some(format!(
                "backup: {first} when it looked, {now} before deleting{}",
                new.unwrap_or_default()
            ));
        }
        TeardownRunRefusal::Remote(TeardownRemoteRefusal::Admission(refusal)) => *refusal,
        _ => match outcome.preparation_failure()?.refusal() {
            TeardownCarrierRefusal::Admission(refusal) => refusal,
            TeardownCarrierRefusal::Preparation => return None,
        },
    };
    let TeardownAdmissionRefusal::Reader(reader) = admission else {
        return None;
    };
    Some(match reader {
        TeardownReaderRefusal::Changed(JournalChange::Record { looked, now }) => format!(
            "journal: {} in its media offload record when it looked, {now} still there before deleting",
            count(looked, "entry", "entries")
        ),
        TeardownReaderRefusal::Changed(JournalChange::Missing { new }) => format!(
            "journal: {} whose recording is missing before deleting and wasn't when it looked",
            count(new, "uploaded copy", "uploaded copies")
        ),
        TeardownReaderRefusal::Changed(JournalChange::Here { looked, now }) => format!(
            "journal: {} it relied on when it looked, {now} still there before deleting",
            count(looked, "recording", "recordings")
        ),
        TeardownReaderRefusal::BackupOnlyHeld | TeardownReaderRefusal::BackupOnlyUnplaced => {
            "journal: every recording it still lists as offloaded was accounted for when it looked, at least 1 wasn't before deleting"
                .to_owned()
        }
        TeardownReaderRefusal::CatalogUnavailable => {
            "journal: its media offload record was readable when it looked, unreadable before deleting"
                .to_owned()
        }
        TeardownReaderRefusal::RecoveryHeld => {
            "journal: no unfinished restore when it looked, at least 1 before deleting".to_owned()
        }
        TeardownReaderRefusal::RecoveryUnavailable => {
            "journal: it could check for an unfinished restore when it looked, but couldn't before deleting"
                .to_owned()
        }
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
    let digests = Digests::default();
    read_coverage(root, configuration, carrier, &Reading::new(false, &digests)).map(|_| ())
}

/// What the coverage check read: the record, and the recordings that are here.
struct Observed {
    catalog: JournalCatalog,
    local: RawMediaPopulation,
    /// Uploaded files that aren't here, by witness, whose recordings are. What
    /// a turn-off does about them is for its caller to say.
    absent: BTreeSet<String>,
    /// Those of them that their owner let go of. Nothing waits for these.
    let_go: BTreeSet<String>,
}

/// What a reading of the coverage goes by.
struct Reading<'a> {
    /// The backup itself was looked through, so the record needn't be whole.
    looked: bool,
    /// Originals that were let go of are passed over. Each held file that shows
    /// it is read once.
    let_go: Option<&'a Digests>,
    /// Uploaded files the storage was found not to have, by witness. Deleting
    /// the backup loses nothing of them.
    gone: Option<&'a BTreeSet<String>>,
}

/// Whether bring-back and turn-off pass over what was let go of, and a turn-off
/// over what the storage doesn't have either.
pub(crate) fn passes_over() -> bool {
    #[cfg(all(test, feature = "full-tests"))]
    if tests::as_on_a_phone() {
        return false;
    }
    PASSED_OVER
}

impl<'a> Reading<'a> {
    fn new(looked: bool, digests: &'a Digests) -> Self {
        Self {
            looked,
            let_go: passes_over().then_some(digests),
            gone: None,
        }
    }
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
    let digests = Digests::default();
    move |root, configuration, carrier| {
        let reading = Reading {
            gone: Some(&basis.gone),
            ..Reading::new(basis.looked, &digests)
        };
        let observed = read_coverage(root, configuration, carrier, &reading)?;
        basis
            .still_holds(root, &observed)
            .map_err(TeardownReaderRefusal::Changed)
    }
}

fn read_coverage(
    root: &Arc<JournalRoot>,
    configuration: &TeardownConfiguration,
    carrier: Option<RootCarrierObservation<'_>>,
    reading: &Reading<'_>,
) -> Result<Observed, TeardownReaderRefusal> {
    let observed = observe_coverage(root, configuration, carrier, reading)?;
    let lost = |id| reading.gone.is_some_and(|gone| gone.contains(id));
    if observed.absent.iter().all(lost) {
        Ok(observed)
    } else {
        Err(TeardownReaderRefusal::BackupOnlyHeld)
    }
}

/// [`read_coverage`], with what is only missing here left to the caller.
fn observe_coverage(
    root: &Arc<JournalRoot>,
    configuration: &TeardownConfiguration,
    carrier: Option<RootCarrierObservation<'_>>,
    reading: &Reading<'_>,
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
    // Then only a look through the backup itself can say what is in it.
    let empty = catalog.days.is_empty() && offload_recorded(configuration.backup());
    if (empty || set_aside::any(root)) && !reading.looked {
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
    let (mut absent, mut passed_over) = (BTreeSet::new(), BTreeSet::new());
    let evidence = reading.let_go.map(|digests| Evidence::read(root, digests));
    let let_go = |file: &CatalogMediaObservation| {
        let segments = catalog.days.iter().flat_map(|day| &day.segments);
        let mut segments = segments.filter(|segment| segment.active.contains(&file.witness));
        evidence
            .as_ref()
            .is_some_and(|evidence| segments.any(|segment| evidence.let_go(segment, &file.witness)))
    };
    for file in &observed.files {
        match coverage(root, &mut days, file) {
            Coverage::Covered => {}
            Coverage::Missing => {
                let not_here = if let_go(file) {
                    &mut passed_over
                } else {
                    &mut absent
                };
                not_here.insert(file.witness.witness_id.clone());
            }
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
        Ok(Observed {
            catalog,
            local,
            absent,
            let_go: passed_over,
        })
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
    /// Not here, and its recording is: a restore returns it, if the backup has it.
    Missing,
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
                Ok(OwnerDeletionState::Live) if path.is_dir() => Coverage::Missing,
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
pub(crate) mod tests;
