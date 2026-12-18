// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! SPL/2 home transitions. The journal serializes a transaction with
//! authorization, commits the single identity record, and applies
//! cancellations before acknowledging.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub mod carriers;
mod storage;
mod succession;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use storage::files::AdmissionLedger;
#[cfg(all(test, unix))]
pub(crate) use storage::files::FIXED_MODES;
#[cfg(any(unix, windows))]
pub use storage::files::HomeFiles;
pub use storage::publication;

use spl_core::{
    ca::sha256,
    generation::Parents,
    movement::{MoveRequest, Moved, Receipt},
    proof::{Lookup, ProofKind, Tombstone},
};

pub type Id = [u8; 16];
pub type Cid = [u8; 32];
const PROVISIONAL: u64 = 15 * 60;
const RETENTION: u64 = 90 * 24 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    Ineligible,
    Collision,
    Replay,
    Unavailable,
}

type Result<T> = std::result::Result<T, Denied>;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(Debug))]
enum Retirement {
    Revoked,
    Replaced,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(Debug))]
enum Phase {
    Provisional(u64),
    Migrating,
    Moving(u64),
    Active,
    Retired(Retirement, u64),
}

impl Phase {
    fn cleanup_due(self, now: u64) -> bool {
        self.expired(now)
            || matches!(self, Self::Retired(_, at) if now.saturating_sub(at) >= RETENTION)
    }

    fn expired(self, now: u64) -> bool {
        matches!(self, Self::Provisional(until) | Self::Moving(until) if now >= until)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Relation {
    promoted: bool,
    parent: Id,
    parent_cid: Cid,
    operation_hash: [u8; 32],
}

enum Secret {
    Live(Parents, Option<Box<Receipt>>),
    Retired(Tombstone),
}

struct Row {
    cid: Cid,
    origin: Option<Relation>,
    floor: bool,
    phase: Phase,
    secret: Secret,
    staging: Option<storage::Staging>,
}

/// In-memory view of one validated journal's SPL/2 identity record.
pub struct Generations {
    jid: Id,
    rows: BTreeMap<Id, Row>,
}

impl fmt::Debug for Generations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Generations([redacted])")
    }
}

/// Unique to this in-flight pairing issuance. Nothing is persisted until commit.
pub struct Issued {
    jid: Id,
    id: Id,
    cid: Cid,
}

/// One transition to commit and apply before returning a traffic verdict.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub enum Promotion {
    Existing,
    Paired(Cid),
    /// Close legacy carriers and in-flight issuance for this cid.
    Enforced(Cid),
    /// Close all predecessor carriers and record one owner event.
    Moved {
        predecessor: Id,
        successor: Id,
    },
}

/// Cancel carriers and issuance for the affected identities.
#[derive(PartialEq, Eq)]
pub struct Removal {
    pub generations: BTreeSet<Id>,
    pub certificates: BTreeSet<Cid>,
}

fn operation_hash(predecessor: Id, operation: Id) -> [u8; 32] {
    let mut fields = [0; 36];
    fields[1] = 16;
    fields[2..18].copy_from_slice(&predecessor);
    fields[19] = 16;
    fields[20..].copy_from_slice(&operation);
    sha256(&fields)
}

impl Generations {
    pub fn new(jid: Id) -> Self {
        Self {
            jid,
            rows: BTreeMap::new(),
        }
    }

    /// A negative filter only. The live authorization ledger must also admit.
    pub fn permits_legacy(&self, cid: Cid) -> bool {
        !self
            .rows
            .values()
            .any(|r| r.cid == cid && (r.floor || matches!(r.phase, Phase::Retired(..))))
    }

    fn unused(&self, id: Id) -> Result<()> {
        if self.rows.contains_key(&id) {
            return Err(Denied::Collision);
        }
        Ok(())
    }

    pub(crate) fn fresh_cid(&self, cid: Cid) -> Result<()> {
        if self.rows.values().any(|row| row.cid == cid) {
            return Err(Denied::Collision);
        }
        Ok(())
    }

    fn new_leaf(&self, id: Id, cid: Cid) -> Result<()> {
        self.unused(id)?;
        self.fresh_cid(cid)
    }

    /// Validate uniqueness before returning the signed leaf. The caller also
    /// rejects collisions with legacy cids in the authorization ledger.
    /// Nothing is written to disk until the matching verified COMMIT arrives.
    pub fn issue(&self, id: Id, cid: Cid) -> Result<Issued> {
        self.new_leaf(id, cid)?;
        Ok(Issued {
            jid: self.jid,
            id,
            cid,
        })
    }

