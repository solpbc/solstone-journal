// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Final legacy eligibility and succession checks. The caller owns the
//! authorization sidecar on each entry, but releases it to sign.

use super::*;
use crate::generations::{
    Cid, HomeFiles,
    publication::{self, ProofView},
};
#[cfg(unix)]
use nix::unistd::fsync;
use seed::{FileObservation, FlatDirectory};
use solstone_core_journal_io as io;
use solstone_core_journal_io::whole_journal_restore::TargetUse;
use std::ffi::OsStr;

const OFF: MigrationError = MigrationError {
    reason: Code::MigrationStateUnavailable,
};
const DENY: MigrationError = MigrationError {
    reason: Code::MigrationForbidden,
};

pub struct RekeyAccess<'a> {
    pub files: &'a HomeFiles,
    pub view: &'a ProofView,
    pub target: &'a TargetUse,
    pub active: &'a dyn Fn() -> bool,
}

pub(super) fn time() -> Result<u64, MigrationError> {
    unix_seconds()?.try_into().map_err(|_| OFF)
}

impl RekeyAccess<'_> {
    pub(super) fn current(
        &self,
        journal: &Path,
        caller: &ClientEntry,
    ) -> Result<Cid, MigrationError> {
        let root = self.target.root();
        if !(self.active)() {
            return Err(DENY);
        }
        if solstone_core_journal_io::read_only_locks_enabled()
            || journal != root.canonical_path()
            || !self.files.owns_journal(&root)
            || crate::committed::load_committed_identity_bound(&root)
                .map_err(|_| OFF)?
                .instance_id()
                != caller.instance_id
        {
            return Err(OFF);
        }
        certificate_digest(&caller.fingerprint).ok_or(OFF)
    }

    // Check before reservation, after signing and on every replay.
    pub(super) fn check(
        &self,
        journal: &Path,
        caller: &ClientEntry,
        child: Option<(Cid, bool)>,
    ) -> Result<(), MigrationError> {
        let issuer = self.current(journal, caller)?;
        let now = time()?;
        let eligible = self
            .files
            .with_lock(|store| {
                publication::inspect_legacy(store, self.view, now, |home| match child {
                    None => home.permits_legacy(issuer),
                    Some((child, _)) => {
                        issuer != child && home.permits_legacy(issuer) && home.permits_legacy(child)
                    }
                })
            })
            .map_err(|_| OFF)?
            .map_err(|_| OFF)?;
        if !eligible {
            return Err(DENY);
        }
        self.current(journal, caller)?;
        Ok(())
    }

    pub(super) fn record(
        &self,
        journal: &Path,
        caller: &ClientEntry,
        entries: &[ClientEntry],
        cid: &str,
    ) -> Result<(), MigrationError> {
        let issuer = self.current(journal, caller)?;
        if entries.iter().any(|entry| entry.fingerprint == cid) {
            return Err(DENY);
        }
        let child = certificate_digest(cid).ok_or(OFF)?;
        if issuer == child {
            return Err(DENY);
        }
        let now = time()?;
        let allowed = self
            .files
            .with_lock(|store| {
                publication::inspect_legacy(store, self.view, now, |home| {
                    home.permits_legacy(issuer) && home.fresh_cid(child).is_ok()
                })
            })
            .map_err(|_| OFF)?
            .map_err(|_| OFF)?;
        if !allowed {
            return Err(DENY);
        }
        self.current(journal, caller)?;
        Ok(())
    }
}

/// Re-use the winning response only after proving the child can still
/// connect. An Issued checkpoint never authorizes a missing ledger row.
pub(super) fn replay(
    journal: &Path,
    guard: &Transaction<'_>,
    caller: &ClientEntry,
    entries: &[ClientEntry],
    record: &mut OperationRecord,
    access: &RekeyAccess<'_>,
) -> Result<RekeyOutcome, MigrationError> {
    let repair = match record.checkpoint {
        OperationCheckpoint::Issued => false,
        OperationCheckpoint::CertRecorded => true,
        OperationCheckpoint::Reserved => return Err(OFF),
    };
    access.current(journal, caller)?;
    let home =
        crate::committed::load_committed_identity_bound(&access.target.root()).map_err(|_| OFF)?;
    let child = seed::verify_child(&home, record)?;
    access.check(journal, caller, Some((child, repair)))?;
    match entries
        .iter()
        .find(|e| Some(&e.fingerprint) == record.issued_cid.as_ref())
    {
        Some(e) if e.instance_id != caller.instance_id => return Err(OFF),
        None if !repair => return Err(DENY),
        _ => {}
    }
    let response = rekey_response(record)?;
    if repair {
        guard.add(caller, record)?;
        record.checkpoint = OperationCheckpoint::Issued;
        guard.save(record)?;
    } else {
        guard.confirm_record(record)?;
        guard.confirm_row(record)?;
    }
    #[cfg(test)]
    tests::issuance::event(tests::issuance::Event::Confirmed)?;
    access.check(journal, caller, Some((child, repair)))?;
    Ok(RekeyOutcome {
        response,
        created: false,
    })
}

