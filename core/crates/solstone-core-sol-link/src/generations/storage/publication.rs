// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One serialized change to the home's single durable identity record.

use super::*;
use spl_core::proof::{Auth, Refusal, Verified};
use std::sync::Arc;
pub(super) use view::Watermark;

pub mod admission;
pub mod explicit;
mod view;
pub use view::{ProofView, inspect_legacy, start_view};

/// One per journal for the entire process, shared across lock renewals.
#[derive(Default)]
pub struct HomeClock {
    latest: Arc<Watermark>,
    binding: Option<solstone_core_journal_io::ObjectIdentity>,
    fenced: BTreeSet<Id>,
}

#[cfg(test)]
impl Clone for HomeClock {
    fn clone(&self) -> Self {
        Self {
            latest: Arc::new(Watermark::at(self.latest())),
            fenced: self.fenced.clone(),
            ..Default::default()
        }
    }
}

impl HomeClock {
    pub(super) fn watermark(&self) -> Arc<Watermark> {
        self.latest.clone()
    }
    fn latest(&self) -> u64 {
        self.latest.state().0
    }
    fn observe(&self, now: u64) -> u64 {
        self.latest.advance(now)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    NoWrite,
    Uncertain,
    Refused(Denied),
}

type Operation<T> = std::result::Result<T, Failure>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Publication {
    Durable,
    Unpublished,
    Uncertain,
}

/// Implement only on the exclusive per-journal guard. Reads must distinguish
/// absence (`Ok(None)`) from failure (`Err`). A single atomic write is the
/// durability barrier for the entire record.
pub trait LockedRecords {
    fn jid(&self) -> Id;
    fn view_root(&self) -> Option<solstone_core_journal_io::ObjectIdentity>;
    fn clock(&mut self) -> &mut HomeClock;
    fn read(&mut self) -> Result<Option<Vec<u8>>>;
    fn write(&mut self, bytes: &[u8]) -> Publication;
}

fn publish(store: &mut impl LockedRecords, home: &Generations, now: u64) -> Operation<()> {
    let jid = store.jid();
    let bytes = home.encode_state(now).map_err(|_| Failure::NoWrite)?;
    Generations::decode_state(jid, &bytes).map_err(|_| Failure::NoWrite)?;
    match store.write(&bytes) {
        Publication::Durable => Ok(()),
        Publication::Unpublished => Err(Failure::NoWrite),
        Publication::Uncertain => Err(Failure::Uncertain),
    }
}

fn fence_expired(clock: &mut HomeClock, home: &Generations, now: u64) -> bool {
    let mut cleanup = false;
    for (&id, row) in &home.rows {
        if row.phase.cleanup_due(now) {
            clock.fenced.insert(id);
            cleanup = true;
        }
    }
    cleanup
}

// A wall-clock rewind before pairing retires only Provisional rows (never
// Active rows, so an enforced legacy floor is never downgraded).
fn purge_rewound_staging(clock: &mut HomeClock, home: &mut Generations, wall: u64) -> bool {
    let before = home.rows.len();
    home.rows.retain(|&id, row| {
        if matches!(row.phase, Phase::Provisional(_))
            && (clock.fenced.contains(&id)
                || row.staging.as_ref().is_some_and(|stage| wall < stage.at))
        {
            clock.fenced.insert(id);
            return false;
        }
        true
    });
    home.rows.len() != before
}

fn recover(
    store: &mut impl LockedRecords,
    now: u64,
    persist_if_absent: bool,
) -> Result<(Generations, u64)> {
    let root = store.view_root();
    let clock = store.clock();
    clock.invalidate();
    if clock.binding != root {
        clock.latest.state().1 = Default::default();
    }
    let wall = now;
    let now = store.clock().observe(now);
    let jid = store.jid();
    let Some(bytes) = store.read()? else {
        let home = Generations::new(jid);
        if persist_if_absent {
            publish(store, &home, now).map_err(|_| BAD)?;
        }
        store.clock().fenced.clear();
        return Ok((home, now));
    };
    let (mut home, observed) = Generations::decode_state(jid, &bytes)?;
    store.clock().observe(observed);
    loop {
        let now = store.clock().latest();
        let expired = fence_expired(store.clock(), &home, now);
        let rewound = purge_rewound_staging(store.clock(), &mut home, wall);
        if expired || rewound {
            home.expire(now);
            publish(store, &home, now).map_err(|_| BAD)?;
        } else {
            store.clock().fenced.clear();
            return Ok((home, now));
        }
    }
}

/// Admission checks run under the same lock after recovery and durable cleanup.
pub fn inspect<T>(
    store: &mut impl LockedRecords,
    now: u64,
    read: impl FnOnce(&Generations, u64) -> Result<T>,
) -> Result<T> {
    let (home, now) = recover(store, now, false)?;
    let result = read(&home, now);
    store.clock().refresh(home);
    result
}

/// Verify only. Authorization, promotion and cancellation remain with
/// the holder of the same exclusive guard, before any reply is released.
pub fn verify(
    store: &mut impl LockedRecords,
    now: u64,
    auth: Auth,
) -> std::result::Result<Verified, Refusal> {
    let (id, kind) = auth.lookup();
    let row = match recover(store, now, false) {
        Ok((home, now)) => {
            let result = auth.verify(home.lookup(id, kind, now));
            store.clock().refresh(home);
            return result;
        }
        Err(_) if store.clock().fenced.contains(&id) => Lookup::Unknown,
        Err(_) => Lookup::Unavailable,
    };
    auth.verify(row)
}

fn change<T>(
    store: &mut impl LockedRecords,
    now: u64,
    apply: impl FnOnce(&mut Generations, u64) -> Result<T>,
) -> Operation<T> {
    let (mut home, now) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let result = apply(&mut home, now).map_err(Failure::Refused)?;
    publish(store, &home, now)?;
    store.clock().refresh(home);
    Ok(result)
}

pub fn issue(store: &mut impl LockedRecords, id: Id, cid: Cid, now: u64) -> Operation<Issued> {
    let (home, _) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let result = home.issue(id, cid).map_err(Failure::Refused);
    store.clock().refresh(home);
    result
}

pub fn commit(
    store: &mut impl LockedRecords,
    ticket: Issued,
    parents: Parents,
    now: u64,
) -> Operation<()> {
    change(store, now, |home, now| home.commit(ticket, parents, now))
}

pub fn migrate(
    store: &mut impl LockedRecords,
    id: Id,
    cid: Cid,
    parents: Parents,
    now: u64,
) -> Operation<()> {
    change(store, now, |home, _| home.migrate(id, cid, parents))
}

pub fn stage_move(
    store: &mut impl LockedRecords,
    parent: Id,
    request: MoveRequest,
    id: Id,
    nonce: [u8; 32],
    leaf: &[u8],
    now: u64,
) -> Operation<()> {
    change(store, now, |home, now| {
        home.stage_move(parent, request, id, nonce, leaf, now)
    })
}

pub fn promote(store: &mut impl LockedRecords, id: Id, now: u64) -> Operation<Promotion> {
    let (mut home, now) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let result = home.promote(id, now).map_err(Failure::Refused)?;
    if result != Promotion::Existing {
        publish(store, &home, now)?;
    }
    store.clock().refresh(home);
    Ok(result)
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) fn guarded_choice(
    store: &mut impl LockedRecords,
    view: &ProofView,
    chooser: Cid,
    keyed: bool,
    retired: Option<Cid>,
    now: u64,
    active: impl Fn() -> bool,
) -> Operation<()> {
    view::current(store, view, now).map_err(Failure::Refused)?;
    let (mut home, now) = recover(store, now, false).map_err(|_| Failure::Uncertain)?;
    if !home.may_choose(chooser, keyed) || !active() {
        store.clock().refresh(home);
        return Err(Failure::Refused(Denied::Ineligible));
    }
    if let Some(target) = retired {
        let changed = match home.retire_migrating(chooser, keyed, target, now) {
            Ok(changed) => changed,
            Err(error) => {
                store.clock().refresh(home);
                return Err(Failure::Refused(error));
            }
        };
        if changed {
            publish(store, &home, now)?;
        }
    }
    store.clock().refresh(home);
    Ok(())
}

pub fn revoke(store: &mut impl LockedRecords, cid: Cid, now: u64) -> Operation<Removal> {
    let (mut home, now) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let affected = home.affected(home.descendants(cid));
    let changed = home.revoke_set(&affected, now).map_err(Failure::Refused)?;
    if changed {
        publish(store, &home, now)?;
    }
    store.clock().refresh(home);
    Ok(affected)
}

#[cfg(test)]
pub(super) mod tests;
