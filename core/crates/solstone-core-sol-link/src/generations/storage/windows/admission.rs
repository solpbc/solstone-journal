// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::restore_import::ledger::seed_inventory;
use super::*;
use io::whole_journal_restore::{TargetUse, whole_journal_restore_blocks};
use io::windows_sync_dir::read_single_link_file;

const LEDGER: &str = "authorized_clients.json";

/// Release the ordinary ledger lock before ending restore exclusion.
pub struct AdmissionLedger<'a> {
    files: &'a HomeFiles,
    lock: io::BoundParentLock,
    link: WindowsFlatDirectory,
    target: TargetUse,
}

impl HomeFiles {
    fn ledger_binding(&self, target: &TargetUse, link: &WindowsFlatDirectory) -> Result<()> {
        let root = target.root();
        if io::read_only_locks_enabled()
            || root.identity() != self.root.identity()
            || whole_journal_restore_blocks(root.canonical_path())
            || self.check_identity()?.identity() != link.identity()
        {
            return Err(BAD);
        }
        root.revalidate_canonical_binding().map_err(|_| BAD)?;
        link.revalidate_bound().map_err(|_| BAD)
    }

    /// Acquire before the generation lock. Do not retain over network waits.
    pub fn admission_ledger(&self, target: TargetUse) -> Result<AdmissionLedger<'_>> {
        let link = self.check_identity()?;
        self.ledger_binding(&target, &link)?;
        let lock = io::hold_exclusive_parent_lock_bound_checked(
            &link,
            OsStr::new(LEDGER),
            &self.root.canonical_path().join("link"),
            io::LockOptions::default(),
            &|| {
                self.ledger_binding(&target, &link)
                    .map_err(|_| String::new())
            },
        )
        .map_err(|_| BAD)?;
        let ledger = AdmissionLedger {
            files: self,
            lock,
            link,
            target,
        };
        ledger.current().then_some(ledger).ok_or(BAD)
    }
}

impl AdmissionLedger<'_> {
    pub fn current(&self) -> bool {
        self.files.ledger_binding(&self.target, &self.link).is_ok()
            && self
                .lock
                .revalidate_bound(&self.link, OsStr::new("authorized_clients.json.lock"))
                .is_ok()
    }

    pub(in crate::generations::storage) fn move_context(
        &self,
    ) -> Result<(&HomeFiles, crate::committed::CommittedIdentity)> {
        let identity = load_committed_identity_bound(&self.target.root()).map_err(|_| BAD)?;
        if identity.instance_id().replace('-', "") != self.files.name || !self.current() {
            return Err(BAD);
        }
        Ok((self.files, identity))
    }

    /// Membership is necessary for a live device and never overrides retirement.
    pub fn permits(&self, cid: [u8; 32]) -> Result<bool> {
        if !self.current() {
            return Err(BAD);
        }
        let read = || read_single_link_file(&self.link, OsStr::new(LEDGER)).map_err(|_| BAD);
        let Some(ledger) = read()? else {
            return (self.current() && read()?.is_none())
                .then_some(false)
                .ok_or(BAD);
        };
        let member = seed_inventory(self.files.jid, ledger.bytes())?.contains(&cid);
        let _held = ledger.verify_and_hold(&self.link).map_err(|_| BAD)?;
        self.current().then_some(member).ok_or(BAD)
    }
}