    /// Call only inside the matching verified COMMIT callback.
    pub fn commit(&mut self, ticket: Issued, parents: Parents, now: u64) -> Result<()> {
        let until = now.checked_add(PROVISIONAL).ok_or(Denied::Unavailable)?;
        if ticket.jid != self.jid {
            return Err(Denied::Ineligible);
        }
        self.new_leaf(ticket.id, ticket.cid)?;
        self.rows.insert(
            ticket.id,
            Row {
                cid: ticket.cid,
                origin: None,
                floor: true,
                phase: Phase::Provisional(until),
                secret: Secret::Live(parents, None),
                staging: None,
            },
        );
        Ok(())
    }

    /// Only on an admitted and still authorized legacy carrier.
    pub fn migrate(&mut self, id: Id, cid: Cid, parents: Parents) -> Result<()> {
        self.unused(id)?;
        if !self.permits_legacy(cid) {
            return Err(Denied::Ineligible);
        }
        self.rows
            .retain(|_, row| !(row.cid == cid && !row.floor && row.phase == Phase::Migrating));
        self.rows.insert(
            id,
            Row {
                cid,
                origin: None,
                floor: false,
                phase: Phase::Migrating,
                secret: Secret::Live(parents, None),
                staging: None,
            },
        );
        Ok(())
    }

