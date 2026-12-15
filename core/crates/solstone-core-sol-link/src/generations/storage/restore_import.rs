// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure owner-confirmed import when no local history survives. A
//! protected file never proves the ledger complete or a restore fresh.

use super::*;
mod in_place;
pub mod ledger;
pub use in_place::{History, Staged};

#[derive(Clone, Copy)]
pub enum Backup<'a> {
    VerifiedLegacy,
    Protected(&'a [u8]),
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub jid: Id,
    pub operation: [u8; 32],
    pub snapshot: [u8; 32],
    pub revision: [u8; 32],
}

/// A row identity covers the full reviewed metadata and authorization.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub cid: Cid,
    pub digest: [u8; 32],
}

/// The restore owner must independently attest that the exact snapshot is
/// verified, the stated history disposition holds, exclusion still
/// holds, and these complete rows and bytes represent one reconciled cut.
/// A retired key in the backup cannot identify a stale ledger certificate.
pub struct Snapshot<'a> {
    pub binding: Binding,
    pub history: History,
    pub ledger: &'a [Row],
    pub backup: Backup<'a>,
    pub attested: &'a dyn Fn(&Snapshot<'_>) -> bool,
}

#[derive(PartialEq, Eq)]
pub struct Review {
    binding: Binding,
    protected: Option<[u8; 32]>,
    ledger: Vec<Row>,
    eligible: BTreeSet<Cid>,
}

/// A plan for atomic publication only. Keep admission closed until the
/// caller durably reconciles both halves with the same decision.
pub struct Import {
    pub records: Records,
    pub authorized: BTreeSet<Cid>,
}

impl Snapshot<'_> {
    pub fn review(&self) -> Result<Review> {
        if self.history != History::Absent {
            return Err(BAD);
        }
        self.inspect().map(|(r, _)| r)
    }

    fn inspect(&self) -> Result<(Review, Generations)> {
        let binding = self.binding;
        if [binding.operation, binding.snapshot, binding.revision].contains(&[0; 32])
            || !(self.attested)(self)
        {
            return Err(BAD);
        }
        let (eligible, protected, state) = check_rows(binding.jid, self.ledger, self.backup)?;
        if !(self.attested)(self) {
            return Err(BAD);
        }
        Ok((
            Review {
                binding,
                protected,
                ledger: self.ledger.to_vec(),
                eligible,
            },
            state,
        ))
    }
}

fn check_rows(
    jid: Id,
    ledger: &[Row],
    backup: Backup<'_>,
) -> Result<(BTreeSet<Cid>, Option<[u8; 32]>, Generations)> {
    let mut eligible = BTreeSet::new();
    for row in ledger {
        if row.digest == [0; 32] || !eligible.insert(row.cid) {
            return Err(BAD);
        }
    }
    let mut state = Generations::new(jid);
    let protected = match backup {
        Backup::VerifiedLegacy => None,
        Backup::Protected(bytes) => {
            state = decode(jid, bytes)?;
            for row in state.history.rows.values() {
                match row.phase {
                    Phase::Active | Phase::Migrating if eligible.contains(&row.cid) => {}
                    Phase::Provisional(_) | Phase::Moving(_) => {
                        eligible.remove(&row.cid);
                    }
                    _ => return Err(BAD),
                }
            }
            Some(sha256(bytes))
        }
    };
    Ok((eligible, protected, state))
}

impl Review {
    pub fn eligible(&self) -> &BTreeSet<Cid> {
        &self.eligible
    }

    /// None skips the question only for an empty eligible set. Some(&[])
    /// is a deliberate decision. No selection survives a changed review.
    pub fn apply(
        self,
        fresh: &Snapshot<'_>,
        selection: Option<&[Cid]>,
        now: u64,
    ) -> Result<Import> {
        if fresh.history != History::Absent {
            return Err(BAD);
        }
        let (current, mut home) = fresh.inspect()?;
        if current != self || (selection.is_none() && !self.eligible.is_empty()) {
            return Err(BAD);
        }
        let mut authorized = BTreeSet::new();
        for &cid in selection.unwrap_or_default() {
            if !self.eligible.contains(&cid) || !authorized.insert(cid) {
                return Err(BAD);
            }
        }
        for (id, row) in &mut home.history.rows {
            if !authorized.contains(&row.cid) {
                home.keys.remove(id);
                row.phase = match row.phase {
                    Phase::Moving(_) | Phase::Provisional(_) => Phase::Unknown,
                    _ => Phase::Omitted,
                };
            }
            // A surviving active predecessor has no relation to a dropped
            // pending child on new hardware. No move receipt is imported.
            row.origin = None;
        }
        home.history.confirmed = Some(authorized.clone());
        finish(home, authorized, now, fresh)
    }
}

fn finish(
    mut home: Generations,
    authorized: BTreeSet<Cid>,
    now: u64,
    fresh: &Snapshot<'_>,
) -> Result<Import> {
    home.expire(now);
    home.validate()?;
    let records = in_place::at_time(&home, now)?;
    if !(fresh.attested)(fresh) {
        return Err(BAD);
    }
    Ok(Import {
        records,
        authorized,
    })
}

// Validate even those entries that will be dropped. Reconstruct only the
// pending relations actually encoded in this protected snapshot.
fn decode(jid: Id, bytes: &[u8]) -> Result<Generations> {
    let file: KeyFile = parse(bytes)?;
    if file.jid != jid || file.version != VERSION {
        return Err(BAD);
    }
    let mut home = Generations::new(jid);
    for (id, entry) in file.entries {
        home.unused(id).map_err(|_| BAD)?;
        match &entry {
            // A committed but incomplete projection is never a backup cut.
            Entry::Live {
                phase: Phase::Active,
                staging: Some(_),
                ..
            } => return Err(BAD),
            Entry::Live {
                cid,
                floor,
                phase,
                replay,
                ..
            } => {
                let origin = match replay {
                    Some(p) => {
                        let request = MoveRequest::decode(&p.request).ok_or(BAD)?;
                        Some(Relation {
                            parent: p.parent,
                            promoted: false,
                            operation_hash: operation_hash(p.parent, request.operation()),
                        })
                    }
                    None => None,
                };
                home.history.rows.insert(
                    id,
                    Record {
                        cid: *cid,
                        origin,
                        floor: *floor,
                        phase: *phase,
                    },
                );
            }
            Entry::Tombstone { reason, at, .. } => {
                home.history
                    .detached
                    .insert(id, Phase::Retired(*reason, *at));
            }
        }
        home.keys.insert(id, entry.into_secret(id, &home.history)?);
    }
    home.validate()?;
    Ok(home)
}

#[cfg(test)]
mod tests;
