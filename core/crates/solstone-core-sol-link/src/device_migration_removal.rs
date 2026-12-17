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
            .with_lock(|s| {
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

    pub(super) fn checked_entries(
        &self,
        guard: &AuthorizationGuard,
    ) -> Result<Vec<ClientEntry>, MigrationError> {
        let file = self.snapshot(guard)?.ok_or(OFF)?;
        guard.entries(&file.bytes).map_err(|_| OFF)
    }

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
            {
                let expected = (file.0, spl_core::ca::sha256(&file.bytes));
                let outcome = io::atomic_replace_detailed_bound_checked(
                    guard.link(),
                    guard.held(),
                    OsStr::new("authorized_clients.json"),
                    &bytes,
                    0o600,
                    &|| {
                        if !gate.valid()
                            || guard.check().is_err()
                            || !self.link.files.owns_journal(&self.link.target.root())
                        {
                            return Err(String::new());
                        }
                        let current =
                            seed::read(guard.link(), OsStr::new("authorized_clients.json"))
                                .map_err(|_| String::new())?;
                        if current
                            .as_ref()
                            .map(|f| (f.0, spl_core::ca::sha256(&f.bytes)))
                            != Some(expected)
                        {
                            return Err(String::new());
                        }
                        Ok(())
                    },
                )
                .map_err(|_| OFF)?;
                if !matches!(outcome, io::DetailedAtomicOutcome::Published) {
                    return Err(OFF);
                }
            }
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
    // Use the DecisionRecord checkpoint directly: discard losing Prepared
    // intents and finish already-committed AuthRetired/AwaitingPush records.
    fn interrupted(
        &self,
        journal: &Path,
        guard: &AuthorizationGuard,
        set: &Removal,
        gate: RetirementGate<'_>,
    ) -> Result<Vec<DecisionRecord>, MigrationError> {
        let mut work = Vec::new();
        let mut losing = Vec::new();
        let records = decision_records(journal, Some(self))?;
        for d in records.decisions {
            let chooser = digest(&d.caller_cid)?;
            let target = d.replaced_cid.as_deref().map(digest).transpose()?;
            if !(set.certificates.contains(&chooser)
                || target.is_some_and(|c| set.certificates.contains(&c)))
            {
                continue;
            }
            choice_guard::validate_choice(&d, &records.operations)?;
            if d.checkpoint == DecisionCheckpoint::Prepared {
                losing.push(d);
                continue;
            }
            if d.checkpoint != DecisionCheckpoint::Complete {
                self.barrier(&d)?;
                if let Some(old) = d.replaced_cid.as_ref() {
                    self.retire_rows(guard, std::slice::from_ref(old), gate)?;
                }
                work.push(d);
            }
        }
        for record in losing {
            gate.check()?;
            choice_guard::discard(journal, &record)?;
        }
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
    /// Finish only already-committed transfers, without granting the removed
    /// chooser authority to make another decision.
    pub fn finish(
        self,
        _boundary: impl FnMut(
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
            let Some(old) = decision.replaced_cid.as_deref() else {
                continue;
            };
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
