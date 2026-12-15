// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authorized explicit removal. The caller retains restore exclusion through
//! cleanup and waits on the cancellation set after releasing all guards.

use super::choice_guard::digest;
use super::issuance_guard::time;
use super::*;
use crate::generations::{
    Cid, Removal,
    publication::{
        self,
        explicit::{self, Authority, Selection},
    },
};
use crate::ledger::AuthorizationGuard;
use solstone_core_journal_io as io;
use std::ffi::OsStr;
use std::fmt::Write;

#[path = "device_migration_recovery.rs"]
mod recovery;
pub use recovery::recover_retirements;

const OFF: MigrationError = MigrationError {
    reason: Code::MigrationStateUnavailable,
};
const MISSING: MigrationError = MigrationError {
    reason: Code::PairedDeviceNotFound,
};
const DENY: MigrationError = MigrationError {
    reason: Code::MigrationForbidden,
};

pub enum RemovalCaller<'a> {
    Local,
    Linked(&'a str),
}

#[must_use]
pub struct Revocation<'a, 'b> {
    access: &'a ChoiceAccess<'b>,
    changed: bool,
    cleanup: Vec<String>,
    decisions: Vec<DecisionRecord>,
    gate: RetirementGate<'a>,
}

// Live self-removal must finish after its carrier closes. Offline replay
// instead depends on continued authority over this installation.
#[derive(Clone, Copy)]
enum RetirementGate<'a> {
    Committed,
    Startup(&'a dyn Fn() -> bool),
}

impl RetirementGate<'_> {
    fn valid(self) -> bool {
        match self {
            Self::Committed => true,
            Self::Startup(check) => check(),
        }
    }

    fn check(self) -> Result<(), MigrationError> {
        self.valid().then_some(()).ok_or(OFF)
    }
}

fn fingerprint(cid: &Cid) -> String {
    let mut result = String::from("sha256:");
    for byte in cid {
        write!(result, "{byte:02x}").expect("string write");
    }
    result
}

impl<'b> ChoiceAccess<'b> {
    pub fn revoke(
        &self,
        journal: &Path,
        caller: RemovalCaller<'_>,
        selected: &str,
        current_only: bool,
        check: impl FnOnce(&[ClientEntry]) -> Result<(), MigrationError>,
    ) -> Result<Revocation<'_, 'b>, MigrationError> {
        let root = self.link.target.root();
        if io::read_only_locks_enabled()
            || journal != root.canonical_path()
            || !self.link.files.owns_journal(&root)
        {
            return Err(OFF);
        }
        let cid = digest(selected).map_err(|_| MISSING)?;
        let guard = AuthorizationGuard::acquire(self.link.target).map_err(|_| OFF)?;
        let ledger = self.snapshot(&guard)?;
        let entries = match &ledger {
            Some(file) => guard.entries(&file.bytes).map_err(|_| OFF)?,
            None => Vec::new(),
        };
        let authority = match caller {
            RemovalCaller::Local => Authority::Local,
            RemovalCaller::Linked(id) => {
                let entry = entries.iter().find(|e| e.fingerprint == id).ok_or(DENY)?;
                let identity = self.link.current(journal, entry)?;
                if self.keyed {
                    Authority::Keyed(identity)
                } else {
                    Authority::Legacy(identity)
                }
            }
        };
        check(&entries)?;
        let listed = entries.iter().any(|e| e.fingerprint == selected);
        let now = time()?;
        let affected = self
            .link
            .files
            .with_lock(false, |s| {
                explicit::revoke_selected(
                    s,
                    self.link.view,
                    Selection {
                        authority,
                        cid,
                        listed,
                        current_only,
                    },
                    now,
                    || {
                        (self.link.active)()
                            && self.snapshot(&guard).is_ok_and(|file| file == ledger)
                    },
                    |set| {
                        self.drain.replace(Some(self.live.retire(set)));
                    },
                )
            })
            .map_err(|_| OFF)?
            .map_err(|why| match why {
                explicit::Refusal::Forbidden => DENY,
                explicit::Refusal::Missing => MISSING,
                explicit::Refusal::Unavailable => OFF,
            })?;
        self.retire(journal, &guard, &affected, RetirementGate::Committed)
    }

