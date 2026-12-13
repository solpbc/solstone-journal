// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One serialized change to the home. The protected record selects which
//! history survived. No secret or protected before-image goes into prepare.

use super::*;
use spl_core::proof::{Auth, Refusal, Verified};

/// One per journal for the entire process, shared across lock renewals.
#[cfg_attr(test, derive(Clone))]
#[derive(Default)]
pub struct HomeClock {
    latest: u64,
    fenced: BTreeSet<Id>,
}

impl HomeClock {
    fn observe(&mut self, now: u64) -> u64 {
        self.latest = self.latest.max(now);
        self.latest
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
        previous: Option<HistoryFile>,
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
                                && proposed.removed.is_empty()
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
    let prepare = Manifest::Prepared { previous, proposed };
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
    for (id, row) in &history.rows {
        if row.phase.expired(now)
            || matches!(row.phase, Phase::Retired(_,at) if now.saturating_sub(at)>=RETENTION)
        {
            clock.fenced.insert(*id);
            cleanup = true;
        }
    }
    cleanup
}

fn recover(
    store: &mut impl LockedRecords,
    now: u64,
    bootstrap: bool,
) -> Result<(HistoryFile, Generations)> {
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
    }
    let protected = store.protected()?;
    let (mut h, protected, prepared) = match (manifest, protected) {
        (None, None) if bootstrap => {
            let home = Generations::new(jid);
            let h = publish(store, None, &home, now).map_err(|_| BAD)?;
            return Ok((h, home));
        }
        (
            Some(Manifest::Prepared {
                previous: None,
                mut proposed,
            }),
            protected,
        ) if bootstrap => {
            proposed.observed = store.clock().latest;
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
                previous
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
    let observed = store.clock().observe(h.observed);
    let home = Generations::load_records(jid, &records, observed)?;
    let cleanup = fence_expired(store.clock(), &h, observed);
    // A visible commit can still be the result of an uncertain final rename.
    store.barrier()?;
    let h = if cleanup {
        publish(store, Some(h), &home, observed).map_err(|_| BAD)?
    } else if prepared {
        h.observed = observed;
        finish(store, h)?
    } else {
        h
    };
    store.clock().fenced.clear();
    Ok((h, home))
}

/// Reserved for a verified fresh installation or first upgrade, never restore.
pub fn initialize(store: &mut impl LockedRecords, now: u64) -> Result<()> {
    recover(store, now, true).map(|_| ())
}

/// Admission checks run under the same lock after recovery and durable cleanup.
pub fn inspect<T>(
    store: &mut impl LockedRecords,
    now: u64,
    read: impl FnOnce(&Generations, u64) -> Result<T>,
) -> Result<T> {
    let (_, home) = recover(store, now, false)?;
    read(&home, store.clock().latest)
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
        Ok((_, home)) => return auth.verify(home.lookup(id, kind, store.clock().latest)),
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
    let (h, mut home) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let now = store.clock().latest;
    let result = apply(&mut home, now).map_err(Failure::Refused)?;
    publish(store, Some(h), &home, now)?;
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
    let (h, mut home) = recover(store, now, false).map_err(|_| Failure::NoWrite)?;
    let now = store.clock().latest;
    let result = home.promote(id, now).map_err(Failure::Refused)?;
    if result != Promotion::Existing {
        publish(store, Some(h), &home, now)?;
    }
    Ok(result)
}

pub fn revoke(store: &mut impl LockedRecords, cid: Cid, now: u64) -> Operation<Removal> {
    change(store, now, |home, now| home.revoke(cid, now))
}

#[cfg(test)]
mod tests;
