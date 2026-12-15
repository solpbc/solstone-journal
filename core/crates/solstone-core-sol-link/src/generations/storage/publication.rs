// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One serialized change to the home. The protected record selects which
//! history survived. No secret or protected before-image goes into prepare.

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
    binding: Option<[solstone_core_journal_io::ObjectIdentity; 2]>,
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
    /// This attempt did not publish its requested change. Recovery of
    /// earlier state may still be required before any admission.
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

/// Implement only on the exclusive per-jid guard. Reads must distinguish
/// absence from failure. A barrier makes both observed records
/// and their directories durable before releasing a recovered choice.
pub trait LockedRecords {
    fn jid(&self) -> Id;
    fn view_roots(&self) -> Option<[solstone_core_journal_io::ObjectIdentity; 2]>;
    fn clock(&mut self) -> &mut HomeClock;
    /// Bind history before opening credentials so an interrupted purge
    /// restores the expiry fence even if protected storage is unreadable.
    fn history(&mut self) -> Result<Option<Vec<u8>>>;
    fn protected(&mut self) -> Result<Option<Vec<u8>>>;
    fn write_history(&mut self, bytes: &[u8]) -> Publication;
    fn write_protected(&mut self, bytes: &[u8]) -> Publication;
    fn barrier(&mut self) -> Result<()>;
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Manifest {
    Committed(HistoryFile),
    Prepared {
        previous: Option<Box<HistoryFile>>,
        proposed: HistoryFile,
    },
}

impl Manifest {
    fn bytes(&self) -> Result<Vec<u8>> {
        encode(&(sha256(&encode(self)?), self))
    }

