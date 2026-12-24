// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! When the last change was over, for an answer kept in memory: one from before
//! it may show what the owner has just put right.
//!
//! `session_gate` puts this layer inside itself. The routes there are the same
//! ones for the local port, the owner's socket and the paired door, so a change
//! that came through any of them is known to all. And a change the gate has let
//! in runs to its end also when its connection goes, so it is over here only
//! once its handler is.
//!
//! Every request that isn't a read counts, whoever sent it. What changes without
//! a request, by the command line or the journal's own work, isn't known here.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use axum::Router;
use axum::extract::{Request, State};
use axum::middleware::{self, Next};
use axum::response::Response;

/// Given to every read.
#[derive(Clone, Default)]
pub(crate) struct LastChange(Arc<Mutex<Option<Instant>>>);

impl LastChange {
    /// When the last change was over, whatever became of it.
    pub(crate) fn over(&self) -> Option<Instant> {
        *self.lock()
    }

    fn lock(&self) -> MutexGuard<'_, Option<Instant>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Held while a change runs. Dropped with it, also when its handler panics.
struct Running(LastChange);

impl Drop for Running {
    fn drop(&mut self) {
        *self.0.lock() = Some(Instant::now());
    }
}

/// Puts the layer on every route `router` has now.
pub(crate) fn apply(router: Router) -> Router {
    router.route_layer(middleware::from_fn_with_state(LastChange::default(), note))
}

async fn note(State(last): State<LastChange>, mut request: Request, next: Next) -> Response {
    if request.method().is_safe() {
        request.extensions_mut().insert(last);
        return next.run(request).await;
    }
    let _running = Running(last);
    next.run(request).await
}
