// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reconcile surviving revoked generations and stale prepared decisions before
//! any new admission on startup.

use super::*;
use crate::generations::{HomeFiles, carriers::Registry, publication::ProofView};
use io::whole_journal_restore::TargetUse;

/// The caller holds exclusive startup and restore exclusion with no active
/// carriers. Keep the view private until all other startup checks succeed.
/// `step` names what is being checked, so a refusal can be logged.
pub fn recover_retirements(
    files: &HomeFiles,
    target: &TargetUse,
    authorized: &dyn Fn() -> bool,
    boundary: impl FnMut(
        &str,
        &str,
        &Value,
        &mut dyn FnMut(&mut ContinuityPublisher<'_>) -> Result<(), MigrationError>,
    ) -> Result<(), MigrationError>,
    cleanup: impl FnMut(&str) -> Result<(), MigrationError>,
    step: &mut &'static str,
) -> Result<ProofView, MigrationError> {
    *step = "paired devices file lock";
    let root = target.root();
    let open_link = || crate::ledger::authorization_guard::open_link(&root).map_err(|_| OFF);
    let original = open_link()?;
    let current = || {
        authorized()
            && files.owns_journal(&root)
            && !io::read_only_locks_enabled()
            && open_link().is_ok_and(|now| now.identity() == original.identity())
    };
    if !current() {
        return Err(OFF);
    }
    let journal = root.canonical_path();
    let guard = AuthorizationGuard::acquire_checked(target, &current).map_err(|_| OFF)?;
    if !current() {
        return Err(OFF);
    }
    *step = "device key record";
    let now = time()?;
    let view = files
        .with_lock(|s| publication::start_view(s, now))
        .map_err(|_| OFF)?
        .map_err(|_| OFF)?;
    let live = Registry::default();
    let access = ChoiceAccess {
        link: RekeyAccess {
            files,
            target,
            view: &view,
            active: &current,
        },
        keyed: false,
        live: &live,
        drain: Default::default(),
    };
    *step = "paired devices file";
    // The file must be readable as a whole. A row from before the journal took
    // its current id is not a reason to refuse the rest: see `ledger::listed`.
    if let Some(file) = access.snapshot(&guard)? {
        guard.entries(&file.bytes).map_err(|_| OFF)?;
    }
    *step = "unfinished device changes";
    // Discard any Prepared legacy decision whose target is already SPL/2-enforced
    // or was already replaced by an SPL/2 move.
    let records = decision_records(journal, Some(&access))?;
    for d in &records.decisions {
        if d.checkpoint != DecisionCheckpoint::Prepared {
            continue;
        }
        let Some(target_cid) = d.replaced_cid.as_deref() else {
            continue;
        };
        let target_digest = digest(target_cid)?;
        let blocked = files
            .with_lock(|s| {
                publication::inspect_legacy(s, &view, now, |home| {
                    home.may_choose(target_digest, true)
                        || home.moved_parents().any(|p| p == target_digest)
                })
            })
            .map_err(|_| OFF)?
            .map_err(|_| OFF)?;
        if blocked {
            choice_guard::validate_choice(d, &records.operations)?;
            guard.check().map_err(|_| OFF)?;
            if !current() {
                return Err(OFF);
            }
            choice_guard::discard(journal, d)?;
        }
    }
    let removed = files
        .with_lock(|s| {
            publication::inspect_legacy(s, &view, now, |home| home.revoked_certificates())
        })
        .map_err(|_| OFF)?
        .map_err(|_| OFF)?;
    if !removed.certificates.is_empty() {
        *step = "unfinished device removals";
        let job = access.retire(journal, &guard, &removed, RetirementGate::Startup(&current))?;
        drop(guard);
        job.finish(boundary, cleanup)?;
    }
    *step = "journal unchanged during startup";
    if !current() {
        return Err(OFF);
    }
    *step = "device key record after startup";
    files
        .with_lock(|s| publication::inspect_legacy(s, &view, now, |_| ()))
        .map_err(|_| OFF)?
        .map_err(|_| OFF)?;
    Ok(view)
}
