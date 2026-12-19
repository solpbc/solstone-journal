// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::collections::HashMap;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::io;
use std::process::Child;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::process::ExitStatus;
use std::time::{Duration, Instant};

#[cfg(any(target_os = "linux", target_os = "macos"))]
use super::super::signal_aware_exit_code;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use super::super::{
    Descendant, InspectResult, InstanceCensus, InstanceVerdict, KILL_REAP_GRACE, ProcessBirth,
    ProcessTreeSnapshot, SystemProcessInstanceSource,
};
use super::super::{
    DescendantObservationFailure, DescendantTerminationOutcome, ProcessInstance,
    ProcessInstanceSource, SignalKind, TerminationError, TerminationEvidence, TerminationOutcome,
};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use super::descendants::{own_pgid, snapshot};

/// Stop an exact, same-UID descendant tree without ever signalling `root`.
///
/// `stop_service` runs after the initial census and before the TERM census so
/// callers can close listeners and drain work while preserving the first
/// provenance observation for their handoff witness.
pub fn terminate_descendants_exact<F>(
    root: ProcessInstance,
    owner_uid: u32,
    timeout: Duration,
    source: &dyn ProcessInstanceSource,
    stop_service: F,
) -> Result<DescendantTerminationOutcome, DescendantObservationFailure>
where
    F: FnOnce(),
{
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        terminate_descendants_exact_with(
            root,
            owner_uid,
            timeout,
            source,
            stop_service,
            |pid, signal| {
                let _ = nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), signal);
            },
        )
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (root, owner_uid, timeout, source);
        stop_service();
        Err(DescendantObservationFailure::CensusIncomplete)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn terminate_descendants_exact_with<F, S>(
    root: ProcessInstance,
    owner_uid: u32,
    timeout: Duration,
    source: &dyn ProcessInstanceSource,
    stop_service: F,
    mut signal: S,
) -> Result<DescendantTerminationOutcome, DescendantObservationFailure>
where
    F: FnOnce(),
    S: FnMut(i32, nix::sys::signal::Signal),
{
    let initial = exact_descendant_tree(root, owner_uid, source)?;
    let mut owned = Vec::new();
    remember_descendants(&mut owned, &initial)?;
    stop_service();

    let before_term = exact_descendant_tree(root, owner_uid, source)?;
    remember_descendants(&mut owned, &before_term)?;
    signal_tracked_descendants(
        &owned,
        owner_uid,
        source,
        SignalKind::Terminate,
        &mut signal,
    )?;

    // While the root remains live this second complete census is mandatory: a
    // child forked while a direct parent was receiving TERM remains in the
    // owned set for the escalation pass.
    match exact_descendant_tree(root, owner_uid, source) {
        Ok(after_term) => remember_descendants(&mut owned, &after_term)?,
        Err(error) if root_disappeared(error, root, source) => {
            // A shell-style service root can exit as soon as one child accepts
            // TERM while another inherited the ignored signal. The complete
            // pre-TERM census is still authoritative: prove all of its exact
            // descendants gone, escalating the survivors, before succeeding.
            return finish_tracked_after_root_exit(&owned, owner_uid, source, &mut signal);
        }
        Err(error) => return Err(error),
    }
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if tracked_descendants_are_gone(&owned, owner_uid, source)? {
            return Ok(DescendantTerminationOutcome::Graceful);
        }
        std::thread::sleep(Duration::from_millis(10));
        match exact_descendant_tree(root, owner_uid, source) {
            Ok(tree) => remember_descendants(&mut owned, &tree)?,
            Err(error) if root_disappeared(error, root, source) => {
                return finish_tracked_after_root_exit(&owned, owner_uid, source, &mut signal);
            }
            Err(error) => return Err(error),
        }
    }
    if tracked_descendants_are_gone(&owned, owner_uid, source)? {
        return Ok(DescendantTerminationOutcome::Graceful);
    }

    signal_tracked_descendants(&owned, owner_uid, source, SignalKind::Kill, &mut signal)?;
    let kill_deadline = Instant::now() + KILL_REAP_GRACE;
    loop {
        match exact_descendant_tree(root, owner_uid, source) {
            Ok(tree) => remember_descendants(&mut owned, &tree)?,
            Err(error) if root_disappeared(error, root, source) => {
                return finish_tracked_after_root_exit(&owned, owner_uid, source, &mut signal);
            }
            Err(error) => return Err(error),
        }
        if tracked_descendants_are_gone(&owned, owner_uid, source)? {
            return Ok(DescendantTerminationOutcome::EscalatedAndReaped);
        }
        if Instant::now() >= kill_deadline {
            return Err(DescendantObservationFailure::Stale);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn root_disappeared(
    error: DescendantObservationFailure,
    root: ProcessInstance,
    source: &dyn ProcessInstanceSource,
) -> bool {
    matches!(
        error,
        DescendantObservationFailure::RootNotSameOrExited
            | DescendantObservationFailure::Missing
            | DescendantObservationFailure::CensusIncomplete
    ) && matches!(source.observe(&root), InstanceVerdict::NotSameOrExited)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn finish_tracked_after_root_exit<S>(
    owned: &[TrackedDescendant],
    owner_uid: u32,
    source: &dyn ProcessInstanceSource,
    signal: &mut S,
) -> Result<DescendantTerminationOutcome, DescendantObservationFailure>
where
    S: FnMut(i32, nix::sys::signal::Signal),
{
    if tracked_descendants_are_gone(owned, owner_uid, source)? {
        return Ok(DescendantTerminationOutcome::Graceful);
    }
    signal_tracked_descendants(owned, owner_uid, source, SignalKind::Kill, signal)?;
    let deadline = Instant::now() + KILL_REAP_GRACE;
    loop {
        if tracked_descendants_are_gone(owned, owner_uid, source)? {
            return Ok(DescendantTerminationOutcome::EscalatedAndReaped);
        }
        if Instant::now() >= deadline {
            return Err(DescendantObservationFailure::Stale);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn exact_descendant_tree(
    root: ProcessInstance,
    owner_uid: u32,
    source: &dyn ProcessInstanceSource,
) -> Result<ProcessTreeSnapshot, DescendantObservationFailure> {
    match source.inspect(root.pid) {
        InspectResult::Absent => return Err(DescendantObservationFailure::RootNotSameOrExited),
        InspectResult::Unverifiable => return Err(DescendantObservationFailure::RootUnverifiable),
        InspectResult::Present { instance, .. } if instance != root => {
            return Err(DescendantObservationFailure::RootNotSameOrExited);
        }
        InspectResult::Present { uid, .. } if uid != owner_uid => {
            return Err(DescendantObservationFailure::WrongUid);
        }
        InspectResult::Present { .. } => {}
    }
    let rows = match source.census_tree(root.pid, None) {
        InstanceCensus::Complete(rows) => rows,
        InstanceCensus::Incomplete(_) => {
            return Err(DescendantObservationFailure::CensusIncomplete);
        }
    };
    let Some(census_root) = rows.iter().find(|row| row.instance.pid == root.pid) else {
        return Err(DescendantObservationFailure::Missing);
    };
    if census_root.instance != root {
        return Err(DescendantObservationFailure::RootNotSameOrExited);
    }
    if census_root.uid != owner_uid {
        return Err(DescendantObservationFailure::WrongUid);
    }
    super::descendants::tree_from_census(
        i32::try_from(root.pid).map_err(|_| DescendantObservationFailure::Missing)?,
        &rows,
    )
    .map_err(|_| DescendantObservationFailure::Missing)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[derive(Clone, Copy)]
struct TrackedDescendant {
    descendant: Descendant,
    birth: ProcessBirth,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn remember_descendants(
    owned: &mut Vec<TrackedDescendant>,
    tree: &ProcessTreeSnapshot,
) -> Result<(), DescendantObservationFailure> {
    for descendant in &tree.descendants {
        let birth = tree
            .descendant_births
            .get(&descendant.pid)
            .copied()
            .ok_or(DescendantObservationFailure::Missing)?;
        if let Some(existing) = owned
            .iter()
            .find(|existing| existing.descendant.pid == descendant.pid)
        {
            if existing.birth != birth {
                return Err(DescendantObservationFailure::Reused);
            }
            if existing.descendant.uid != descendant.uid {
                return Err(DescendantObservationFailure::WrongUid);
            }
            continue;
        }
        owned.push(TrackedDescendant {
            descendant: *descendant,
            birth,
        });
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn signal_tracked_descendants<S>(
    owned: &[TrackedDescendant],
    owner_uid: u32,
    source: &dyn ProcessInstanceSource,
    kind: SignalKind,
    signal: &mut S,
) -> Result<(), DescendantObservationFailure>
where
    S: FnMut(i32, nix::sys::signal::Signal),
{
    for tracked in owned {
        match revalidate_descendant(*tracked, owner_uid, source)? {
            DescendantLiveness::Gone => {}
            DescendantLiveness::Live => signal(tracked.descendant.pid, nix_signal(kind)),
        }
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn tracked_descendants_are_gone(
    owned: &[TrackedDescendant],
    owner_uid: u32,
    source: &dyn ProcessInstanceSource,
) -> Result<bool, DescendantObservationFailure> {
    for tracked in owned {
        if matches!(
            revalidate_descendant(*tracked, owner_uid, source)?,
            DescendantLiveness::Live
        ) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
enum DescendantLiveness {
    Gone,
    Live,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn revalidate_descendant(
    tracked: TrackedDescendant,
    owner_uid: u32,
    source: &dyn ProcessInstanceSource,
) -> Result<DescendantLiveness, DescendantObservationFailure> {
    let pid =
        u32::try_from(tracked.descendant.pid).map_err(|_| DescendantObservationFailure::Missing)?;
    match source.inspect(pid) {
        InspectResult::Absent => Ok(DescendantLiveness::Gone),
        InspectResult::Unverifiable => Err(DescendantObservationFailure::Unverifiable),
        InspectResult::Present { instance, uid, .. } => {
            if instance.birth != tracked.birth {
                return Err(DescendantObservationFailure::Reused);
            }
            if uid != owner_uid || uid != tracked.descendant.uid {
                return Err(DescendantObservationFailure::WrongUid);
            }
            Ok(DescendantLiveness::Live)
        }
    }
}

/// Snapshot before every signal so escaped descendants retain direct PID targets.
pub fn terminate(
    child: &mut Child,
    timeout: Duration,
) -> Result<TerminationOutcome, TerminationError> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        terminate_unix(child, timeout)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        terminate_without_descendant_coverage(child, timeout)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn retained_snapshot(
    parent_pid: i32,
    source: &dyn ProcessInstanceSource,
    deadline: Option<Instant>,
) -> Option<ProcessTreeSnapshot> {
    snapshot(parent_pid, source, deadline).ok()
}

/// Finish only members observed while the rejected leader still pinned
/// its group. After the reap, the numeric group ID is no longer authority.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn finish_rejected_group(
    leader: u32,
    group: InstanceCensus,
) -> Result<(), TerminationError> {
    let source = &SystemProcessInstanceSource;
    let complete = matches!(group, InstanceCensus::Complete(_));
    let (InstanceCensus::Complete(rows) | InstanceCensus::Incomplete(rows)) = group;
    let mut births = HashMap::new();
    let mut members = Vec::new();
    for row in rows {
        if row.instance.pid != leader && row.pgid == leader as i32 {
            let pid = row.instance.pid as i32;
            births.insert(pid, row.instance.birth);
            members.push(Descendant {
                pid,
                ppid: row.ppid as i32,
                pgid: Some(row.pgid),
                uid: row.uid,
            });
        }
    }
    let guard = SignalGuard::current();
    let mut remaining = live_descendants(&members, source);
    for kind in [SignalKind::Terminate, SignalKind::Kill] {
        if remaining.is_empty() {
            break;
        }
        let (confirmed, _) = select_confirmed_descendants(&remaining, &births, source);
        signal_descendants(&confirmed, kind, &guard);
        remaining = wait_for_descendants(&remaining, Instant::now() + KILL_REAP_GRACE, source);
    }
    // A member can fork during shutdown. Observe the numeric group again
    // only to withhold discharge, never to authorize another signal.
    let empty = matches!(
        source.census_group(leader as i32, Some(Instant::now() + KILL_REAP_GRACE)),
        InstanceCensus::Complete(rows) if rows.is_empty()
    );
    if !complete || !remaining.is_empty() || !empty {
        return Err(TerminationError::ProcessTreeNotReaped {
            reason: "cleanup_unproven",
            survivors: remaining,
        });
    }
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(super) fn finish_rejected_group(
    _leader: u32,
    _group: super::super::InstanceCensus,
) -> Result<(), TerminationError> {
    Err(TerminationError::DescendantCoverageUnavailable)
}

/// Terminate one birth-bound child tree without process-group fallback.
///
/// Every mutation is preceded by a fresh identity observation. A caller that
/// cannot prove the remembered parent still names the target must not signal.
pub fn terminate_exact_instance(
    child: &mut Child,
    expected: ProcessInstance,
    timeout: Duration,
    source: &dyn ProcessInstanceSource,
) -> Result<TerminationOutcome, TerminationError> {
    terminate_exact_instance_with_snapshot(child, expected, timeout, source).result
}

pub(crate) fn terminate_exact_instance_with_snapshot(
    child: &mut Child,
    expected: ProcessInstance,
    timeout: Duration,
    source: &dyn ProcessInstanceSource,
) -> TerminationEvidence {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        terminate_exact_unix(child, expected, timeout, source)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (expected, source);
        TerminationEvidence {
            result: terminate_without_descendant_coverage(child, timeout),
            snapshot: None,
        }
    }
}

/// Terminate one birth-bound child tree without waiting beyond `deadline`.
///
/// As with [`terminate_exact_instance`], every signal remains guarded by a
/// fresh exact-instance observation. A deadline expiry reports the existing
/// forced-shutdown error rather than widening authority to a replacement.
#[allow(dead_code)]
pub(crate) fn terminate_exact_instance_until(
    child: &mut Child,
    expected: ProcessInstance,
    deadline: Instant,
    source: &dyn ProcessInstanceSource,
) -> Result<TerminationOutcome, TerminationError> {
    terminate_exact_instance_until_with_snapshot(child, expected, deadline, source).result
}

pub(crate) fn terminate_exact_instance_until_with_snapshot(
    child: &mut Child,
    expected: ProcessInstance,
    deadline: Instant,
    source: &dyn ProcessInstanceSource,
) -> TerminationEvidence {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        terminate_exact_unix_until(child, expected, deadline, source)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (child, expected, deadline, source);
        TerminationEvidence {
            result: Err(TerminationError::DescendantCoverageUnavailable),
            snapshot: None,
        }
    }
}

/// Send a direct signal only after revalidating the exact remembered process.
pub fn signal_exact_instance(
    expected: ProcessInstance,
    signal: SignalKind,
    source: &dyn ProcessInstanceSource,
) -> Result<(), TerminationError> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let guard = SignalGuard::current();
        signal_parent_exact(expected, nix_signal(signal), &guard, source)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (expected, signal, source);
        Err(TerminationError::DescendantCoverageUnavailable)
    }
}

/// Report a managed child that is already gone as the exit it is, not as a
/// termination failure.
///
/// A managed child is routinely gone before termination even runs. systemd's
/// `KillMode=control-group` — what `solstone.service` ships — SIGTERMs every
/// process in the unit's cgroup, and the supervisor's parent-loss handshake
/// separately asks children to retire and waits for their acknowledgement. Both
/// happen before the shutdown loop reaches `terminate_exact`.
///
/// At that moment the exit is unreaped, so the child is a zombie — and the
/// census drops zombies (`inspect_from_linux_stat` maps state `Z` to `Absent`,
/// which `census_linux` discards). `snapshot` then cannot find the managed
/// parent in its own census and fails with "managed parent not found", which
/// the exact-termination paths turned into
/// `ProcessTreeNotReaped { reason: "cleanup_unproven", survivors: [] }`.
///
/// That is a false negative, and the empty survivor list is its own tell: the
/// error claimed a tree was not reaped while simultaneously proving nothing
/// survived. The perverse part is that the better shutdown worked, the louder
/// it reported failure — on an owner's journal every clean stop logged
/// `failed to terminate {cortex,sense,convey} during shutdown`.
///
/// Checking for the exit first matches `ManagedProcess::exact_exited_outcome`,
/// which already reports exactly this condition as `Graceful`; the exact paths
/// simply never asked. ⚠ No verification is weakened — a child that is still
/// alive takes the full snapshot/signal/verify path unchanged, and the previous
/// behaviour performed no descendant cleanup on this branch either (it returned
/// before sending any signal), so none is lost here.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn already_exited_outcome(child: &mut Child) -> io::Result<Option<TerminationOutcome>> {
    Ok(child
        .try_wait()?
        .map(|status| TerminationOutcome::Graceful {
            exit_code: Some(signal_aware_exit_code(&status)),
        }))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn terminate_exact_unix(
    child: &mut Child,
    expected: ProcessInstance,
    timeout: Duration,
    source: &dyn ProcessInstanceSource,
) -> TerminationEvidence {
    let parent_pid =
        match i32::try_from(expected.pid).map_err(|_| io::Error::other("invalid child pid")) {
            Ok(pid) => pid,
            Err(err) => {
                return TerminationEvidence {
                    result: Err(TerminationError::Io(err)),
                    snapshot: None,
                };
            }
        };
    if i32::try_from(child.id()).ok() != Some(parent_pid) {
        return TerminationEvidence {
            result: Err(TerminationError::ExactInstanceUnavailable),
            snapshot: None,
        };
    }
    match already_exited_outcome(child) {
        Ok(Some(outcome)) => {
            return TerminationEvidence {
                result: Ok(outcome),
                snapshot: None,
            };
        }
        Err(err) => {
            return TerminationEvidence {
                result: Err(TerminationError::Io(err)),
                snapshot: None,
            };
        }
        Ok(None) => {}
    }
    let deadline = Instant::now() + timeout;
    let evidence_snapshot = retained_snapshot(parent_pid, source, Some(deadline));
    let snapshot_uncertain = evidence_snapshot.is_none();
    let tree = evidence_snapshot.clone().unwrap_or(ProcessTreeSnapshot {
        parent_pid,
        parent_pgid: None,
        descendants: Vec::new(),
        descendant_births: HashMap::new(),
    });
    let guard = SignalGuard::current();
    if let Err(err) = signal_tree_exact(
        child,
        &tree,
        expected,
        SignalKind::Terminate,
        &guard,
        source,
        deadline,
    ) {
        return TerminationEvidence {
            result: Err(err),
            snapshot: evidence_snapshot,
        };
    }
    let parent_exit = match wait_for_child(child, deadline) {
        Ok(exit) => exit,
        Err(err) => {
            return TerminationEvidence {
                result: Err(TerminationError::Io(err)),
                snapshot: evidence_snapshot,
            };
        }
    };
    let Some(parent_exit) = parent_exit else {
        let _ = signal_tree_exact(
            child,
            &tree,
            expected,
            SignalKind::Kill,
            &guard,
            source,
            deadline,
        );
        let _ = wait_for_child(child, Instant::now() + KILL_REAP_GRACE);
        let _ = wait_for_descendants(&tree.descendants, Instant::now() + KILL_REAP_GRACE, source);
        return TerminationEvidence {
            result: Err(TerminationError::ParentGraceTimeout),
            snapshot: evidence_snapshot,
        };
    };
    let exit_code = Some(signal_aware_exit_code(&parent_exit));
    if snapshot_uncertain {
        return TerminationEvidence {
            result: Err(TerminationError::ProcessTreeNotReaped {
                reason: "cleanup_unproven",
                survivors: Vec::new(),
            }),
            snapshot: None,
        };
    }
    let survivors = wait_for_descendants(&tree.descendants, deadline, source);
    if survivors.is_empty() {
        return TerminationEvidence {
            result: Ok(TerminationOutcome::Graceful { exit_code }),
            snapshot: evidence_snapshot,
        };
    }
    let (confirmed, unproven) =
        select_confirmed_descendants(&survivors, &tree.descendant_births, source);
    if !unproven.is_empty() {
        return TerminationEvidence {
            result: Err(TerminationError::ProcessTreeNotReaped {
                reason: "cleanup_unproven",
                survivors: unproven,
            }),
            snapshot: evidence_snapshot,
        };
    }
    signal_descendants(&confirmed, SignalKind::Kill, &guard);
    let leftover = wait_for_descendants(&confirmed, Instant::now() + KILL_REAP_GRACE, source);
    if leftover.is_empty() {
        TerminationEvidence {
            result: Ok(TerminationOutcome::EscalatedAndReaped { exit_code }),
            snapshot: evidence_snapshot,
        }
    } else {
        TerminationEvidence {
            result: Err(TerminationError::ProcessTreeNotReaped {
                reason: "survived_sigkill",
                survivors: leftover,
            }),
            snapshot: evidence_snapshot,
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn terminate_exact_unix_until(
    child: &mut Child,
    expected: ProcessInstance,
    deadline: Instant,
    source: &dyn ProcessInstanceSource,
) -> TerminationEvidence {
    match already_exited_outcome(child) {
        Ok(Some(outcome)) => {
            return TerminationEvidence {
                result: Ok(outcome),
                snapshot: None,
            };
        }
        Err(err) => {
            return TerminationEvidence {
                result: Err(TerminationError::Io(err)),
                snapshot: None,
            };
        }
        Ok(None) => {}
    }
    if Instant::now() >= deadline {
        return TerminationEvidence {
            result: Err(TerminationError::ParentGraceTimeout),
            snapshot: None,
        };
    }
    let parent_pid =
        match i32::try_from(expected.pid).map_err(|_| io::Error::other("invalid child pid")) {
            Ok(pid) => pid,
            Err(err) => {
                return TerminationEvidence {
                    result: Err(TerminationError::Io(err)),
                    snapshot: None,
                };
            }
        };
    if i32::try_from(child.id()).ok() != Some(parent_pid) {
        return TerminationEvidence {
            result: Err(TerminationError::ExactInstanceUnavailable),
            snapshot: None,
        };
    }
    let evidence_snapshot = retained_snapshot(parent_pid, source, Some(deadline));
    let tree = match &evidence_snapshot {
        Some(tree) => tree.clone(),
        None => {
            return TerminationEvidence {
                result: Err(TerminationError::ProcessTreeNotReaped {
                    reason: "cleanup_unproven",
                    survivors: Vec::new(),
                }),
                snapshot: None,
            };
        }
    };
    let guard = SignalGuard::current();
    if let Err(err) = signal_tree_exact(
        child,
        &tree,
        expected,
        SignalKind::Terminate,
        &guard,
        source,
        deadline,
    ) {
        return TerminationEvidence {
            result: Err(err),
            snapshot: evidence_snapshot,
        };
    }
    let parent_exit = match wait_for_child(child, deadline) {
        Ok(exit) => exit,
        Err(err) => {
            return TerminationEvidence {
                result: Err(TerminationError::Io(err)),
                snapshot: evidence_snapshot,
            };
        }
    };
    let Some(parent_exit) = parent_exit else {
        let _ = signal_tree_exact(
            child,
            &tree,
            expected,
            SignalKind::Kill,
            &guard,
            source,
            deadline,
        );
        let _ = wait_for_child(child, deadline);
        let _ = wait_for_descendants(&tree.descendants, deadline, source);
        return TerminationEvidence {
            result: Err(TerminationError::ParentGraceTimeout),
            snapshot: evidence_snapshot,
        };
    };
    let exit_code = Some(signal_aware_exit_code(&parent_exit));
    let survivors = wait_for_descendants(&tree.descendants, deadline, source);
    if survivors.is_empty() {
        return TerminationEvidence {
            result: Ok(TerminationOutcome::Graceful { exit_code }),
            snapshot: evidence_snapshot,
        };
    }
    let (confirmed, unproven) =
        select_confirmed_descendants(&survivors, &tree.descendant_births, source);
    if !unproven.is_empty() {
        return TerminationEvidence {
            result: Err(TerminationError::ProcessTreeNotReaped {
                reason: "cleanup_unproven",
                survivors: unproven,
            }),
            snapshot: evidence_snapshot,
        };
    }
    signal_descendants(&confirmed, SignalKind::Kill, &guard);
    let leftover = wait_for_descendants(&confirmed, deadline, source);
    if leftover.is_empty() {
        TerminationEvidence {
            result: Ok(TerminationOutcome::EscalatedAndReaped { exit_code }),
            snapshot: evidence_snapshot,
        }
    } else {
        TerminationEvidence {
            result: Err(TerminationError::ProcessTreeNotReaped {
                reason: "survived_sigkill",
                survivors: leftover,
            }),
            snapshot: evidence_snapshot,
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn terminate_unix(
    child: &mut Child,
    timeout: Duration,
) -> Result<TerminationOutcome, TerminationError> {
    let parent_pid =
        i32::try_from(child.id()).map_err(|_| io::Error::other("invalid child pid"))?;
    // Same class as the exact paths, and here it also removes a signal hazard:
    // on a failed snapshot this path falls back to a degenerate tree whose pgid
    // is the parent pid, then signals the whole group. If the child is already
    // gone, that group may have been reused by an unrelated process.
    if let Some(outcome) = already_exited_outcome(child)? {
        return Ok(outcome);
    }
    let source = SystemProcessInstanceSource;
    let snapshot_result = snapshot(parent_pid, &source, None);
    let snapshot_uncertain = snapshot_result.is_err();
    let tree = snapshot_result.unwrap_or(ProcessTreeSnapshot {
        parent_pid,
        parent_pgid: Some(parent_pid),
        descendants: Vec::new(),
        descendant_births: HashMap::new(),
    });
    let guard = SignalGuard::current();

    // Parent PID, parent PGID, and confirmed descendant PIDs.
    signal_tree(&tree, SignalKind::Terminate, &guard, &source);
    let deadline = Instant::now() + timeout;
    let parent_exit = wait_for_child(child, deadline)?;
    let Some(parent_exit) = parent_exit else {
        signal_tree(&tree, SignalKind::Kill, &guard, &source);
        let _ = wait_for_child(child, Instant::now() + KILL_REAP_GRACE)?;
        let _ = wait_for_descendants(&tree.descendants, Instant::now() + KILL_REAP_GRACE, &source);
        // Preserve Python: a missed graceful parent deadline remains distinct.
        return Err(TerminationError::ParentGraceTimeout);
    };
    let parent_exit_code = Some(signal_aware_exit_code(&parent_exit));

    if snapshot_uncertain {
        return Err(TerminationError::ProcessTreeNotReaped {
            reason: "cleanup_unproven",
            survivors: Vec::new(),
        });
    }

    let survivors = wait_for_descendants(&tree.descendants, deadline, &source);
    if survivors.is_empty() {
        return Ok(TerminationOutcome::Graceful {
            exit_code: parent_exit_code,
        });
    }

    let (confirmed, unproven) =
        select_confirmed_descendants(&survivors, &tree.descendant_births, &source);
    if !confirmed.is_empty() {
        signal_descendants(&confirmed, SignalKind::Kill, &guard);
    }
    let leftover = wait_for_descendants(&confirmed, Instant::now() + KILL_REAP_GRACE, &source);
    if !unproven.is_empty() {
        let mut reported = unproven;
        reported.extend(leftover);
        return Err(TerminationError::ProcessTreeNotReaped {
            reason: "cleanup_unproven",
            survivors: reported,
        });
    }
    if leftover.is_empty() {
        Ok(TerminationOutcome::EscalatedAndReaped {
            exit_code: parent_exit_code,
        })
    } else {
        Err(TerminationError::ProcessTreeNotReaped {
            reason: "survived_sigkill",
            survivors: leftover,
        })
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn terminate_without_descendant_coverage(
    child: &mut Child,
    _timeout: Duration,
) -> Result<TerminationOutcome, TerminationError> {
    child.kill()?;
    let _ = child.wait()?;
    Err(TerminationError::DescendantCoverageUnavailable)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn wait_for_child(child: &mut Child, deadline: Instant) -> io::Result<Option<ExitStatus>> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= deadline {
            return Ok(None);
        }
        std::thread::sleep(
            Duration::from_millis(10).min(deadline.saturating_duration_since(Instant::now())),
        );
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn wait_for_descendants(
    descendants: &[Descendant],
    deadline: Instant,
    source: &dyn ProcessInstanceSource,
) -> Vec<Descendant> {
    let mut survivors = live_descendants(descendants, source);
    while !survivors.is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
        survivors = live_descendants(descendants, source);
    }
    survivors
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn live_descendants(
    descendants: &[Descendant],
    source: &dyn ProcessInstanceSource,
) -> Vec<Descendant> {
    descendants
        .iter()
        .copied()
        .filter(|descendant| descendant_present(descendant.pid, source))
        .collect()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn descendant_present(pid: i32, source: &dyn ProcessInstanceSource) -> bool {
    u32::try_from(pid).is_ok_and(|pid| !matches!(source.inspect(pid), InspectResult::Absent))
}

/// Shared same-birth gate behind all three `terminate_unix` signal sites
/// (initial TERM, parent-grace-timeout KILL, survivor KILL). Takes no
/// `SignalKind`, so one test suite covers every site that calls it.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn select_confirmed_descendants(
    survivors: &[Descendant],
    births: &HashMap<i32, ProcessBirth>,
    source: &dyn ProcessInstanceSource,
) -> (Vec<Descendant>, Vec<Descendant>) {
    let mut confirmed = Vec::new();
    let mut unproven = Vec::new();
    for survivor in survivors {
        let Some(pid) = u32::try_from(survivor.pid).ok() else {
            unproven.push(*survivor);
            continue;
        };
        let Some(birth) = births.get(&survivor.pid).copied() else {
            unproven.push(*survivor);
            continue;
        };
        match source.observe(&ProcessInstance { pid, birth }) {
            InstanceVerdict::SameLive { .. } => confirmed.push(*survivor),
            InstanceVerdict::NotSameOrExited | InstanceVerdict::Unverifiable => {
                unproven.push(*survivor);
            }
        }
    }
    (confirmed, unproven)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[derive(Debug, Clone, Copy)]
struct SignalGuard {
    own_pid: i32,
    own_pgid: Option<i32>,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl SignalGuard {
    fn current() -> Self {
        Self {
            own_pid: i32::try_from(std::process::id()).unwrap_or(i32::MAX),
            own_pgid: own_pgid(),
        }
    }

    fn permits_pid(self, pid: i32) -> bool {
        pid > 1 && pid != self.own_pid
    }

    fn permits_pgid(self, pgid: i32) -> bool {
        pgid > 1 && pgid != self.own_pid && self.own_pgid.is_some_and(|own| pgid != own)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn signal_tree(
    tree: &ProcessTreeSnapshot,
    kind: SignalKind,
    guard: &SignalGuard,
    source: &dyn ProcessInstanceSource,
) {
    signal_pid_guarded(tree.parent_pid, kind, guard);
    if let Some(pgid) = tree.parent_pgid {
        signal_pgid(pgid, kind, guard);
    }
    let (confirmed, _unproven) =
        select_confirmed_descendants(&tree.descendants, &tree.descendant_births, source);
    // Sites 1/2 have no payload-carrying error to report unproven through;
    // site 3 re-derives the authoritative unproven set later.
    signal_descendants(&confirmed, kind, guard);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn signal_tree_exact(
    child: &mut Child,
    tree: &ProcessTreeSnapshot,
    expected: ProcessInstance,
    kind: SignalKind,
    guard: &SignalGuard,
    source: &dyn ProcessInstanceSource,
    deadline: Instant,
) -> Result<(), TerminationError> {
    let (mut confirmed, unproven) =
        select_confirmed_descendants(&tree.descendants, &tree.descendant_births, source);
    if !unproven.is_empty() {
        return Err(TerminationError::ProcessTreeNotReaped {
            reason: "cleanup_unproven",
            survivors: unproven,
        });
    }
    let signal = nix_signal(kind);
    if let Err(error) = signal_parent_exact(expected, signal, guard, source) {
        // Exit can race the census. Only the owned Child's wait status proves
        // that no parent signal is needed; an absent/unverifiable PID alone
        // cannot do so. Known descendants still require cleanup below.
        if !matches!(
            &error,
            TerminationError::ProcessTreeNotReaped {
                reason: "parent_unproven",
                ..
            }
        ) {
            return Err(error);
        }
        let until = if source.inspect(expected.pid) == InspectResult::Absent {
            deadline.min(Instant::now() + Duration::from_secs(1))
        } else {
            Instant::now()
        };
        if wait_for_child(child, until)?.is_none() {
            return Err(error);
        }
        // The census predates the wait. Never signal a PID on that old proof.
        let live = live_descendants(&confirmed, source);
        let (current, unproven) =
            select_confirmed_descendants(&live, &tree.descendant_births, source);
        if !unproven.is_empty() {
            return Err(TerminationError::ProcessTreeNotReaped {
                reason: "cleanup_unproven",
                survivors: unproven,
            });
        }
        confirmed = current;
    }
    signal_descendants(&confirmed, kind, guard);
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn signal_parent_exact(
    expected: ProcessInstance,
    signal: nix::sys::signal::Signal,
    guard: &SignalGuard,
    source: &dyn ProcessInstanceSource,
) -> Result<(), TerminationError> {
    if !matches!(source.observe(&expected), InstanceVerdict::SameLive { .. }) {
        return Err(TerminationError::ProcessTreeNotReaped {
            reason: "parent_unproven",
            survivors: Vec::new(),
        });
    }
    let pid = i32::try_from(expected.pid).map_err(|_| io::Error::other("invalid child pid"))?;
    if guard.permits_pid(pid) {
        let _ = nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), signal);
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn signal_descendants(descendants: &[Descendant], kind: SignalKind, guard: &SignalGuard) {
    for descendant in descendants {
        signal_pid_guarded(descendant.pid, kind, guard);
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn signal_pid_guarded(pid: i32, kind: SignalKind, guard: &SignalGuard) {
    if !guard.permits_pid(pid) {
        return;
    }
    let _ = nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), nix_signal(kind));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn signal_pgid(pgid: i32, kind: SignalKind, guard: &SignalGuard) {
    if !guard.permits_pgid(pgid) {
        return;
    }
    let _ = nix::sys::signal::killpg(nix::unistd::Pid::from_raw(pgid), nix_signal(kind));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn nix_signal(kind: SignalKind) -> nix::sys::signal::Signal {
    match kind {
        SignalKind::Terminate => nix::sys::signal::Signal::SIGTERM,
        SignalKind::Kill => nix::sys::signal::Signal::SIGKILL,
    }
}

/// Signal one already-identified process without taking ownership of a child.
///
/// Lifecycle orphan cleanup owns candidate selection and deliberately uses this
/// narrow crate-private seam rather than widening the public process API.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn signal_pid(pid: i32, signal: nix::sys::signal::Signal) -> nix::Result<()> {
    nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), signal)
}

#[cfg(test)]
mod tests {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    use super::super::super::{CensusRow, ExecutionState, InstanceCensus};
    use super::*;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    use std::collections::HashMap;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    use std::collections::VecDeque;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    use std::sync::Mutex;

    #[test]
    fn ac15_signal_guard_never_targets_the_caller_or_its_process_group() {
        let guard = SignalGuard::current();
        assert!(!guard.permits_pid(0));
        assert!(!guard.permits_pid(1));
        assert!(!guard.permits_pid(guard.own_pid));
        assert!(guard.permits_pid(guard.own_pid.saturating_add(10_000)));

        assert!(!guard.permits_pgid(0));
        assert!(!guard.permits_pgid(1));
        if let Some(own_pgid) = guard.own_pgid {
            assert!(!guard.permits_pgid(own_pgid));
        }
        assert!(guard.permits_pgid(guard.own_pid.saturating_add(10_000)));
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    struct FakeSource {
        result: InspectResult,
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    impl ProcessInstanceSource for FakeSource {
        fn inspect(&self, _pid: u32) -> InspectResult {
            self.result
        }

        fn census(&self) -> InstanceCensus {
            InstanceCensus::Incomplete(Vec::new())
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    struct SequenceSource {
        inspections: Mutex<VecDeque<InspectResult>>,
        censuses: Mutex<VecDeque<InstanceCensus>>,
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    impl ProcessInstanceSource for SequenceSource {
        fn inspect(&self, _pid: u32) -> InspectResult {
            self.inspections
                .lock()
                .expect("inspection queue")
                .pop_front()
                .unwrap_or(InspectResult::Unverifiable)
        }

        fn census(&self) -> InstanceCensus {
            self.censuses
                .lock()
                .expect("census queue")
                .pop_front()
                .unwrap_or(InstanceCensus::Incomplete(Vec::new()))
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn exact(pid: u32, birth: u64, ppid: u32, uid: u32) -> InspectResult {
        InspectResult::Present {
            instance: ProcessInstance {
                pid,
                birth: ProcessBirth::linux(birth, 1, 100),
            },
            uid,
            execution: ExecutionState::Running,
            ppid: Some(ppid),
            pgid: Some(i32::try_from(pid).expect("synthetic PID fits")),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn row(pid: u32, birth: u64, ppid: u32, uid: u32) -> CensusRow {
        CensusRow {
            instance: ProcessInstance {
                pid,
                birth: ProcessBirth::linux(birth, 1, 100),
            },
            uid,
            ppid,
            pgid: i32::try_from(pid).expect("synthetic PID fits"),
            execution: ExecutionState::Running,
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn root() -> ProcessInstance {
        ProcessInstance {
            pid: 10,
            birth: ProcessBirth::linux(1, 1, 100),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn exact_descendant_cleanup_catches_a_child_added_between_the_recensuses() {
        let source = SequenceSource {
            inspections: Mutex::new(VecDeque::from([
                exact(10, 1, 1, 501),
                exact(10, 1, 1, 501),
                exact(20, 2, 10, 501),
                exact(10, 1, 1, 501),
                exact(20, 2, 10, 501),
                exact(20, 2, 10, 501),
                exact(21, 3, 20, 501),
                exact(10, 1, 1, 501),
                InspectResult::Absent,
                InspectResult::Absent,
            ])),
            censuses: Mutex::new(VecDeque::from([
                InstanceCensus::Complete(vec![row(10, 1, 1, 501), row(20, 2, 10, 501)]),
                InstanceCensus::Complete(vec![row(10, 1, 1, 501), row(20, 2, 10, 501)]),
                InstanceCensus::Complete(vec![
                    row(10, 1, 1, 501),
                    row(20, 2, 10, 501),
                    row(21, 3, 20, 501),
                ]),
                InstanceCensus::Complete(vec![row(10, 1, 1, 501)]),
            ])),
        };
        let signals = Mutex::new(Vec::new());
        let outcome = terminate_descendants_exact_with(
            root(),
            501,
            Duration::ZERO,
            &source,
            || {},
            |pid, signal| signals.lock().expect("signals").push((pid, signal)),
        )
        .expect("late child is covered by escalation");
        assert_eq!(outcome, DescendantTerminationOutcome::EscalatedAndReaped);
        assert_eq!(
            *signals.lock().expect("signals"),
            vec![
                (20, nix::sys::signal::Signal::SIGTERM),
                (20, nix::sys::signal::Signal::SIGKILL),
                (21, nix::sys::signal::Signal::SIGKILL),
            ]
        );
        assert!(
            signals
                .lock()
                .expect("signals")
                .iter()
                .all(|(pid, _)| *pid != 10)
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    struct ReparentedSource {
        censuses: Mutex<VecDeque<InstanceCensus>>,
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    impl ProcessInstanceSource for ReparentedSource {
        fn inspect(&self, pid: u32) -> InspectResult {
            match pid {
                10 => exact(10, 1, 1, 501),
                // The child remains live after it leaves the rooted tree.
                20 => exact(20, 2, 1, 501),
                _ => InspectResult::Unverifiable,
            }
        }

        fn census(&self) -> InstanceCensus {
            self.censuses
                .lock()
                .expect("census queue")
                .pop_front()
                .unwrap_or_else(|| InstanceCensus::Complete(vec![row(10, 1, 1, 501)]))
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn exact_descendant_cleanup_tracks_a_reparented_child_until_it_is_gone() {
        let source = ReparentedSource {
            censuses: Mutex::new(VecDeque::from([
                InstanceCensus::Complete(vec![row(10, 1, 1, 501), row(20, 2, 10, 501)]),
                InstanceCensus::Complete(vec![row(10, 1, 1, 501)]),
                InstanceCensus::Complete(vec![row(10, 1, 1, 501)]),
            ])),
        };
        let signals = Mutex::new(Vec::new());

        assert_eq!(
            terminate_descendants_exact_with(
                root(),
                501,
                Duration::ZERO,
                &source,
                || {},
                |pid, signal| signals.lock().expect("signals").push((pid, signal)),
            ),
            Err(DescendantObservationFailure::Stale)
        );
        assert_eq!(
            *signals.lock().expect("signals"),
            vec![
                (20, nix::sys::signal::Signal::SIGTERM),
                (20, nix::sys::signal::Signal::SIGKILL),
            ]
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn exact_descendant_cleanup_rejects_a_uid_change_without_signalling() {
        let source = SequenceSource {
            inspections: Mutex::new(VecDeque::from([
                exact(10, 1, 1, 501),
                exact(10, 1, 1, 501),
                exact(20, 2, 10, 502),
            ])),
            censuses: Mutex::new(VecDeque::from([
                InstanceCensus::Complete(vec![row(10, 1, 1, 501), row(20, 2, 10, 501)]),
                InstanceCensus::Complete(vec![row(10, 1, 1, 501), row(20, 2, 10, 501)]),
            ])),
        };
        let signals = Mutex::new(Vec::new());
        assert_eq!(
            terminate_descendants_exact_with(
                root(),
                501,
                Duration::ZERO,
                &source,
                || {},
                |pid, signal| signals.lock().expect("signals").push((pid, signal)),
            ),
            Err(DescendantObservationFailure::WrongUid)
        );
        assert!(signals.lock().expect("signals").is_empty());
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn exact_descendant_cleanup_rejects_pid_reuse_without_signalling() {
        let source = SequenceSource {
            inspections: Mutex::new(VecDeque::from([
                exact(10, 1, 1, 501),
                exact(10, 1, 1, 501),
                exact(20, 99, 10, 501),
            ])),
            censuses: Mutex::new(VecDeque::from([
                InstanceCensus::Complete(vec![row(10, 1, 1, 501), row(20, 2, 10, 501)]),
                InstanceCensus::Complete(vec![row(10, 1, 1, 501), row(20, 2, 10, 501)]),
            ])),
        };
        let signals = Mutex::new(Vec::new());
        assert_eq!(
            terminate_descendants_exact_with(
                root(),
                501,
                Duration::ZERO,
                &source,
                || {},
                |pid, signal| signals.lock().expect("signals").push((pid, signal)),
            ),
            Err(DescendantObservationFailure::Reused)
        );
        assert!(signals.lock().expect("signals").is_empty());
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn incomplete_census_cannot_report_empty_descendant_success() {
        let source = SequenceSource {
            inspections: Mutex::new(VecDeque::from([exact(10, 1, 1, 501)])),
            censuses: Mutex::new(VecDeque::from([InstanceCensus::Incomplete(Vec::new())])),
        };
        assert_eq!(
            terminate_descendants_exact_with(
                root(),
                501,
                Duration::ZERO,
                &source,
                || panic!("stop must not run without initial complete census"),
                |_, _| panic!("incomplete census must not signal"),
            ),
            Err(DescendantObservationFailure::CensusIncomplete)
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn case9_error(
        confirmed: Vec<Descendant>,
        unproven: Vec<Descendant>,
    ) -> Result<TerminationOutcome, TerminationError> {
        assert!(
            confirmed.is_empty(),
            "mismatch/unverifiable pids must not be selected for KILL"
        );
        Err(TerminationError::ProcessTreeNotReaped {
            reason: "cleanup_unproven",
            survivors: unproven,
        })
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn case9_kill_gate_mismatch_reports_cleanup_unproven_without_kill_targets() {
        let snapshotted = ProcessBirth::linux(10, 100, 100);
        let current = ProcessBirth::linux(99, 100, 100);
        let survivor = Descendant {
            pid: 42,
            ppid: 1,
            pgid: Some(42),
            uid: 501,
        };
        let mut births = HashMap::new();
        births.insert(42, snapshotted);
        let source = FakeSource {
            result: InspectResult::Present {
                instance: ProcessInstance {
                    pid: 42,
                    birth: current,
                },
                uid: 501,
                execution: ExecutionState::Running,
                ppid: Some(1),
                pgid: Some(42),
            },
        };
        let (confirmed, unproven) = select_confirmed_descendants(&[survivor], &births, &source);
        let error = case9_error(confirmed, unproven).expect_err("cleanup_unproven");
        match error {
            TerminationError::ProcessTreeNotReaped { reason, survivors } => {
                assert_eq!(reason, "cleanup_unproven");
                assert_eq!(survivors, vec![survivor]);
            }
            other => panic!("expected ProcessTreeNotReaped, got {other:?}"),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn case9_kill_gate_unverifiable_reports_cleanup_unproven_without_kill_targets() {
        let snapshotted = ProcessBirth::linux(10, 100, 100);
        let survivor = Descendant {
            pid: 42,
            ppid: 1,
            pgid: Some(42),
            uid: 501,
        };
        let mut births = HashMap::new();
        births.insert(42, snapshotted);
        let source = FakeSource {
            result: InspectResult::Unverifiable,
        };
        let (confirmed, unproven) = select_confirmed_descendants(&[survivor], &births, &source);
        let error = case9_error(confirmed, unproven).expect_err("cleanup_unproven");
        match error {
            TerminationError::ProcessTreeNotReaped { reason, survivors } => {
                assert_eq!(reason, "cleanup_unproven");
                assert_eq!(survivors, vec![survivor]);
            }
            other => panic!("expected ProcessTreeNotReaped, got {other:?}"),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn case9_same_birth_live_is_confirmed() {
        let birth = ProcessBirth::linux(10, 100, 100);
        let survivor = Descendant {
            pid: 42,
            ppid: 1,
            pgid: Some(42),
            uid: 501,
        };
        let mut births = HashMap::new();
        births.insert(42, birth);
        let source = FakeSource {
            result: InspectResult::Present {
                instance: ProcessInstance { pid: 42, birth },
                uid: 501,
                execution: ExecutionState::Running,
                ppid: Some(1),
                pgid: Some(42),
            },
        };
        let (confirmed, unproven) = select_confirmed_descendants(&[survivor], &births, &source);
        assert_eq!(confirmed, vec![survivor]);
        assert!(unproven.is_empty());
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn rejection_with_a_new_member_during_term_cannot_claim_cleanup() {
        use std::io::{BufRead, BufReader};
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};
        let mut leader = Command::new("/bin/sh")
            .args(["-c", "read line"])
            .stdin(Stdio::piped())
            .process_group(0)
            .spawn()
            .unwrap();
        let pid = leader.id();
        let mut member = Command::new("/bin/sh")
            .args([
                "-c",
                "trap '/bin/sleep 1 & echo $!; exit 0' TERM; echo ready; while :; do :; done",
            ])
            .stdout(Stdio::piped())
            .process_group(pid as i32)
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(member.stdout.take().unwrap()).lines();
        assert_eq!(lines.next().unwrap().unwrap(), "ready");
        let group = SystemProcessInstanceSource.census_group(pid as i32, None);
        drop(leader.stdin.take());
        leader.wait().unwrap();
        let result = finish_rejected_group(pid, group);
        if member.try_wait().unwrap().is_none() {
            let _ = member.kill();
        }
        member.wait().unwrap();
        let new_pid: u32 = lines.next().unwrap().unwrap().parse().unwrap();
        assert!(matches!(
            result,
            Err(TerminationError::ProcessTreeNotReaped {
                reason: "cleanup_unproven",
                ..
            })
        ));
        let deadline = Instant::now() + Duration::from_secs(3);
        while SystemProcessInstanceSource.inspect(new_pid) != InspectResult::Absent {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn exact_termination_charges_the_tree_census_to_both_deadlines() {
        struct SlowCensus;
        impl ProcessInstanceSource for SlowCensus {
            fn inspect(&self, _: u32) -> InspectResult {
                InspectResult::Absent
            }
            fn census(&self) -> InstanceCensus {
                unreachable!()
            }
            fn census_tree(&self, _: u32, deadline: Option<Instant>) -> InstanceCensus {
                let deadline = deadline.expect("termination must bound the census");
                std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
                InstanceCensus::Incomplete(Vec::new())
            }
        }
        for absolute in [false, true] {
            let mut child = std::process::Command::new("/bin/sleep")
                .arg("5")
                .spawn()
                .unwrap();
            let InspectResult::Present { instance, .. } =
                SystemProcessInstanceSource.inspect(child.id())
            else {
                panic!("child");
            };
            let budget = Duration::from_millis(250);
            let start = Instant::now();
            let result = if absolute {
                terminate_exact_instance_until(&mut child, instance, start + budget, &SlowCensus)
            } else {
                terminate_exact_instance(&mut child, instance, budget, &SlowCensus)
            };
            let elapsed = start.elapsed();
            child.kill().unwrap();
            child.wait().unwrap();
            assert!(result.is_err());
            assert!(elapsed >= budget && elapsed < budget + Duration::from_millis(150));
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn parent_absent_before_wait_status_still_cleans_the_verified_descendant() {
        use std::process::{Command, Stdio};

        use std::sync::atomic::{AtomicBool, Ordering};

        struct GoneParent {
            pid: u32,
            lose_proof: bool,
            observed: AtomicBool,
        }
        impl ProcessInstanceSource for GoneParent {
            fn inspect(&self, pid: u32) -> InspectResult {
                if pid == self.pid {
                    self.observed.store(true, Ordering::Relaxed);
                    InspectResult::Absent
                } else if self.lose_proof && self.observed.load(Ordering::Relaxed) {
                    InspectResult::Unverifiable
                } else {
                    SystemProcessInstanceSource.inspect(pid)
                }
            }
            fn census(&self) -> InstanceCensus {
                InstanceCensus::Incomplete(Vec::new())
            }
        }

        let mut parent = Command::new("/bin/sh")
            .args(["-c", "read line; exit 75"])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut sibling = Command::new("/bin/sleep").arg("5").spawn().unwrap();
        let InspectResult::Present { instance, .. } =
            SystemProcessInstanceSource.inspect(parent.id())
        else {
            panic!("parent");
        };
        let InspectResult::Present {
            instance: other,
            uid,
            pgid,
            ..
        } = SystemProcessInstanceSource.inspect(sibling.id())
        else {
            panic!("descendant");
        };
        let pid = other.pid as i32;
        let tree = ProcessTreeSnapshot {
            parent_pid: instance.pid as i32,
            parent_pgid: None,
            descendants: vec![Descendant {
                pid,
                ppid: instance.pid as i32,
                pgid,
                uid,
            }],
            descendant_births: HashMap::from([(pid, other.birth)]),
        };
        let signal = |child: &mut Child, lose_proof, deadline| {
            signal_tree_exact(
                child,
                &tree,
                instance,
                SignalKind::Terminate,
                &SignalGuard::current(),
                &GoneParent {
                    pid: instance.pid,
                    lose_proof,
                    observed: AtomicBool::new(false),
                },
                deadline,
            )
        };
        let start = Instant::now();
        assert!(matches!(
            signal(&mut parent, false, start),
            Err(TerminationError::ProcessTreeNotReaped {
                reason: "parent_unproven",
                ..
            })
        ));
        assert!(start.elapsed() < Duration::from_millis(500));
        let input = parent.stdin.take().unwrap();
        let closer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(80));
            drop(input);
        });
        let refused = signal(&mut parent, true, Instant::now() + Duration::from_secs(1));
        closer.join().unwrap();
        let exit = parent.wait().unwrap();
        let untouched = sibling.try_wait().unwrap().is_none();
        let result = signal(&mut parent, false, Instant::now() + Duration::from_secs(1));
        let other_exit =
            wait_for_child(&mut sibling, Instant::now() + Duration::from_millis(500)).unwrap();
        if other_exit.is_none() {
            let _ = sibling.kill();
            sibling.wait().unwrap();
        }
        assert!(matches!(
            refused,
            Err(TerminationError::ProcessTreeNotReaped {
                reason: "cleanup_unproven",
                ..
            })
        ));
        assert!(untouched);
        result.unwrap();
        assert_eq!(exit.code(), Some(75));
        assert_eq!(
            signal_aware_exit_code(&other_exit.expect("descendant survived")),
            -15
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn ac16_exact_parent_signal_refuses_a_reused_or_unverifiable_identity() {
        let expected = ProcessInstance {
            pid: 42,
            birth: ProcessBirth::linux(10, 100, 100),
        };
        let guard = SignalGuard::current();
        let reused = FakeSource {
            result: InspectResult::Present {
                instance: ProcessInstance {
                    pid: 42,
                    birth: ProcessBirth::linux(11, 100, 100),
                },
                uid: 501,
                execution: ExecutionState::Running,
                ppid: Some(1),
                pgid: Some(42),
            },
        };
        for source in [
            reused,
            FakeSource {
                result: InspectResult::Unverifiable,
            },
        ] {
            assert!(matches!(
                signal_parent_exact(expected, nix::sys::signal::Signal::SIGTERM, &guard, &source),
                Err(TerminationError::ProcessTreeNotReaped {
                    reason: "parent_unproven",
                    ..
                })
            ));
        }
    }
}
