// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::{
    generations::{
        publication::admission::{PairProjection, Status},
        storage::restore_import::ledger::pair_row,
    },
    ledger::{ClientEntry, ClientRole},
    pairing_identity::Platform,
};
use spl_core::proof::ProofKind;

impl AdmissionLedger<'_> {
    pub fn pairing(&self, pair: PairProjection<'_>) -> Result<()> {
        let c = pair.candidate;
        if pair.roots != Some(self.files.view_roots())
            || c.predecessor.is_some()
            || !matches!(c.status, Status::Provisional | Status::Active)
            || c.kind != ProofKind::Traffic
        {
            return Err(BAD);
        }
        let (files, identity) = self.move_context()?;
        let stage = pair.stage;
        let at = stage.timestamp().ok_or(BAD)?;
        let cid = c.identity.cid;
        let digest = cid.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut entry = ClientEntry::new(
            format!("sha256:{digest}"),
            &stage.label,
            at,
            identity.instance_id(),
            ClientRole::from_wire(Some(&stage.role)),
        );
        entry.client_label = stage.client_label.clone().unwrap_or_default();
        entry.platform = stage.platform.as_deref().and_then(Platform::from_wire);
        let link = files.check_identity()?;
        let held = Held::capture(&link, LEDGER)?;
        let replacement = pair_row(
            files.jid,
            held.as_ref().map(|h| h.observed.bytes.as_slice()),
            cid,
            entry,
            c.status == Status::Active,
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
