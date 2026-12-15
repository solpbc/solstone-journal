// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pending migration never changes the legacy floor. Only the live
//! transport can supply the material or release a response.
use super::*;
use crate::generations::AdmissionLedger;

impl AdmissionLedger<'_> {
    pub fn migration_challenge(&self, view: &ProofView, cid: Cid) -> Result<(Id, [u8; 32])> {
        let (files, _) = self.move_context()?;
        let mut id = [0; 16];
        let mut nonce = [0; 32];
        let rng = SystemRandom::new();
        rng.fill(&mut id).map_err(|_| BAD)?;
        rng.fill(&mut nonce).map_err(|_| BAD)?;
        files.with_lock(false, |store| {
            let now = wall_clock()?;
            view::current(store, view, now)?;
            inspect(store, now, |home, _| {
                home.unused(id)?;
                if !home.permits_legacy(cid) || !self.permits(cid)? {
                    return Err(BAD);
                }
                Ok((id, nonce))
            })
        })?
    }

    pub fn publish_migration(
        &self,
        view: &ProofView,
        cid: Cid,
        pending: spl_home::PendingMigration,
        active: &dyn Fn() -> bool,
    ) -> Result<[u8; 129]> {
        let (files, _) = self.move_context()?;
        files.with_lock(false, |store| {
            let wall = wall_clock()?;
            view::current(store, view, wall)?;
            if !self.permits(cid)? || !active() {
                return Err(BAD);
            }
            // Recover before the transport rechecks the individual stream.
            // A reset can cancel the stream without stopping its carrier.
            let mut recovered = Some(recover(store, wall, false)?);
            // Finish blocking authority checks before the driver checks
            // stream liveness and its deadline. Only memory checks follow.
            let authorized = self.current();
            #[cfg(all(unix, feature = "test-hooks"))]
            if let Some(pause) = files.migration_pause.lock().unwrap().take() {
                pause();
            }
            let result = pending.publish(|identity, id, parents| {
                if !authorized || identity.jid != store.jid() || identity.cid != cid || !active() {
                    return false;
                }
                let Some((history, mut home, now)) = recovered.take() else {
                    return false;
                };
                if home.migrate(id, cid, parents).is_err() {
                    store.clock().refresh(home);
                    return false;
                }
                match publish(store, Some(history), &home, now) {
                    Ok(_) => {
                        store.clock().refresh(home);
                        true
                    }
                    Err(Failure::Uncertain) => false,
                    Err(_) => {
                        if let Ok((_, previous, _)) = recover(store, wall, false) {
                            store.clock().refresh(previous);
                        }
                        false
                    }
                }
            });
            // A refused stream never entered the write. Undo recovery's
            // screening invalidation without touching the protected records.
            if let Some((_, home, _)) = recovered {
                store.clock().refresh(home);
            }
            result.filter(|_| active()).ok_or(BAD)
        })?
    }
}
