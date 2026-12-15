// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reject invalid device tags without entering file recovery. Never sign
//! a response from this view. A match only allows the serialized lookup.

use super::*;
use std::sync::{Arc, Mutex, Weak};

type Rows = Mutex<Option<Generations>>;
// A screen may observe expiry while another operation holds the disk
// guard. This small lock never spans storage work. Lock it before rows.
#[derive(Default)]
pub(in crate::generations::storage) struct Watermark(Mutex<(u64, Weak<Rows>)>);

impl Watermark {
    #[cfg(test)]
    pub(super) fn at(now: u64) -> Self {
        Self(Mutex::new((now, Weak::new())))
    }

    pub(super) fn state(&self) -> std::sync::MutexGuard<'_, (u64, Weak<Rows>)> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(in crate::generations::storage) fn advance(&self, now: u64) -> u64 {
        let mut state = self.state();
        if state.0 < now {
            state.0 = now;
            if let Some(rows) = state.1.upgrade()
                && let Some(home) = rows.lock().unwrap_or_else(|p| p.into_inner()).as_mut()
            {
                home.expire(now);
            }
        }
        state.0
    }
}

/// The service is the sole owner. Drop before restore or shutdown.
pub struct ProofView {
    jid: Id,
    pub(super) rows: Arc<Rows>,
}

impl ProofView {
    /// Fixed when the service is installed. Rechecked under lock at publication.
    pub fn journal_id(&self) -> Id {
        self.jid
    }
}

impl fmt::Debug for ProofView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProofView([redacted])")
    }
}

/// Replace the service's previous view. No bootstrap through this entry.
/// A failed start leaves the old view inactive.
pub fn start_view(store: &mut impl LockedRecords, now: u64) -> Result<ProofView> {
    store.clock().invalidate();
    store.clock().latest.state().1 = Weak::new();
    let (_, home, _) = recover(store, now, false)?;
    let view = ProofView {
        jid: store.jid(),
        rows: Arc::new(Mutex::new(None)),
    };
    store.clock().binding = store.view_roots();
    store.clock().latest.state().1 = Arc::downgrade(&view.rows);
    store.clock().refresh(home);
    Ok(view)
}

/// Serialize the last legacy check and registration with any promotion.
/// A superseded service cannot rebind a newer view or admit on its behalf.
pub fn inspect_legacy<T>(
    store: &mut impl LockedRecords,
    view: &ProofView,
    now: u64,
    read: impl FnOnce(&Generations) -> T,
) -> Result<T> {
    current(store, view, now)?;
    inspect(store, now, |home, _| Ok(read(home)))
}

pub(super) fn current(store: &mut impl LockedRecords, view: &ProofView, now: u64) -> Result<()> {
    let roots = store.view_roots();
    let jid = store.jid();
    let clock = store.clock();
    clock.observe(now);
    if clock.binding != roots
        || !clock.current_view(jid, view)
        || view.rows.lock().map_err(|_| BAD)?.is_none()
    {
        return Err(BAD);
    }
    Ok(())
}

impl HomeClock {
    // All access is ordered clock then view. The service can never hold
    // the view across a callback, file operation or await.
    pub(super) fn invalidate(&mut self) {
        if let Some(rows) = self.latest.state().1.upgrade() {
            *rows.lock().unwrap_or_else(|p| p.into_inner()) = None;
        }
    }

    pub(super) fn refresh(&mut self, mut home: Generations) {
        let state = self.latest.state();
        let Some(rows) = state.1.upgrade() else {
            return;
        };
        // Keep only proof-bearing rows. Forget duplicate metadata and
        // receipts immediately, including the operation and CSR.
        home.expire(state.0);
        home.staged.clear();
        home.history.confirmed = None;
        home.history
            .detached
            .retain(|id, _| home.keys.contains_key(id));
        home.history.removed.clear();
        home.history.rekeys.clear();
        home.history.successors.clear();
        home.history.rows.retain(|id, row| {
            row.origin = None;
            home.keys.contains_key(id)
        });
        for secret in home.keys.values_mut() {
            if let Secret::Live(_, receipt) = secret {
                *receipt = None;
            }
        }
        *rows.lock().unwrap_or_else(|p| p.into_inner()) = Some(home);
    }

    pub(in crate::generations::storage) fn matches_roots(
        &self,
        roots: [solstone_core_journal_io::ObjectIdentity; 2],
    ) -> bool {
        self.binding == Some(roots)
    }

    pub(super) fn current_view(&self, jid: Id, view: &ProofView) -> bool {
        jid == view.jid && self.latest.state().1.ptr_eq(&Arc::downgrade(&view.rows))
    }

    pub(in crate::generations::storage) fn screen(
        &mut self,
        jid: Id,
        view: &ProofView,
        now: u64,
        auth: &Auth,
    ) -> std::result::Result<(), Refusal> {
        self.observe(now);
        let state = self.latest.state();
        if jid != view.jid || !state.1.ptr_eq(&Arc::downgrade(&view.rows)) {
            return Err(Refusal::Unavailable);
        }
        let (id, kind) = auth.lookup();
        let mut rows = view.rows.lock().map_err(|_| Refusal::Unavailable)?;
        if self.fenced.contains(&id) {
            return Err(Refusal::Unknown);
        }
        let home = rows.as_mut().ok_or(Refusal::Unavailable)?;
        if home.jid != jid {
            return Err(Refusal::Unavailable);
        }
        auth.screen(home.lookup(id, kind, state.0))
    }
}

#[cfg(all(test, feature = "full-tests"))]
impl ProofView {
    pub(in crate::generations::storage) fn has_key(&self, id: Id) -> bool {
        self.rows
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .keys
            .contains_key(&id)
    }
}