    fn retire<'a>(
        &'a self,
        journal: &Path,
        guard: &AuthorizationGuard,
        affected: &Removal,
        gate: RetirementGate<'a>,
    ) -> Result<Revocation<'a, 'b>, MigrationError> {
        let cleanup = affected
            .certificates
            .iter()
            .map(fingerprint)
            .collect::<Vec<_>>();
        let changed = self.retire_rows(guard, &cleanup, gate)?;
        let decisions = self.interrupted(journal, guard, affected, gate)?;
        Ok(Revocation {
            access: self,
            changed,
            cleanup,
            decisions,
            gate,
        })
    }

    #[cfg(windows)]
    pub(super) fn checked_entries(
        &self,
        guard: &AuthorizationGuard,
    ) -> Result<Vec<ClientEntry>, MigrationError> {
        let file = self.snapshot(guard)?.ok_or(OFF)?;
        guard.entries(&file.bytes).map_err(|_| OFF)
    }

    #[cfg(windows)]
    pub(super) fn retire_choice(
        &self,
        guard: &AuthorizationGuard,
        old: &String,
    ) -> Result<(), MigrationError> {
        self.retire_rows(guard, std::slice::from_ref(old), RetirementGate::Committed)
            .map(|_| ())
    }

    fn snapshot(
        &self,
        guard: &AuthorizationGuard,
    ) -> Result<Option<seed::FileObservation>, MigrationError> {
        guard.check().map_err(|_| OFF)?;
        if !self.link.files.owns_journal(&self.link.target.root()) {
            return Err(OFF);
        }
        let file = seed::read(guard.link(), OsStr::new("authorized_clients.json"))?;
        if let Some(current) = &file {
            self.link
                .files
                .validate_inventory(&current.bytes)
                .map_err(|_| OFF)?;
        }
        Ok(file)
    }

    // A self-removal closes its own leg. Once the durable retirement
    // succeeds, cleanup depends on the retained target, never that leg.
    fn retire_rows(
        &self,
        guard: &AuthorizationGuard,
        cids: &[String],
        gate: RetirementGate<'_>,
    ) -> Result<bool, MigrationError> {
        gate.check()?;
        let retired = cids.iter().map(|id| digest(id)).collect::<Result<_, _>>()?;
        let prior = self.snapshot(guard)?;
        let mut changed = false;
        if let Some(file) = &prior
            && let Some(bytes) = self
                .link
                .files
                .omit_retired(&file.bytes, &retired)
                .map_err(|_| OFF)?
        {
            #[cfg(unix)]
            let checkpoint = || {
                if gate.valid() && self.snapshot(guard).is_ok_and(|current| current == prior) {
                    Ok(())
                } else {
                    Err(String::new())
                }
            };
            #[cfg(windows)]
            io::checkpoint_ntfs_ledger(
                guard.link(),
                guard.held(),
                Some(&file.0),
                Some(&bytes),
                &|| {
                    if gate.valid()
                        && guard.check().is_ok()
                        && self.link.files.owns_journal(&self.link.target.root())
                    {
                        Ok(())
                    } else {
                        Err(String::new())
                    }
                },
            )
            .map_err(|_| OFF)?;
            #[cfg(unix)]
            {
                let Ok(io::BoundAtomicOutcome::Published { observation }) =
                    io::atomic_replace_bound_checked(
                        guard.link(),
                        OsStr::new("authorized_clients.json"),
                        &bytes,
                        0o600,
                        &checkpoint,
                    )
                else {
                    return Err(OFF);
                };
                if observation.bytes != bytes
                    || self.snapshot(guard)?.as_ref() != Some(&observation)
                {
                    return Err(OFF);
                }
            }
            changed = true;
        }
        guard
            .retire_metadata(cids, &|| gate.valid())
            .map_err(|_| OFF)?;
        self.confirm_directory("link")?;
        guard.check().map_err(|_| OFF)?;
        Ok(changed)
    }

    // After durable revocation a participant may never send another PUT.
    // Keep a committed succession, and clear only losing prepared intents.
    fn interrupted(
        &self,
        journal: &Path,
        guard: &AuthorizationGuard,
        set: &Removal,
        gate: RetirementGate<'_>,
    ) -> Result<Vec<DecisionRecord>, MigrationError> {
        // A committed retirement needs its exact plan even if the
        // chooser's authorization is already gone. Missing evidence
        // must withhold success rather than silently skipping cleanup.
        let now = time()?;
        let mut edges = self
            .link
            .files
            .with_lock(false, |s| {
                publication::inspect_legacy(s, self.link.view, now, |home| {
                    home.affected_successions(set)
                })
            })
            .map_err(|_| OFF)?
            .map_err(|_| OFF)?;
        let mut work = Vec::new();
        let mut losing = Vec::new();
        let records = decision_records(journal, Some(self))?;
        for mut d in records.decisions {
            let chooser = digest(&d.caller_cid)?;
            let target = d.replaced_cid.as_deref().map(digest).transpose()?;
            if !(set.certificates.contains(&chooser)
                || target.is_some_and(|c| set.certificates.contains(&c)))
            {
                continue;
            }
            let now = time()?;
            let committed = self
                .link
                .files
                .with_lock(false, |s| {
                    publication::inspect_legacy(s, self.link.view, now, |home| {
                        match (d.choice, target) {
                            (Choice::NewDevice, None) => Ok(!home.issuance_pending(chooser)),
                            (Choice::SameDevice | Choice::ReplaceDevice, Some(c)) => {
                                Ok(home.replaced_by(c, chooser))
                            }
                            _ => Err(OFF),
                        }
                    })
                })
                .map_err(|_| OFF)?
                .map_err(|_| OFF)??;
            choice_guard::validate_choice(&d, &records.operations)?;
            if d.checkpoint == DecisionCheckpoint::Prepared && !committed {
                losing.push(d);
                continue;
            }
            if let Some(old) = target
                && committed
                && edges.remove(&old) != Some(chooser)
            {
                return Err(OFF);
            }
            self.barrier(&d)?;
            if d.choice == Choice::NewDevice {
                if d.checkpoint == DecisionCheckpoint::Prepared {
                    decision_response(&d)?;
                    d.checkpoint = DecisionCheckpoint::Complete;
                    gate.check()?;
                    write_decision(journal, &d)?;
                    self.barrier(&d)?;
                }
                continue;
            }
            if d.checkpoint != DecisionCheckpoint::Prepared && committed {
                let old = d.replaced_cid.as_ref().ok_or(OFF)?;
                self.retire_rows(guard, std::slice::from_ref(old), gate)?;
            }
            if d.checkpoint != DecisionCheckpoint::Complete {
                if !committed {
                    // Pre-upgrade AuthRetired and AwaitingPush have no
                    // succession. Only finish cleanup of an absent row.
                    // Never replay continuity or retire a current device.
                    let old = d.replaced_cid.as_ref().ok_or(OFF)?;
                    if let Some(file) = self.snapshot(guard)?
                        && guard
                            .entries(&file.bytes)
                            .map_err(|_| OFF)?
                            .iter()
                            .any(|row| row.fingerprint == *old)
                    {
                        return Err(OFF);
                    }
                    // Legacy ledger removal tolerated failed cleanup.
                    // The absent row proves no new retirement is needed.
                    guard
                        .retire_metadata(std::slice::from_ref(old), &|| gate.valid())
                        .map_err(|_| OFF)?;
                    self.confirm_directory("link")?;
                }
                work.push(d);
            }
        }
        if !edges.is_empty() {
            return Err(OFF);
        }
        // An inconsistent record could be the only copy of a committed
        // plan. Never unlink any candidate until all edges have evidence.
        for record in losing {
            gate.check()?;
            choice_guard::discard(journal, &record)?;
        }
        // A prior unlink may have been visible without a successful flush.
        let directory = format!("link/{RECORD_DIR}/{DECISION_DIR}");
        if journal.join(&directory).try_exists().map_err(|_| OFF)? {
            #[cfg(test)]
            tests::issuance::event(tests::issuance::Event::Discard)?;
            solstone_core_journal_io::sync_dir(journal, &directory).map_err(|_| OFF)?;
        }
        Ok(work)
    }
}

