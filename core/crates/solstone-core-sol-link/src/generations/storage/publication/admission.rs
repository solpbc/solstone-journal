// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Serialize the TLS decision with the journal's authorization guard.
//! Only the returned Reply can write, after both guards are released.

use super::*;
use spl_home::{AuthLeg, HomeError, MuxLimits, Reply};
use tokio::sync::oneshot;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod migration;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod movement;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub mod pairing;

type Decision<S> = std::result::Result<Reply<S>, HomeError>;
type Approval<T> = std::result::Result<T, Refusal>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub id: Id,
    pub cid: Cid,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Provisional,
    Migrating,
    Moving,
    Active,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub identity: Identity,
    pub kind: ProofKind,
    /// Retained on retry, even after the predecessor tombstone expires.
    pub predecessor: Option<Identity>,
    pub status: Status,
}

/// Only the locked decision can supply this proof of durable admission.
/// Borrowed for the duration of registration, never retained by the caller.
pub struct Committed {
    pub candidate: Candidate,
    pub transition: Promotion,
    roots: Option<[solstone_core_journal_io::ObjectIdentity; 2]>,
}
impl Committed {
    pub fn bound_to(&self, roots: [solstone_core_journal_io::ObjectIdentity; 2]) -> bool {
        self.roots == Some(roots)
    }
}

/// A verified traffic proof for one staged pairing, borrowed only under
/// both locks. A preflight cannot publish a row.
pub struct PairProjection<'a> {
    pub(in crate::generations::storage) candidate: Candidate,
    pub(in crate::generations::storage) stage: &'a Staging,
    pub(in crate::generations::storage) roots:
        Option<[solstone_core_journal_io::ObjectIdentity; 2]>,
    pub(in crate::generations::storage) committed: bool,
}

impl PairProjection<'_> {
    pub fn committed(&self) -> bool {
        self.committed
    }

    fn apply(self, guard: &mut impl AdmissionGuard) -> Approval<()> {
        if self.roots.is_none()
            || self.candidate.kind != ProofKind::Traffic
            || self.candidate.predecessor.is_some()
            || !self.stage.role.is_empty()
        {
            return Err(Refusal::Unavailable);
        }
        guard.pairing(self)
    }
}

/// The caller holds authorization and restore exclusion for this lifetime.
/// Never perform network IO or reacquire the generation lock here.
pub trait AdmissionGuard {
    /// Check the current ledger, pending owner action and eligibility.
    /// An already-active successor may still require ledger reconciliation.
    fn authorize(
        &mut self,
        candidate: Candidate,
        transfers: &std::collections::BTreeMap<Cid, Cid>,
    ) -> Approval<()>;

    /// Preflight a staged pairing, then project only after durable promotion.
    fn pairing(&mut self, _pair: PairProjection<'_>) -> Approval<()> {
        Err(Refusal::Unavailable)
    }

    /// Check the leg again after any blocking authorization or cleanup.
    fn still_current(&self) -> bool;

    /// Fence affected carriers and issuance on indeterminate state.
    fn fence(&mut self, candidate: Candidate);

    /// Idempotently reconcile ledger, floor, cancellations and MOVE event
    /// by generation, even on Existing. Register this leg before returning.
    fn register(&mut self, decision: &Committed) -> Approval<oneshot::Receiver<()>>;

    /// Opt in only when a fresh locked decision always repairs the ledger
    /// before admitting a committed successor, even on an active retry.
    fn retries_projection(&self) -> bool {
        false
    }
}

pub(super) fn refuse<S>(leg: AuthLeg<S>, limits: MuxLimits, reason: Refusal) -> Decision<S> {
    let lookup = match reason {
        Refusal::Unknown => Lookup::Unknown,
        Refusal::Unavailable => Lookup::Unavailable,
    };
    leg.decide(lookup, limits, |_, _| unreachable!())
}

fn wall_clock() -> Result<u64> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|t| t.as_secs())
        .map_err(|_| BAD)
}

impl HomeFiles {
    /// Run on a blocking worker. Screen before either lock, then take
    /// authorization first. A failed lock never permits a legacy retry.
    pub fn decide<S, G: AdmissionGuard>(
        &self,
        view: &ProofView,
        leg: AuthLeg<S>,
        limits: MuxLimits,
        lock: impl FnOnce() -> Option<G>,
    ) -> Decision<S> {
        limits.validate()?;
        let Ok(now) = wall_clock() else {
            return refuse(leg, limits, Refusal::Unavailable);
        };
        if let Err(reason) = self.screen(view, now, leg.request()) {
            return refuse(leg, limits, reason);
        }
        let Some(mut guard) = lock() else {
            return refuse(leg, limits, Refusal::Unavailable);
        };
        let mut pending = Some(leg);
        match self.with_lock(false, |store| {
            let leg = pending.take().expect("single locked decision");
            locked(store, view, leg, limits, &mut guard, wall_clock)
        }) {
            Ok(result) => result,
            Err(_) => refuse(
                pending.expect("lock not acquired"),
                limits,
                Refusal::Unavailable,
            ),
        }
    }
}

// Recovery or authorization can cross a deadline. Commit any new
// expiry before using the decision, including for unrelated active legs.
// As in recover(), leave the view invalid and affected handles fenced
// until independent recovery if either record cannot be published.
fn at_decision(
    store: &mut impl LockedRecords,
    mut history: HistoryFile,
    home: &mut Generations,
    id: Id,
    time: &mut impl FnMut() -> Result<u64>,
) -> Approval<(HistoryFile, u64)> {
    // Each pass that repeats has permanently expired at least one row.
    // Resample after disk IO before applying any further transition.
    loop {
        let wall = time().map_err(|_| Refusal::Unavailable)?;
        let now = store.clock().observe(wall);
        let cleanup = fence_expired(store.clock(), &history, now);
        if !purge_staging(store.clock(), &history, home, wall) && !cleanup {
            return Ok((history, now));
        }
        home.expire(now);
        history =
            publish(store, Some(history), home, now).map_err(|_| storage_refusal(store, id))?;
        store.clock().fenced.clear();
    }
}

