// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! SPL/2 home transitions. The journal serializes a transaction with
//! authorization, commits both stores and applies cancellations before ok.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub mod carriers;
mod storage;
mod succession;
#[cfg(unix)]
pub use storage::unix::HomeFiles;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use storage::unix::{AdmissionLedger, restore as unix_restore};
#[cfg(windows)]
pub use storage::windows::{AdmissionLedger, HomeFiles};
pub use storage::{Records, publication, restore_import};
use succession::Rekey;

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
enum Retirement {
    Revoked,
    Replaced,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    Issued,
    Provisional(u64),
    Migrating,
    Moving(u64),
    Active,
    Unknown,
    Omitted,
    Retired(Retirement, u64),
    Purged(Retirement, u64),
}

impl Phase {
    fn cleanup_due(self, now: u64) -> bool {
        self.expired(now) || matches!(self,Self::Retired(_,at) if now.saturating_sub(at)>=RETENTION)
    }
    fn expired(self, now: u64) -> bool {
        matches!(self,Self::Provisional(until)|Self::Moving(until) if now>=until)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Relation {
    promoted: bool,
    parent: Id,
    operation_hash: [u8; 32],
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    cid: Cid,
    origin: Option<Relation>,
    floor: bool,
    phase: Phase,
}

// This permanent, keyless history belongs outside the backup boundary.
#[derive(Default)]
struct Lineage {
    rows: BTreeMap<Id, Record>,
    // A backup carries retirement by key id, with no certificate or parent.
    detached: BTreeMap<Id, Phase>,
    // None only on the original home. Empty is a durable owner decision.
    confirmed: Option<BTreeSet<Cid>>,
    removed: BTreeSet<Cid>,
    rekeys: BTreeMap<Cid, Rekey>,
    successors: BTreeMap<Cid, Cid>,
}

impl Lineage {
    fn allowed(&self, cid: Cid) -> bool {
        self.confirmed.as_ref().is_none_or(|set| set.contains(&cid))
    }
    fn issued(&mut self, cid: Cid) {
        if let Some(set) = &mut self.confirmed {
            set.insert(cid);
        }
    }

    fn phase(&self, id: Id) -> Option<Phase> {
        self.rows
            .get(&id)
            .map(|r| r.phase)
            .or_else(|| self.detached.get(&id).copied())
    }
}

enum Secret {
    Live(Parents, Option<Box<Receipt>>),
    Retired(Tombstone),
}

/// In-memory view of one validated journal. Never serialize this union.
pub struct Generations {
    jid: Id,
    history: Lineage,
    keys: BTreeMap<Id, Secret>,
    staged: BTreeMap<Id, storage::Staging>,
}

impl fmt::Debug for Generations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Generations([redacted])")
    }
}

/// Unique to this issuance. Dropping it leaves the cid excluded.
pub struct Issued {
    jid: Id,
    id: Id,
    cid: Cid,
}

