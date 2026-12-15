// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::restore_import::ledger::seed_inventory;
use super::*;
use crate::ledger::AuthorizationGuard;
use io::whole_journal_restore::TargetUse;

const LEDGER: &str = "authorized_clients.json";

/// Keep target use until the bound authorization lock has been released.
/// Only read membership for live devices. A tombstone needs no ledger row.
pub struct AdmissionLedger<'a> {
    files: &'a HomeFiles,
    lock: AuthorizationGuard,
    target: TargetUse,
}

impl HomeFiles {
    pub(crate) fn validate_inventory(&self, bytes: &[u8]) -> Result<()> {
        seed_inventory(self.jid, bytes).map(|_| ())
    }

    pub(crate) fn omit_retired(
        &self,
        bytes: &[u8],
        retired: &std::collections::BTreeSet<[u8; 32]>,
    ) -> Result<Option<Vec<u8>>> {
        super::super::restore_import::ledger::omit_retired(self.jid, bytes, retired)
    }

    pub fn admission_ledger(&self, target: TargetUse) -> Result<AdmissionLedger<'_>> {
        let lock = AuthorizationGuard::acquire(&target).map_err(|_| BAD)?;
        let guard = AdmissionLedger {
            files: self,
            lock,
            target,
        };
        guard.current().then_some(guard).ok_or(BAD)
    }
}

impl AdmissionLedger<'_> {
    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        any(feature = "test-hooks", all(test, feature = "full-tests"))
    ))]
    pub(in crate::generations::storage) fn move_context(
        &self,
    ) -> Result<(&HomeFiles, crate::committed::CommittedIdentity)> {
        if !self.current() || io::read_only_locks_enabled() {
            return Err(BAD);
        }
        let identity = load_committed_identity_bound(&self.target.root()).map_err(|_| BAD)?;
        if identity.instance_id().replace('-', "") != self.files.name {
            return Err(BAD);
        }
        Ok((self.files, identity))
    }

    pub fn current(&self) -> bool {
        self.files.owns_journal(&self.target.root()) && self.lock.check().is_ok()
    }

    pub fn permits(&self, cid: [u8; 32]) -> Result<bool> {
        if !self.current() {
            return Err(BAD);
        }
        let link = self.files.check_identity()?;
        let file = Held::capture(&link, LEDGER)?;
        let authorized = match &file {
            Some(ledger) => seed_inventory(self.files.jid, &ledger.observed.bytes)?.contains(&cid),
            None => false,
        };
        Held::verify(&file, &link, LEDGER)?;
        if !self.current() {
            return Err(BAD);
        }
        Ok(authorized)
    }
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(feature = "test-hooks", all(test, feature = "full-tests"))
))]
mod successor;

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(feature = "test-hooks", all(test, feature = "full-tests"))
))]
mod pairing;