fn storage_refusal(store: &mut impl LockedRecords, id: Id) -> Refusal {
    if store.clock().fenced.contains(&id) {
        Refusal::Unknown
    } else {
        Refusal::Unavailable
    }
}

pub(super) fn locked<S>(
    store: &mut impl LockedRecords,
    view: &ProofView,
    leg: AuthLeg<S>,
    limits: MuxLimits,
    guard: &mut impl AdmissionGuard,
    mut time: impl FnMut() -> Result<u64>,
) -> Decision<S> {
    let (id, kind) = leg.lookup();
    let Ok(now) = time() else {
        return refuse(leg, limits, Refusal::Unavailable);
    };
    let jid = store.jid();
    // A new service or journal may have replaced the original view
    // while the caller waited for the outer guard.
    store.clock().observe(now);
    let roots = store.view_roots();
    if store.clock().binding != roots {
        return refuse(leg, limits, Refusal::Unavailable);
    }
    // The preliminary tag check already passed. Do not screen again
    // here. Expiry while waiting must reach durable cleanup before refusal.
    if !store.clock().current_view(jid, view) {
        return refuse(leg, limits, Refusal::Unavailable);
    }
    if !matches!(view.rows.lock().as_deref(), Ok(Some(_))) {
        return refuse(leg, limits, storage_refusal(store, id));
    }
    let Ok((history, mut home, _)) = recover(store, now, false) else {
        return refuse(leg, limits, storage_refusal(store, id));
    };
    let (history, now) = match at_decision(store, history, &mut home, id, &mut time) {
        Ok(record) => record,
        Err(reason) => return refuse(leg, limits, reason),
    };
    let row = home.lookup(id, kind, now);
    let Lookup::Live { dev, mig, .. } = row else {
        let decision = leg.decide(row, limits, |_, _| unreachable!());
        store.clock().refresh(home);
        return decision;
    };

    let record = home.history.rows[&id];
    let candidate = Candidate {
        identity: Identity {
            id,
            cid: record.cid,
        },
        kind,
        predecessor: record.origin.map(|origin| Identity {
            id: origin.parent,
            cid: home.history.rows[&origin.parent].cid,
        }),
        status: match record.phase {
            Phase::Active => Status::Active,
            Phase::Provisional(_) => Status::Provisional,
            Phase::Migrating => Status::Migrating,
            Phase::Moving(_) => Status::Moving,
            _ => return refuse(leg, limits, Refusal::Unavailable),
        },
    };
    // Borrow from a short-lived copy of this live pair so the verified
    // callback can mutate the store. Never copy a receipt or tombstone.
    let pair = Parents {
        dev: *dev,
        mig: *mig,
    };
    let mut refresh = true;
    let decision = leg.decide(
        Lookup::Live {
            id,
            dev: &pair.dev,
            mig: &pair.mig,
        },
        limits,
        |_, _| {
            let pairing = home.staged.contains_key(&id);
            let allowed = match home.staged.get(&id) {
                Some(stage) => PairProjection {
                    candidate,
                    stage,
                    roots,
                    committed: false,
                }
                .apply(guard),
                None => guard.authorize(candidate, &home.history.successors),
            };
            // Check again after authorization. An expiry observed while waiting
            // wins even if the OS clock was subsequently set back.
            let (mut history, now) = at_decision(store, history, &mut home, id, &mut time)
                .inspect_err(|_| {
                    refresh = false;
                })?;
            // A known expiry wins over an unrelated ledger outage.
            if record.phase.expired(now) || home.history.rows[&id].phase == Phase::Unknown {
                return Err(Refusal::Unknown);
            }
            allowed?;
            if !guard.still_current() {
                return Err(Refusal::Unavailable);
            }
            // After this point publication and its fence must finish even
            // if the leg is lost. The caller can still drop the reply.
            let transition = match kind {
                ProofKind::Move => Promotion::Existing,
                ProofKind::Traffic => home.promote_locked(id, now).map_err(|e| match e {
                    Denied::Ineligible => Refusal::Unknown,
                    _ => Refusal::Unavailable,
                })?,
            };
            let mut failed = |_| {
                refresh = false;
                guard.fence(candidate);
                Refusal::Unavailable
            };
            if transition != Promotion::Existing {
                history = publish(store, Some(history), &home, now).map_err(&mut failed)?;
            }
            if let Some(stage) = home.staged.get(&id) {
                // A failed projection leaves durable Active + staging.
                // A retry still has to authenticate and check that exact row.
                PairProjection {
                    candidate,
                    stage,
                    roots,
                    committed: true,
                }
                .apply(guard)
                .inspect_err(|_| guard.fence(candidate))?;
                home.staged.remove(&id);
                if publish(store, Some(history), &home, now).is_err() {
                    refresh = false;
                    guard.fence(candidate);
                    return Err(Refusal::Unavailable);
                }
            }
            guard
                .register(&Committed {
                    candidate,
                    transition,
                    roots,
                })
                .inspect_err(|_| {
                    // Publication succeeded. A screen allows another proof to
                    // reach the locked ledger check, never an unlocked grant.
                    refresh =
                        (pairing || candidate.predecessor.is_some()) && guard.retries_projection();
                    guard.fence(candidate);
                })
        },
    );
    if refresh {
        store.clock().refresh(home);
    }
    decision
}