    /// Apply eligibility before verification even when cleanup is delayed.
    pub fn lookup(&self, id: Id, kind: ProofKind, now: u64) -> Lookup<'_> {
        let Some(row) = self.rows.get(&id) else {
            return Lookup::Unknown;
        };
        match (row.phase, &row.secret) {
            (Phase::Retired(_, at), Secret::Retired(keys))
                if now.saturating_sub(at) < RETENTION =>
            {
                Lookup::Retired(id, keys)
            }
            (Phase::Retired(..), _) => Lookup::Unknown,
            (phase, _)
                if phase.expired(now)
                    || (kind == ProofKind::Move
                        && (phase != Phase::Active || row.staging.is_some())) =>
            {
                Lookup::Unknown
            }
            (_, Secret::Live(keys, _)) => Lookup::Live {
                id,
                dev: &keys.dev,
                mig: &keys.mig,
            },
            _ => Lookup::Unavailable,
        }
    }

    fn active(&self, id: Id) -> Result<(Cid, &Parents)> {
        match self.rows.get(&id) {
            Some(row) if row.phase == Phase::Active && row.staging.is_none() => match &row.secret {
                Secret::Live(keys, None) => Ok((row.cid, keys)),
                _ => Err(Denied::Ineligible),
            },
            _ => Err(Denied::Ineligible),
        }
    }

    /// Check before signing another leaf. While a move is pending, an identical
    /// retry returns the cached receipt and a changed nonce or CSR is refused.
    pub fn retry(&self, parent: Id, request: &MoveRequest, now: u64) -> Result<Option<&Receipt>> {
        self.active(parent)?;
        let digest = operation_hash(parent, request.operation());
        for row in self.rows.values() {
            if !row
                .origin
                .is_some_and(|r| r.parent == parent && r.operation_hash == digest)
            {
                continue;
            }
            let Phase::Moving(until) = row.phase else {
                return Err(Denied::Replay);
            };
            if now >= until {
                return Ok(None);
            }
            let Secret::Live(_, Some(saved)) = &row.secret else {
                return Err(Denied::Unavailable);
            };
            if saved.response_for(parent, request).is_none() {
                return Err(Denied::Replay);
            }
            return Ok(Some(saved));
        }
        Ok(None)
    }

    /// Supply the validated request and a fresh certificate issued for it.
    /// Persist before releasing MOVED. All fallible work precedes replacement.
    pub fn stage_move(
        &mut self,
        parent: Id,
        request: MoveRequest,
        id: Id,
        nonce: [u8; 32],
        leaf: &[u8],
        now: u64,
    ) -> Result<()> {
        if self.retry(parent, &request, now)?.is_some() {
            return Err(Denied::Replay);
        }
        let cid = sha256(leaf);
        self.new_leaf(id, cid)?;
        let until = now.checked_add(PROVISIONAL).ok_or(Denied::Unavailable)?;
        let (parent_cid, parent_keys) = self.active(parent)?;
        let response = Moved::issue(&request, id, nonce, leaf).ok_or(Denied::Ineligible)?;
        let keys = response
            .parents(&request, &parent_keys.mig, &self.jid)
            .ok_or(Denied::Unavailable)?;
        let origin = Relation {
            promoted: false,
            parent,
            parent_cid,
            operation_hash: operation_hash(parent, request.operation()),
        };
        let receipt = Receipt::new(parent, request, response).ok_or(Denied::Unavailable)?;
        self.rows.retain(|_, row| {
            !(matches!(row.phase, Phase::Moving(_))
                && row.origin.is_some_and(|r| r.parent == parent))
        });
        self.rows.insert(
            id,
            Row {
                cid,
                origin: Some(origin),
                floor: true,
                phase: Phase::Moving(until),
                secret: Secret::Live(keys, Some(Box::new(receipt))),
                staging: None,
            },
        );
        Ok(())
    }

    fn tombstone(&self, id: Id, now: u64) -> Result<Secret> {
        now.checked_add(RETENTION).ok_or(Denied::Unavailable)?;
        let Some(Row {
            secret: Secret::Live(keys, _),
            ..
        }) = self.rows.get(&id)
        else {
            return Err(Denied::Unavailable);
        };
        Tombstone::derive(&keys.dev, &keys.mig)
            .map(Secret::Retired)
            .ok_or(Denied::Unavailable)
    }

    /// Call only after verifying fresh traffic AUTH under the same lock.
    pub fn promote(&mut self, id: Id, now: u64) -> Result<Promotion> {
        if self.rows.get(&id).is_some_and(|row| row.staging.is_some()) {
            return Err(Denied::Ineligible);
        }
        self.promote_locked(id, now)
    }

    fn promote_locked(&mut self, id: Id, now: u64) -> Result<Promotion> {
        let row = self.rows.get(&id).ok_or(Denied::Ineligible)?;
        if row.phase.expired(now) || !matches!(row.secret, Secret::Live(..)) {
            return Err(Denied::Ineligible);
        }
        let effect = match row.phase {
            Phase::Active => return Ok(Promotion::Existing),
            Phase::Provisional(_) => Promotion::Paired(row.cid),
            Phase::Migrating => Promotion::Enforced(row.cid),
            Phase::Moving(_) => {
                let parent = row.origin.ok_or(Denied::Unavailable)?.parent;
                self.active(parent)?;
                let tombstone = self.tombstone(parent, now)?;
                let parent_row = self.rows.get_mut(&parent).expect("active parent");
                parent_row.secret = tombstone;
                parent_row.phase = Phase::Retired(Retirement::Replaced, now);
                Promotion::Moved {
                    predecessor: parent,
                    successor: id,
                }
            }
            Phase::Retired(..) => return Err(Denied::Ineligible),
        };
        let row = self.rows.get_mut(&id).expect("checked generation");
        if let Some(origin) = &mut row.origin {
            origin.promoted = true;
        }
        row.phase = Phase::Active;
        row.floor = true;
        if let Secret::Live(_, replay) = &mut row.secret {
            *replay = None;
        }
        Ok(effect)
    }

    /// Explicit owner action. Walk surviving move relations (covering an active
    /// device plus any in-flight or in-window successor).
    pub fn revoke(&mut self, cid: Cid, now: u64) -> Result<Removal> {
        let affected = self.affected(self.descendants(cid));
        self.revoke_set(&affected, now)?;
        Ok(affected)
    }

    fn revoke_set(&mut self, affected: &Removal, now: u64) -> Result<bool> {
        let mut prepared = Vec::new();
        for &id in &affected.generations {
            let Some(row) = self.rows.get(&id) else {
                continue;
            };
            if !row.phase.expired(now) && !matches!(row.phase, Phase::Retired(..)) {
                prepared.push((id, self.tombstone(id, now)?));
            }
        }
        let mut changed = self.expire(now);
        for (id, secret) in prepared {
            if let Some(row) = self.rows.get_mut(&id) {
                row.staging = None;
                row.secret = secret;
                row.phase = Phase::Retired(Retirement::Revoked, now);
                changed = true;
            }
        }
        // Flip a still-valid Replaced predecessor to Revoked while preserving its
        // original timestamp so startup recovery removes it without extending TTL.
        for &id in &affected.generations {
            if let Some(row) = self.rows.get_mut(&id)
                && let Phase::Retired(Retirement::Replaced, at) = row.phase
            {
                row.phase = Phase::Retired(Retirement::Revoked, at);
                changed = true;
            }
        }
        Ok(changed)
    }

    /// Remove expired provisional/move rows and tombstones past the retention TTL.
    pub fn expire(&mut self, now: u64) -> bool {
        let before = self.rows.len();
        self.rows.retain(|_, row| !row.phase.cleanup_due(now));
        self.rows.len() != before
    }
}

#[cfg(test)]
mod tests;
