// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The only place in this tree that removes the owner's media.
//!
//! Every other module is barred from naming a removal primitive, and
//! `tests/architecture.rs` makes that a test failure rather than a convention.
//! Within this module every filesystem call goes through the journal-I/O
//! boundary's contained primitives, so containment is resolved immediately before
//! each syscall rather than once for a batch.
//!
//! # What this module does
//!
//! The raw-release verb and the whole-segment verb — with its staging rename,
//! its tombstone, its lock and its crash-recovery pass — both live here.
//! Callers that remain pass targets: transcripts-web `delete_segment` and
//! `solstone-core-retention-cli` `run_remove_segments`. This module resolves
//! nothing.

#![allow(
    clippy::disallowed_methods,
    reason = "this is the door: the crate-wide ban exists so that only this module reaches a removal primitive"
)]

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use jiff::Timestamp;
use serde_json::Value;
use solstone_core_callosum::{CallosumEnvelope, DurableEvent, append_durable_event};
use solstone_core_journal_io::activity::{ActivityAdmissionError, ActivityLease};
use solstone_core_journal_io::activity_obligations::{
    RecoveryObservationError, RecoveryObservationFailure, is_stage_namespace_name,
    observe_obligations, observe_with_carrier,
};
use solstone_core_journal_io::atomic::atomic_replace;
use solstone_core_journal_io::entry::{Removed, remove_file, rename_within, sync_dir};
use solstone_core_journal_io::media::{
    RootActivityCarrier, exclusive_local_activity, retire_orphan_root_carriers,
};
use solstone_core_journal_io::operational_log::{
    LeaseProbe, catalog_oplogs, probe_retained_oplog_lease,
};
use solstone_core_journal_io::paths::{
    DirEntryKind, contained_path, list_dir_entries, path_lexists,
};
use solstone_core_journal_io::removal::remove_dir_all;
use solstone_core_journal_io::{
    AtomicWriteOptions, HealthMarkerKind, JournalRoot, LockOptions, bump_stream_marker,
    health_marker_path, hold_daily_location_admission, hold_lock, write_bytes_exclusive,
};

use crate::eligibility::{Evidence, ProvenRaw};
use crate::layout;
use crate::notify::{IndexNotify, NotifyError, PruneCounts};
use crate::original_deletion::RawReleaseClass;
use crate::receipt::{
    NotRemoved, Outcome, PostCommitFailure, RemovedPath, RunHalt, Target, TargetOutcome,
};
use crate::staging::staged_name;
use crate::tombstone::{
    EXECUTOR_NAME, OPERATION, RemovalReason, SANITIZATION_STANDARD, TOMBSTONE_NAME, TombstoneBody,
    tombstone_bytes,
};

/// How many files a run released on pre-record evidence rather than on a record.
///
/// Reported so a receipt can say which files rested on the weaker justification.
/// ⚠ The read-old rule requires honouring that evidence; it does not permit
/// honouring it silently.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EvidenceTally {
    pub on_record: usize,
    pub on_legacy_rows: usize,
}

#[cfg(any(unix, windows))]
pub(crate) struct BoundOrdinaryRelease {
    pub(crate) native: solstone_core_journal_io::media::MediaRemoval,
    pub(crate) removed: Option<RemovedPath>,
}

#[cfg(any(unix, windows))]
pub(crate) fn release_reviewed_ordinary(
    release: crate::remove_marked::OrdinaryRelease,
    stage: solstone_core_journal_io::media::MediaStage,
) -> BoundOrdinaryRelease {
    let (source, proven, observation) = release.into_parts();
    let relative = proven.rel();
    release_reviewed_parts(&source, proven.name(), &observation, stage, relative)
}

#[cfg(any(unix, windows))]
pub(crate) struct BoundArchiveRefusal {
    pub(crate) reason: crate::remove_marked::ReviewedRemovalRefusal,
    pub(crate) stage: solstone_core_journal_io::media::MediaStage,
}

#[cfg(any(unix, windows))]
pub(crate) fn release_reviewed_archive(
    release: crate::remove_marked::ArchiveRelease<'_, '_>,
    stage: solstone_core_journal_io::media::MediaStage,
) -> Result<BoundOrdinaryRelease, Box<BoundArchiveRefusal>> {
    if let Err(reason) = release.revalidate() {
        return Err(Box::new(BoundArchiveRefusal { reason, stage }));
    }
    let (source, proven, observation, relative) = match release.into_parts() {
        Ok(parts) => parts,
        Err(reason) => return Err(Box::new(BoundArchiveRefusal { reason, stage })),
    };
    Ok(release_reviewed_parts(
        &source,
        proven.name(),
        &observation,
        stage,
        relative,
    ))
}

#[cfg(any(unix, windows))]
fn release_reviewed_parts(
    source: &std::sync::Arc<solstone_core_journal_io::media::MediaDirectory>,
    name: &str,
    observation: &solstone_core_journal_io::media::MediaObservation,
    stage: solstone_core_journal_io::media::MediaStage,
    relative: String,
) -> BoundOrdinaryRelease {
    use solstone_core_journal_io::media::{Confirmation, OriginalName, RemovalEffect};
    let native = source.remove_observed(std::ffi::OsStr::new(name), observation, stage);
    let receipt = native.receipt();
    let removed = (receipt.effect == RemovalEffect::Deleted
        && receipt.original_name == OriginalName::Absent
        && receipt.claim_confirmation == Confirmation::Confirmed)
        .then(|| RemovedPath::confirmed(relative));
    BoundOrdinaryRelease { native, removed }
}

/// Release proven raw originals, leaving every derived output in place.
///
/// ⛔ Takes proofs, never paths. A caller cannot ask this to remove a sidecar, a
/// derived output or journal-authored metadata, because it cannot construct the
/// value that would name one — the guarantee is that the request is
/// unrepresentable, not that a check refuses it.
///
/// ⛔ Returns [`Outcome`] and never `Result`: `?` is illegal in a function
/// returning it, so this cannot lose its own report by propagating an error out
/// from under the caller. That is the defect the reference implementation has —
/// an owner told an irreversible removal failed after it completed.
///
/// One [`TargetOutcome`] per segment, in first-seen order. A file that fails is a
/// row on its segment; ⛔ it never aborts the run and never becomes a run-level
/// halt, because one file cannot be allowed to discard a sibling's result.
pub fn release_raw(
    journal: &Path,
    proven: &[ProvenRaw],
    class: RawReleaseClass,
    at: Timestamp,
) -> (Outcome, EvidenceTally) {
    if proven.is_empty() {
        return (
            Outcome {
                targets: Vec::new(),
                halted: None,
            },
            EvidenceTally::default(),
        );
    }
    match admit_whole_segment_activity(journal) {
        Ok(admitted) => {
            let guard = WholeSegmentActivity::admitted(&admitted);
            release_raw_for_activity(&guard, proven, class, at)
        }
        Err(reason) => release_raw_guarded(None, Some(reason), proven, class, at),
    }
}

/// Release a serialized raw batch under its caller's original admission.
/// Same-lease creators must not interleave with this call.
pub fn release_raw_with_activity(
    activity: &Arc<ActivityLease>,
    carrier: Option<&RootActivityCarrier>,
    proven: &[ProvenRaw],
    class: RawReleaseClass,
    at: Timestamp,
) -> (Outcome, EvidenceTally) {
    let guard = WholeSegmentActivity::borrowed(activity, carrier);
    release_raw_for_activity(&guard, proven, class, at)
}

fn release_raw_for_activity(
    guard: &WholeSegmentActivity<'_>,
    proven: &[ProvenRaw],
    class: RawReleaseClass,
    at: Timestamp,
) -> (Outcome, EvidenceTally) {
    let refusal = if proven.is_empty() {
        None
    } else {
        guard.population().err()
    };
    release_raw_guarded(Some(guard), refusal, proven, class, at)
}

fn release_raw_guarded(
    guard: Option<&WholeSegmentActivity<'_>>,
    refusal: Option<String>,
    proven: &[ProvenRaw],
    class: RawReleaseClass,
    at: Timestamp,
) -> (Outcome, EvidenceTally) {
    let mut outcome = Outcome {
        targets: Vec::new(),
        halted: None,
    };
    let mut marker_failures: Vec<bool> = Vec::new();
    let mut tally = EvidenceTally::default();

    for item in proven {
        let target = Target {
            day: item.day().to_owned(),
            stream: item.stream().to_owned(),
            dir: item.dir().to_owned(),
        };
        // Group by segment: the row an owner reads is per-segment, and the proof
        // carries its own segment so no extra parameter is needed to find it.
        let index = match outcome
            .targets
            .iter()
            .position(|existing| existing.target == target)
        {
            Some(index) => index,
            None => {
                outcome.targets.push(TargetOutcome {
                    target,
                    removed: Vec::new(),
                    not_removed: Vec::new(),
                    post_commit_failure: None,
                });
                marker_failures.push(false);
                outcome.targets.len().saturating_sub(1)
            }
        };
        let Some(row) = outcome.targets.get_mut(index) else {
            continue;
        };

        let rel = item.rel();
        if let Some(reason) = refusal
            .clone()
            .or_else(|| guard.and_then(|guard| guard.target(&row.target).err()))
        {
            row.not_removed.push(NotRemoved {
                entry: rel,
                reason,
                staged: None,
            });
            continue;
        }
        let Some(guard) = guard else {
            row.not_removed.push(NotRemoved {
                entry: rel,
                reason: stored_reason("journal.cli.retention.recovery.activity.binding"),
                staged: None,
            });
            continue;
        };
        let journal = guard.journal();
        match remove_file(journal, &rel) {
            Ok(Removed::Unlinked) => {
                // The directory entry is gone; make that durable before anything
                // reports it. `fsync` on a file does not persist the entry naming
                // it, and a record saying a removal happened at a given moment
                // has to be true at that moment.
                if let Err(error) = guard.target(&row.target).and_then(|()| {
                    sync_dir(journal, &item.segment_rel()).map_err(|error| error.to_string())
                }) {
                    row.not_removed.push(NotRemoved {
                        entry: rel.clone(),
                        reason: format!(
                            "removed, but the change could not be flushed to disk: {error}"
                        ),
                        staged: None,
                    });
                    continue;
                }
                row.removed.push(RemovedPath::confirmed(rel));
                #[cfg(all(test, unix, feature = "full-tests"))]
                cooperation_tests::checkpoint(cooperation_tests::Phase::AfterRaw, &row.target);
                let marker_failed = match guard.target(&row.target) {
                    Ok(()) => dirty_removed_day(journal, row),
                    Err(reason) if row.post_commit_failure.is_none() => {
                        row.post_commit_failure = Some(PostCommitFailure {
                            entry: item.segment_rel(),
                            reason,
                        });
                        true
                    }
                    Err(_) => false,
                };
                if marker_failed && let Some(flag) = marker_failures.get_mut(index) {
                    *flag = true;
                }
                match item.evidence() {
                    Evidence::Record => tally.on_record = tally.on_record.saturating_add(1),
                    Evidence::LegacyRows => {
                        tally.on_legacy_rows = tally.on_legacy_rows.saturating_add(1);
                    }
                }

                let record_result = (|| -> Result<(), ()> {
                    guard.target(&row.target).map_err(|_| ())?;
                    let resolved_dir =
                        contained_path(journal, &item.segment_rel()).map_err(|_| ())?;
                    let mut extra = serde_json::Map::new();
                    extra.insert("name".to_owned(), Value::String(item.name().to_owned()));
                    extra.insert("class".to_owned(), Value::String(class.tag().to_owned()));
                    let envelope = CallosumEnvelope {
                        tract: "retention".to_owned(),
                        event: "original_deleted".to_owned(),
                        ts: Some(at.as_millisecond()),
                        extra,
                    };
                    append_durable_event(&resolved_dir, &DurableEvent::Callosum(envelope))
                        .map_err(|_| ())?;
                    Ok(())
                })();

                if record_result.is_err() {
                    let is_marker_failure = marker_failures.get(index).copied().unwrap_or(false);
                    if row.post_commit_failure.is_none() || is_marker_failure {
                        let entry = layout::content_rel(
                            &row.target.day,
                            &row.target.stream,
                            &row.target.dir,
                            "events.jsonl",
                        );
                        let reason = "original media was deleted from this segment, but the record of how couldn't be written, so this segment's page won't name a reason.".to_owned();
                        row.post_commit_failure = Some(PostCommitFailure { entry, reason });
                        if let Some(flag) = marker_failures.get_mut(index) {
                            *flag = false;
                        }
                    }
                }
            }
            // ⛔ Not a removal this run performed, so no RemovedPath is minted.
            // The receipt describes THIS run; conflating the two would report a
            // deletion that did not happen here.
            Ok(Removed::AlreadyAbsent) => row.not_removed.push(NotRemoved {
                entry: rel,
                reason: "this was already gone before the run started".to_owned(),
                staged: None,
            }),
            Err(error) => row.not_removed.push(NotRemoved {
                entry: rel,
                reason: owner_reason(&error),
                staged: None,
            }),
        }
    }

    (outcome, tally)
}

fn stored_reason(id: &str) -> String {
    solstone_core_cli_copy::render_for(solstone_core_cli_copy::ENGLISH, id, &[])
}

/// Turn a path error into something a person can act on.
///
/// ⛔ Never the raw error's `Display`: it carries absolute paths and errno prose,
/// and it is the text an owner would be shown about their own data.
fn owner_reason(error: &solstone_core_journal_io::errors::PathError) -> String {
    use solstone_core_journal_io::errors::PathError;
    match error {
        PathError::Escape(_) => stored_reason("journal.cli.retention.recovery.path.outside"),
        PathError::InvalidRelativePath { .. } => {
            stored_reason("journal.cli.retention.recovery.path.invalid")
        }
        PathError::Io { source, .. } => match source.kind() {
            std::io::ErrorKind::PermissionDenied => {
                stored_reason("journal.cli.retention.recovery.path.permission")
            }
            std::io::ErrorKind::IsADirectory => {
                stored_reason("journal.cli.retention.recovery.path.directory")
            }
            _ => stored_reason("journal.cli.retention.recovery.path.unavailable"),
        },
    }
}