impl Revocation<'_, '_> {
    /// Finish only the previously committed transfer, without granting
    /// the removed chooser authority to make another decision.
    pub fn finish(
        self,
        mut boundary: impl FnMut(
            &str,
            &str,
            &Value,
            &mut dyn FnMut(&mut ContinuityPublisher<'_>) -> Result<(), MigrationError>,
        ) -> Result<(), MigrationError>,
        mut cleanup: impl FnMut(&str) -> Result<(), MigrationError>,
    ) -> Result<bool, MigrationError> {
        let access = self.access;
        let root = access.link.target.root();
        root.revalidate_canonical_binding().map_err(|_| OFF)?;
        let journal = root.canonical_path();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut complete = true;
        for cid in &self.cleanup {
            if !access.live.wait_writers(digest(cid)?, deadline) {
                return Err(OFF);
            }
            self.gate.check()?;
            let cleaned = cleanup(cid).is_ok();
            #[cfg(windows)]
            let cleaned =
                cleaned && self.gate.valid() && access.confirm_directory("config").is_ok();
            complete &= cleaned;
        }
        for decision in &self.decisions {
            self.gate.check()?;
            let child = &decision.caller_cid;
            let old = decision.replaced_cid.as_ref().ok_or(OFF)?;
            if decision.checkpoint == DecisionCheckpoint::Prepared {
                let stored = decision.continuity_plan.as_ref().ok_or(OFF)?;
                boundary(child, old, stored, &mut |publish| {
                    let lock = AuthorizationGuard::acquire_checked(access.link.target, &|| {
                        self.gate.valid()
                    })
                    .map_err(|_| OFF)?;
                    let mut records = decision_records(journal, Some(access))?;
                    let current = records
                        .decisions
                        .iter_mut()
                        .find(|r| r.decision_id == decision.decision_id)
                        .ok_or(OFF)?;
                    if current.caller_cid != *child
                        || current.replaced_cid.as_ref() != Some(old)
                        || current.continuity_plan.as_ref() != Some(stored)
                        || current.raw_body != decision.raw_body
                        || current.response != decision.response
                        || current.operation_id != decision.operation_id
                        || current.choice != decision.choice
                    {
                        return Err(OFF);
                    }
                    access.barrier(current)?;
                    if current.checkpoint != DecisionCheckpoint::Prepared {
                        return Ok(());
                    }
                    let surviving = verify_predecessor(
                        access,
                        old,
                        child,
                        matches!(self.gate, RetirementGate::Startup(_)),
                    )?;
                    let response = decision_response(current)?;
                    if surviving
                        && !lock
                            .entries(&access.snapshot(&lock)?.ok_or(OFF)?.bytes)
                            .map_err(|_| OFF)?
                            .iter()
                            .any(|e| e.fingerprint == *child)
                    {
                        return Err(OFF);
                    }
                    self.gate.check()?;
                    publish(stored)?;
                    access.confirm_directory("streams")?;
                    if surviving {
                        self.gate.check()?;
                        set_owner_label_locked(
                            journal,
                            child,
                            &response.display_label,
                            OffsetDateTime::now_utc(),
                        )
                        .map_err(|_| OFF)?;
                    }
                    access.retire_rows(&lock, std::slice::from_ref(old), self.gate)?;
                    current.checkpoint = DecisionCheckpoint::AuthRetired;
                    self.gate.check()?;
                    write_decision(journal, current)?;
                    access.barrier(current)
                })?;
            }
            if !access.live.wait_writers(digest(old)?, deadline) {
                return Err(OFF);
            }
            self.gate.check()?;
            cleanup(old)?;
            self.gate.check()?;
            let lock =
                AuthorizationGuard::acquire_checked(access.link.target, &|| self.gate.valid())
                    .map_err(|_| OFF)?;
            record_push_locked(
                journal,
                child,
                &decision.decision_id,
                true,
                Some(access),
                &|| self.gate.valid() && lock.check().is_ok(),
            )?;
        }
        complete.then_some(self.changed).ok_or(OFF)
    }
}

fn verify_predecessor(
    access: &ChoiceAccess<'_>,
    old: &str,
    child: &str,
    offline: bool,
) -> Result<bool, MigrationError> {
    let parent = digest(old)?;
    let chooser = digest(child)?;
    let now = time()?;
    if offline && !(access.link.active)() {
        return Err(OFF);
    }
    access
        .link
        .files
        .with_lock(false, |s| {
            publication::inspect_legacy(s, access.link.view, now, |h| {
                if !h.replaced_by(parent, chooser) {
                    return Err(OFF);
                }
                if h.removed(chooser) {
                    return Ok(false);
                }
                if offline && (h.may_choose(chooser, false) || h.may_choose(chooser, true)) {
                    return Ok(true);
                }
                Err(OFF)
            })
        })
        .map_err(|_| OFF)?
        .map_err(|_| OFF)?
}