    fn read(jid: Id, bytes: &[u8]) -> Result<Self> {
        let (checksum, manifest): ([u8; 32], Self) = parse(bytes)?;
        if checksum != sha256(&encode(&manifest)?) {
            return Err(BAD);
        }
        let check = |h: &HistoryFile| h.version == VERSION && h.jid == jid;
        let valid = match &manifest {
            Self::Committed(h) => check(h),
            Self::Prepared { previous, proposed } => {
                check(proposed)
                    && match previous {
                        Some(old) => {
                            check(old)
                                && old.revision != proposed.revision
                                && old.digest != proposed.digest
                                && old.observed <= proposed.observed
                        }
                        None => {
                            proposed.rows.is_empty()
                                && proposed.detached.is_empty()
                                && proposed.confirmed.is_none()
                                && proposed.removed.is_empty()
                                && proposed.rekeys.is_empty()
                                && proposed.successors.is_empty()
                                && proposed.digest == sha256(&empty_keys(proposed)?)
                        }
                    }
            }
        };
        if !valid {
            return Err(BAD);
        }
        Ok(manifest)
    }
}

fn empty_keys(h: &HistoryFile) -> Result<Vec<u8>> {
    encode(&KeyFile {
        version: VERSION,
        jid: h.jid,
        revision: h.revision,
        entries: Vec::new(),
    })
}

fn finish(store: &mut impl LockedRecords, h: HistoryFile) -> Result<HistoryFile> {
    let manifest = Manifest::Committed(h);
    let bytes = manifest.bytes()?;
    if store.write_history(&bytes) != Publication::Durable {
        return Err(BAD);
    }
    let Manifest::Committed(h) = manifest else {
        unreachable!()
    };
    Ok(h)
}

fn publish(
    store: &mut impl LockedRecords,
    previous: Option<HistoryFile>,
    home: &Generations,
    now: u64,
) -> Operation<HistoryFile> {
    let jid = store.jid();
    let records = home.records().map_err(|_| Failure::NoWrite)?;
    Generations::load_records(jid, &records, now).map_err(|_| Failure::NoWrite)?;
    let mut proposed = HistoryFile::read(jid, &records.history).map_err(|_| Failure::NoWrite)?;
    proposed.observed = now;
    let prepare = Manifest::Prepared {
        previous: previous.map(Box::new),
        proposed,
    };
    let bytes = prepare.bytes().map_err(|_| Failure::NoWrite)?;
    Manifest::read(jid, &bytes).map_err(|_| Failure::NoWrite)?;
    // No protected publication has been attempted. Even a surviving
    // prepare cannot commit this mutation without the proposed keys.
    if store.write_history(&bytes) != Publication::Durable {
        return Err(Failure::NoWrite);
    }
    match store.write_protected(&records.protected) {
        Publication::Unpublished => return Err(Failure::NoWrite),
        Publication::Uncertain => return Err(Failure::Uncertain),
        Publication::Durable => {}
    }
    let Manifest::Prepared { proposed, .. } = prepare else {
        unreachable!()
    };
    finish(store, proposed).map_err(|_| Failure::Uncertain)
}

fn fence_expired(clock: &mut HomeClock, history: &HistoryFile, now: u64) -> bool {
    let mut cleanup = false;
    for (id, phase) in history
        .rows
        .iter()
        .map(|(id, r)| (id, r.phase))
        .chain(history.detached.iter().map(|(id, p)| (id, *p)))
    {
        if phase.cleanup_due(now) {
            clock.fenced.insert(*id);
            cleanup = true;
        }
    }
    cleanup
}

// The high-water mark must not conceal a wall-clock rewind before
// pairing. Keep a failed cleanup fenced across retries in this process.
fn purge_staging(
    clock: &mut HomeClock,
    history: &HistoryFile,
    home: &mut Generations,
    wall: u64,
) -> bool {
    let mut changed = false;
    for &(id, row) in &history.rows {
        if (row.phase == Phase::Active && home.history.rows[&id].phase == Phase::Unknown)
            || (matches!(row.phase, Phase::Provisional(_))
                && (clock.fenced.contains(&id)
                    || home.history.rows[&id].phase == Phase::Unknown
                    || home.staged.get(&id).is_some_and(|stage| wall < stage.at)))
        {
            clock.fenced.insert(id);
            home.discard(id);
            changed = true;
        }
    }
    changed
}

fn recover(
    store: &mut impl LockedRecords,
    now: u64,
    bootstrap: bool,
) -> Result<(HistoryFile, Generations, u64)> {
    let roots = store.view_roots();
    let clock = store.clock();
    clock.invalidate();
    if clock.binding != roots {
        clock.latest.state().1 = Default::default();
    }
    let wall = now;
    let now = store.clock().observe(now);
    let jid = store.jid();
    let manifest = store
        .history()?
        .as_deref()
        .map(|bytes| Manifest::read(jid, bytes))
        .transpose()?;
    if let Some(Manifest::Committed(h) | Manifest::Prepared { proposed: h, .. }) = &manifest {
        store.clock().observe(h.observed);
    }
    // The protected half may already have been purged. Recover the
    // fence from the prior deadlines before any further fallible reads.
    if let Some(Manifest::Prepared {
        previous: Some(previous),
        proposed,
    }) = &manifest
    {
        fence_expired(store.clock(), previous, proposed.observed);
        // A rewind or invalid staging can retire a pairing before its
        // deadline. The durable prepare is enough to remember that decision
        // even if the old protected file survived and the clock recovered.
        let discarded: BTreeSet<Id> = proposed
            .rows
            .iter()
            .filter_map(|(id, row)| (row.phase == Phase::Unknown).then_some(*id))
            .collect();
        for (id, row) in &previous.rows {
            if matches!(row.phase, Phase::Provisional(_)) && discarded.contains(id) {
                store.clock().fenced.insert(*id);
            }
        }
    }
    let protected = store.protected()?;
    let (mut h, protected, prepared) = match (manifest, protected) {
        (None, None) if bootstrap => {
            let home = Generations::new(jid);
            let h = publish(store, None, &home, now).map_err(|_| BAD)?;
            return Ok((h, home, now));
        }
        (
            Some(Manifest::Prepared {
                previous: None,
                mut proposed,
            }),
            protected,
        ) if bootstrap => {
            proposed.observed = store.clock().latest();
            let bytes = match protected {
                Some(bytes) => bytes,
                None => {
                    let bytes = empty_keys(&proposed)?;
                    // Renew even a visible prepare before writing the missing half.
                    let first = Manifest::Prepared {
                        previous: None,
                        proposed,
                    };
                    if store.write_history(&first.bytes()?) != Publication::Durable
                        || store.write_protected(&bytes) != Publication::Durable
                    {
                        return Err(BAD);
                    }
                    let Manifest::Prepared {
                        proposed: renewed, ..
                    } = first
                    else {
                        unreachable!()
                    };
                    proposed = renewed;
                    bytes
                }
            };
            (proposed, bytes, true)
        }
        (
            Some(Manifest::Prepared {
                previous: Some(mut previous),
                proposed,
            }),
            Some(bytes),
        ) => {
            let digest = sha256(&bytes);
            let selected = if proposed.digest == digest {
                proposed
            } else if previous.digest == digest {
                // An observed expiry is irreversible. Never finalize the
                // old half in between retries, even on clock rewind.
                previous.observed = proposed.observed;
                *previous
            } else {
                return Err(BAD);
            };
            (selected, bytes, true)
        }
        (Some(Manifest::Committed(h)), Some(bytes)) => (h, bytes, false),
        _ => return Err(BAD),
    };
    let records = Records {
        history: h.checked_bytes()?,
        protected,
    };
    store.clock().observe(h.observed);
    let mut home = Generations::load_records(jid, &records, wall)?;
    purge_staging(store.clock(), &h, &mut home, wall);
    // A visible commit can still be the result of an uncertain final rename.
    if let Err(error) = store.barrier() {
        let now = store.clock().latest();
        fence_expired(store.clock(), &h, now);
        return Err(error);
    }
    let mut prepared = prepared;
    loop {
        // A busy screen can advance time during a barrier or cleanup write.
        // Hand off the clock and the state together. Each retry removes at
        // least one expired row or finishes the single outstanding prepare.
        let now = store.clock().latest();
        let cleanup = fence_expired(store.clock(), &h, now);
        if purge_staging(store.clock(), &h, &mut home, wall) || cleanup {
            home.expire(now);
            h = publish(store, Some(h), &home, now).map_err(|_| BAD)?;
        } else if prepared {
            h.observed = now;
            h = finish(store, h)?;
        } else {
            store.clock().fenced.clear();
            return Ok((h, home, now));
        }
        prepared = false;
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn backup_cut(
    store: &mut impl LockedRecords,
    now: u64,
    ledger: Option<&[u8]>,
) -> Result<(Vec<u8>, u64)> {
    let (mut h, home, high) = recover(store, now, false)?;
    let result = (|| {
        if h.observed < high {
            h.observed = high;
            finish(store, h)?;
        }
        let protected = store.protected()?.ok_or(BAD)?;
        let bytes = restore_import::ledger::backup::prepare(&home, &protected, ledger)?;
        store.barrier()?;
        Ok((bytes, high))
    })();
    store.clock().refresh(home);
    result
}

/// Recover the exact committed pair without reattaching a proof view.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn restore_source(store: &mut impl LockedRecords, now: u64) -> Result<(Records, u64)> {
    let clock = store.clock();
    clock.invalidate();
    clock.latest.state().1 = Default::default();
    let (committed, _, _) = recover(store, now, false)?;
    let records = Records {
        history: committed.checked_bytes()?,
        protected: store.protected()?.ok_or(BAD)?,
    };
    store.barrier()?;
    Ok((records, store.clock().latest()))
}

/// Pre-copy only. The stage is the recovery authority for expiry.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn matches_source(store: &mut impl LockedRecords, expected: [u8; 32]) -> Result<()> {
    let bytes = store.history()?.ok_or(BAD)?;
    let Manifest::Committed(h) = Manifest::read(store.jid(), &bytes)? else {
        return Err(BAD);
    };
    if sha256(&h.checked_bytes()?) != expected
        || sha256(&store.protected()?.ok_or(BAD)?) != h.digest
    {
        return Err(BAD);
    }
    store.barrier()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn prior_commit(jid: Id, bytes: &[u8]) -> Result<[u8; 32]> {
    let Manifest::Committed(h) = Manifest::read(jid, bytes)? else {
        return Err(BAD);
    };
    Ok(sha256(&h.checked_bytes()?))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn restored_manifest(jid: Id, pair: &Records) -> Result<Vec<u8>> {
    let h = HistoryFile::read(jid, &pair.history)?;
    Generations::load_records(jid, pair, h.observed)?;
    Manifest::Committed(h).bytes()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn offline_clock(store: &mut impl LockedRecords, now: u64) -> u64 {
    let clock = store.clock();
    clock.invalidate();
    clock.latest.state().1 = Default::default();
    clock.observe(now)
}

/// Reserved for a verified fresh installation or first upgrade, never restore.
pub fn initialize(store: &mut impl LockedRecords, now: u64) -> Result<()> {
    let (_, home, _) = recover(store, now, true)?;
    store.clock().refresh(home);
    Ok(())
}

/// Admission checks run under the same lock after recovery and durable cleanup.
pub fn inspect<T>(
    store: &mut impl LockedRecords,
    now: u64,
    read: impl FnOnce(&Generations, u64) -> Result<T>,
) -> Result<T> {
    let (_, home, now) = recover(store, now, false)?;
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
        Ok((_, home, now)) => {
            let result = auth.verify(home.lookup(id, kind, now));
            store.clock().refresh(home);
            return result;
        }
        Err(_) if store.clock().fenced.contains(&id) => Lookup::Unknown,
        Err(_) => Lookup::Unavailable,
    };
    auth.verify(row)
}

// Keep mutation private. A caller cannot supply a stale Generations snapshot.
fn change<T>(
    store: &mut impl LockedRecords,
    now: u64,
    apply: impl FnOnce(&mut Generations, u64) -> Result<T>,
) -> Operation<T> {
    let (h, mut home, now) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let result = apply(&mut home, now).map_err(Failure::Refused)?;
    publish(store, Some(h), &home, now)?;
    store.clock().refresh(home);
    Ok(result)
}

pub fn issue(store: &mut impl LockedRecords, id: Id, cid: Cid, now: u64) -> Operation<Issued> {
    change(store, now, |home, _| home.issue(id, cid))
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
    let (h, mut home, now) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let result = home.promote(id, now).map_err(Failure::Refused)?;
    if result != Promotion::Existing {
        publish(store, Some(h), &home, now)?;
    }
    store.clock().refresh(home);
    Ok(result)
}

pub fn legacy_pair(store: &mut impl LockedRecords, cid: Cid, now: u64) -> Operation<()> {
    change(store, now, |home, _| home.legacy_pair(cid))
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
/// Reservation is serialized with the caller's ledger check. Only a
/// recorded winning operation may reuse an existing edge on replay.
pub(crate) fn fresh_legacy_issue(
    store: &mut impl LockedRecords,
    view: &ProofView,
    issuer: Cid,
    child: Cid,
    now: u64,
    active: impl Fn() -> bool,
) -> Operation<()> {
    view::current(store, view, now).map_err(Failure::Refused)?;
    let (h, mut home, now) = recover(store, now, false).map_err(|_| Failure::Uncertain)?;
    if !active() {
        store.clock().refresh(home);
        return Err(Failure::Refused(Denied::Ineligible));
    }
    let result = home
        .fresh_cid(child)
        .and_then(|_| home.legacy_issue(issuer, child));
    if let Err(error) = result {
        store.clock().refresh(home);
        return Err(Failure::Refused(error));
    }
    publish(store, Some(h), &home, now)?;
    store.clock().refresh(home);
    Ok(())
}

pub fn legacy_issue(
    store: &mut impl LockedRecords,
    issuer: Cid,
    child: Cid,
    now: u64,
) -> Operation<()> {
    change(store, now, |home, _| home.legacy_issue(issuer, child))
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
) -> Operation<Removal> {
    view::current(store, view, now).map_err(Failure::Refused)?;
    let (h, mut home, now) = recover(store, now, false).map_err(|_| Failure::Uncertain)?;
    if !home.may_choose(chooser, keyed) || !active() {
        store.clock().refresh(home);
        return Err(Failure::Refused(Denied::Ineligible));
    }
    let effects = home
        .legacy_choice(chooser, retired, now)
        .map_err(Failure::Refused)?;
    publish(store, Some(h), &home, now)?;
    store.clock().refresh(home);
    Ok(effects)
}

pub fn legacy_choice(
    store: &mut impl LockedRecords,
    chooser: Cid,
    retired: Option<Cid>,
    now: u64,
) -> Operation<Removal> {
    change(store, now, |home, now| {
        home.legacy_choice(chooser, retired, now)
    })
}

pub fn revoke(store: &mut impl LockedRecords, cid: Cid, now: u64) -> Operation<Removal> {
    change(store, now, |home, now| home.revoke(cid, now))
}

#[cfg(test)]
pub(super) mod tests;

// Before startup recovery may finalize a prepare or sweep a candidate,
// check both revisions. Only ordered prefixes of this exact upgrade can
// have reached disk. Credentials in each such revision are empty.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn seed_prefix(
    jid: Id,
    history: Option<&[u8]>,
    keys: Option<&[u8]>,
    edges: &[(Cid, Cid)],
) -> Result<usize> {
    let Some(history) = history else {
        return keys.is_none().then_some(0).ok_or(BAD);
    };
    let prefix = |h: &HistoryFile| -> Result<usize> {
        let count = h.rekeys.len();
        if count > edges.len()
            || !h.rows.is_empty()
            || !h.detached.is_empty()
            || h.confirmed.is_some()
            || !h.removed.is_empty()
            || !h.successors.is_empty()
            || h.digest != sha256(&empty_keys(h)?)
        {
            return Err(BAD);
        }
        let expected = edges[..count]
            .iter()
            .map(|&(issuer, child)| (child, issuer))
            .collect::<BTreeMap<_, _>>();
        if count != expected.len()
            || !h
                .rekeys
                .iter()
                .zip(expected)
                .all(|((child, edge), (want, issuer))| {
                    *child == want && edge.pending && edge.issuer == issuer
                })
        {
            return Err(BAD);
        }
        Ok(count)
    };
    let matches = |h: &HistoryFile| keys.is_some_and(|k| sha256(k) == h.digest);
    match Manifest::read(jid, history)? {
        Manifest::Committed(h) if matches(&h) => prefix(&h),
        Manifest::Prepared {
            previous: None,
            proposed,
        } if keys.is_none() || matches(&proposed) => prefix(&proposed),
        Manifest::Prepared {
            previous: Some(old),
            proposed,
        } => {
            let before = prefix(&old)?;
            let after = prefix(&proposed)?;
            if before.checked_add(1) != Some(after) {
                return Err(BAD);
            }
            if matches(&old) {
                Ok(before)
            } else if matches(&proposed) {
                Ok(after)
            } else {
                Err(BAD)
            }
        }
        _ => Err(BAD),
    }
}
