// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reconcile durable removals and committed transfers before any new admission.

use super::*;
use crate::generations::{HomeFiles, carriers::Registry, publication::ProofView};
use io::whole_journal_restore::TargetUse;
use std::collections::{BTreeMap, BTreeSet};

#[derive(PartialEq, Eq)]
struct Retired {
    removed: Removal,
    transfers: BTreeMap<Cid, Cid>,
    issued: BTreeMap<Cid, (Cid, bool)>,
    moved: BTreeSet<Cid>,
}

impl Retired {
    fn read(files: &HomeFiles, view: &ProofView) -> Result<Self, MigrationError> {
        let now = time()?;
        files
            .with_lock(false, |s| {
                publication::inspect_legacy(s, view, now, |home| Self {
                    removed: home.revoked_certificates(),
                    transfers: home.successions().collect(),
                    issued: home.issued_children().collect(),
                    moved: home.moved_parents().collect(),
                })
            })
            .map_err(|_| OFF)?
            .map_err(|_| OFF)
    }

    fn current(&self, cid: Cid) -> bool {
        !self.removed.certificates.contains(&cid)
            && !self.transfers.contains_key(&cid)
            && !self.moved.contains(&cid)
    }

    fn verify_issuance(
        &self,
        access: &ChoiceAccess<'_>,
        records: &MigrationRecords,
        decision: &DecisionRecord,
        child: Cid,
        response: &DecisionResponse,
    ) -> Result<(), MigrationError> {
        let mut matches = records
            .operations
            .iter()
            .filter(|op| op.issued_cid.as_deref() == Some(&decision.caller_cid));
        let issuance = matches.next();
        if let Some(op) = issuance {
            if matches.next().is_some() || op.checkpoint == OperationCheckpoint::Reserved {
                return Err(OFF);
            }
            let home = crate::committed::load_committed_identity_bound(&access.link.target.root())
                .map_err(|_| OFF)?;
            if seed::verify_child(&home, op)? != child {
                return Err(OFF);
            }
        }
        if decision.operation_id.as_ref() != issuance.map(|op| &op.operation_id)
            || response.previous_cid.as_ref() != issuance.map(|op| &op.previous_cid)
            || issuance
                .is_some_and(|op| op.previous_cid != op.caller_cid || op.order >= decision.order)
        {
            return Err(OFF);
        }
        if let Some(&(issuer, pending)) = self.issued.get(&child) {
            let previous = response.previous_cid.as_deref().ok_or(OFF)?;
            if pending || digest(previous)? != issuer {
                return Err(OFF);
            }
        }
        Ok(())
    }

    // Explicit removal handles unfinished decisions for removed callers.
    // Completed predecessors still need strict metadata cleanup.
    fn verify(
        &self,
        access: &ChoiceAccess<'_>,
        guard: &AuthorizationGuard,
        finished: bool,
    ) -> Result<Vec<DecisionRecord>, MigrationError> {
        let mut work = Vec::new();
        if self.transfers.is_empty()
            && self.issued.is_empty()
            && self.removed.certificates.is_empty()
        {
            return Ok(work);
        }
        let root = access.link.target.root();
        let records = decision_records(root.canonical_path(), Some(access))?;
        let rows = access
            .snapshot(guard)?
            .map(|file| guard.entries(&file.bytes))
            .transpose()
            .map_err(|_| OFF)?
            .unwrap_or_default();
        let mut expected = self.transfers.clone();
        for d in &records.decisions {
            let child = digest(&d.caller_cid)?;
            let independent = d.choice == Choice::NewDevice
                && self
                    .issued
                    .get(&child)
                    .is_some_and(|&(_, pending)| !pending)
                && !self.removed.certificates.contains(&child);
            let parent = d.replaced_cid.as_deref().map(digest).transpose()?;
            if self.removed.certificates.contains(&child)
                || parent.is_some_and(|c| self.removed.certificates.contains(&c))
            {
                choice_guard::validate_choice(d, &records.operations)?;
                if finished && d.checkpoint != DecisionCheckpoint::Complete {
                    return Err(OFF);
                }
            }
            if !independent {
                let Some(parent) = parent else { continue };
                let Some(&selected) = self.transfers.get(&parent) else {
                    continue;
                };
                if child != selected || expected.remove(&parent).is_none() {
                    return Err(OFF);
                }
            }
            if self.current(child) && !rows.iter().any(|e| e.fingerprint == d.caller_cid) {
                return Err(OFF);
            }
            choice_guard::validate_choice(d, &records.operations)?;
            let response = decision_response(d)?;
            self.verify_issuance(access, &records, d, child, &response)?;
            if d.checkpoint == DecisionCheckpoint::Prepared {
                // A prepared choice fences both participants. If either
                // chose again the snapshot cannot be replayed in order.
                let overlaps =
                    |id: &str| id == d.caller_cid || d.replaced_cid.as_deref() == Some(id);
                if records.decisions.iter().any(|later| {
                    later.decision_id != d.decision_id
                        && (later.order >= d.order
                            || later.checkpoint == DecisionCheckpoint::Prepared)
                        && (overlaps(&later.caller_cid)
                            || later.replaced_cid.as_deref().is_some_and(overlaps))
                }) {
                    return Err(OFF);
                }
                if !independent
                    && self.current(child)
                    && choice_guard::transfer_label(None, response.display_label.clone())?
                        != response.display_label
                {
                    return Err(OFF);
                }
            }
            if finished && d.checkpoint != DecisionCheckpoint::Complete {
                return Err(OFF);
            }
            if independent {
                if !matches!(
                    d.checkpoint,
                    DecisionCheckpoint::Prepared | DecisionCheckpoint::Complete
                ) || parent.is_some()
                    || d.continuity_plan.is_some()
                {
                    return Err(OFF);
                }
                work.push(d.clone());
                continue;
            }
            let old = d.replaced_cid.as_deref().ok_or(OFF)?;
            let plan = d.continuity_plan.as_ref().ok_or(OFF)?;
            if plan["adopted_cid"] != d.caller_cid
                || plan["retired_cid"] != old
                || !plan["sources"].is_array()
            {
                return Err(OFF);
            }
            if d.checkpoint == DecisionCheckpoint::Complete
                || !self.removed.certificates.contains(&child)
            {
                if d.checkpoint == DecisionCheckpoint::Prepared && !self.current(child) {
                    return Err(OFF);
                }
                work.push(d.clone());
            }
        }
        if !expected.is_empty() {
            return Err(OFF);
        }
        Ok(work)
    }
}

