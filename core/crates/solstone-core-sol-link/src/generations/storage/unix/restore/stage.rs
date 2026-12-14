// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One native rename publishes the receipt and its protected state.
//! A pending operation can carry the outgoing journal, never its live keys.

use super::super::super::{
    Entry, Generations, HistoryFile, KeyFile, Records, encode, parse,
    restore_import::{Binding, History, Staged},
};
use super::*;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) const PREFIX: usize = BASE.len() + 32 + 1 + 32 + 32;
pub(super) const MAX: usize = 64 * 1024 * 1024;
type Digest = [u8; 32];

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub jid: Id,
    pub committed: Digest,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub incoming: Binding,
    pub history: History,
    pub outgoing: Option<Source>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Prepare,
    Copy,
    Reconcile,
    Published,
}

impl Plan {
    /// Independent callers must derive this from their own expected plan.
    pub fn intent(self, action: Action) -> Result<Intent> {
        Ok(Intent::Stage(action, sha256(&encode(&self)?)))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    source: Source,
    history: Vec<u8>,
    protected: Vec<u8>,
}

impl Saved {
    fn records(&self) -> Records {
        Records {
            history: self.history.clone(),
            protected: self.protected.clone(),
        }
    }

    fn recover(&mut self, now: u64) -> Result<bool> {
        let jid = self.source.jid;
        let mut h = HistoryFile::read(jid, &self.history)?;
        let k: KeyFile = parse(&self.protected)?;
        use crate::generations::Phase as Stored;
        if self.source.committed == [0; 32]
            || h.rows.iter().any(|(_, r)| {
                !matches!(
                    r.phase,
                    Stored::Unknown | Stored::Omitted | Stored::Retired(..) | Stored::Purged(..)
                )
            })
            || k.entries
                .iter()
                .any(|(_, e)| !matches!(e, Entry::Tombstone { .. }))
        {
            return Err(BAD);
        }
        let home = Generations::load_records(jid, &self.records(), now)?;
        if home.keys.len() == k.entries.len() {
            return Ok(false);
        }
        let records = home.records()?;
        let observed = now.max(h.observed);
        h = HistoryFile::read(jid, &records.history)?;
        h.observed = observed;
        self.history = h.checked_bytes()?;
        self.protected = records.protected;
        Ok(true)
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Archive {
    pub(super) observed: u64,
    retained: Vec<Saved>,
    pub(super) pending: Option<Plan>,
    #[serde(default)]
    pub(super) copied: bool,
    #[serde(default)]
    pub(super) layout: Option<Layout>,
    #[serde(default)]
    pub(super) writing: Option<publish::Writing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) first: Option<fresh::First>,
    #[serde(default)]
    pub(super) settings: Option<Settings>,
    #[serde(default)]
    pub(super) marked: bool,
}

impl Archive {
    pub(super) fn open(
        record: Option<&Held>,
        expected: Option<&[u8]>,
        prior: Option<Phase>,
        d: &Destination<'_>,
    ) -> Result<Self> {
        let state = match (record, expected) {
            (None, None) => Self::default(),
            (Some(r), Some(prefix)) => {
                let bytes = &r.observed.bytes;
                let remainder = bytes.strip_prefix(prefix).ok_or(BAD)?;
                if remainder.is_empty() {
                    Self::default()
                } else {
                    let split = bytes
                        .len()
                        .checked_sub(32)
                        .filter(|i| *i > PREFIX)
                        .ok_or(BAD)?;
                    if sha256(&bytes[..split]) != bytes[split..] {
                        return Err(BAD);
                    }
                    parse::<Self>(&bytes[PREFIX..split])?
                }
            }
            _ => return Err(BAD),
        };
        if (state.pending.is_none() && state.copied)
            || (state.settings.is_some() && !state.copied)
            || (state.marked && state.settings.is_none())
            || ((state.first.is_some() || state.layout.is_some()) && !state.marked)
            || (state.writing.is_some() && state.layout.is_none())
        {
            return Err(BAD);
        }
        if state.first.is_some()
            && (!state.copied
                || !matches!(
                    state.pending,
                    Some(Plan {
                        history: History::Absent,
                        ..
                    })
                ))
        {
            return Err(BAD);
        }
        let mut inventory = BTreeMap::new();
        for row in &state.retained {
            if inventory
                .insert(row.source.jid, row.source.committed)
                .is_some()
            {
                return Err(BAD);
            }
        }
        if let Some(plan) = state.pending {
            if prior != Some(Phase::Pending(plan.incoming.operation)) {
                return Err(BAD);
            }
            state.check_incoming(plan, d.expected_target)?;
            if let Some(old) = plan.outgoing
                && inventory.remove(&old.jid) != Some(old.committed)
            {
                return Err(BAD);
            }
        }
        for source in d.retained {
            if inventory.remove(&source.jid) != Some(source.committed) {
                return Err(BAD);
            }
        }
        if !inventory.is_empty() {
            return Err(BAD);
        }
        Ok(state)
    }