const LEDGER: &str = "authorized_clients.json";
pub(super) struct Transaction<'a> {
    access: &'a RekeyAccess<'a>,
    lock: crate::ledger::AuthorizationGuard,
}

#[cfg(windows)]
fn directory(
    parent: &FlatDirectory,
    name: &str,
    create: bool,
) -> Result<FlatDirectory, MigrationError> {
    if create {
        parent.create_child_bound(OsStr::new(name)).map_err(|_| OFF)
    } else {
        seed::child(parent, name)?.ok_or(OFF)
    }
}

#[cfg(unix)]
fn directory(
    parent: &FlatDirectory,
    name: &str,
    create: bool,
) -> Result<FlatDirectory, MigrationError> {
    let name = OsStr::new(name);
    if create && parent.observe(name).map_err(|_| OFF)?.is_none() {
        parent.create_child(name, 0o700).map_err(|_| OFF)
    } else {
        parent.descend_normal(Path::new(name)).map_err(|_| OFF)
    }
}

impl<'a> Transaction<'a> {
    pub(super) fn acquire(
        journal: &Path,
        access: &'a RekeyAccess<'a>,
    ) -> Result<Self, MigrationError> {
        if journal != access.target.root().canonical_path() || !(access.active)() {
            return Err(OFF);
        }
        let lock = crate::ledger::AuthorizationGuard::acquire(access.target).map_err(|_| OFF)?;
        let tx = Self { access, lock };
        tx.check()?;
        Ok(tx)
    }

    fn check(&self) -> Result<(), MigrationError> {
        self.lock.check().map_err(|_| OFF)?;
        if !(self.access.active)() || !self.access.files.owns_journal(&self.access.target.root()) {
            return Err(OFF);
        }
        Ok(())
    }

    pub(super) fn records(&self) -> Result<MigrationRecords, MigrationError> {
        self.check()?;
        let records = seed::checked_records(self.access.target)?;
        self.check()?;
        Ok(records)
    }

    fn ledger(&self) -> Result<FileObservation, MigrationError> {
        self.check()?;
        let ledger = seed::read(self.lock.link(), OsStr::new(LEDGER))?.ok_or(OFF)?;
        self.access
            .files
            .validate_inventory(&ledger.bytes)
            .map_err(|_| OFF)?;
        self.check()?;
        Ok(ledger)
    }

    pub(super) fn entries(&self) -> Result<Vec<ClientEntry>, MigrationError> {
        self.lock.entries(&self.ledger()?.bytes).map_err(|_| OFF)
    }

    fn operations(&self, create: bool) -> Result<FlatDirectory, MigrationError> {
        self.check()?;
        let link = self.lock.link();
        let base = directory(link, RECORD_DIR, create)?;
        let ops = directory(&base, OPERATION_DIR, create)?;
        // Repeat the mkdir barriers on retry, including after interrupted
        // first creation. The row must never outlive its winning operation.
        #[cfg(unix)]
        for dir in [&ops, &base, link] {
            fsync(dir).map_err(|_| OFF)?;
        }
        self.bound(&ops)?;
        Ok(ops)
    }

    fn bound(&self, dir: &FlatDirectory) -> Result<(), MigrationError> {
        self.check()?;
        let link = self.lock.link();
        if dir.identity() != link.identity() {
            let base = directory(link, RECORD_DIR, false)?;
            if directory(&base, OPERATION_DIR, false)?.identity() != dir.identity() {
                return Err(OFF);
            }
        }
        Ok(())
    }

    #[cfg(windows)]
    fn checkpoint(
        &self,
        dir: &FlatDirectory,
        name: &OsStr,
        prior: Option<&FileObservation>,
        bytes: Option<&[u8]>,
    ) -> Result<(), MigrationError> {
        let authority = || {
            self.bound(dir).map_err(|_| String::new())?;
            if seed::read(dir, name).map_err(|_| String::new())?.as_ref() != prior {
                return Err(String::new());
            }
            Ok(())
        };
        if let Some(contents) = bytes {
            let link = self.lock.link();
            let outcome = if dir.identity() == link.identity() {
                if name != OsStr::new(LEDGER) {
                    return Err(OFF);
                }
                io::atomic_replace_detailed_bound_checked(
                    link,
                    self.lock.held(),
                    name,
                    contents,
                    0o600,
                    &authority,
                )
            } else {
                io::atomic_replace_from_bound_stage_checked(
                    dir, dir, name, contents, 0o600, &authority,
                )
            }
            .map_err(|_| OFF)?;
            if !matches!(outcome, io::DetailedAtomicOutcome::Published) {
                return Err(OFF);
            }
        } else {
            authority().map_err(|_| OFF)?;
        }
        self.bound(dir)
    }

