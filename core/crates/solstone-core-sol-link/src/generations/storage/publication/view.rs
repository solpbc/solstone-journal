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
    /// Fixed when the service is opened. Rechecked under lock at publication.
    pub fn journal_id(&self) -> Id {
        self.jid
    }
}

impl fmt::Debug for ProofView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProofView([redacted])")
    }
}

/// Replace the service's previous view, auto-initializing an absent record.
/// Resets the in-process watermark and fence set so an in-place point-in-time
/// restore (which keeps the same journal root identity) matches a fresh process.
pub fn start_view(store: &mut impl LockedRecords, now: u64) -> Result<ProofView> {
    {
        let clock = store.clock();
        clock.invalidate();
        clock.fenced.clear();
        let mut state = clock.latest.state();
        state.0 = 0;
        state.1 = Weak::new();
    }
    let (home, _) = recover(store, now, true)?;
    let view = ProofView {
        jid: store.jid(),
        rows: Arc::new(Mutex::new(None)),
    };
    store.clock().binding = store.view_root();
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
    let root = store.view_root();
    let jid = store.jid();
    let clock = store.clock();
    clock.observe(now);
    if clock.binding != root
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
        // Keep only proof-bearing rows. Forget staging metadata and move
        // receipts immediately, including the operation and CSR.
        home.expire(state.0);
        for row in home.rows.values_mut() {
            row.origin = None;
            row.staging = None;
            if let Secret::Live(_, receipt) = &mut row.secret {
                *receipt = None;
            }
        }
        *rows.lock().unwrap_or_else(|p| p.into_inner()) = Some(home);
    }

    pub(in crate::generations::storage) fn matches_root(
        &self,
        root: solstone_core_journal_io::ObjectIdentity,
    ) -> bool {
        self.binding == Some(root)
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
            .rows
            .contains_key(&id)
    }
}