    fn check_incoming(&self, plan: Plan, target: Digest) -> Result<()> {
        let binding = plan.incoming;
        let found = self.retained.iter().find(|s| s.source.jid == binding.jid);
        let history = found.map_or(History::Absent, |row| History::Surviving {
            target,
            committed: row.source.committed,
        });
        if [binding.operation, binding.snapshot, binding.revision].contains(&[0; 32])
            || plan.history != history
        {
            return Err(BAD);
        }
        Ok(())
    }

    fn purge(&mut self, target: Digest) -> Result<bool> {
        // Recovery can skip encoding a copied receipt. Sample the
        // pending journal before deciding whether cleanup is due.
        if let Some(plan) = self.pending {
            let clock = HomeFiles::clocks(plan.incoming.jid)?.1;
            self.observed = self.observed.max(clock.advance(0));
        }
        let now = observe_time(target, self.observed)?;
        let mut changed = false;
        for saved in &mut self.retained {
            changed |= saved.recover(now)?;
        }
        self.observed = now;
        Ok(changed)
    }
}

static TIMES: OnceLock<Mutex<BTreeMap<Digest, u64>>> = OnceLock::new();

#[cfg(all(test, feature = "full-tests"))]
pub(super) fn forget_time(target: Digest) {
    TIMES.get().unwrap().lock().unwrap().remove(&target);
}

// Retain a failed cleanup's watermark through a rewind and a new lease.
pub(super) fn observe_time(target: Digest, persisted: u64) -> Result<u64> {
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| BAD)?
        .as_secs();
    let mut map = TIMES.get_or_init(Mutex::default).lock().map_err(|_| BAD)?;
    let high = map.entry(target).or_default();
    *high = (*high).max(persisted).max(clock);
    Ok(*high)
}

impl Lease<'_> {
    pub(super) fn recover_archive(&mut self, prior: Option<Phase>) -> Result<()> {
        for entry in io::list_flat_directory(&self.dir, 1024)
            .map_err(|_| BAD)?
            .ok_or(BAD)?
        {
            let name = entry.name.to_str().ok_or(BAD)?;
            if matches!(name, LOCK | RECEIPT) {
                continue;
            }
            if !candidate(name) {
                return Err(BAD);
            }
            self.current()?;
            check_file(&self.dir, name)?.ok_or(BAD)?;
            self.dir.remove_observed_entry(&entry).map_err(|_| BAD)?;
            sync(&self.dir)?;
        }
        if self.archive.purge(self.destination.expected_target)? {
            self.write_phase(prior.ok_or(BAD)?)?;
        }
        self.current()
    }

    pub(super) fn encode_archive(&mut self, phase: Phase) -> Result<Vec<u8>> {
        let target = self.destination.expected_target;
        self.archive.purge(target)?;
        let mut bytes = phase.bytes(target)?;
        if !self.archive.retained.is_empty() || self.archive.pending.is_some() {
            bytes.extend(encode(&self.archive)?);
            bytes.extend(sha256(&bytes));
        }
        if bytes.len() > MAX {
            return Err(BAD);
        }
        Ok(bytes)
    }

    pub(super) fn grant(&self, action: Action, plan: Plan) -> Result<()> {
        self.current()?;
        let result = self
            .destination
            .check(plan.intent(action)?)
            .and_then(|_| self.current());
        if result.is_err() {
            self.failed.set(true);
        }
        result
    }

    pub(super) fn allow_helper(&self) -> Result<()> {
        if self.published.is_some() || self.copy_closed {
            return Err(BAD);
        }
        let plan = self.archive.pending.ok_or(BAD)?;
        if let Some(expected) = plan.outgoing {
            let original = self.original.ok_or(BAD)?;
            self.grant(Action::Copy, plan)?;
            if original.check(self, expected, Action::Copy).is_err() {
                self.failed.set(true);
                return Err(BAD);
            }
            return Ok(());
        }
        self.grant(Action::Copy, plan)
    }