/// Remove whole segments, leaving each holding only its tombstone.
///
/// ⛔ **Not all-or-nothing.** An owner deleting forty segments must not lose the
/// thirty-nine that succeeded because the fortieth was unreadable, so each target
/// is independent and a failure is a row on that target. `halted` means the run
/// stopped before reaching every target, ⛔ never that one target failed.
///
/// ⛔ **This resolves nothing.** It receives targets the caller chose. There is no
/// query anywhere in this crate from a source name to a set of segments. No caller
/// names a source and resolves it to a set.
///
/// Duplicate targets are collapsed at entry: the second occurrence would meet the
/// already-tombstoned guard and be reported as refused, telling an owner a segment
/// they asked to delete was declined when in fact it was removed.
pub fn remove_segments(
    journal: &Path,
    targets: &[Target],
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Outcome {
    if targets.is_empty() {
        return Outcome {
            targets: Vec::new(),
            halted: None,
        };
    }
    match admit_whole_segment_activity(journal) {
        Ok(admitted) => remove_segments_guarded(
            &WholeSegmentActivity::admitted(&admitted),
            targets,
            deleted_at,
            reason,
            cid,
        ),
        Err(reason) => {
            let mut outcome = Outcome {
                targets: Vec::new(),
                halted: None,
            };
            for target in targets {
                if !outcome.targets.iter().any(|row| &row.target == target) {
                    outcome
                        .targets
                        .push(refused(target, segment_rel(target), reason.clone()));
                }
            }
            outcome
        }
    }
}

/// Remove segments using the caller's original activity, without reacquiring it.
///
/// The caller must serialize its own stage creators before this phase. A shared
/// activity and a fresh census do not establish sibling quiescence.
/// The caller must not already hold a target's whole-segment lock.
pub fn remove_segments_with_activity(
    activity: &Arc<ActivityLease>,
    carrier: Option<&RootActivityCarrier>,
    targets: &[Target],
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Outcome {
    remove_segments_guarded(
        &WholeSegmentActivity::borrowed(activity, carrier),
        targets,
        deleted_at,
        reason,
        cid,
    )
}

fn remove_segments_guarded(
    guard: &WholeSegmentActivity<'_>,
    targets: &[Target],
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Outcome {
    // A borrowed activity may refer to a root that has since been replaced.
    // Refuse it before creating even a coordination sidecar in that replacement.
    if let Err(reason) = guard.revalidate() {
        let mut outcome = Outcome {
            targets: Vec::new(),
            halted: None,
        };
        for target in targets {
            if !outcome.targets.iter().any(|row| &row.target == target) {
                outcome
                    .targets
                    .push(refused(target, segment_rel(target), reason.clone()));
            }
        }
        return outcome;
    }
    let _admission = match hold_daily_location_admission(guard.journal()) {
        Ok(lock) => lock,
        Err(_) => {
            let mut outcome = Outcome {
                targets: Vec::new(),
                halted: None,
            };
            for target in targets {
                if !outcome.targets.iter().any(|row| &row.target == target) {
                    outcome.targets.push(refused(
                        target,
                        segment_rel(target),
                        "couldn't remove these segments; try again".to_owned(),
                    ));
                }
            }
            return outcome;
        }
    };
    let mut outcome = Outcome {
        targets: Vec::new(),
        halted: None,
    };
    let mut seen: Vec<&Target> = Vec::new();
    for target in targets {
        if seen.contains(&target) {
            continue;
        }
        seen.push(target);
        let (mut row, mutated) = remove_one(guard, target, deleted_at, reason, cid);
        if mutated {
            dirty_whole_segment_day(guard, &mut row);
        }
        outcome.targets.push(row);
    }
    outcome
}

/// What keeps the journal's other writers off one segment while the trash
/// moves it: the same admission, location lock and segment lock the
/// whole-segment verb takes, held until dropped.
///
/// ⛔ Taken before the trash's own lock, never after, so the two always nest
/// the same way.
pub struct SegmentHold {
    admitted: AdmittedActivity,
    _admission: solstone_core_journal_io::FileLock,
    _locks: Vec<solstone_core_journal_io::FileLock>,
    targets: Vec<Target>,
}

impl SegmentHold {
    /// Hold `target`, which need not exist: a recovery puts a segment back
    /// where nothing is.
    pub fn acquire(journal: &Path, target: &Target) -> Result<Self, String> {
        Self::acquire_many(journal, std::slice::from_ref(target))
    }

    /// Hold every one of `targets` under one lease, for a thing that is many
    /// segments (an import). Segment locks are taken in path order, so two
    /// holders never wait on each other. None of them need exist.
    pub fn acquire_many(journal: &Path, targets: &[Target]) -> Result<Self, String> {
        let admitted = admit_whole_segment_activity(journal)?;
        let guard = WholeSegmentActivity::admitted(&admitted);
        for target in targets {
            guard.target(target)?;
        }
        let admission = hold_daily_location_admission(guard.journal())
            .map_err(|_| "couldn't hold your journal for this; try again".to_owned())?;
        let mut targets = targets.to_vec();
        targets.sort_by_key(segment_rel);
        targets.dedup_by_key(|target| segment_rel(target));
        let mut locks = Vec::with_capacity(targets.len());
        for target in &targets {
            // The segment lock's sidecar sits in the stream folder, which a
            // recovery may have to bring back first.
            let live = segment_rel(target);
            if let Some(parent) = guard.journal().join(&live).parent() {
                solstone_core_journal_io::paths::ensure_directory(parent)
                    .map_err(|error| owner_reason(&error))?;
            }
            locks.push(
                hold_lock(guard.journal().join(&live), LockOptions::default())
                    .map_err(|_| stored_reason("journal.cli.retention.recovery.segment.busy"))?,
            );
        }
        Ok(Self {
            admitted,
            _admission: admission,
            _locks: locks,
            targets,
        })
    }

    /// Hold the journal for a thing of many segments (an import) without
    /// locking each: the caller locks each one as it moves
    /// ([`SegmentHold::lock_one`]), so a thing of thousands of segments never
    /// holds thousands of locks at once.
    pub fn acquire_lease(journal: &Path, targets: &[Target]) -> Result<Self, String> {
        let admitted = admit_whole_segment_activity(journal)?;
        let guard = WholeSegmentActivity::admitted(&admitted);
        for target in targets {
            guard.target(target)?;
        }
        let admission = hold_daily_location_admission(guard.journal())
            .map_err(|_| "couldn't hold your journal for this; try again".to_owned())?;
        Ok(Self {
            admitted,
            _admission: admission,
            _locks: Vec::new(),
            targets: targets.to_vec(),
        })
    }

    /// [`SegmentHold::check`] for one move: this target, or, for something
    /// outside the chronicle, the lease alone. The whole list was checked when
    /// the hold was taken, so a thing of thousands of segments isn't walked
    /// again for each of them.
    pub fn check_one(&self, target: Option<&Target>) -> Result<(), String> {
        let guard = WholeSegmentActivity::admitted(&self.admitted);
        match target {
            Some(target) => guard.before_phase(target),
            None => guard.population(),
        }
    }

    /// Lock one segment under this hold, for the length of its move.
    pub fn lock_one(&self, target: &Target) -> Result<solstone_core_journal_io::FileLock, String> {
        let guard = WholeSegmentActivity::admitted(&self.admitted);
        guard.target(target)?;
        let live = segment_rel(target);
        if let Some(parent) = guard.journal().join(&live).parent() {
            solstone_core_journal_io::paths::ensure_directory(parent)
                .map_err(|error| owner_reason(&error))?;
        }
        hold_lock(guard.journal().join(&live), LockOptions::default())
            .map_err(|_| stored_reason("journal.cli.retention.recovery.segment.busy"))
    }

    /// Whether the segments may move now: the lease still stands and nothing
    /// else is part-way through the journal.
    pub fn check(&self) -> Result<(), String> {
        let guard = WholeSegmentActivity::admitted(&self.admitted);
        match self.targets.first() {
            Some(first) => {
                for target in self.targets.iter().skip(1) {
                    guard.target(target)?;
                }
                guard.before_phase(first)
            }
            None => guard.population(),
        }
    }
}

/// Leave a tombstone where a segment the trash just took was, so every reader
/// keeps seeing a removed recording rather than a missing one (a stream's
/// chain, backup teardown, memory reads). Nothing is written when something
/// already sits there: a recording that arrived again stands.
pub fn place_tombstone(
    journal: &Path,
    target: &Target,
    manifest: Vec<String>,
    deleted_at: &str,
    cid: &str,
) -> Result<(), String> {
    let live = segment_rel(target);
    let path = contained_path(journal, &live).map_err(|error| owner_reason(&error))?;
    match path_lexists(&path) {
        Ok(true) => return Ok(()),
        Ok(false) => {}
        Err(error) => return Err(owner_reason(&error)),
    }
    solstone_core_journal_io::paths::ensure_directory(&path)
        .map_err(|error| owner_reason(&error))?;
    let body = TombstoneBody {
        deleted_at: deleted_at.to_owned(),
        cid: cid.to_owned(),
        reason: RemovalReason::OwnerSegmentDelete,
        manifest,
    };
    let bytes = tombstone_bytes(&body)
        .map_err(|_| stored_reason("journal.cli.retention.recovery.record.prepare"))?;
    match write_bytes_exclusive(
        path.join(TOMBSTONE_NAME),
        &bytes,
        AtomicWriteOptions::default(),
    ) {
        Ok(()) => {}
        Err(solstone_core_journal_io::errors::AtomicWriteError::Io { source, .. })
            if source.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err(stored_reason("journal.cli.retention.recovery.record.write")),
    }
    sync_dir(journal, &live).map_err(|error| owner_reason(&error))?;
    sync_dir(journal, &parent_rel(target)).map_err(|error| owner_reason(&error))
}

/// When the trash erases item `cid`, what a run going at the delete wrote into
/// its recording's place beside the tombstone goes with it: the deleted
/// recording's own outputs. Only while the tombstone there is the item's; a
/// recording that arrived again since is left alone. Under the segment lock
/// a removal and an arrival take. Returns how many entries went.
pub fn clear_beside_tombstone(journal: &Path, target: &Target, cid: &str) -> Result<usize, String> {
    let live = segment_rel(target);
    let path = contained_path(journal, &live).map_err(|error| owner_reason(&error))?;
    if !path.is_dir() {
        return Ok(0);
    }
    let _lock = solstone_core_journal_io::hold_lock(
        &path,
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|_| "the recording's place is busy".to_owned())?;
    let ours = std::fs::read(path.join(TOMBSTONE_NAME))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .is_some_and(|body| body.get("cid").and_then(serde_json::Value::as_str) == Some(cid));
    if !ours {
        return Ok(0);
    }
    let mut cleared: usize = 0;
    for entry in std::fs::read_dir(&path).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name();
        if name == TOMBSTONE_NAME || name.to_string_lossy().ends_with(".lock") {
            continue;
        }
        let place = entry.path();
        // System internal: the deleted recording's own outputs, which a run
        // going at the delete wrote after it left, erased with it.
        let gone = if entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir()
        {
            std::fs::remove_dir_all(&place)
        } else {
            std::fs::remove_file(&place)
        };
        match gone {
            Ok(()) => cleared = cleared.saturating_add(1),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", place.display())),
        }
    }
    if cleared > 0 {
        sync_dir(journal, &live).map_err(|error| owner_reason(&error))?;
    }
    Ok(cleared)
}

/// Tell the index about everything a run removed — **after** the run.
///
/// Separate from the verbs on purpose. A verb's job is to remove and report; this
/// is the step that can only be correct if it happens second, and keeping it a
/// distinct call makes the ordering visible at every call site rather than buried
/// in a verb.
///
/// ⛔ Takes the outcome, so the paths it names are exactly the ones a verb
/// confirmed gone. A failure here is reported and does not undo the removal: the
/// removal already happened, the chronicle is authoritative, and telling the
/// index first would hide content that is still on disk. Search returns that
/// hit's text from the index without opening the file, and a day discovery found
/// nothing in keeps those rows until a full rescan.
pub fn notify_index(
    index: &dyn IndexNotify,
    outcome: &Outcome,
) -> Result<PruneCounts, NotifyError> {
    let removed: Vec<RemovedPath> = outcome.removed_paths().cloned().collect();
    if removed.is_empty() {
        return Ok(PruneCounts::default());
    }
    index.paths_removed(&removed)
}

/// Remove operational log entries a plan judged prunable.
///
/// ⛔ Takes [`LogTarget`](crate::logs::LogTarget)s, never paths. Only the log planner
/// can mint one and only from a declared class root — which matters more here than for
/// media, because one class prunes `chronicle/<day>/health/`, a directory sitting
/// beside the owner's streams. The guarantee that this cannot reach a recording is
/// that it cannot be *asked* to.
///
/// ⛔ Returns [`Outcome`] and never `Result`, so it cannot lose its own report.
///
/// One [`TargetOutcome`] per class, in table order. A failed entry is a row on its
/// class and never halts the run: one unreadable log must not stop the rest.
pub fn remove_logs(journal: &Path, targets: &[crate::logs::LogTarget]) -> Outcome {
    remove_logs_checked(journal, targets, &|| Ok(()))
}

pub fn remove_logs_checked(
    journal: &Path,
    targets: &[crate::logs::LogTarget],
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Outcome {
    use crate::logs::EntryKind;

    let mut by_class: Vec<TargetOutcome> = Vec::new();
    for target in targets {
        if let Err(reason) = checkpoint() {
            return Outcome {
                targets: by_class,
                halted: Some(RunHalt { reason }),
            };
        }
        let class = target.class();
        if !by_class.iter().any(|done| done.target.dir == class) {
            by_class.push(TargetOutcome {
                // ⚠ A log class is not a segment. `Target` is reused for its shape;
                // the day and stream are empty because a class spans every day.
                target: Target {
                    day: String::new(),
                    stream: String::new(),
                    dir: class.to_owned(),
                },
                removed: Vec::new(),
                not_removed: Vec::new(),
                post_commit_failure: None,
            });
        }
        let Some(slot) = by_class.iter_mut().find(|done| done.target.dir == class) else {
            continue;
        };

        let outcome = match target.kind() {
            EntryKind::File => remove_file(journal, target.rel()),
            EntryKind::Directory => {
                remove_dir_all(journal, target.rel()).map(|()| Removed::Unlinked)
            }
        };
        match outcome {
            Ok(Removed::Unlinked | Removed::AlreadyAbsent) => {
                slot.removed
                    .push(RemovedPath::confirmed(target.rel().to_owned()));
            }
            Err(error) => slot.not_removed.push(NotRemoved {
                entry: target.rel().to_owned(),
                reason: format!("the log entry could not be removed: {error}"),
                staged: None,
            }),
        }
    }
    Outcome {
        targets: by_class,
        halted: None,
    }
}

/// Remove canonical oplogs that a liveness-gated plan admitted.
///
/// Every target is catalogued again for its one containing day before removal. This
/// confirms the planned identity and re-probes its retained descriptor, so a path
/// replacement or a newly active writer is reported rather than unlinked.
pub fn remove_planned_oplogs(
    journal: &Path,
    targets: &[crate::oplog_retention::OplogRetentionTarget],
) -> Outcome {
    remove_planned_oplogs_checked(journal, targets, &|| Ok(()))
}

pub fn remove_planned_oplogs_checked(
    journal: &Path,
    targets: &[crate::oplog_retention::OplogRetentionTarget],
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Outcome {
    if targets.is_empty() {
        return Outcome {
            targets: Vec::new(),
            halted: None,
        };
    }
    let target = Target {
        day: String::new(),
        stream: String::new(),
        dir: "oplog_retention".to_owned(),
    };
    let mut row = TargetOutcome {
        target: target.clone(),
        removed: Vec::new(),
        not_removed: Vec::new(),
        post_commit_failure: None,
    };

    for planned in targets {
        if let Err(reason) = checkpoint() {
            return Outcome {
                targets: vec![row],
                halted: Some(RunHalt { reason }),
            };
        }
        let rel = planned.rel();
        let root = match JournalRoot::open(journal) {
            Ok(root) => root,
            Err(_) => {
                row.not_removed.push(NotRemoved {
                    entry: rel,
                    reason: "the oplog could not be revalidated before removal".to_owned(),
                    staged: None,
                });
                continue;
            }
        };
        let snapshot = match catalog_oplogs(root, &[planned.day()]) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                row.not_removed.push(NotRemoved {
                    entry: rel,
                    reason: format!(
                        "the oplog changed before removal and its day could not be recatalogued: {}",
                        error.kind()
                    ),
                    staged: None,
                });
                continue;
            }
        };
        let found = snapshot
            .into_catalogued_entries()
            .into_iter()
            .find(|(entry, _)| entry.leaf() == std::ffi::OsStr::new(planned.leaf()));
        let Some((entry, file)) = found else {
            // An absent target is idempotent success, like an already-absent log
            // entry in the ordinary log door.
            row.removed.push(RemovedPath::confirmed(rel));
            continue;
        };
        if entry.identity() != planned.identity() {
            row.not_removed.push(NotRemoved {
                entry: rel,
                reason: "the oplog changed before removal".to_owned(),
                staged: None,
            });
            continue;
        }
        match probe_retained_oplog_lease(&file, entry.identity()) {
            LeaseProbe::Released => {
                if let Err(reason) = checkpoint() {
                    return Outcome {
                        targets: vec![row],
                        halted: Some(RunHalt { reason }),
                    };
                }
                match remove_file(journal, &rel) {
                    Ok(Removed::Unlinked | Removed::AlreadyAbsent) => {
                        row.removed.push(RemovedPath::confirmed(rel));
                    }
                    Err(error) => row.not_removed.push(NotRemoved {
                        entry: rel,
                        reason: format!("the oplog could not be removed: {error}"),
                        staged: None,
                    }),
                }
            }
            LeaseProbe::Active | LeaseProbe::Indeterminate => row.not_removed.push(NotRemoved {
                entry: rel,
                reason: "the oplog changed before removal because its lease is no longer released"
                    .to_owned(),
                staged: None,
            }),
        }
    }

    Outcome {
        targets: vec![row],
        halted: None,
    }
}

#[cfg(unix)]
fn existing_mode(path: &Path) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::metadata(path)
        .ok()
        .map(|meta| meta.permissions().mode() & 0o777)
}

#[cfg(not(unix))]
fn existing_mode(_path: &Path) -> Option<u32> {
    // Windows has no Unix permission mode to preserve. The Windows atomic
    // publisher validates a supplied mode but otherwise treats it as inert.
    None
}

/// Perform a planned log compaction.
///
/// ⛔ Writes the bytes the plan carries, published atomically with the file's existing
/// mode, so a reader never sees a half-rewritten log and a crash leaves the original.
/// The mode is read from the file being replaced rather than defaulted: a log the
/// operator tightened must not be widened by being pruned.
pub fn compact_log(journal: &Path, planned: &crate::logs::Compaction) -> Outcome {
    compact_log_checked(journal, planned, &|| Ok(()))
}

pub fn compact_log_checked(
    journal: &Path,
    planned: &crate::logs::Compaction,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Outcome {
    let target = Target {
        day: String::new(),
        stream: String::new(),
        dir: planned.name().to_owned(),
    };
    let path = match contained_path(journal, planned.rel()) {
        Ok(path) => path,
        Err(error) => {
            return Outcome {
                targets: vec![refused(
                    &target,
                    planned.rel().to_owned(),
                    format!("the log is not inside the journal: {error}"),
                )],
                halted: None,
            };
        }
    };
    let mode = existing_mode(&path);
    if let Err(reason) = checkpoint() {
        return Outcome {
            targets: Vec::new(),
            halted: Some(RunHalt { reason }),
        };
    }
    match atomic_replace(&path, planned.contents(), AtomicWriteOptions { mode }) {
        Ok(()) => Outcome {
            targets: vec![TargetOutcome {
                target,
                // ⚠ A compaction removed lines, not a path. The receipt names the
                // file whose old end is gone.
                removed: vec![RemovedPath::confirmed(planned.rel().to_owned())],
                not_removed: Vec::new(),
                post_commit_failure: None,
            }],
            halted: None,
        },
        Err(error) => Outcome {
            targets: vec![refused(
                &target,
                planned.rel().to_owned(),
                format!("the log could not be rewritten: {error}"),
            )],
            halted: None,
        },
    }
}

#[cfg(all(test, unix, feature = "full-tests"))]
const WHOLE_ACTIVITY_HOLD: &str =
    "another journal operation needs attention before this removal can continue";
pub const WHOLE_BUSY: &str = "your journal is busy with another job";
pub const WHOLE_BINDING_HOLD: &str = "your journal couldn't be checked, so this delete stopped";

/// How many whole-journal censuses one check may take when new directories keep
/// appearing, as the restore path allows.
const CENSUS_ATTEMPTS: usize = 3;

/// A hold the owner reads in one line, with what actually failed kept in the log.
fn binding_hold(during: &str, cause: impl std::fmt::Display) -> String {
    log::warn!("removal held: the journal check failed during {during}: {cause}");
    stored_reason("journal.cli.retention.recovery.activity.binding")
}

/// Repeat a census that saw a new directory arrive (such as the first folder of
/// a new day) or a concurrent directory listing change under a live journal
/// (such as atomic status-file replacement under `health/`). Only a fresh
/// complete census answers; every other refusal (permanent I/O, changed
/// evidence/frontier, non-directory, budget) stands immediately.
fn settled_census<T>(
    observe: impl FnMut() -> Result<T, RecoveryObservationError>,
) -> Result<T, RecoveryObservationError> {
    settled_census_with(observe, |error| {
        let delay = if error.is_media_changed() {
            std::time::Duration::from_millis(100)
        } else {
            std::time::Duration::from_millis(10)
        };
        std::thread::sleep(delay);
    })
}

fn settled_census_with<T>(
    mut observe: impl FnMut() -> Result<T, RecoveryObservationError>,
    mut pause: impl FnMut(&RecoveryObservationError),
) -> Result<T, RecoveryObservationError> {
    let mut attempt = 1;
    loop {
        match observe() {
            Err(error)
                if (error.failure == RecoveryObservationFailure::DirectoryAdded
                    || error.is_media_changed())
                    && attempt < CENSUS_ATTEMPTS =>
            {
                log::info!("journal census attempt {attempt} repeated: {error}");
                attempt = attempt.saturating_add(1);
                pause(&error);
            }
            other => return other,
        }
    }
}

/// A freshly acquired lease, and whether a census under it already found nothing.
struct AdmittedActivity {
    activity: Arc<ActivityLease>,
    census_clear: bool,
}

enum ExclusiveAdmissionCensus {
    NotExclusive,
    Clear,
    HasObligations,
}

/// Whether one census can answer for the whole of this operation. Holding a fresh
/// lease on exclusive storage keeps every cooperating owner out until it is
/// released, so nothing can create a stage or an intent after a census under it
/// finds none. Each recovery acts only on what its own census finds, so a clear
/// answer leaves them nothing to do, and a failed census cannot be repaired by
/// running the same observation again inside each recovery.
fn check_exclusive_lease_census(
    activity: &Arc<ActivityLease>,
) -> Result<ExclusiveAdmissionCensus, String> {
    if !matches!(exclusive_local_activity(activity), Ok(true)) {
        return Ok(ExclusiveAdmissionCensus::NotExclusive);
    }
    let census = settled_census(|| observe_obligations(activity.journal_root()))
        .map_err(|error| binding_hold("census", error))?;
    if census.entries().is_empty() {
        Ok(ExclusiveAdmissionCensus::Clear)
    } else {
        Ok(ExclusiveAdmissionCensus::HasObligations)
    }
}

fn admit_whole_segment_activity(journal: &Path) -> Result<AdmittedActivity, String> {
    let root = JournalRoot::open(journal).map_err(|error| binding_hold("open", error))?;
    let activity = ActivityLease::try_acquire(Arc::new(root)).map_err(|error| match error {
        ActivityAdmissionError::Busy => {
            stored_reason("journal.cli.retention.recovery.activity.busy")
        }
        error @ ActivityAdmissionError::Unavailable(_) => binding_hold("admission", error),
    })?;
    if matches!(
        check_exclusive_lease_census(&activity)?,
        ExclusiveAdmissionCensus::Clear
    ) {
        return Ok(AdmittedActivity {
            activity,
            census_clear: true,
        });
    }
    // An owner deletion must not wait on what an ended owner left behind: an
    // interrupted removal, a restore that never published, then empty
    // reservations. Each phase's fresh census still decides.
    crate::remove_marked::recover_interrupted_removals(&activity)
        .map_err(|error| binding_hold("interrupted-removal recovery", error))?;
    crate::restore_intent::recover_abandoned_restores(&activity)
        .map_err(|error| binding_hold("abandoned-restore recovery", error))?;
    retire_orphan_root_carriers(&activity)
        .map_err(|error| binding_hold("reservation cleanup", error))?;
    Ok(AdmittedActivity {
        activity,
        census_clear: false,
    })
}

pub(crate) fn admit_legacy_raw_activity(journal: &Path) -> Result<Arc<ActivityLease>, String> {
    admit_whole_segment_activity(journal).map(|admitted| admitted.activity)
}

pub(crate) fn require_legacy_raw_target(
    activity: &Arc<ActivityLease>,
    target: &Target,
) -> Result<(), String> {
    WholeSegmentActivity::borrowed(activity, None).before_phase(target)
}

// A phase-local borrow, never a certificate or a substitute for creator exclusion.
// Only a lease this operation acquired for itself on exclusive storage may reuse a
// census; `census_clear` is never set for a borrowed activity.
struct WholeSegmentActivity<'a> {
    activity: &'a Arc<ActivityLease>,
    carrier: Option<&'a RootActivityCarrier>,
    census_clear: bool,
}

impl<'a> WholeSegmentActivity<'a> {
    fn borrowed(
        activity: &'a Arc<ActivityLease>,
        carrier: Option<&'a RootActivityCarrier>,
    ) -> Self {
        Self {
            activity,
            carrier,
            census_clear: false,
        }
    }

    fn admitted(admitted: &'a AdmittedActivity) -> Self {
        Self {
            activity: &admitted.activity,
            carrier: None,
            census_clear: admitted.census_clear,
        }
    }
}

impl WholeSegmentActivity<'_> {
    fn journal(&self) -> &Path {
        self.activity.journal_root().canonical_path()
    }

    fn revalidate(&self) -> Result<(), String> {
        self.activity
            .revalidate()
            .map_err(|error| binding_hold("lease check", error))?;
        self.activity
            .journal_root()
            .revalidate_canonical_binding()
            .map_err(|error| binding_hold("root check", error))?;
        if let Some(carrier) = self.carrier {
            if !Arc::ptr_eq(self.activity, carrier.activity())
                || !Arc::ptr_eq(self.activity.journal_root(), carrier.journal_root())
            {
                return Err(binding_hold("carrier check", "another activity's carrier"));
            }
            carrier
                .revalidate()
                .map_err(|error| binding_hold("carrier check", error))?;
        }
        Ok(())
    }

    fn population(&self) -> Result<(), String> {
        self.revalidate()?;
        if self.census_clear {
            return Ok(());
        }
        let root = self.activity.journal_root();
        let clear = match self.carrier {
            Some(carrier) => settled_census(|| observe_with_carrier(root, carrier.observation()))
                .map(|population| population.unresolved_entries().next().is_none()),
            None => settled_census(|| observe_obligations(root))
                .map(|population| population.entries().is_empty()),
        }
        .map_err(|error| binding_hold("census", error))?;
        if !clear {
            return Err(stored_reason(
                "journal.cli.retention.recovery.activity.hold",
            ));
        }
        self.revalidate()
    }

    fn target(&self, target: &Target) -> Result<(), String> {
        self.revalidate()?;
        let live = segment_rel(target);
        let staged = format!("{}/{}", parent_rel(target), staged_name(&target.dir));
        for relative in [&live, &staged] {
            if Path::new(relative)
                .components()
                .any(|part| reserved_whole_component(part.as_os_str()))
            {
                return Err(stored_reason(
                    "journal.cli.retention.recovery.activity.reserved",
                ));
            }
            let path =
                contained_path(self.journal(), relative).map_err(|error| owner_reason(&error))?;
            if let Some(carrier) = self.carrier
                && carrier.diagnostic_path().starts_with(&path)
            {
                return Err(stored_reason(
                    "journal.cli.retention.recovery.activity.reserved",
                ));
            }
        }
        Ok(())
    }

    fn before_phase(&self, target: &Target) -> Result<(), String> {
        self.target(target)?;
        self.population()
    }
}

