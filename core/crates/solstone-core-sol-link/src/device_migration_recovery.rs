// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reconcile durable removals before any new admission.

use super::*;
use crate::generations::{HomeFiles, carriers::Registry, publication::ProofView};
use io::whole_journal_restore::TargetUse;
use std::collections::BTreeMap;

#[derive(PartialEq, Eq)]
struct Retired {
    removed: Removal,
    transfers: BTreeMap<Cid, Cid>,
}

impl Retired {
    fn read(files: &HomeFiles, view: &ProofView) -> Result<Self, MigrationError> {
        let now = time()?;
        files
            .with_lock(false, |s| {
                publication::inspect_legacy(s, view, now, |home| {
                    let removed = home.revoked_certificates();
                    let transfers = home.affected_successions(&removed);
                    Self { removed, transfers }
                })
            })
            .map_err(|_| OFF)?
            .map_err(|_| OFF)
    }

    // Check evidence before pruning anything and again before returning.
    // Neither missing decisions nor a surviving stale plan can prove success.
    fn verify(&self, access: &ChoiceAccess<'_>, finished: bool) -> Result<(), MigrationError> {
        let root = access.link.target.root();
        let records = decision_records(root.canonical_path(), Some(access))?;
        let mut expected = self.transfers.clone();
        for d in &records.decisions {
            let child = digest(&d.caller_cid)?;
            let old = d.replaced_cid.as_deref().map(digest).transpose()?;
            if !self.removed.certificates.contains(&child)
                && !old.is_some_and(|cid| self.removed.certificates.contains(&cid))
            {
                continue;
            }
            choice_guard::validate_choice(d, &records.operations)?;
            if finished && d.checkpoint != DecisionCheckpoint::Complete {
                return Err(OFF);
            }
            let Some(parent) = old else { continue };
            if self.transfers.get(&parent) != Some(&child) {
                continue;
            }
            let plan = d.continuity_plan.as_ref().ok_or(OFF)?;
            if expected.remove(&parent).is_none()
                || d.response.is_none()
                || plan["adopted_cid"] != d.caller_cid
                || plan["retired_cid"] != fingerprint(&parent)
                || !plan["sources"].is_array()
            {
                return Err(OFF);
            }
        }
        expected.is_empty().then_some(()).ok_or(OFF)
    }
}

/// The caller holds exclusive startup and restore exclusion with no active
/// carriers. Keep the view private until all other startup checks succeed.
pub fn recover_removals(
    files: &HomeFiles,
    target: &TargetUse,
    boundary: impl FnMut(
        &str,
        &str,
        &Value,
        &mut dyn FnMut(&mut ContinuityPublisher<'_>) -> Result<(), MigrationError>,
    ) -> Result<(), MigrationError>,
    cleanup: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<ProofView, MigrationError> {
    let root = target.root();
    if !files.owns_journal(&root) || io::read_only_locks_enabled() {
        return Err(OFF);
    }
    let journal = root.canonical_path();
    let guard = AuthorizationGuard::acquire(target).map_err(|_| OFF)?;
    let now = time()?;
    let view = files
        .with_lock(false, |s| publication::start_view(s, now))
        .map_err(|_| OFF)?
        .map_err(|_| OFF)?;
    let live = Registry::default();
    let access = ChoiceAccess {
        link: RekeyAccess {
            files,
            target,
            view: &view,
            active: &|| files.owns_journal(&root),
        },
        keyed: false,
        live: &live,
        drain: Default::default(),
    };
    let before = access.snapshot(&guard)?;
    let retired = Retired::read(files, &view)?;
    let guard = if retired.removed.certificates.is_empty() {
        guard
    } else {
        retired.verify(&access, false)?;
        let job = access.retire(journal, &guard, &retired.removed)?;
        drop(guard);
        job.finish(boundary, cleanup)?;
        let guard = AuthorizationGuard::acquire(target).map_err(|_| OFF)?;
        retired.verify(&access, true)?;
        guard
    };
    let after = access.snapshot(&guard)?;
    let mut retired_rows = retired.removed.certificates.clone();
    retired_rows.extend(retired.transfers.keys().copied());
    let expected = before
        .as_ref()
        .map(|file| {
            files
                .omit_retired(&file.bytes, &retired_rows)
                .map(|updated| updated.unwrap_or_else(|| file.bytes.clone()))
        })
        .transpose()
        .map_err(|_| OFF)?;
    if after.as_ref().map(|file| &file.bytes) != expected.as_ref()
        || Retired::read(files, &view)? != retired
        || access.snapshot(&guard)? != after
    {
        return Err(OFF);
    }
    Ok(view)
}