    pub(super) fn finalize_archive(&mut self, op: Digest) -> Result<()> {
        let plan = self.published.ok_or(BAD)?;
        if plan.incoming.operation != op || self.archive.pending != Some(plan) {
            return Err(BAD);
        }
        self.checkpoint = Some(plan.intent(Action::Published)?);
        self.grant(Action::Published, plan)?;
        self.archive.pending = None;
        self.archive.copied = false;
        self.archive.layout = None;
        self.archive.writing = None;
        self.archive.first = None;
        self.archive.settings = None;
        self.archive.marked = false;
        self.archive
            .retained
            .retain(|s| s.source.jid != plan.incoming.jid);
        Ok(())
    }
}

impl CopyLease<'_> {
    /// A new copy needs positive pre-copy evidence. Never regenerate a
    /// stage from a journal that has already been overwritten.
    pub fn prepare_empty(&mut self, plan: Plan) -> Result<()> {
        self.prepare_stage(plan, None)
    }

    pub(super) fn prepare_stage(&mut self, plan: Plan, stage: Option<Staged>) -> Result<()> {
        let result = self.install(plan, stage, &|| Ok(()));
        if result.is_err() {
            self.0.failed.set(true);
        }
        result
    }

    pub(super) fn install(
        &mut self,
        plan: Plan,
        stage: Option<Staged>,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        let lease = &mut self.0;
        if plan.incoming.operation != self.1 || lease.archive.pending.is_some() {
            return Err(BAD);
        }
        lease.checkpoint = Some(plan.intent(Action::Prepare)?);
        lease.grant(Action::Prepare, plan)?;
        match (stage, plan.outgoing) {
            (None, None) => {}
            (Some(s), Some(source)) => {
                if s.binding
                    != (Binding {
                        jid: source.jid,
                        ..plan.incoming
                    })
                    || s.history
                        != (History::Surviving {
                            target: lease.destination.expected_target,
                            committed: source.committed,
                        })
                    || lease
                        .archive
                        .retained
                        .iter()
                        .any(|r| r.source.jid == source.jid)
                {
                    return Err(BAD);
                }
                lease.archive.retained.push(Saved {
                    source,
                    history: s.records.history,
                    protected: s.records.protected,
                });
            }
            _ => return Err(BAD),
        }
        lease
            .archive
            .check_incoming(plan, lease.destination.expected_target)?;
        lease.archive.pending = Some(plan);
        lease.write_checked(Phase::Pending(self.1), check)?;
        lease.current()?;
        lease.checkpoint = None;
        Ok(())
    }

    pub fn copy_permitted(&self, plan: Plan) -> bool {
        self.0.archive.pending == Some(plan) && self.0.allow_helper().is_ok()
    }

    /// After verified copy, independently authorize this operation's
    /// recovery. The retained history is rebound to the new snapshot.
    pub fn for_reconciliation(&mut self, plan: Plan) -> Result<Option<Staged>> {
        let lease = &mut self.0;
        if lease.published.is_some()
            || lease.archive.pending != Some(plan)
            || Arc::get_mut(&mut lease.lock).is_none()
        {
            return Err(BAD);
        }
        lease.copy_closed = true;
        lease.checkpoint = Some(plan.intent(Action::Reconcile)?);
        lease.current()?;
        if lease.archive.purge(lease.destination.expected_target)? || !lease.archive.copied {
            lease.archive.copied = true;
            lease.write_phase(Phase::Pending(self.1))?;
        }
        lease.current()?;
        lease.checkpoint = None;
        let Some(saved) = lease
            .archive
            .retained
            .iter()
            .find(|s| s.source.jid == plan.incoming.jid)
        else {
            return Ok(None);
        };
        let mut records = saved.records();
        let mut history = HistoryFile::read(saved.source.jid, &records.history)?;
        history.observed = history.observed.max(lease.archive.observed);
        records.history = history.checked_bytes()?;
        Ok(Some(Staged {
            binding: plan.incoming,
            history: plan.history,
            records,
        }))
    }

    /// Assert independent durable publication of this exact operation
    /// and selection. Finish rechecks before consuming the stage.
    pub fn confirm_publication(&mut self, plan: Plan) -> Result<()> {
        if self.0.verified.is_none() {
            return Err(BAD);
        }
        self.accept_publication(plan)
    }

    pub(super) fn accept_publication(&mut self, plan: Plan) -> Result<()> {
        if self.0.archive.pending != Some(plan) || Arc::get_mut(&mut self.0.lock).is_none() {
            return Err(BAD);
        }
        self.0.grant(Action::Published, plan)?;
        self.0.published = Some(plan);
        Ok(())
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests;