fn stage_survivors(
    job: &mut Revocation<'_, '_>,
    journal: &Path,
    guard: &AuthorizationGuard,
    work: Vec<DecisionRecord>,
) -> Result<(), MigrationError> {
    job.gate.check()?;
    for mut d in work {
        let access = job.access;
        access.barrier(&d)?;
        if d.choice == Choice::NewDevice {
            if d.checkpoint == DecisionCheckpoint::Prepared {
                d.checkpoint = DecisionCheckpoint::Complete;
                job.gate.check()?;
                write_decision(journal, &d)?;
                access.barrier(&d)?;
            }
            continue;
        }
        // Only Prepared may publish a label or continuity. Later local
        // choices and owner changes may already supersede both.
        if d.checkpoint != DecisionCheckpoint::Prepared {
            let old = d.replaced_cid.as_ref().ok_or(OFF)?;
            access.retire_rows(guard, std::slice::from_ref(old), job.gate)?;
            if d.checkpoint == DecisionCheckpoint::Complete {
                job.cleanup.push(old.clone());
                continue;
            }
        }
        job.decisions.push(d);
    }
    Ok(())
}

/// The caller holds exclusive startup and restore exclusion with no active
/// carriers. Keep the view private until all other startup checks succeed.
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
) -> Result<ProofView, MigrationError> {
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
            active: &current,
        },
        keyed: false,
        live: &live,
        drain: Default::default(),
    };
    #[cfg(windows)]
    {
        // An unlinked intent can reappear after a crash. An enforced
        // target cannot be replaced by a pending legacy choice.
        let records = decision_records(journal, Some(&access))?;
        for d in &records.decisions {
            if d.checkpoint != DecisionCheckpoint::Prepared {
                continue;
            }
            let Some(target) = d.replaced_cid.as_deref() else {
                continue;
            };
            let target = digest(target)?;
            let chooser = digest(&d.caller_cid)?;
            let blocked = files
                .with_lock(false, |s| {
                    publication::inspect_legacy(s, &view, now, |home| {
                        (home.may_choose(target, true) || home.moved_parents().any(|p| p == target))
                            && !home.replaced_by(target, chooser)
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
    }
    let before = access.snapshot(&guard)?;
    let retired = Retired::read(files, &view)?;
    let work = retired.verify(&access, &guard, false)?;
    let guard = if retired.removed.certificates.is_empty() && work.is_empty() {
        guard
    } else {
        let mut job = access.retire(
            journal,
            &guard,
            &retired.removed,
            RetirementGate::Startup(&current),
        )?;
        stage_survivors(&mut job, journal, &guard, work)?;
        drop(guard);
        job.finish(boundary, cleanup)?;
        let guard = AuthorizationGuard::acquire_checked(target, &current).map_err(|_| OFF)?;
        retired.verify(&access, &guard, true)?;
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
    if !current() {
        return Err(OFF);
    }
    Ok(view)
}
