// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use spl_home::{Acknowledgement, Persistence};

pub struct Stored<S>(Acknowledgement<S>);

impl<S: AsyncRead + AsyncWrite + Unpin> Stored<S> {
    pub async fn acknowledge(self) -> Result<()> {
        self.0
            .send(b"HTTP/1.1 204 No Content\r\n\r\n")
            .await
            .map_err(|_| BAD)
    }
}

impl AdmissionLedger<'_> {
    /// Keep the admission guard through publication only. The caller drops
    /// it before writing the acknowledgement on this same restricted leg.
    pub fn commit_pair<S>(
        &self,
        view: &ProofView,
        pending: Pending<S>,
        active: &dyn Fn() -> bool,
    ) -> Result<Stored<S>> {
        let Pending {
            verified,
            ticket,
            binding,
            label,
            hints,
        } = pending;
        if !binding.live(view, active) || binding.id != ticket.id {
            return Err(BAD);
        }
        let (files, identity) = self.move_context()?;
        if identity.certificate_der() != binding.ca {
            return Err(BAD);
        }
        files.with_lock(|store| {
            view::current(store, view, wall_clock()?)?;
            if self.permits(ticket.cid)? {
                return Err(BAD);
            }
            let stage = Staging {
                label,
                platform: hints.platform.map(|platform| platform.as_wire().to_owned()),
                client_label: hints.client_label,
                role: String::new(),
                at: 0,
            };
            // Finish blocking recovery before entering the window critical
            // section. Explicit closure during that work wins over COMMIT.
            let ready = recover(store, wall_clock()?, false)?;
            if !self.current() || !binding.live(view, active) {
                store.clock().refresh(ready.0);
                return Err(BAD);
            }
            let cid = ticket.cid;
            let mut pending = Some(ready);
            let result = verified.persist(|parents| {
                let result = stage_pair(
                    store,
                    pending.take().expect("one callback"),
                    ticket,
                    parents,
                    stage,
                    wall_clock(),
                );
                let outcome = match result {
                    Persistence::NoWrite => return result,
                    Persistence::Stored => WindowOutcome::Stored(cid),
                    Persistence::Uncertain => WindowOutcome::Uncertain,
                };
                let _ = binding.outcome.set(outcome);
                result
            });
            if let Some((home, _)) = pending {
                store.clock().refresh(home);
            }
            let ack = result.map_err(|_| BAD)?;
            if !self.current() || !active() {
                return Err(BAD);
            }
            Ok(Stored(ack))
        })?
    }
}

pub(in crate::generations::storage::publication) fn stage_pair(
    store: &mut impl LockedRecords,
    (mut home, _): (Generations, u64),
    ticket: Issued,
    parents: Parents,
    mut stage: Staging,
    wall: Result<u64>,
) -> Persistence {
    let id = ticket.id;
    let Ok(wall) = wall else {
        store.clock().refresh(home);
        return Persistence::NoWrite;
    };
    let now = store.clock().observe(wall);
    stage.at = now;
    if now != wall || stage.timestamp().is_none() || home.commit(ticket, parents, now).is_err() {
        store.clock().refresh(home);
        return Persistence::NoWrite;
    }
    if let Some(row) = home.rows.get_mut(&id) {
        row.staging = Some(stage);
    }
    match publish(store, &home, now) {
        Ok(_) => {
            store.clock().refresh(home);
            Persistence::Stored
        }
        Err(Failure::Uncertain) => Persistence::Uncertain,
        Err(_) => {
            if let Ok((previous, _)) = recover(store, wall, false) {
                store.clock().refresh(previous);
            }
            Persistence::NoWrite
        }
    }
}
