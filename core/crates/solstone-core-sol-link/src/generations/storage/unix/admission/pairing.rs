// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{publication::admission::PairProjection, storage::projection};

impl AdmissionLedger<'_> {
    pub fn pairing(&self, pair: PairProjection<'_>) -> Result<()> {
        let cid = pair.candidate.identity.cid;
        let (files, identity) = self.move_context()?;
        let link = files.check_identity()?;
        let held = Held::capture(&link, LEDGER)?;
        let replacement = projection::pair(
            files.jid,
            files.view_roots(),
            identity.instance_id(),
            held.as_ref().map(|h| h.observed.bytes.as_slice()),
            &pair,
        )?;
        Held::verify(&held, &link, LEDGER)?;
        if pair.committed {
            self.publish_ledger(link, held, replacement, sync)?;
            if !self.permits(cid)? {
                return Err(BAD);
            }
        }
        Ok(())
    }
}
