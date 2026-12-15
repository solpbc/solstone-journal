// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Project one committed successor onto the authorized certificate ledger.
//! The promoted relation is durable before this projection can change.

use super::super::super::restore_import::ledger::move_fingerprint;
use super::*;
use crate::generations::publication::admission::{Candidate, Committed, Status};
use spl_core::proof::ProofKind;

impl AdmissionLedger<'_> {
    fn successor_row(
        &self,
        c: Candidate,
    ) -> Result<(FlatDirectory, Option<Held>, Option<Vec<u8>>)> {
        let old = c.predecessor.ok_or(BAD)?.cid;
        let new = c.identity.cid;
        if old == new || !self.current() || io::read_only_locks_enabled() {
            return Err(BAD);
        }
        let link = self.files.check_identity()?;
        let held = Held::capture(&link, LEDGER)?;
        let bytes = &held.as_ref().ok_or(BAD)?.observed.bytes;
        let ids = seed_inventory(self.files.jid, bytes)?;
        let replace = match (c.status, c.kind, ids.contains(&old), ids.contains(&new)) {
            (Status::Moving | Status::Active, ProofKind::Traffic, true, false) => {
                Some(move_fingerprint(self.files.jid, bytes, old, new)?)
            }
            (Status::Active, _, false, true) => None,
            _ => return Err(BAD),
        };
        Held::verify(&held, &link, LEDGER)?;
        Ok((link, held, replace))
    }

    /// Check the complete source row before retiring any generation.
    pub fn check_successor(&self, c: Candidate) -> Result<()> {
        self.successor_row(c).map(|_| ())
    }

    /// Called only under the still-held admission guards after publication.
    pub fn project_successor(&self, committed: &Committed) -> Result<()> {
        if !committed.bound_to(self.files.view_roots()) {
            return Err(BAD);
        }
        self.project_with(committed.candidate, sync)
    }

    pub(in crate::generations::storage::unix) fn project_with(
        &self,
        candidate: Candidate,
        checkpoint: impl FnOnce(&FlatDirectory) -> Result<()>,
    ) -> Result<()> {
        let (link, held, replace) = self.successor_row(candidate)?;
        self.publish_ledger(link, held, replace, checkpoint)
    }

    pub(super) fn publish_ledger(
        &self,
        link: FlatDirectory,
        mut held: Option<Held>,
        replace: Option<Vec<u8>>,
        checkpoint: impl FnOnce(&FlatDirectory) -> Result<()>,
    ) -> Result<()> {
        let current = || {
            if !self.current()
                || io::read_only_locks_enabled()
                || self.files.roots()?.identity() != link.identity()
            {
                return Err(BAD);
            }
            Ok(())
        };
        if let Some(bytes) = replace {
            let result =
                io::atomic_replace_bound_checked(&link, OsStr::new(LEDGER), &bytes, 0o600, &|| {
                    current()
                        .and_then(|()| Held::verify(&held, &link, LEDGER))
                        .map_err(|_| String::new())
                })
                .map_err(|_| BAD)?;
            let BoundAtomicOutcome::Published { observation } = result else {
                return Err(BAD);
            };
            held = Held::capture(&link, LEDGER)?;
            if held.as_ref().ok_or(BAD)?.observed != observation || observation.bytes != bytes {
                return Err(BAD);
            }
        }
        // A previous rename might be visible without proven durability.
        // Checkpoint even an unchanged row before allowing a fresh verdict.
        current()?;
        held.as_ref().ok_or(BAD)?.file.sync_all().map_err(|_| BAD)?;
        checkpoint(&link)?;
        Held::verify(&held, &link, LEDGER)?;
        current()
    }
}