fn reserved_whole_component(name: &OsStr) -> bool {
    let mut current = name;
    loop {
        if is_stage_namespace_name(current) {
            return true;
        }
        let Some(original) = current.to_str().and_then(crate::staging::original_name) else {
            return false;
        };
        current = OsStr::new(original);
    }
}

fn dirty_whole_segment_day(guard: &WholeSegmentActivity<'_>, row: &mut TargetOutcome) {
    #[cfg(all(test, unix, feature = "full-tests"))]
    cooperation_tests::checkpoint(cooperation_tests::Phase::BeforeMarker, &row.target);
    if let Err(reason) = guard.revalidate() {
        if row.post_commit_failure.is_none() {
            row.post_commit_failure = Some(PostCommitFailure {
                entry: health_marker_path(Path::new(""), &row.target.day, HealthMarkerKind::Stream)
                    .components()
                    .map(|component| component.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/"),
                reason,
            });
        }
        return;
    }
    dirty_removed_day(guard.journal(), row);
}

/// The parent directory of a segment, journal-relative.
fn parent_rel(target: &Target) -> String {
    crate::layout::stream_rel(&target.day, &target.stream)
}

fn segment_rel(target: &Target) -> String {
    crate::layout::segment_rel(&target.day, &target.stream, &target.dir)
}

fn refused(target: &Target, entry: String, reason: String) -> TargetOutcome {
    TargetOutcome {
        target: target.clone(),
        removed: Vec::new(),
        not_removed: vec![NotRemoved {
            entry,
            reason,
            staged: None,
        }],
        post_commit_failure: None,
    }
}

fn refused_staged(target: &Target, staged: String, reason: String) -> TargetOutcome {
    TargetOutcome {
        target: target.clone(),
        removed: Vec::new(),
        not_removed: vec![NotRemoved {
            entry: staged.clone(),
            reason,
            staged: Some(staged),
        }],
        post_commit_failure: None,
    }
}

fn remove_one(
    guard: &WholeSegmentActivity<'_>,
    target: &Target,
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> (TargetOutcome, bool) {
    let journal = guard.journal();
    let live = segment_rel(target);
    let staged = format!("{}/{}", parent_rel(target), staged_name(&target.dir));
    if let Err(reason) = guard.target(target) {
        return (refused(target, live, reason), false);
    }

    // ⚠ A pre-lock existence filter, before step 0. Taking the lock creates the
    // sidecar's parent directories, so locking a target whose day or stream
    // directory does not exist would leave a phantom day in the chronicle behind a
    // request that was then REFUSED. The authoritative checks still run under the
    // lock below; this only avoids the side effect.
    match path_lexists(&journal.join(&live)) {
        Ok(true) => {}
        Ok(false) => {
            return (
                refused(
                    target,
                    live,
                    stored_reason("journal.cli.retention.recovery.segment.missing"),
                ),
                false,
            );
        }
        Err(error) => return (refused(target, live, owner_reason(&error)), false),
    }

    // Step 0: the lock, keyed on the segment's DIRECTORY NAME.
    //
    // ⛔ Both the door and the recovery pass must derive it from the same string.
    // The lock helper builds its sidecar from the path it is handed, so a door
    // keyed on the live name and a recovery pass keyed on the staged name would
    // take different sidecars and exclude nothing -- which is the one race this
    // lock exists to prevent.
    let _lock = match hold_lock(journal.join(&live), LockOptions::default()) {
        Ok(lock) => lock,
        Err(error) => {
            log::warn!("removal refused: the segment lock was not available: {error}");
            return (
                refused(
                    target,
                    live,
                    stored_reason("journal.cli.retention.recovery.segment.busy"),
                ),
                false,
            );
        }
    };

    // Step 1: the guard, UNDER the lock.
    //
    // ⛔ Checking before locking lets two callers both pass and the second act on a
    // verdict computed before the first ran -- by which time the segment is
    // tombstone-only, so it would be staged again and step 4 would delete the
    // owner's deletion record.
    match path_lexists(&journal.join(&live).join(TOMBSTONE_NAME)) {
        Ok(true) => {
            return (
                refused(
                    target,
                    live,
                    stored_reason("journal.cli.retention.recovery.segment.gone"),
                ),
                false,
            );
        }
        Ok(false) => {}
        Err(error) => return (refused(target, live, owner_reason(&error)), false),
    }
    if !matches!(path_lexists(&journal.join(&live)), Ok(true)) {
        return (
            refused(
                target,
                live,
                stored_reason("journal.cli.retention.recovery.segment.missing"),
            ),
            false,
        );
    }
    // ⛔ Refuse rather than clobber: a rename onto an existing empty directory
    // succeeds and destroys it.
    if !matches!(path_lexists(&journal.join(&staged)), Ok(false)) {
        return (
            refused_staged(
                target,
                staged,
                stored_reason("journal.cli.retention.recovery.segment.unfinished"),
            ),
            false,
        );
    }

    let _entity = match solstone_core_entity::faceprints::hold_source_removal(journal) {
        Ok(held) => held,
        Err(reason) => return (refused(target, live, reason), false),
    };

    // Step 2: stage, then make the move durable.
    if let Err(reason) = stage_segment(guard, target, &live, &staged) {
        return (refused(target, live, reason), false);
    }
    #[cfg(all(test, unix, feature = "full-tests"))]
    cooperation_tests::checkpoint(cooperation_tests::Phase::AfterPivot, target);
    if let Err(reason) = guard.revalidate() {
        return (refused_staged(target, staged, reason), true);
    }
    if let Err(error) = sync_dir(journal, &parent_rel(target)) {
        return (refused_staged(target, staged, owner_reason(&error)), true);
    }

    (
        finish_staged(guard, target, &staged, deleted_at, reason, cid),
        true,
    )
}

// Windows cannot rename a directory while a reader holds a leaf anywhere below
// it, even with delete sharing. Wait for those short reads at the claim boundary;
// do not replace the claim with an in-place delete or change recovery's name.
fn stage_segment(
    guard: &WholeSegmentActivity<'_>,
    target: &Target,
    live: &str,
    staged: &str,
) -> Result<(), String> {
    #[cfg(not(windows))]
    {
        guard.before_phase(target)?;
        rename_within(guard.journal(), live, staged).map_err(|error| owner_reason(&error))
    }
    #[cfg(windows)]
    stage_segment_windows(guard, target, live, staged)
}

#[cfg(windows)]
fn stage_segment_windows(
    guard: &WholeSegmentActivity<'_>,
    target: &Target,
    live: &str,
    staged: &str,
) -> Result<(), String> {
    // Bound the I/O retries without reading the clock inside retention. The
    // wait budget is ten seconds; claim checks and filesystem calls add time.
    let mut retries = 400_u16;
    loop {
        guard.before_phase(target)?;
        // Recheck on each attempt: a retry must never overwrite another claim.
        if !matches!(path_lexists(&guard.journal().join(staged)), Ok(false)) {
            return Err(stored_reason(
                "journal.cli.retention.recovery.segment.unfinished",
            ));
        }
        match rename_within(guard.journal(), live, staged) {
            Ok(()) => return Ok(()),
            Err(error) => {
                if matches!(
                    &error,
                    solstone_core_journal_io::PathError::Io { source, .. }
                        if matches!(source.raw_os_error(), Some(5 | 32))
                ) && retries > 0
                {
                    retries = retries.saturating_sub(1);
                    #[cfg(any(test, feature = "test-hooks"))]
                    stage_test_hook::retrying();
                    std::thread::sleep(std::time::Duration::from_millis(25));
                    continue;
                }
                return Err(owner_reason(&error));
            }
        }
    }
}

/// One-shot interleaving at a refused Windows removal claim.
#[cfg(all(windows, any(test, feature = "test-hooks")))]
pub mod stage_test_hook {
    use std::cell::RefCell;

    thread_local! {
        static HOOK: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    }

    /// Run the callback after this thread's first transient staging refusal.
    pub fn on_retry(callback: impl FnOnce() + 'static) {
        HOOK.with(|hook| *hook.borrow_mut() = Some(Box::new(callback)));
    }

    pub(super) fn retrying() {
        let callback = HOOK.with(|hook| hook.borrow_mut().take());
        if let Some(callback) = callback {
            callback();
        }
    }
}

/// Bump the day's stream marker, and record a failure in the row's single
/// `post_commit_failure` slot only when that slot is still empty.
///
/// The bump is attempted on every call, even when the slot is already taken, so a
/// transient marker failure on one file can still be followed by a successful bump
/// on a later file in the same segment. Returns whether this call filled the slot
/// with a marker failure.
fn dirty_removed_day(journal: &Path, row: &mut TargetOutcome) -> bool {
    if let Err(error) = bump_stream_marker(journal, &row.target.day)
        && row.post_commit_failure.is_none()
    {
        let path = health_marker_path(journal, &row.target.day, HealthMarkerKind::Stream);
        // A journal rel is `/`-separated on every platform; `display()` would
        // spell it with backslashes on Windows.
        let relative = match path.strip_prefix(journal) {
            Ok(relative) => relative
                .components()
                .map(|component| component.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/"),
            Err(_) => path.display().to_string(),
        };
        row.post_commit_failure = Some(PostCommitFailure {
            entry: relative,
            reason: format!(
                "the retention mutation completed, but the day could not be queued for follow-up processing: {error}"
            ),
        });
        return true;
    }
    false
}

/// Steps 3 to 6, from a staged directory. Shared with the recovery pass.
fn finish_staged(
    guard: &WholeSegmentActivity<'_>,
    target: &Target,
    staged: &str,
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> TargetOutcome {
    let journal = guard.journal();
    let live = segment_rel(target);
    if let Err(reason) = guard.before_phase(target) {
        return refused_staged(target, staged.to_owned(), reason);
    }

    let _entity = match solstone_core_entity::faceprints::hold_source_removal(journal) {
        Ok(held) => held,
        Err(reason) => return refused_staged(target, staged.to_owned(), reason),
    };

    // Step 3: the manifest and the tombstone, written INTO the staged directory.
    //
    // ⚠ The manifest has to be captured here, before anything is removed: the
    // tombstone is the only artifact that survives, so it is the only place a later
    // pass can learn what went.
    let entries = match list_dir_entries(&journal.join(staged)) {
        Ok(entries) => entries,
        Err(error) => return refused_staged(target, staged.to_owned(), owner_reason(&error)),
    };
    let mut manifest = Vec::new();
    let mut to_remove = Vec::new();
    for entry in &entries {
        let name = entry.name.to_string_lossy().into_owned();
        if name == TOMBSTONE_NAME {
            continue;
        }
        manifest.push(format!("{live}/{name}"));
        to_remove.push((name, entry.kind));
    }
    manifest.sort();

    let tombstone_path = journal.join(staged).join(TOMBSTONE_NAME);
    if !matches!(path_lexists(&tombstone_path), Ok(true)) {
        let body = TombstoneBody {
            deleted_at: deleted_at.to_owned(),
            cid: cid.to_owned(),
            reason,
            manifest: manifest.clone(),
        };
        let bytes = match tombstone_bytes(&body) {
            Ok(bytes) => bytes,
            Err(_) => {
                return refused_staged(
                    target,
                    staged.to_owned(),
                    stored_reason("journal.cli.retention.recovery.record.prepare"),
                );
            }
        };
        if let Err(reason) = guard.revalidate() {
            return refused_staged(target, staged.to_owned(), reason);
        }
        if write_bytes_exclusive(&tombstone_path, &bytes, AtomicWriteOptions::default()).is_err() {
            return refused_staged(
                target,
                staged.to_owned(),
                stored_reason("journal.cli.retention.recovery.record.write"),
            );
        }
    }

    // Step 4: empty the staged directory, keeping the tombstone.
    //
    // ⚠ Directories and files need different primitives; a file-only removal would
    // fail on a `talents/` subdirectory and never reach the rest.
    let mut failures = Vec::new();
    for (name, kind) in &to_remove {
        let rel = format!("{staged}/{name}");
        if let Err(reason) = guard.revalidate() {
            failures.push(NotRemoved {
                entry: format!("{live}/{name}"),
                reason,
                staged: None,
            });
            break;
        }
        let result = match kind {
            DirEntryKind::Directory => remove_dir_all(journal, &rel).map(|()| Removed::Unlinked),
            _ => remove_file(journal, &rel),
        };
        if let Err(error) = result {
            failures.push(NotRemoved {
                entry: format!("{live}/{name}"),
                reason: owner_reason(&error),
                staged: None,
            });
        }
    }
    if !failures.is_empty() {
        // ⛔ Leave it staged and say where it went. Escalate rather than retry: the
        // segment is not enumerable under its real name, so the reason is the only
        // way anyone learns it is there.
        failures.push(NotRemoved {
            entry: staged.to_owned(),
            reason: stored_reason("journal.cli.retention.recovery.segment.staged"),
            staged: Some(staged.to_owned()),
        });
        return TargetOutcome {
            target: target.clone(),
            removed: Vec::new(),
            not_removed: failures,
            post_commit_failure: None,
        };
    }
    if let Err(reason) = guard.revalidate() {
        return refused_staged(target, staged.to_owned(), reason);
    }
    if let Err(error) = sync_dir(journal, staged) {
        return refused_staged(target, staged.to_owned(), owner_reason(&error));
    }

    if let Err(error) = solstone_core_entity::faceprints::remove_segment_rows(journal, &live) {
        return refused_staged(target, staged.to_owned(), error);
    }
    // Step 5: restore, refusing a name something else has taken.
    #[cfg(all(test, unix, feature = "full-tests"))]
    cooperation_tests::checkpoint(cooperation_tests::Phase::BeforeRestore, target);
    if let Err(reason) = guard.before_phase(target) {
        return refused_staged(target, staged.to_owned(), reason);
    }
    if !matches!(path_lexists(&journal.join(&live)), Ok(false)) {
        return refused_staged(
            target,
            staged.to_owned(),
            stored_reason("journal.cli.retention.recovery.segment.live.occupied"),
        );
    }
    if let Err(error) = rename_within(journal, staged, &live) {
        return refused_staged(target, staged.to_owned(), owner_reason(&error));
    }
    if let Err(reason) = guard.revalidate() {
        return refused(target, live, reason);
    }
    if let Err(error) = sync_dir(journal, &parent_rel(target)) {
        return refused(target, live, owner_reason(&error));
    }

    // Step 6: mint, against the RESTORED path.
    //
    // ⛔ Not earlier. Staging makes every path under the live name absent the
    // instant the rename lands, because the directory moved rather than because
    // anything was removed -- so minting then would claim files nothing touched.
    let mut removed = Vec::new();
    let mut unverified = Vec::new();
    for rel in &manifest {
        match path_lexists(&journal.join(rel)) {
            Ok(false) => removed.push(RemovedPath::confirmed(rel.clone())),
            _ => unverified.push(NotRemoved {
                entry: rel.clone(),
                reason: stored_reason("journal.cli.retention.recovery.segment.unconfirmed"),
                staged: None,
            }),
        }
    }
    TargetOutcome {
        target: target.clone(),
        removed,
        not_removed: unverified,
        post_commit_failure: None,
    }
}

/// Finish removals a previous run left staged.
///
/// 🔴 Enumerates staged directories and **never inspects a live segment.** That is
/// the whole contract: a live segment carries no evidence that a removal was ever
/// requested, so a pass that acted on one would remove segments nobody asked about
/// — including any segment where a *raw release* was merely interrupted, which by
/// definition must keep its derived output.
pub fn recover(journal: &Path, deleted_at: &str, reason: RemovalReason, cid: &str) -> Outcome {
    match admit_whole_segment_activity(journal) {
        Ok(admitted) => recover_guarded(
            &WholeSegmentActivity::admitted(&admitted),
            deleted_at,
            reason,
            cid,
        ),
        Err(reason) => Outcome {
            targets: Vec::new(),
            halted: Some(RunHalt { reason }),
        },
    }
}

/// Resume staged removals under the caller's original serial activity.
/// The caller must not already hold a target's whole-segment lock.
pub fn recover_with_activity(
    activity: &Arc<ActivityLease>,
    carrier: Option<&RootActivityCarrier>,
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Outcome {
    recover_guarded(
        &WholeSegmentActivity::borrowed(activity, carrier),
        deleted_at,
        reason,
        cid,
    )
}

fn recover_guarded(
    guard: &WholeSegmentActivity<'_>,
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Outcome {
    let journal = guard.journal();
    let mut outcome = Outcome {
        targets: Vec::new(),
        halted: None,
    };
    if let Err(reason) = guard.population() {
        outcome.halted = Some(RunHalt { reason });
        return outcome;
    }
    let chronicle = journal.join("chronicle");
    let days = match list_dir_entries(&chronicle) {
        Ok(days) => days,
        Err(error) => {
            outcome.halted = Some(RunHalt {
                reason: owner_reason(&error),
            });
            return outcome;
        }
    };
    for day in days.iter().filter(|d| d.kind == DirEntryKind::Directory) {
        let day_name = day.name.to_string_lossy().into_owned();
        let Ok(streams) = list_dir_entries(&day.path) else {
            continue;
        };
        for stream in streams.iter().filter(|s| s.kind == DirEntryKind::Directory) {
            let stream_name = stream.name.to_string_lossy().into_owned();
            let Ok(entries) = list_dir_entries(&stream.path) else {
                continue;
            };
            for entry in entries.iter().filter(|e| e.kind == DirEntryKind::Directory) {
                let staged_dir = entry.name.to_string_lossy().into_owned();
                // ⛔ A name alone is weak provenance, so the recovered original
                // must be a name this crate could have staged.
                let Some(original) = crate::staging::original_name(&staged_dir) else {
                    continue;
                };
                let target = Target {
                    day: day_name.clone(),
                    stream: stream_name.clone(),
                    dir: original.to_owned(),
                };
                let live = segment_rel(&target);
                let staged = format!("{}/{}", parent_rel(&target), staged_dir);
                if let Err(reason) = guard.before_phase(&target) {
                    outcome
                        .targets
                        .push(refused_staged(&target, staged, reason));
                    continue;
                }
                // Same key as the door's, derived from the LIVE name.
                let Ok(_lock) = hold_lock(journal.join(&live), LockOptions::default()) else {
                    continue;
                };
                let mut row = finish_staged(guard, &target, &staged, deleted_at, reason, cid);
                dirty_whole_segment_day(guard, &mut row);
                outcome.targets.push(row);
            }
        }
    }
    outcome
}

/// Finish the removal of one named segment that a previous run staged and did
/// not complete.
///
/// The per-segment half of [`recover`], for a caller that already knows which
/// segment the owner asked to remove and is resuming exactly that request. Like
/// [`recover`] it acts only on a staged directory and ⛔ never inspects a live
/// segment. `None` means nothing is staged under that name.
pub fn recover_segment(
    journal: &Path,
    target: &Target,
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Option<TargetOutcome> {
    match admit_whole_segment_activity(journal) {
        Ok(admitted) => recover_segment_guarded(
            &WholeSegmentActivity::admitted(&admitted),
            target,
            deleted_at,
            reason,
            cid,
        ),
        Err(reason) => Some(refused_staged(
            target,
            format!("{}/{}", parent_rel(target), staged_name(&target.dir)),
            reason,
        )),
    }
}

/// Resume one staged removal without reacquiring the original activity.
/// The caller must not already hold the target's whole-segment lock.
pub fn recover_segment_with_activity(
    activity: &Arc<ActivityLease>,
    carrier: Option<&RootActivityCarrier>,
    target: &Target,
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Option<TargetOutcome> {
    recover_segment_guarded(
        &WholeSegmentActivity::borrowed(activity, carrier),
        target,
        deleted_at,
        reason,
        cid,
    )
}

fn recover_segment_guarded(
    guard: &WholeSegmentActivity<'_>,
    target: &Target,
    deleted_at: &str,
    reason: RemovalReason,
    cid: &str,
) -> Option<TargetOutcome> {
    let journal = guard.journal();
    let staged = format!("{}/{}", parent_rel(target), staged_name(&target.dir));
    if let Err(reason) = guard.target(target) {
        return Some(refused_staged(target, staged, reason));
    }
    match path_lexists(&journal.join(&staged)) {
        Ok(false) => return None,
        Ok(true) => {}
        Err(error) => return Some(refused_staged(target, staged, owner_reason(&error))),
    }
    if let Err(reason) = guard.before_phase(target) {
        return Some(refused_staged(target, staged, reason));
    }
    // Same key as the door's, derived from the LIVE name.
    let live = segment_rel(target);
    let Ok(_lock) = hold_lock(journal.join(&live), LockOptions::default()) else {
        return Some(refused_staged(
            target,
            staged,
            stored_reason("journal.cli.retention.recovery.segment.busy"),
        ));
    };
    if let Err(reason) = guard.revalidate() {
        return Some(refused_staged(target, staged, reason));
    }
    match path_lexists(&journal.join(&staged)) {
        Ok(false) => return None,
        Ok(true) => {}
        Err(error) => return Some(refused_staged(target, staged, owner_reason(&error))),
    }
    let mut row = finish_staged(guard, target, &staged, deleted_at, reason, cid);
    dirty_whole_segment_day(guard, &mut row);
    Some(row)
}

#[derive(serde::Deserialize)]
struct ReceiptManifestOnly {
    deleted_at: String,
    cid: String,
    reason: String,
    manifest: Vec<String>,
    manifest_count: usize,
    sanitization_standard: String,
    sanitization_level: Value,
    operation: String,
    executor: ReceiptExecutor,
}

#[derive(serde::Deserialize)]
struct ReceiptExecutor {
    name: String,
    version: String,
}

/// Read and validate a tombstone manifest written by the removal door.
pub fn receipt_manifest(journal: &Path, target: &Target, holding: &Path) -> Option<Vec<String>> {
    let rel_holding = if holding.is_absolute() {
        holding.strip_prefix(journal).ok()?
    } else {
        holding
    };
    for comp in rel_holding.components() {
        match comp {
            std::path::Component::ParentDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => return None,
            _ => {}
        }
    }
    let rel_tombstone = rel_holding.join(TOMBSTONE_NAME);
    // Admission consumes a logical journal coordinate, not native separators.
    let coordinate = rel_tombstone
        .iter()
        .map(|part| part.to_str())
        .collect::<Option<Vec<_>>>()?
        .join("/");
    let path = contained_path(journal, &coordinate).ok()?;
    let bytes = std::fs::read(&path).ok()?;
    let parsed: ReceiptManifestOnly = serde_json::from_slice(&bytes).ok()?;

    if parsed.deleted_at.is_empty() || parsed.cid.is_empty() {
        return None;
    }
    if !matches!(
        parsed.reason.as_str(),
        "owner_segment_delete" | "retention_policy"
    ) {
        return None;
    }
    if parsed.manifest_count != parsed.manifest.len() {
        return None;
    }
    if parsed.sanitization_standard != SANITIZATION_STANDARD {
        return None;
    }
    if !parsed.sanitization_level.is_null() {
        return None;
    }
    if parsed.operation != OPERATION {
        return None;
    }
    if parsed.executor.name != EXECUTOR_NAME {
        return None;
    }
    if parsed.executor.version.is_empty() {
        return None;
    }

    let live = segment_rel(target);
    let prefix = format!("{live}/");
    for entry in &parsed.manifest {
        let rest = entry.strip_prefix(&prefix)?;
        if rest.is_empty()
            || rest.contains('/')
            || rest.contains('\\')
            || rest == "."
            || rest == ".."
        {
            return None;
        }
    }
    Some(parsed.manifest)
}

/// Verify which paths named in an existing segment tombstone are absent on disk.
pub fn confirmed_absent(journal: &Path, target: &Target) -> Outcome {
    let live_dir = journal.join(segment_rel(target));
    let manifest = match receipt_manifest(journal, target, &live_dir) {
        Some(manifest) => manifest,
        None => {
            return Outcome {
                targets: vec![TargetOutcome {
                    target: target.clone(),
                    removed: Vec::new(),
                    not_removed: Vec::new(),
                    post_commit_failure: None,
                }],
                halted: None,
            };
        }
    };

    let mut removed = Vec::new();
    let mut not_removed = Vec::new();
    for rel in manifest {
        match contained_path(journal, &rel).and_then(|path| path_lexists(&path)) {
            Ok(false) => removed.push(RemovedPath::confirmed(rel)),
            _ => not_removed.push(NotRemoved {
                entry: rel,
                reason: stored_reason("journal.cli.retention.recovery.segment.unconfirmed"),
                staged: None,
            }),
        }
    }

    Outcome {
        targets: vec![TargetOutcome {
            target: target.clone(),
            removed,
            not_removed,
            post_commit_failure: None,
        }],
        halted: None,
    }
}

#[cfg(all(test, unix, feature = "full-tests"))]
#[path = "door/cooperation_tests.rs"]
pub(crate) mod cooperation_tests;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test code; the crate-level denials exist to constrain the verbs"
)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    #[cfg(feature = "full-tests")]
    use std::sync::mpsc;
    #[cfg(feature = "full-tests")]
    use std::thread;
    #[cfg(feature = "full-tests")]
    use std::time::Duration;

    use super::*;
    use crate::content::{ContentName, MediaClassifier};

    struct Bed {
        root: PathBuf,
    }

    impl Bed {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "retention-door-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }

        fn segment(&self, day: &str, stream: &str, dir: &str) -> PathBuf {
            let path = self.root.join(format!("chronicle/{day}/{stream}/{dir}"));
            fs::create_dir_all(&path).unwrap();
            path
        }
    }

    impl Drop for Bed {
        fn drop(&mut self) {
            let _ignored = fs::remove_dir_all(&self.root);
        }
    }

    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    fn media_only(name: &ContentName) -> bool {
        matches!(name.extension().as_deref(), Some("flac" | "mp4" | "wav"))
    }

    fn test_at() -> Timestamp {
        Timestamp::from_millisecond(1_772_614_800_000).unwrap()
    }

    fn proof(day: &str, stream: &str, dir: &str, name: &str, size: u64) -> ProvenRaw {
        let classifier: &dyn MediaClassifier = &media_only;
        ProvenRaw::for_test(classifier, day, stream, dir, name, size).unwrap()
    }

    fn census_failure(failure: RecoveryObservationFailure) -> RecoveryObservationError {
        RecoveryObservationError {
            failure,
            relative: PathBuf::from("chronicle/20261105"),
            source: None,
        }
    }

    #[test]
    fn a_census_repeats_only_for_a_new_directory_or_live_listing_change_and_only_a_complete_one_answers()
     {
        let mut calls = 0;
        let settled = settled_census_with(
            || {
                calls += 1;
                if calls < CENSUS_ATTEMPTS {
                    Err(census_failure(RecoveryObservationFailure::DirectoryAdded))
                } else {
                    Ok("complete")
                }
            },
            |_| {},
        );
        assert_eq!(settled.unwrap(), "complete");

        let mut calls = 0;
        let exhausted = settled_census_with::<()>(
            || {
                calls += 1;
                Err(census_failure(RecoveryObservationFailure::DirectoryAdded))
            },
            |_| {},
        );
        assert!(exhausted.is_err());
        assert_eq!(calls, CENSUS_ATTEMPTS);

        for failure in [
            RecoveryObservationFailure::Changed,
            RecoveryObservationFailure::Io,
            RecoveryObservationFailure::NotDirectory,
            RecoveryObservationFailure::Budget(
                solstone_core_journal_io::activity_obligations::RecoveryBudget::TotalEntries,
            ),
            RecoveryObservationFailure::Budget(
                solstone_core_journal_io::activity_obligations::RecoveryBudget::Directories,
            ),
            RecoveryObservationFailure::Budget(
                solstone_core_journal_io::activity_obligations::RecoveryBudget::DirectoryEntries,
            ),
        ] {
            let mut calls = 0;
            let refused = settled_census_with::<()>(
                || {
                    calls += 1;
                    Err(census_failure(failure))
                },
                |_| {},
            );
            assert!(refused.is_err());
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn release_raw_settles_across_live_atomic_replace_and_reuses_admitted_census() {
        use solstone_core_journal_io::media::{MediaPrimitive, run_with_media_hook};

        // 1. Live atomic replacement during the first directory enumeration
        // retries cleanly on a fresh complete census instead of holding.
        let bed = Bed::new();
        let seg = bed.segment("20261001", "import.audio", "120001_7");
        let audio = seg.join("imported_audio.wav");
        fs::write(&audio, b"wave-bytes").unwrap();
        let status = bed.root.join("processing-display.json");
        let staged = bed.root.join(".processing-display.json.tmp");
        fs::write(&status, b"{\"v\":1}").unwrap();

        let item = proof(
            "20261001",
            "import.audio",
            "120001_7",
            "imported_audio.wav",
            10,
        );
        let ((outcome, _), fired) = run_with_media_hook(
            MediaPrimitive::AfterFirstEnumeration,
            move || {
                fs::write(&staged, b"{\"v\":2}")?;
                fs::rename(&staged, &status)?;
                Ok(())
            },
            || release_raw(&bed.root, &[item], RawReleaseClass::Import, test_at()),
        );
        assert!(fired);
        assert!(outcome.halted.is_none(), "{outcome:?}");
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert!(outcome.targets[0].not_removed.is_empty(), "{outcome:?}");
        assert!(!audio.exists());

        // 2. When admission already proved a clear census on an exclusive lease,
        // release_raw_for_activity reuses `admitted.census_clear` with zero extra
        // censuses, whereas a borrowed activity runs a fresh census.
        let bed2 = Bed::new();
        let seg2 = bed2.segment("20261001", "import.audio", "120002_7");
        let audio2 = seg2.join("imported_audio.wav");
        fs::write(&audio2, b"wave-bytes").unwrap();
        let admitted = admit_whole_segment_activity(&bed2.root).unwrap();
        assert!(admitted.census_clear);
        let item2 = proof(
            "20261001",
            "import.audio",
            "120002_7",
            "imported_audio.wav",
            10,
        );
        let ((outcome2, _), fired2) = run_with_media_hook(
            MediaPrimitive::AfterFirstEnumeration,
            || {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "no extra census",
                ))
            },
            || {
                let guard = WholeSegmentActivity::admitted(&admitted);
                release_raw_for_activity(&guard, &[item2], RawReleaseClass::Import, test_at())
            },
        );
        assert!(
            !fired2,
            "admitted clear census must not run a second census"
        );
        assert!(outcome2.targets[0].not_removed.is_empty(), "{outcome2:?}");
        assert!(!audio2.exists());
    }

    #[test]
    fn exclusive_admission_fails_fast_in_one_census_and_recovers_when_obligations_exist() {
        use solstone_core_journal_io::media::run_with_census_trace;

        let bed = Bed::new();
        fs::write(bed.root.join("health"), b"not a directory").unwrap();
        let (result, trace) = run_with_census_trace(|| admit_whole_segment_activity(&bed.root));
        assert_eq!(result.err().as_deref(), Some(WHOLE_BINDING_HOLD));
        assert_eq!(
            trace.walks, 1,
            "permanent census failure must not fall through to recovery passes"
        );

        #[cfg(target_os = "linux")]
        {
            let bed = Bed::new();
            let orphan = {
                let root = Arc::new(JournalRoot::open(&bed.root).unwrap());
                let lease = ActivityLease::try_acquire(root).unwrap();
                let carrier = RootActivityCarrier::prepare(lease)
                    .unwrap_or_else(|_| panic!("carrier preparation failed"));
                carrier.diagnostic_path()
            };
            let admitted = admit_whole_segment_activity(&bed.root).unwrap();
            assert!(!admitted.census_clear);
            assert!(!orphan.exists());
        }
    }

    #[test]
    fn recover_reuses_admitted_census_while_borrowed_recover_runs_fresh_census() {
        use solstone_core_journal_io::media::run_with_census_trace;

        let bed = Bed::new();
        let seg = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(seg.join("a.flac"), b"bytes").unwrap();
        let stream = bed.root.join("chronicle/20260805/field.audio");
        let staged = stream.join(staged_name("070000_17"));
        fs::rename(&seg, &staged).unwrap();

        let (outcome, trace) = run_with_census_trace(|| {
            recover(
                &bed.root,
                "2026-08-05T00:00:00Z",
                RemovalReason::OwnerSegmentDelete,
                "cid",
            )
        });
        assert!(outcome.halted.is_none(), "{outcome:?}");
        assert_eq!(outcome.targets.len(), 1);
        assert!(!outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty(), "{outcome:?}");
        assert!(seg.join(TOMBSTONE_NAME).exists());
        assert!(!staged.exists());
        assert_eq!(trace.walks, 1, "recover must reuse admitted clear census");

        // Negative twin: borrowed activity still performs a fresh census.
        let bed2 = Bed::new();
        let seg2 = bed2.segment("20260805", "field.audio", "080000_17");
        fs::write(seg2.join("b.flac"), b"bytes").unwrap();
        let stream2 = bed2.root.join("chronicle/20260805/field.audio");
        fs::rename(&seg2, stream2.join(staged_name("080000_17"))).unwrap();
        let root2 = Arc::new(JournalRoot::open(&bed2.root).unwrap());
        let lease2 = ActivityLease::try_acquire(root2).unwrap();
        let (outcome2, trace2) = run_with_census_trace(|| {
            recover_with_activity(
                &lease2,
                None,
                "2026-08-05T00:00:00Z",
                RemovalReason::OwnerSegmentDelete,
                "cid",
            )
        });
        assert!(outcome2.halted.is_none(), "{outcome2:?}");
        assert!(trace2.walks >= 1);
    }

    #[test]
    fn recover_segment_finishes_only_the_named_staged_segment() {
        let bed = Bed::new();
        let mine = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(mine.join("a.flac"), b"bytes").unwrap();
        let other = bed.segment("20260805", "field.audio", "080000_17");
        fs::write(other.join("b.flac"), b"bytes").unwrap();
        let stream = bed.root.join("chronicle/20260805/field.audio");
        fs::rename(&mine, stream.join(staged_name("070000_17"))).unwrap();
        fs::rename(&other, stream.join(staged_name("080000_17"))).unwrap();
        let target = Target {
            day: "20260805".into(),
            stream: "field.audio".into(),
            dir: "070000_17".into(),
        };
        let row = recover_segment(
            &bed.root,
            &target,
            "2026-08-05T00:00:00Z",
            RemovalReason::OwnerSegmentDelete,
            "cid",
        )
        .expect("a staged segment is finished");
        assert!(row.not_removed.is_empty(), "{row:?}");
        assert!(stream.join("070000_17").join(TOMBSTONE_NAME).is_file());
        assert!(!stream.join(staged_name("070000_17")).exists());
        assert!(
            stream.join(staged_name("080000_17")).exists(),
            "another staged segment is left for its own caller"
        );
        let untouched = Target {
            dir: "090000_17".into(),
            ..target
        };
        assert!(
            recover_segment(
                &bed.root,
                &untouched,
                "2026-08-05T00:00:00Z",
                RemovalReason::OwnerSegmentDelete,
                "cid",
            )
            .is_none()
        );
    }

    #[test]
    fn releases_only_the_proven_files_and_leaves_everything_else() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        for name in ["a.flac", "a.jsonl", "stream.json"] {
            fs::write(segment.join(name), b"bytes").unwrap();
        }
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(segment.join("talents/sense.json"), b"{}").unwrap();

        let (outcome, tally) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "a.flac", 5)],
            RawReleaseClass::Owner,
            test_at(),
        );

        assert!(outcome.halted.is_none());
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert!(outcome.targets[0].not_removed.is_empty());
        assert_eq!(tally.on_record, 1);

        assert!(!segment.join("a.flac").exists(), "the proven raw is gone");
        for survivor in ["a.jsonl", "stream.json", "talents/sense.json"] {
            assert!(
                segment.join(survivor).exists(),
                "{survivor} must survive a raw release"
            );
        }
        assert!(
            !segment.join("tombstone.json").exists(),
            "a released segment is not a removed segment"
        );
    }

    /// Two files in the SAME segment failing for different reasons are both
    /// reported, and the run does not abort.
    ///
    /// This is the shape a single failure slot could not represent, one level
    /// below the run: the verb groups N files into one row.
    #[test]
    fn two_files_in_one_segment_failing_differently_are_both_reported() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("kept.flac"), b"gone").unwrap();
        // A directory where a recording was expected: unlink refuses it.
        fs::create_dir_all(segment.join("dir.flac")).unwrap();
        // And one that is simply not there.

        let (outcome, _) = release_raw(
            &bed.root,
            &[
                proof("20260805", "field.audio", "070000_17", "kept.flac", 4),
                proof("20260805", "field.audio", "070000_17", "dir.flac", 4),
                proof("20260805", "field.audio", "070000_17", "absent.flac", 4),
            ],
            RawReleaseClass::Owner,
            test_at(),
        );

        assert_eq!(outcome.targets.len(), 1, "one segment, one row");
        let row = &outcome.targets[0];
        assert_eq!(row.removed.len(), 1);
        assert_eq!(row.not_removed.len(), 2, "both failures are reported");
        assert_ne!(
            row.not_removed[0].reason, row.not_removed[1].reason,
            "the two reasons are distinct"
        );
        assert!(outcome.halted.is_none(), "a file failure is not a run halt");
    }

    /// An absent file is disclosed, and mints no removal.
    #[test]
    fn an_already_absent_file_mints_no_removed_path() {
        let bed = Bed::new();
        bed.segment("20260805", "field.audio", "070000_17");
        let (outcome, tally) = release_raw(
            &bed.root,
            &[proof(
                "20260805",
                "field.audio",
                "070000_17",
                "gone.flac",
                4,
            )],
            RawReleaseClass::Owner,
            test_at(),
        );
        assert!(outcome.targets[0].removed.is_empty());
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert_eq!(tally.on_record, 0);
    }

    #[test]
    fn files_from_two_segments_produce_two_rows_in_first_seen_order() {
        let bed = Bed::new();
        for dir in ["070000_17", "070100_17"] {
            let segment = bed.segment("20260805", "field.audio", dir);
            fs::write(segment.join("a.flac"), b"x").unwrap();
        }
        let (outcome, _) = release_raw(
            &bed.root,
            &[
                proof("20260805", "field.audio", "070100_17", "a.flac", 1),
                proof("20260805", "field.audio", "070000_17", "a.flac", 1),
            ],
            RawReleaseClass::Owner,
            test_at(),
        );
        assert_eq!(outcome.targets.len(), 2);
        assert_eq!(outcome.targets[0].target.dir, "070100_17");
        assert_eq!(outcome.targets[1].target.dir, "070000_17");
    }

    #[test]
    fn a_second_run_over_the_same_set_removes_nothing() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"x").unwrap();
        let set = [proof("20260805", "field.audio", "070000_17", "a.flac", 1)];

        let (first, _) = release_raw(&bed.root, &set, RawReleaseClass::Owner, test_at());
        assert_eq!(first.targets[0].removed.len(), 1);

        let (second, tally) = release_raw(&bed.root, &set, RawReleaseClass::Owner, test_at());
        assert!(second.targets[0].removed.is_empty(), "idempotent");
        assert_eq!(second.targets[0].not_removed.len(), 1);
        assert_eq!(tally.on_record, 0);
    }

    #[test]
    fn every_minted_path_is_absent_when_the_verb_returns() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        for name in ["a.flac", "b.wav"] {
            fs::write(segment.join(name), b"x").unwrap();
        }
        let (outcome, _) = release_raw(
            &bed.root,
            &[
                proof("20260805", "field.audio", "070000_17", "a.flac", 1),
                proof("20260805", "field.audio", "070000_17", "b.wav", 1),
            ],
            RawReleaseClass::Owner,
            test_at(),
        );
        let minted: Vec<&str> = outcome.removed_paths().map(RemovedPath::as_str).collect();
        assert_eq!(minted.len(), 2);
        for rel in minted {
            assert!(!rel.starts_with('/'), "{rel} must be journal-relative");
            assert!(!rel.contains(".."), "{rel} must not contain ..");
            assert!(
                !bed.root.join(rel).exists(),
                "{rel} was minted but still exists"
            );
        }
    }

    /// A reason must be readable by a person, not an errno dump.
    #[test]
    fn a_failure_reason_is_owner_readable() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::create_dir_all(segment.join("dir.flac")).unwrap();
        let (outcome, _) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "dir.flac", 1)],
            RawReleaseClass::Owner,
            test_at(),
        );
        let reason = &outcome.targets[0].not_removed[0].reason;
        assert!(!reason.contains(&bed.root.display().to_string()));
        assert!(
            [
                "there is a folder where a recording was expected",
                "the file could not be read or removed, which usually means a permission problem",
            ]
            .contains(&reason.as_str()),
            "got {reason}"
        );
    }

    #[test]
    fn ac1_two_proven_files_one_segment_policy_records_events_and_round_trips() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio1").unwrap();
        fs::write(segment.join("b.flac"), b"audio2").unwrap();

        let at = test_at();
        let (outcome, tally) = release_raw(
            &bed.root,
            &[
                proof("20260805", "field.audio", "070000_17", "a.flac", 6),
                proof("20260805", "field.audio", "070000_17", "b.flac", 6),
            ],
            RawReleaseClass::Policy,
            at,
        );

        assert!(outcome.halted.is_none());
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed.len(), 2);
        assert!(outcome.targets[0].not_removed.is_empty());
        assert_eq!(tally.on_record, 2);

        let events_path = segment.join("events.jsonl");
        assert!(events_path.is_file());
        let lines: Vec<String> = fs::read_to_string(&events_path)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        assert_eq!(lines.len(), 2);

        let first: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
        assert_eq!(first["tract"], "retention");
        assert_eq!(first["event"], "original_deleted");
        assert_eq!(first["ts"], at.as_millisecond());
        assert_eq!(first["name"], "a.flac");
        assert_eq!(first["class"], "policy_raw_release");

        let second: serde_json::Value = serde_json::from_str(&lines[1]).unwrap();
        assert_eq!(second["tract"], "retention");
        assert_eq!(second["event"], "original_deleted");
        assert_eq!(second["ts"], at.as_millisecond());
        assert_eq!(second["name"], "b.flac");
        assert_eq!(second["class"], "policy_raw_release");

        let deletions = crate::original_deletion::recorded_original_deletions(&segment);
        assert_eq!(deletions.len(), 2);
        assert_eq!(deletions.get("a.flac"), Some(&RawReleaseClass::Policy));
        assert_eq!(deletions.get("b.flac"), Some(&RawReleaseClass::Policy));

        let summary = solstone_core_callosum::read_durable_events(&segment).unwrap();
        assert_eq!(summary.unparseable, 0);
        assert_eq!(summary.unrecognized, 0);
    }

    #[test]
    fn ac1_twin_already_absent_and_unlink_fail_add_no_row() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::create_dir_all(segment.join("dir.flac")).unwrap();

        let (outcome, tally) = release_raw(
            &bed.root,
            &[
                proof("20260805", "field.audio", "070000_17", "absent.flac", 5),
                proof("20260805", "field.audio", "070000_17", "dir.flac", 5),
            ],
            RawReleaseClass::Policy,
            test_at(),
        );

        assert_eq!(outcome.targets[0].removed.len(), 0);
        assert_eq!(outcome.targets[0].not_removed.len(), 2);
        assert_eq!(tally.on_record, 0);

        let events_path = segment.join("events.jsonl");
        assert!(!events_path.exists());
    }

    #[test]
    fn ac1_record_failure_on_directory_collision() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio").unwrap();
        fs::create_dir_all(segment.join("events.jsonl")).unwrap();

        let (outcome, tally) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "a.flac", 5)],
            RawReleaseClass::Policy,
            test_at(),
        );

        assert!(!segment.join("a.flac").exists());
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert!(outcome.targets[0].not_removed.is_empty());
        assert_eq!(tally.on_record, 1);
        assert!(outcome.halted.is_none());

        let failure = outcome.targets[0].post_commit_failure.as_ref().unwrap();
        assert!(failure.entry.ends_with("events.jsonl"));
        assert_eq!(
            failure.reason,
            "original media was deleted from this segment, but the record of how couldn't be written, so this segment's page won't name a reason."
        );
    }

    #[test]
    fn ac1_priority_twin_marker_and_events_collision() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio").unwrap();
        // Day's stream marker is a directory
        let marker_path = health_marker_path(&bed.root, "20260805", HealthMarkerKind::Stream);
        fs::create_dir_all(&marker_path).unwrap();
        // events.jsonl is also a directory
        fs::create_dir_all(segment.join("events.jsonl")).unwrap();

        let (outcome, _) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "a.flac", 5)],
            RawReleaseClass::Policy,
            test_at(),
        );

        let failure = outcome.targets[0].post_commit_failure.as_ref().unwrap();
        assert!(failure.entry.ends_with("events.jsonl"));
        assert_eq!(
            failure.reason,
            "original media was deleted from this segment, but the record of how couldn't be written, so this segment's page won't name a reason."
        );
    }

    #[test]
    fn marker_is_bumped_for_every_file_after_the_failure_slot_is_taken() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio1").unwrap();
        fs::write(segment.join("b.flac"), b"audio2").unwrap();
        // The record append fails for both files, so the row's failure slot is
        // taken after the first file. The day marker must still be bumped for the
        // second file.
        fs::create_dir_all(segment.join("events.jsonl")).unwrap();

        let (outcome, _) = release_raw(
            &bed.root,
            &[
                proof("20260805", "field.audio", "070000_17", "a.flac", 6),
                proof("20260805", "field.audio", "070000_17", "b.flac", 6),
            ],
            RawReleaseClass::Policy,
            test_at(),
        );

        assert_eq!(outcome.targets[0].removed.len(), 2);
        assert!(
            outcome.targets[0]
                .post_commit_failure
                .as_ref()
                .unwrap()
                .entry
                .ends_with("events.jsonl")
        );
        let state = solstone_core_journal_io::read_health_marker(
            &bed.root,
            "20260805",
            HealthMarkerKind::Stream,
        )
        .unwrap();
        let generation = match state {
            solstone_core_journal_io::HealthMarkerState::Versioned { marker, .. } => {
                marker.generation
            }
            other => panic!("expected a versioned stream marker, got {other:?}"),
        };
        assert_eq!(generation, 2, "one stream-marker bump per released file");
    }

    #[test]
    fn ac1_marker_only_failure() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio").unwrap();
        // Day's stream marker is a directory
        let marker_path = health_marker_path(&bed.root, "20260805", HealthMarkerKind::Stream);
        fs::create_dir_all(&marker_path).unwrap();

        let (outcome, _) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "a.flac", 5)],
            RawReleaseClass::Policy,
            test_at(),
        );

        let failure = outcome.targets[0].post_commit_failure.as_ref().unwrap();
        assert!(!failure.entry.ends_with("events.jsonl"));
        assert!(failure.entry.contains("health"));
    }

    #[test]
    fn ac1_second_confirmed_file_while_events_is_directory() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio1").unwrap();
        fs::write(segment.join("b.flac"), b"audio2").unwrap();
        fs::create_dir_all(segment.join("events.jsonl")).unwrap();

        let (outcome, _) = release_raw(
            &bed.root,
            &[
                proof("20260805", "field.audio", "070000_17", "a.flac", 5),
                proof("20260805", "field.audio", "070000_17", "b.flac", 5),
            ],
            RawReleaseClass::Policy,
            test_at(),
        );

        assert_eq!(outcome.targets[0].removed.len(), 2);
        let failure = outcome.targets[0].post_commit_failure.as_ref().unwrap();
        assert!(failure.entry.ends_with("events.jsonl"));
        assert_eq!(
            failure.reason,
            "original media was deleted from this segment, but the record of how couldn't be written, so this segment's page won't name a reason."
        );
    }

    #[cfg(unix)]
    #[test]
    fn ac1_events_symlink_resolving_outside_journal() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio").unwrap();

        let external_temp = tempfile::tempdir().unwrap();
        let external_target = external_temp.path().join("outside_events.jsonl");
        std::os::unix::fs::symlink(&external_target, segment.join("events.jsonl")).unwrap();

        let (outcome, _) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "a.flac", 5)],
            RawReleaseClass::Policy,
            test_at(),
        );

        assert!(!segment.join("a.flac").exists());
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert!(!external_target.exists() || fs::read(&external_target).unwrap().is_empty());
        assert!(outcome.targets[0].post_commit_failure.is_some());
    }

    #[cfg(unix)]
    #[test]
    fn ac1_twin_dangling_symlink_to_outside_path() {
        let bed = Bed::new();
        let segment = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(segment.join("a.flac"), b"audio").unwrap();

        let external_temp = tempfile::tempdir().unwrap();
        let external_target = external_temp.path().join("nonexistent.jsonl");
        std::os::unix::fs::symlink(&external_target, segment.join("events.jsonl")).unwrap();

        let (outcome, _) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "a.flac", 5)],
            RawReleaseClass::Policy,
            test_at(),
        );

        assert!(!segment.join("a.flac").exists());
        assert!(!external_target.exists());
        assert!(outcome.targets[0].post_commit_failure.is_some());
    }

    #[cfg(unix)]
    #[test]
    fn ac1_twin_symlink_to_sibling_segment() {
        let bed = Bed::new();
        let segment1 = bed.segment("20260805", "field.audio", "070000_17");
        let segment2 = bed.segment("20260805", "field.audio", "070100_17");
        fs::write(segment1.join("a.flac"), b"audio").unwrap();

        let sibling_events = segment2.join("events.jsonl");
        fs::write(&sibling_events, b"").unwrap();
        std::os::unix::fs::symlink(&sibling_events, segment1.join("events.jsonl")).unwrap();

        let (outcome, _) = release_raw(
            &bed.root,
            &[proof("20260805", "field.audio", "070000_17", "a.flac", 5)],
            RawReleaseClass::Policy,
            test_at(),
        );

        assert!(!segment1.join("a.flac").exists());
        assert!(outcome.targets[0].post_commit_failure.is_some());
        assert!(fs::read(&sibling_events).unwrap().is_empty());
        assert!(crate::original_deletion::recorded_original_deletions(&segment2).is_empty());

        // Put matching policy row in sibling's log
        let row = r#"{"tract":"retention","event":"original_deleted","ts":1000,"name":"a.flac","class":"policy_raw_release"}"#;
        fs::write(&sibling_events, format!("{row}\n")).unwrap();
        assert_eq!(
            crate::original_deletion::recorded_original_deletions(&segment2).len(),
            1
        );

        // Reader on segment1 (linking segment) must be empty because events.jsonl is a symlink
        assert!(crate::original_deletion::recorded_original_deletions(&segment1).is_empty());
    }

    // ---- remove_segments -------------------------------------------------

    fn target(day: &str, stream: &str, dir: &str) -> Target {
        Target {
            day: day.to_owned(),
            stream: stream.to_owned(),
            dir: dir.to_owned(),
        }
    }

    fn populated(bed: &Bed, dir: &str) -> PathBuf {
        populated_on(bed, "20260805", dir)
    }

    fn populated_on(bed: &Bed, day: &str, dir: &str) -> PathBuf {
        let segment = bed.segment(day, "field.audio", dir);
        fs::write(segment.join("audio.flac"), b"raw").unwrap();
        fs::write(segment.join("audio.jsonl"), b"{}").unwrap();
        fs::write(segment.join("stream.json"), b"{}").unwrap();
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(segment.join("talents/sense.json"), b"{}").unwrap();
        segment
    }

    fn remove(bed: &Bed, targets: &[Target]) -> Outcome {
        remove_segments(
            &bed.root,
            targets,
            "2026-08-05T21:00:00Z",
            RemovalReason::OwnerSegmentDelete,
            "sha256:abc",
        )
    }

    #[test]
    fn a_removed_segment_holds_only_its_tombstone() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        let outcome = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);

        assert!(outcome.halted.is_none());
        assert!(outcome.targets[0].not_removed.is_empty());
        assert_eq!(outcome.targets[0].removed.len(), 4, "four entries removed");

        let names: Vec<String> = fs::read_dir(&segment)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec![TOMBSTONE_NAME.to_owned()]);
    }

    #[test]
    fn a_removed_segment_takes_the_owners_line_answers_with_it() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        fs::write(segment.join("talents/owner_line_labels.json"), b"{}").unwrap();
        let outcome = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);

        assert!(outcome.halted.is_none());
        assert!(!segment.join("talents").exists());
        assert!(segment.join(TOMBSTONE_NAME).is_file());
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn segment_delete_waits_for_ordinary_and_nested_readers() {
        for name in ["audio.flac", "talents/sense.json"] {
            let bed = Bed::new();
            let segment = populated(&bed, "070000_17");
            let reader = fs::File::open(segment.join(name)).unwrap();
            stage_test_hook::on_retry(move || {
                let _reader = reader;
            });
            let outcome = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);
            assert!(!outcome.has_failures(), "{outcome:?}");
            assert!(!segment.join(name).exists());
            assert!(segment.join(TOMBSTONE_NAME).is_file());
        }
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn segment_delete_refuses_a_claim_that_appears_during_retry() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        let reader = fs::File::open(segment.join("audio.flac")).unwrap();
        let staged = segment.with_file_name(".removing_070000_17");
        let hook_staged = staged.clone();
        stage_test_hook::on_retry(move || {
            let _reader = reader;
            fs::create_dir(&hook_staged).unwrap();
            fs::write(hook_staged.join("keep"), b"another claim").unwrap();
        });
        let outcome = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);
        assert!(outcome.has_failures(), "{outcome:?}");
        assert!(segment.join("audio.flac").is_file());
        assert!(!segment.join(TOMBSTONE_NAME).exists());
        assert_eq!(fs::read(staged.join("keep")).unwrap(), b"another claim");
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn segment_delete_refuses_a_reader_that_outlives_the_retry_budget() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        {
            let _reader = fs::File::open(segment.join("audio.flac")).unwrap();
            // The retry budget bounds attempts, not filesystem or scheduler latency.
            let outcome = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);
            assert!(outcome.has_failures(), "{outcome:?}");
            assert_eq!(fs::read(segment.join("audio.flac")).unwrap(), b"raw");
            assert!(!segment.join(TOMBSTONE_NAME).exists());
            assert!(!segment.with_file_name(".removing_070000_17").exists());
        }
        assert!(!remove(&bed, &[target("20260805", "field.audio", "070000_17")]).has_failures());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn remove_segments_waits_for_the_admission_guard() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        let root = bed.root.clone();
        let (started_sender, started) = mpsc::channel();
        let (done_sender, done) = mpsc::channel();
        let removal = {
            let _guard = solstone_core_journal_io::hold_daily_location_admission(&root).unwrap();
            let removal = thread::spawn(move || {
                started_sender.send(()).unwrap();
                let result = remove_segments(
                    &root,
                    &[target("20260805", "field.audio", "070000_17")],
                    "2026-08-05T21:00:00Z",
                    RemovalReason::OwnerSegmentDelete,
                    "sha256:abc",
                );
                done_sender.send(()).unwrap();
                result
            });
            started
                .recv_timeout(Duration::from_secs(2))
                .expect("removal started");
            assert!(matches!(
                done.recv_timeout(Duration::from_millis(100)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ));
            assert!(segment.join("audio.flac").is_file());
            removal
        };
        let outcome = removal.join().unwrap();
        assert!(outcome.halted.is_none());
        assert!(outcome.targets[0].not_removed.is_empty());
        let names: Vec<String> = fs::read_dir(&segment)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec![TOMBSTONE_NAME.to_owned()]);
    }

    #[test]
    fn segment_removal_dirties_each_mutated_day_and_no_untouched_day() {
        let bed = Bed::new();
        populated_on(&bed, "20260805", "070000_17");
        populated_on(&bed, "20260806", "080000_17");
        populated_on(&bed, "20260807", "090000_17");

        let outcome = remove(
            &bed,
            &[
                target("20260805", "field.audio", "070000_17"),
                target("20260806", "field.audio", "080000_17"),
            ],
        );

        assert!(!outcome.has_failures());
        for day in ["20260805", "20260806"] {
            let value: serde_json::Value = serde_json::from_slice(
                &fs::read(
                    bed.root
                        .join("chronicle")
                        .join(day)
                        .join("health/stream.updated"),
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(value["generation"], 1, "{day}");
        }
        assert!(
            !bed.root
                .join("chronicle/20260807/health/stream.updated")
                .exists()
        );
    }

    #[test]
    fn segment_marker_failure_is_terminal_without_claiming_the_removal_rolled_back() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        let marker = bed.root.join("chronicle/20260805/health/stream.updated");
        fs::create_dir_all(&marker).unwrap();

        let outcome = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);

        assert!(outcome.has_failures());
        let row = &outcome.targets[0];
        assert!(row.not_removed.is_empty());
        assert_eq!(row.removed.len(), 4);
        let failure = row.post_commit_failure.as_ref().unwrap();
        assert_eq!(failure.entry, "chronicle/20260805/health/stream.updated");
        assert!(failure.reason.contains("retention mutation completed"));
        assert_eq!(listing(&segment), vec![TOMBSTONE_NAME]);
    }

    /// The tombstone names every path that went.
    #[test]
    fn the_tombstone_carries_the_manifest() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        let setup = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);
        assert!(
            setup.targets[0].not_removed.is_empty(),
            "setup removal failed"
        );
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(segment.join(TOMBSTONE_NAME)).unwrap()).unwrap();
        let manifest: Vec<&str> = json["manifest"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(manifest.len(), 4);
        assert!(manifest.iter().any(|p| p.ends_with("talents")));
        assert!(
            manifest
                .iter()
                .all(|p| p.starts_with("chronicle/20260805/"))
        );
    }

    /// Two targets, the second missing: both reported, the first still removed.
    #[test]
    fn one_failing_target_does_not_abort_the_run() {
        let bed = Bed::new();
        populated(&bed, "070000_17");
        bed.segment("20260805", "field.audio", "070100_17");
        let outcome = remove(
            &bed,
            &[
                target("20260805", "field.audio", "070000_17"),
                target("20260805", "field.audio", "nosuch_99"),
                target("20260805", "field.audio", "070100_17"),
            ],
        );
        assert_eq!(outcome.targets.len(), 3);
        assert!(!outcome.targets[0].removed.is_empty());
        assert_eq!(outcome.targets[1].not_removed.len(), 1);
        assert!(outcome.targets[2].not_removed.is_empty());
        assert!(
            outcome.halted.is_none(),
            "a target failure is not a run halt"
        );
    }

    #[test]
    fn a_duplicate_target_is_collapsed_rather_than_reported_refused() {
        let bed = Bed::new();
        populated(&bed, "070000_17");
        let t = target("20260805", "field.audio", "070000_17");
        let outcome = remove(&bed, &[t.clone(), t]);
        assert_eq!(outcome.targets.len(), 1, "collapsed at entry");
        assert!(outcome.targets[0].not_removed.is_empty());
    }

    /// A second removal is refused, and the first tombstone is untouched.
    #[test]
    fn a_second_removal_is_refused_and_the_deletion_record_survives() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        let t = target("20260805", "field.audio", "070000_17");
        let setup = remove(&bed, std::slice::from_ref(&t));
        assert!(
            setup.targets[0].not_removed.is_empty(),
            "setup removal failed"
        );
        let first = fs::read(segment.join(TOMBSTONE_NAME)).unwrap();

        let second = remove(&bed, std::slice::from_ref(&t));
        assert!(second.targets[0].removed.is_empty());
        assert_eq!(second.targets[0].not_removed.len(), 1);
        assert_eq!(
            fs::read(segment.join(TOMBSTONE_NAME)).unwrap(),
            first,
            "the owner's deletion record must be byte-identical"
        );
    }

    /// A refused request must not leave a phantom day behind.
    ///
    /// The lock helper creates its sidecar's parent directories, so locking before
    /// filtering would create the day and stream for a target that does not exist.
    #[test]
    fn a_refused_request_creates_nothing() {
        let bed = Bed::new();
        let outcome = remove(&bed, &[target("20260806", "field.audio", "080000_1")]);
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert!(
            !bed.root.join("chronicle/20260806").exists(),
            "a refused request must not create a day directory"
        );
    }

    #[test]
    fn the_segment_is_not_listed_under_its_real_name_while_staged() {
        let bed = Bed::new();
        populated(&bed, "070000_17");
        // After a completed removal the name is back, holding the tombstone.
        let setup = remove(&bed, &[target("20260805", "field.audio", "070000_17")]);
        assert!(
            setup.targets[0].not_removed.is_empty(),
            "setup removal failed"
        );
        let stream = bed.root.join("chronicle/20260805/field.audio");
        let names: Vec<String> = fs::read_dir(&stream)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| !n.ends_with(".lock"))
            .collect();
        assert_eq!(names, vec!["070000_17".to_owned()], "no staged leftovers");
    }

    /// A directory name whose key differs from it round-trips exactly.
    #[test]
    fn a_suffixed_segment_name_is_restored_exactly() {
        let bed = Bed::new();
        populated(&bed, "093000_300_summary");
        let outcome = remove(
            &bed,
            &[target("20260805", "field.audio", "093000_300_summary")],
        );
        assert!(outcome.targets[0].not_removed.is_empty());
        assert!(
            bed.root
                .join("chronicle/20260805/field.audio/093000_300_summary")
                .join(TOMBSTONE_NAME)
                .exists(),
            "the original directory name must come back, not the key"
        );
    }

    // ---- recover ---------------------------------------------------------

    fn recover_all(bed: &Bed) -> Outcome {
        recover(
            &bed.root,
            "2026-08-05T22:00:00Z",
            RemovalReason::OwnerSegmentDelete,
            "sha256:abc",
        )
    }

    /// 🔴 The negative twin, and the most important test here.
    ///
    /// A recovery pass must act only on positive evidence. Case (ii) is the one
    /// that matters: an interrupted raw release leaves exactly what a
    /// "nothing started" recovery row would act on, and acting on it would turn a
    /// lifecycle release into a whole-segment deletion.
    #[test]
    fn recover_touches_nothing_without_a_staged_directory() {
        let bed = Bed::new();
        // (i) an ordinary untouched segment
        let untouched = populated(&bed, "070000_17");
        // (ii) a segment where a raw release was interrupted: raw gone, derived intact
        let released = populated(&bed, "070100_17");
        fs::remove_file(released.join("audio.flac")).unwrap();
        // (iii) a completed removal
        populated(&bed, "070200_17");
        let setup = remove(&bed, &[target("20260805", "field.audio", "070200_17")]);
        assert!(
            setup.targets[0].not_removed.is_empty(),
            "setup removal failed"
        );
        let completed = bed.root.join("chronicle/20260805/field.audio/070200_17");
        let tombstone_before = fs::read(completed.join(TOMBSTONE_NAME)).unwrap();

        let before: Vec<Vec<String>> = [&untouched, &released, &completed]
            .iter()
            .map(|dir| listing(dir))
            .collect();

        // (iv) a POSITIVE CONTROL in the same journal, so a pass that scanned
        // nothing cannot satisfy this test.
        populated(&bed, "070300_17");
        let stream = bed.root.join("chronicle/20260805/field.audio");
        fs::rename(stream.join("070300_17"), stream.join(".removing_070300_17")).unwrap();

        let outcome = recover_all(&bed);

        assert_eq!(
            outcome.targets.len(),
            1,
            "exactly the staged segment was acted on"
        );
        assert_eq!(outcome.targets[0].target.dir, "070300_17");
        assert!(outcome.targets[0].not_removed.is_empty());

        let after: Vec<Vec<String>> = [&untouched, &released, &completed]
            .iter()
            .map(|dir| listing(dir))
            .collect();
        assert_eq!(before, after, "no live segment may be touched");
        assert_eq!(
            fs::read(completed.join(TOMBSTONE_NAME)).unwrap(),
            tombstone_before
        );
    }

    fn listing(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// A live segment holding a tombstone beside media is NOT a recovery trigger.
    ///
    /// Ordinary operation can produce that state, so a pass keyed on it would
    /// re-stage and destroy newly captured media.
    #[test]
    fn a_tombstone_beside_media_is_not_a_recovery_trigger() {
        let bed = Bed::new();
        let segment = populated(&bed, "070000_17");
        fs::write(segment.join(TOMBSTONE_NAME), b"{}").unwrap();
        let before = listing(&segment);
        let outcome = recover_all(&bed);
        assert!(outcome.targets.is_empty());
        assert_eq!(listing(&segment), before);
    }

    /// Recovery resumes from each interrupted staged state.
    #[test]
    fn recover_finishes_a_staged_directory_at_every_stage() {
        // media present, no tombstone -> tombstone then empty then restore
        let bed = Bed::new();
        populated(&bed, "070000_17");
        let stream = bed.root.join("chronicle/20260805/field.audio");
        fs::rename(stream.join("070000_17"), stream.join(".removing_070000_17")).unwrap();
        let outcome = recover_all(&bed);
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(listing(&stream.join("070000_17")), vec![TOMBSTONE_NAME]);

        // only the tombstone -> restore
        let bed = Bed::new();
        let staged = bed.segment("20260805", "field.audio", ".removing_070100_17");
        fs::write(staged.join(TOMBSTONE_NAME), b"{}").unwrap();
        let outcome = recover_all(&bed);
        assert_eq!(outcome.targets.len(), 1);
        let stream = bed.root.join("chronicle/20260805/field.audio");
        assert!(stream.join("070100_17").join(TOMBSTONE_NAME).exists());
        assert!(!stream.join(".removing_070100_17").exists());

        // empty staged -> tombstone then restore
        let bed = Bed::new();
        bed.segment("20260805", "field.audio", ".removing_070200_17");
        let outcome = recover_all(&bed);
        assert_eq!(outcome.targets.len(), 1);
        let stream = bed.root.join("chronicle/20260805/field.audio");
        assert!(stream.join("070200_17").join(TOMBSTONE_NAME).exists());
    }

    /// Recovery refuses a staged directory whose real name is occupied again.
    #[test]
    fn recover_refuses_when_the_live_name_was_taken() {
        let bed = Bed::new();
        let staged = bed.segment("20260805", "field.audio", ".removing_070000_17");
        fs::write(staged.join(TOMBSTONE_NAME), b"{}").unwrap();
        // Something new appeared at the original name.
        let fresh = bed.segment("20260805", "field.audio", "070000_17");
        fs::write(fresh.join("audio.flac"), b"new recording").unwrap();

        let outcome = recover_all(&bed);
        assert_eq!(outcome.targets.len(), 1);
        assert!(outcome.targets[0].removed.is_empty());
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert_eq!(
            fs::read(fresh.join("audio.flac")).unwrap(),
            b"new recording",
            "the new recording must survive untouched"
        );
        assert!(
            staged.join(TOMBSTONE_NAME).exists(),
            "the staged directory is left for inspection, not merged"
        );
    }

    /// A directory this crate could not have staged is left alone.
    #[test]
    fn recover_ignores_a_directory_it_could_not_have_staged() {
        let bed = Bed::new();
        let stray = bed.segment("20260805", "field.audio", ".removing_");
        fs::write(stray.join("something.flac"), b"not ours").unwrap();
        let outcome = recover_all(&bed);
        assert!(outcome.targets.is_empty());
        assert!(stray.join("something.flac").exists());
    }

    #[test]
    fn direct_layout_remove_and_confirmed_absent() {
        let bed = Bed::new();
        let day = "20260805";
        let key = "070000_17";
        let named_stream = "field.audio";

        // Direct segment at chronicle/<day>/<key>
        let direct_dir = bed.root.join(format!("chronicle/{day}/{key}"));
        fs::create_dir_all(&direct_dir).unwrap();
        fs::write(direct_dir.join("audio.flac"), b"direct-flac").unwrap();
        fs::write(direct_dir.join("events.jsonl"), b"direct-events").unwrap();

        // Named sibling segment at chronicle/<day>/<named_stream>/<key>
        let named_dir = bed
            .root
            .join(format!("chronicle/{day}/{named_stream}/{key}"));
        fs::create_dir_all(&named_dir).unwrap();
        fs::write(named_dir.join("audio.flac"), b"named-flac").unwrap();

        let direct_target = Target {
            day: day.to_owned(),
            stream: solstone_core_journal_io::paths::DEFAULT_STREAM.to_owned(),
            dir: key.to_owned(),
        };

        let outcome = remove_segments(
            &bed.root,
            std::slice::from_ref(&direct_target),
            "2026-08-05T12:00:00Z",
            RemovalReason::OwnerSegmentDelete,
            "cid-test",
        );
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed.len(), 2);

        // Tombstone written at chronicle/<day>/<key>/tombstone.json
        let tombstone_path = direct_dir.join(TOMBSTONE_NAME);
        assert!(tombstone_path.is_file());

        // Named sibling untouched
        assert!(named_dir.join("audio.flac").is_file());

        // confirmed_absent returns exactly the direct manifest paths
        let confirmed = confirmed_absent(&bed.root, &direct_target);
        assert_eq!(confirmed.targets.len(), 1);
        let confirmed_paths: Vec<_> = confirmed.targets[0]
            .removed
            .iter()
            .map(|r| r.as_str())
            .collect();
        assert_eq!(
            confirmed_paths,
            vec![
                &format!("chronicle/{day}/{key}/audio.flac")[..],
                &format!("chronicle/{day}/{key}/events.jsonl")[..],
            ]
        );
        assert!(confirmed.targets[0].not_removed.is_empty());
    }

    #[test]
    fn confirmed_absent_foreign_manifest_yields_no_removed() {
        let bed = Bed::new();
        let day = "20260805";
        let key = "070000_17";
        let direct_dir = bed.root.join(format!("chronicle/{day}/{key}"));
        fs::create_dir_all(&direct_dir).unwrap();

        let target = Target {
            day: day.to_owned(),
            stream: solstone_core_journal_io::paths::DEFAULT_STREAM.to_owned(),
            dir: key.to_owned(),
        };

        // Write a tombstone that names a different segment
        let foreign_body = TombstoneBody {
            deleted_at: "2026-08-05T12:00:00Z".to_owned(),
            cid: "cid-test".to_owned(),
            reason: RemovalReason::OwnerSegmentDelete,
            manifest: vec![format!("chronicle/{day}/other_segment/audio.flac")],
        };
        let bytes = tombstone_bytes(&foreign_body).unwrap();
        fs::write(direct_dir.join(TOMBSTONE_NAME), bytes).unwrap();

        let outcome = confirmed_absent(&bed.root, &target);
        assert_eq!(outcome.targets.len(), 1);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());
    }

    #[test]
    fn confirmed_absent_manifest_path_still_existing_is_not_minted() {
        let bed = Bed::new();
        let day = "20260805";
        let key = "070000_17";
        let direct_dir = bed.root.join(format!("chronicle/{day}/{key}"));
        fs::create_dir_all(&direct_dir).unwrap();

        // Write a file that still exists
        fs::write(direct_dir.join("audio.flac"), b"still here").unwrap();

        let target = Target {
            day: day.to_owned(),
            stream: solstone_core_journal_io::paths::DEFAULT_STREAM.to_owned(),
            dir: key.to_owned(),
        };

        let body = TombstoneBody {
            deleted_at: "2026-08-05T12:00:00Z".to_owned(),
            cid: "cid-test".to_owned(),
            reason: RemovalReason::OwnerSegmentDelete,
            manifest: vec![
                format!("chronicle/{day}/{key}/audio.flac"),
                format!("chronicle/{day}/{key}/gone.flac"),
            ],
        };
        let bytes = tombstone_bytes(&body).unwrap();
        fs::write(direct_dir.join(TOMBSTONE_NAME), bytes).unwrap();

        let outcome = confirmed_absent(&bed.root, &target);
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert_eq!(
            outcome.targets[0].removed[0].as_str(),
            format!("chronicle/{day}/{key}/gone.flac")
        );
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert_eq!(
            outcome.targets[0].not_removed[0].entry,
            format!("chronicle/{day}/{key}/audio.flac")
        );
    }

    #[test]
    fn confirmed_absent_no_tombstone_yields_no_removed() {
        let bed = Bed::new();
        let target = Target {
            day: "20260805".to_owned(),
            stream: solstone_core_journal_io::paths::DEFAULT_STREAM.to_owned(),
            dir: "070000_17".to_owned(),
        };
        let outcome = confirmed_absent(&bed.root, &target);
        assert_eq!(outcome.targets.len(), 1);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());
    }

    #[test]
    fn confirmed_absent_refuses_invalid_tombstone_variants() {
        let bed = Bed::new();
        let day = "20260805";
        let key = "070000_17";
        let direct_dir = bed.root.join(format!("chronicle/{day}/{key}"));
        fs::create_dir_all(&direct_dir).unwrap();

        let target = Target {
            day: day.to_owned(),
            stream: solstone_core_journal_io::paths::DEFAULT_STREAM.to_owned(),
            dir: key.to_owned(),
        };

        // 1. Manifest-only object
        fs::write(
            direct_dir.join(TOMBSTONE_NAME),
            format!(r#"{{"manifest":["chronicle/{day}/{key}/audio.flac"]}}"#),
        )
        .unwrap();
        let outcome = confirmed_absent(&bed.root, &target);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());

        // 2. Empty JSON object {}
        fs::write(direct_dir.join(TOMBSTONE_NAME), b"{}").unwrap();
        let outcome = confirmed_absent(&bed.root, &target);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());

        // 3. Empty file
        fs::write(direct_dir.join(TOMBSTONE_NAME), b"").unwrap();
        let outcome = confirmed_absent(&bed.root, &target);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());

        // 4. Malformed JSON
        fs::write(direct_dir.join(TOMBSTONE_NAME), b"not json").unwrap();
        let outcome = confirmed_absent(&bed.root, &target);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());

        // Canonical base body for modifications
        let base_body = TombstoneBody {
            deleted_at: "2026-08-05T12:00:00Z".to_owned(),
            cid: "cid-test".to_owned(),
            reason: RemovalReason::OwnerSegmentDelete,
            manifest: vec![format!("chronicle/{day}/{key}/audio.flac")],
        };
        let canonical_bytes = tombstone_bytes(&base_body).unwrap();

        // 5. manifest_count one off from manifest.len()
        let mut json: Value = serde_json::from_slice(&canonical_bytes).unwrap();
        json["manifest_count"] = Value::from(2);
        fs::write(
            direct_dir.join(TOMBSTONE_NAME),
            serde_json::to_vec(&json).unwrap(),
        )
        .unwrap();
        let outcome = confirmed_absent(&bed.root, &target);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());

        // 6. Required field absent (drop cid)
        let mut json: Value = serde_json::from_slice(&canonical_bytes).unwrap();
        json.as_object_mut().unwrap().remove("cid");
        fs::write(
            direct_dir.join(TOMBSTONE_NAME),
            serde_json::to_vec(&json).unwrap(),
        )
        .unwrap();
        let outcome = confirmed_absent(&bed.root, &target);
        assert!(outcome.targets[0].removed.is_empty());
        assert!(outcome.targets[0].not_removed.is_empty());
    }

    #[test]
    fn confirmed_absent_admits_older_executor_version() {
        let bed = Bed::new();
        let day = "20260805";
        let key = "070000_17";
        let direct_dir = bed.root.join(format!("chronicle/{day}/{key}"));
        fs::create_dir_all(&direct_dir).unwrap();

        let target = Target {
            day: day.to_owned(),
            stream: solstone_core_journal_io::paths::DEFAULT_STREAM.to_owned(),
            dir: key.to_owned(),
        };

        // Write one present file and one absent file
        fs::write(direct_dir.join("present.flac"), b"present bytes").unwrap();

        let base_body = TombstoneBody {
            deleted_at: "2026-08-05T12:00:00Z".to_owned(),
            cid: "cid-test".to_owned(),
            reason: RemovalReason::OwnerSegmentDelete,
            manifest: vec![
                format!("chronicle/{day}/{key}/gone.flac"),
                format!("chronicle/{day}/{key}/present.flac"),
            ],
        };
        let canonical_bytes = tombstone_bytes(&base_body).unwrap();
        let mut json: Value = serde_json::from_slice(&canonical_bytes).unwrap();
        json["executor"]["version"] = Value::from("0.0.0-older");
        fs::write(
            direct_dir.join(TOMBSTONE_NAME),
            serde_json::to_vec(&json).unwrap(),
        )
        .unwrap();

        let outcome = confirmed_absent(&bed.root, &target);
        assert_eq!(outcome.targets.len(), 1);
        assert_eq!(outcome.targets[0].removed.len(), 1);
        assert_eq!(
            outcome.targets[0].removed[0].as_str(),
            format!("chronicle/{day}/{key}/gone.flac")
        );
        assert_eq!(outcome.targets[0].not_removed.len(), 1);
        assert_eq!(
            outcome.targets[0].not_removed[0].entry,
            format!("chronicle/{day}/{key}/present.flac")
        );
    }
}