    #[cfg(windows)]
    fn publish(
        &self,
        dir: &FlatDirectory,
        name: &OsStr,
        prior: Option<&FileObservation>,
        bytes: &[u8],
    ) -> Result<(), MigrationError> {
        self.checkpoint(dir, name, prior, Some(bytes))
    }

    #[cfg(windows)]
    fn confirm(&self, dir: &FlatDirectory, file: &FileObservation) -> Result<(), MigrationError> {
        self.checkpoint(dir, &file.entry.name, Some(file), None)
    }

    #[cfg(unix)]
    fn publish(
        &self,
        dir: &FlatDirectory,
        name: &OsStr,
        prior: Option<&FileObservation>,
        bytes: &[u8],
    ) -> Result<(), MigrationError> {
        let validate = || {
            self.bound(dir)?;
            if seed::read(dir, name)?.as_ref() != prior {
                return Err(OFF);
            }
            Ok(())
        };
        let result = io::atomic_replace_bound_checked(dir, name, bytes, 0o600, &|| {
            validate().map_err(|_| String::new())
        });
        let Ok(io::BoundAtomicOutcome::Published { observation }) = result else {
            return Err(OFF);
        };
        if observation.bytes != bytes || seed::read(dir, name)?.as_ref() != Some(&observation) {
            return Err(OFF);
        }
        self.bound(dir)
    }

    // A prior writer may have renamed successfully but failed to sync.
    // Re-establish durability from the retained file before proceeding.
    #[cfg(unix)]
    fn confirm(&self, dir: &FlatDirectory, file: &FileObservation) -> Result<(), MigrationError> {
        self.bound(dir)?;
        let held = dir.open_regular_file(&file.entry).map_err(|_| OFF)?;
        held.sync_all().map_err(|_| OFF)?;
        fsync(dir).map_err(|_| OFF)?;
        if seed::read(dir, &file.entry.name)?.as_ref() != Some(file) {
            return Err(OFF);
        }
        self.bound(dir)
    }

    fn confirm_record(&self, record: &OperationRecord) -> Result<(), MigrationError> {
        let ops = self.operations(false)?;
        let name = format!("{}.json", record.operation_id);
        let file = seed::read(&ops, OsStr::new(&name))?.ok_or(OFF)?;
        if serde_json::from_slice::<OperationRecord>(&file.bytes).map_err(|_| OFF)? != *record {
            return Err(OFF);
        }
        self.confirm(&ops, &file)
    }

    fn confirm_row(&self, record: &OperationRecord) -> Result<(), MigrationError> {
        let ledger = self.ledger()?;
        if !self
            .lock
            .entries(&ledger.bytes)
            .map_err(|_| OFF)?
            .iter()
            .any(|row| Some(&row.fingerprint) == record.issued_cid.as_ref())
        {
            return Err(DENY);
        }
        self.confirm(self.lock.link(), &ledger)
    }

    pub(super) fn save(&self, record: &OperationRecord) -> Result<(), MigrationError> {
        let ops = self.operations(record.checkpoint == OperationCheckpoint::Reserved)?;
        let name = format!("{}.json", record.operation_id);
        let name = OsStr::new(&name);
        let prior = seed::read(&ops, name)?;
        let bytes =
            io::serialize_json_bytes(record, JsonWriteOptions::default()).map_err(|_| OFF)?;
        self.publish(&ops, name, prior.as_ref(), &bytes)
    }

    pub(super) fn add(
        &self,
        caller: &ClientEntry,
        record: &OperationRecord,
    ) -> Result<(), MigrationError> {
        if record.checkpoint != OperationCheckpoint::CertRecorded {
            return Err(OFF);
        }
        self.confirm_record(record)?;
        let ledger = self.ledger()?;
        let entries = self.lock.entries(&ledger.bytes).map_err(|_| OFF)?;
        if !entries
            .iter()
            .any(|row| row.fingerprint == caller.fingerprint)
        {
            return Err(DENY);
        }
        if entries
            .iter()
            .any(|row| Some(&row.fingerprint) == record.issued_cid.as_ref())
        {
            return self.confirm(self.lock.link(), &ledger);
        }
        let bytes = self
            .lock
            .append_device(&ledger.bytes, operation_entry(caller, record)?)
            .map_err(|_| OFF)?;
        self.access
            .files
            .validate_inventory(&bytes)
            .map_err(|_| OFF)?;
        self.publish(self.lock.link(), OsStr::new(LEDGER), Some(&ledger), &bytes)
    }
}