/// One transition to commit and apply before returning a traffic verdict.
#[derive(Clone, Copy, PartialEq, Eq)]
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
            history: Lineage::default(),
            keys: BTreeMap::new(),
            staged: BTreeMap::new(),
        }
    }

    /// A negative filter only. The live authorization ledger must also admit.
    pub fn permits_legacy(&self, cid: Cid) -> bool {
        self.history.allowed(cid)
            && !self.history.removed.contains(&cid)
            && !self.history.successors.contains_key(&cid)
            && !self.history.rows.values().any(|r| r.cid == cid && r.floor)
    }

    fn unused(&self, id: Id) -> Result<()> {
        if self.history.rows.contains_key(&id)
            || self.history.detached.contains_key(&id)
            || self.keys.contains_key(&id)
        {
            return Err(Denied::Collision);
        }
        Ok(())
    }

    fn new_leaf(&self, id: Id, cid: Cid) -> Result<()> {
        self.unused(id)?;
        self.fresh_cid(cid)
    }

    /// Commit before returning the leaf. The caller also rejects collisions
    /// with legacy cids in the authorization ledger.
    pub fn issue(&mut self, id: Id, cid: Cid) -> Result<Issued> {
        self.new_leaf(id, cid)?;
        self.history.issued(cid);
        self.history.rows.insert(
            id,
            Record {
                cid,
                origin: None,
                floor: true,
                phase: Phase::Issued,
            },
        );
        Ok(Issued {
            jid: self.jid,
            id,
            cid,
        })
    }

    /// Call only inside the matching verified COMMIT callback.
    pub fn commit(&mut self, ticket: Issued, parents: Parents, now: u64) -> Result<()> {
        let until = now.checked_add(PROVISIONAL).ok_or(Denied::Unavailable)?;
        let row = self
            .history
            .rows
            .get_mut(&ticket.id)
            .ok_or(Denied::Ineligible)?;
        if ticket.jid != self.jid
            || ticket.cid != row.cid
            || row.phase != Phase::Issued
            || self.history.removed.contains(&row.cid)
        {
            return Err(Denied::Ineligible);
        }
        row.phase = Phase::Provisional(until);
        self.keys.insert(ticket.id, Secret::Live(parents, None));
        Ok(())
    }

    /// Only on an admitted and still authorized legacy carrier.
    pub fn migrate(&mut self, id: Id, cid: Cid, parents: Parents) -> Result<()> {
        self.unused(id)?;
        if !self.permits_legacy(cid) {
            return Err(Denied::Ineligible);
        }
        for (old, row) in &mut self.history.rows {
            if row.cid == cid
                && !row.floor
                && matches!(row.phase, Phase::Migrating | Phase::Omitted)
            {
                row.phase = Phase::Unknown;
                self.keys.remove(old);
            }
        }
        self.history.rows.insert(
            id,
            Record {
                cid,
                origin: None,
                floor: false,
                phase: Phase::Migrating,
            },
        );
        self.keys.insert(id, Secret::Live(parents, None));
        Ok(())
    }

    /// Apply eligibility before verification even when cleanup is delayed.
    pub fn lookup(&self, id: Id, kind: ProofKind, now: u64) -> Lookup<'_> {
        let Some(phase) = self.history.phase(id) else {
            return Lookup::Unknown;
        };
        match (phase, self.keys.get(&id)) {
            (Phase::Retired(_, at), Some(Secret::Retired(keys)))
                if now.saturating_sub(at) < RETENTION =>
            {
                Lookup::Retired(id, keys)
            }
            (
                Phase::Issued
                | Phase::Unknown
                | Phase::Omitted
                | Phase::Retired(..)
                | Phase::Purged(..),
                _,
            ) => Lookup::Unknown,
            (phase, _)
                if phase.expired(now)
                    || (kind == ProofKind::Move
                        && (phase != Phase::Active || self.staged.contains_key(&id))) =>
            {
                Lookup::Unknown
            }
            (_, Some(Secret::Live(keys, _))) => Lookup::Live {
                id,
                dev: &keys.dev,
                mig: &keys.mig,
            },
            _ => Lookup::Unavailable,
        }
    }

    fn active(&self, id: Id) -> Result<&Parents> {
        match (self.history.rows.get(&id), self.keys.get(&id)) {
            (Some(row), Some(Secret::Live(keys, None)))
                if row.phase == Phase::Active && !self.staged.contains_key(&id) =>
            {
                Ok(keys)
            }
            _ => Err(Denied::Ineligible),
        }
    }

    /// Check before signing another leaf. A stale operation cannot displace
    /// its replacement even after all replay material has been erased.
    pub fn retry(&self, parent: Id, request: &MoveRequest, now: u64) -> Result<Option<&Receipt>> {
        self.active(parent)?;
        let digest = operation_hash(parent, request.operation());
        for (id, row) in &self.history.rows {
            if !row
                .origin
                .as_ref()
                .is_some_and(|r| r.parent == parent && r.operation_hash == digest)
            {
                continue;
            }
            if !matches!(row.phase, Phase::Moving(until) if now<until) {
                return Err(Denied::Replay);
            }
            let Some(Secret::Live(_, Some(saved))) = self.keys.get(id) else {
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
        let response = Moved::issue(&request, id, nonce, leaf).ok_or(Denied::Ineligible)?;
        let keys = response
            .parents(&request, &self.active(parent)?.mig, &self.jid)
            .ok_or(Denied::Unavailable)?;
        let origin = Relation {
            promoted: false,
            parent,
            operation_hash: operation_hash(parent, request.operation()),
        };
        let receipt = Receipt::new(parent, request, response).ok_or(Denied::Unavailable)?;
        for (old, row) in &mut self.history.rows {
            if matches!(row.phase, Phase::Moving(_))
                && row.origin.as_ref().is_some_and(|r| r.parent == parent)
            {
                row.phase = Phase::Unknown;
                self.keys.remove(old);
            }
        }
        self.history.issued(cid);
        self.keys
            .insert(id, Secret::Live(keys, Some(Box::new(receipt))));
        self.history.rows.insert(
            id,
            Record {
                cid,
                origin: Some(origin),
                floor: true,
                phase: Phase::Moving(until),
            },
        );
        Ok(())
    }

    fn tombstone(&self, id: Id, now: u64) -> Result<Secret> {
        now.checked_add(RETENTION).ok_or(Denied::Unavailable)?;
        let Some(Secret::Live(keys, _)) = self.keys.get(&id) else {
            return Err(Denied::Unavailable);
        };
        Tombstone::derive(&keys.dev, &keys.mig)
            .map(Secret::Retired)
            .ok_or(Denied::Unavailable)
    }

    /// Call only after verifying fresh traffic AUTH under the same lock.
    pub fn promote(&mut self, id: Id, now: u64) -> Result<Promotion> {
        if self.staged.contains_key(&id) {
            return Err(Denied::Ineligible);
        }
        self.promote_locked(id, now)
    }

    fn promote_locked(&mut self, id: Id, now: u64) -> Result<Promotion> {
        let row = self.history.rows.get(&id).ok_or(Denied::Ineligible)?;
        if row.phase.expired(now) || !matches!(self.keys.get(&id), Some(Secret::Live(..))) {
            return Err(Denied::Ineligible);
        }
        let effect = match row.phase {
            Phase::Active => return Ok(Promotion::Existing),
            Phase::Provisional(_) => Promotion::Paired(row.cid),
            Phase::Migrating => Promotion::Enforced(row.cid),
            Phase::Moving(_) => {
                let parent = row.origin.as_ref().ok_or(Denied::Unavailable)?.parent;
                self.active(parent)?;
                let tombstone = self.tombstone(parent, now)?;
                self.keys.insert(parent, tombstone);
                self.history
                    .rows
                    .get_mut(&parent)
                    .expect("active parent")
                    .phase = Phase::Retired(Retirement::Replaced, now);
                Promotion::Moved {
                    predecessor: parent,
                    successor: id,
                }
            }
            _ => return Err(Denied::Ineligible),
        };
        let row = self.history.rows.get_mut(&id).expect("checked generation");
        if let Some(origin) = &mut row.origin {
            origin.promoted = true;
        }
        row.phase = Phase::Active;
        row.floor = true;
        if let Some(Secret::Live(_, replay)) = self.keys.get_mut(&id) {
            *replay = None;
        }
        Ok(effect)
    }

    /// Explicit owner action only. Walk permanent links even when the
    /// ancestor's replacement tombstone is no longer present.
    pub fn revoke(&mut self, cid: Cid, now: u64) -> Result<Removal> {
        let affected = self.affected(self.history.descendants(cid));
        self.revoke_set(&affected, now)?;
        Ok(affected)
    }

    fn revoke_set(&mut self, affected: &Removal, now: u64) -> Result<()> {
        let Removal {
            certificates,
            generations,
        } = affected;
        let mut prepared = Vec::new();
        for &id in generations {
            let phase = self.history.rows[&id].phase;
            if !phase.expired(now)
                && !matches!(
                    phase,
                    Phase::Issued
                        | Phase::Unknown
                        | Phase::Omitted
                        | Phase::Retired(..)
                        | Phase::Purged(..)
                )
            {
                prepared.push((id, self.tombstone(id, now)?));
            }
        }
        self.expire(now);
        for (id, secret) in prepared {
            self.staged.remove(&id);
            self.keys.insert(id, secret);
            self.history
                .rows
                .get_mut(&id)
                .expect("prepared generation")
                .phase = Phase::Retired(Retirement::Revoked, now);
        }
        for id in generations {
            let row = self.history.rows.get_mut(id).expect("known generation");
            if row.phase == Phase::Issued {
                row.phase = Phase::Unknown;
            }
        }
        self.history.removed.extend(certificates);
        Ok(())
    }

    /// Purge protected bytes. Keep only keyless history after expiry.
    pub fn expire(&mut self, now: u64) {
        for (id, phase) in &mut self.history.detached {
            if let Phase::Retired(reason, at) = *phase
                && phase.cleanup_due(now)
            {
                *phase = Phase::Purged(reason, at);
                self.keys.remove(id);
            }
        }
        for (id, row) in &mut self.history.rows {
            if row.phase.expired(now) {
                row.phase = Phase::Unknown;
                self.staged.remove(id);
                self.keys.remove(id);
            } else if let Phase::Retired(reason, at) = row.phase
                && now.saturating_sub(at) >= RETENTION
            {
                row.phase = Phase::Purged(reason, at);
                self.keys.remove(id);
            }
        }
    }
}

#[cfg(test)]
mod tests;
