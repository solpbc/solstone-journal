// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Plan in-place reconciliation against the recovered pre-copy revision.
//! This produces no live view and releases no listener or restore lock.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum History {
    Absent,
    Surviving {
        target: [u8; 32],
        committed: [u8; 32],
    },
}

pub struct Staged {
    pub(in crate::generations::storage) binding: Binding,
    pub(in crate::generations::storage) history: History,
    // Private until the restore runner binds and persists the stage. The
    // protected half contains only the still-current retirement material.
    pub(in crate::generations::storage) records: Records,
}

impl fmt::Debug for Staged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Staged([redacted])")
    }
}

impl Staged {
    /// The caller has recovered the committed pair under exclusion. It
    /// attests the physical target, digest of the exact checked history,
    /// latest observed clock and current operation before and after work.
    pub fn prepare(
        binding: Binding,
        history: History,
        current: &Records,
        now: u64,
        attested: &dyn Fn(Binding, History, u64) -> bool,
    ) -> Result<Self> {
        let History::Surviving { target, committed } = history else {
            return Err(BAD);
        };
        if [
            binding.operation,
            binding.snapshot,
            binding.revision,
            target,
        ]
        .contains(&[0; 32])
            || committed != sha256(&current.history)
            || !attested(binding, history, now)
        {
            return Err(BAD);
        }
        let local = HistoryFile::read(binding.jid, &current.history)?;
        let observed = now.max(local.observed);
        let mut home = Generations::load_records(binding.jid, current, observed)?;
        for row in home.history.rows.values_mut() {
            row.phase = match row.phase {
                Phase::Active | Phase::Migrating => Phase::Omitted,
                Phase::Issued | Phase::Moving(_) | Phase::Provisional(_) => Phase::Unknown,
                other => other,
            };
        }
        home.staged.clear();
        home.keys.retain(|_, s| matches!(s, Secret::Retired(_)));
        home.validate()?;
        let records = at_time(&home, observed)?;
        if !attested(binding, history, observed) {
            return Err(BAD);
        }
        Ok(Self {
            binding,
            history,
            records,
        })
    }

    pub fn reconcile(self, snapshot: &Snapshot<'_>, now: u64) -> Result<Import> {
        if snapshot.binding != self.binding || snapshot.history != self.history {
            return Err(BAD);
        }
        let (review, mut incoming) = snapshot.inspect()?;
        let prior = HistoryFile::read(self.binding.jid, &self.records.history)?;
        let observed = now.max(prior.observed);
        let mut home = Generations::load_records(self.binding.jid, &self.records, observed)?;
        if home
            .keys
            .values()
            .any(|entry| !matches!(entry, Secret::Retired(_)))
        {
            return Err(BAD);
        }
        let mut authorized = BTreeSet::new();
        let mut legacy = review.eligible;
        // An imported tombstone never replaces current material or restores
        // keys after purge. A contradictory retirement cannot authorize a
        // legacy row whose certificate association is absent from the backup.
        for (&id, &phase) in &incoming.history.detached {
            let Phase::Retired(reason, at) = phase else {
                return Err(BAD);
            };
            if !matches!(home.history.phase(id),Some(Phase::Retired(r,t)|Phase::Purged(r,t)) if reason==r && at==t)
            {
                return Err(BAD);
            }
        }
        for (&id, back) in &incoming.history.rows {
            let cid = back.cid;
            legacy.remove(&cid);
            if !home.history.allowed(cid) {
                continue;
            }
            let Some(row) = home.history.rows.get_mut(&id) else {
                // A handle retired before import is known by id only. A
                // purportedly confirmed cid bound to it is contradictory.
                return Err(BAD);
            };
            if row.cid != cid {
                return Err(BAD);
            }
            if row.phase != Phase::Omitted
                || home.history.removed.contains(&cid)
                || home.history.successors.contains_key(&cid)
                || matches!(back.phase, Phase::Moving(_) | Phase::Provisional(_))
            {
                continue;
            }
            // A matching old migration can supply the same parents after
            // enforcement. The local floor wins in either direction.
            if !matches!(back.phase, Phase::Active | Phase::Migrating) {
                return Err(BAD);
            }
            let Some(Secret::Live(keys, None)) = incoming.keys.remove(&id) else {
                return Err(BAD);
            };
            row.floor |= back.floor;
            row.phase = if row.floor {
                Phase::Active
            } else {
                Phase::Migrating
            };
            home.keys.insert(id, Secret::Live(keys, None));
            authorized.insert(cid);
        }
        for cid in legacy {
            if home.permits_legacy(cid) {
                authorized.insert(cid);
            }
        }
        finish(home, authorized, observed, snapshot)
    }
}

pub(super) fn at_time(home: &Generations, now: u64) -> Result<Records> {
    let mut records = home.records()?;
    let mut history = HistoryFile::read(home.jid, &records.history)?;
    history.observed = now;
    records.history = history.checked_bytes()?;
    Ok(records)
}

#[cfg(test)]
mod tests;
