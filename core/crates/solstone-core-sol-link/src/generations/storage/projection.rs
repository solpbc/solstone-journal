// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::{
    generations::{
        publication::admission::{Candidate, PairProjection, Status},
        storage::restore_import::ledger::{move_fingerprint, pair_row, seed_inventory},
    },
    ledger::{ClientEntry, ClientRole},
    pairing_identity::Platform,
};
use spl_core::proof::ProofKind;

pub(super) fn successor(jid: Id, bytes: &[u8], c: Candidate) -> Result<Option<Vec<u8>>> {
    let old = c.predecessor.ok_or(BAD)?.cid;
    let new = c.identity.cid;
    if old == new {
        return Err(BAD);
    }
    let ids = seed_inventory(jid, bytes)?;
    let replace = match (c.status, c.kind, ids.contains(&old), ids.contains(&new)) {
        (Status::Moving | Status::Active, ProofKind::Traffic, true, false) => {
            Some(move_fingerprint(jid, bytes, old, new)?)
        }
        (Status::Active, _, false, true) => None,
        _ => return Err(BAD),
    };
    Ok(replace)
}

pub(super) fn pair(
    jid: Id,
    roots: [solstone_core_journal_io::ObjectIdentity; 2],
    instance_id: &str,
    bytes: Option<&[u8]>,
    pair: &PairProjection<'_>,
) -> Result<Option<Vec<u8>>> {
    let c = pair.candidate;
    if pair.roots != Some(roots)
        || c.predecessor.is_some()
        || !matches!(c.status, Status::Provisional | Status::Active)
        || c.kind != ProofKind::Traffic
    {
        return Err(BAD);
    }
    let stage = pair.stage;
    let at = stage.timestamp().ok_or(BAD)?;
    let cid = c.identity.cid;
    let digest = cid.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let mut entry = ClientEntry::new(
        format!("sha256:{digest}"),
        &stage.label,
        at,
        instance_id,
        ClientRole::from_wire(Some(&stage.role)),
    );
    entry.client_label = stage.client_label.clone().unwrap_or_default();
    entry.platform = stage.platform.as_deref().and_then(Platform::from_wire);
    pair_row(jid, bytes, cid, entry, c.status == Status::Active)
}
