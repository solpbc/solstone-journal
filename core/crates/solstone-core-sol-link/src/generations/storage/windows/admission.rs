// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::{
    projection,
    publication::admission::{Candidate, Committed, PairProjection},
    restore_import::ledger::seed_inventory,
};
use super::*;
use crate::generations::Cid;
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
    pub fn owns_journal(&self, root: &io::JournalRoot) -> bool {
        self.root.identity() == root.identity()
            && root.revalidate_canonical_binding().is_ok()
            && self.check_identity().is_ok()
    }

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

    fn project(
        &self,
        committed: bool,
        plan: impl FnOnce(Option<&[u8]>) -> Result<Option<Vec<u8>>>,
    ) -> Result<()> {
        if !self.current() || !io::preflight_ntfs_ledger(&self.link, &self.lock) {
            return Err(BAD);
        }
        let read = || read_single_link_file(&self.link, OsStr::new(LEDGER)).map_err(|_| BAD);
        let held = read()?;
        let replacement = plan(held.as_ref().map(|r| r.bytes()))?;
        if committed {
            io::checkpoint_ntfs_ledger(
                &self.link,
                &self.lock,
                held.as_ref(),
                replacement.as_deref(),
                &|| self.current().then_some(()).ok_or_else(String::new),
            )
            .map_err(|_| BAD)?;
        } else if let Some(held) = held {
            let _verified = held.verify_and_hold(&self.link).map_err(|_| BAD)?;
            return self.current().then_some(()).ok_or(BAD);
        } else if read()?.is_some() {
            return Err(BAD);
        }
        self.current().then_some(()).ok_or(BAD)
    }

    pub fn check_successor(
        &self,
        c: Candidate,
        transfers: &std::collections::BTreeMap<Cid, Cid>,
    ) -> Result<()> {
        if c.status == crate::generations::publication::admission::Status::Moving
            && !crate::device_migration::can_promote(
                &self.target,
                c.predecessor.ok_or(BAD)?.cid,
                transfers,
            )
        {
            return Err(BAD);
        }
        self.project(false, |bytes| {
            projection::successor(self.files.jid, bytes.ok_or(BAD)?, c)
        })
    }

    pub fn project_successor(&self, committed: &Committed) -> Result<()> {
        if !committed.bound_to(self.files.view_roots()) {
            return Err(BAD);
        }
        self.project(true, |bytes| {
            projection::successor(self.files.jid, bytes.ok_or(BAD)?, committed.candidate)
        })
    }

    pub fn pairing(&self, pair: PairProjection<'_>) -> Result<()> {
        let (files, identity) = self.move_context()?;
        self.project(pair.committed, |bytes| {
            projection::pair(
                files.jid,
                files.view_roots(),
                identity.instance_id(),
                bytes,
                &pair,
            )
        })?;
        if pair.committed && !self.permits(pair.candidate.identity.cid)? {
            return Err(BAD);
        }
        Ok(())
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
