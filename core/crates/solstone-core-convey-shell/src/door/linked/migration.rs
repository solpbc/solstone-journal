// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Only the selected legacy driver can bind this endpoint to a stream.
use super::*;
use axum::{
    body::{Body, to_bytes},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use tokio::time::{Instant, timeout_at};

pub(crate) fn route(router: Router) -> Router {
    router.route("/app/network/spl-migrate", post(handle))
}

#[cfg(test)]
type Saved = (oneshot::Sender<[u8; 16]>, std::sync::mpsc::Receiver<()>);
#[derive(Default)]
pub(in crate::door) struct Switch {
    pub(in crate::door) enabled: AtomicBool,
    #[cfg(test)]
    pub(in crate::door) before_save: Mutex<Option<Hold>>,
    #[cfg(test)]
    pub(in crate::door) after_save: Mutex<Option<Saved>>,
}

impl Switch {
    pub(in crate::door) fn identity(
        &self,
        config: &DoorConnectionConfig,
        cid: Cid,
    ) -> Option<spl_home::MigrationIdentity> {
        self.enabled.load(Ordering::Acquire).then_some(())?;
        let jid = config.dual.proofs.as_ref()?.view.journal_id();
        Some(spl_home::MigrationIdentity { jid, cid })
    }
}

#[derive(Clone)]
pub(in crate::door) struct Request {
    config: Arc<DoorConnectionConfig>,
    work: Work,
    cid: Cid,
    bound: spl_home::MigrationStream,
}
impl Request {
    pub(in crate::door) fn new(
        config: &Arc<DoorConnectionConfig>,
        work: &Work,
        cid: Cid,
        bound: spl_home::MigrationStream,
    ) -> Self {
        Self {
            config: config.clone(),
            work: work.clone(),
            cid,
            bound,
        }
    }
    async fn locked<T: Send + 'static>(
        &self,
        end: Instant,
        op: impl FnOnce(&Locked<'_>, Cid, &dyn Fn() -> bool) -> Option<T> + Send + 'static,
    ) -> Option<T> {
        let Self {
            config, work, cid, ..
        } = self.clone();
        let (send, recv) = oneshot::channel();
        tokio::task::spawn_blocking(move || {
            let _writer = work.writer()?;
            let population = config.dual.population.upgrade()?;
            let _install = population.installation.read().ok()?;
            if !config.dual.current(&population) {
                return None;
            }
            let guard = Locked::acquire(&config)?;
            // This predicate runs inside the stream's final publication
            // check. Filesystem revalidation belongs outside that interval.
            let active = || {
                !send.is_closed()
                    && work.live()
                    && Instant::now() < end
                    && guard.service.migration.enabled.load(Ordering::Acquire)
                    && !guard.service.stopped.load(Ordering::Acquire)
            };
            if active() {
                let result = op(&guard, cid, &active);
                if guard.current() && active() {
                    let _ = send.send(result);
                }
            }
            Some(())
        });
        recv.await.ok()?
    }

    async fn migrate(&self, body: Body, end: Instant) -> Option<[u8; 129]> {
        let wire = to_bytes(body, 33).await.ok()?;
        if wire.len() != 33 || wire[0] != 0x21 {
            return None;
        }
        let (id, nonce) = self
            .locked(end, |guard, cid, _| {
                guard
                    .ledger
                    .migration_challenge(&guard.service.view, cid)
                    .ok()
            })
            .await?;
        let pending = self.bound.prepare(&wire, id, nonce, end).await.ok()?;
        #[cfg(test)]
        let service = self.config.dual.proofs.as_ref()?;
        #[cfg(test)]
        pause(&service.migration.before_save).await?;
        let bytes = self
            .locked(end, move |guard, cid, active| {
                guard
                    .ledger
                    .publish_migration(&guard.service.view, cid, pending, active)
                    .ok()
            })
            .await?;
        #[cfg(test)]
        let saved = service.migration.after_save.lock().ok()?.take();
        #[cfg(test)]
        if let Some((notify, hold)) = saved {
            notify.send(id).ok()?;
            tokio::task::spawn_blocking(move || hold.recv_timeout(Duration::from_secs(10)))
                .await
                .ok()?
                .ok()?;
        }
        (self.work.live() && Instant::now() < end).then_some(bytes)
    }
}

#[cfg(test)]
async fn pause(cell: &Mutex<Option<Hold>>) -> Option<()> {
    let held = cell.lock().ok()?.take();
    if let Some((notify, release)) = held {
        notify.send(()).ok()?;
        tokio::task::spawn_blocking(move || release.recv_timeout(Duration::from_secs(10)))
            .await
            .ok()?
            .ok()?;
    }
    Some(())
}

async fn handle(req: axum::http::Request<Body>) -> Response {
    let end = Instant::now() + Duration::from_secs(10);
    if req.uri().query().is_some() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(request) = req.extensions().get::<Request>().cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(AccessBasis::LinkedDevice { cid, .. }) = req.extensions().get::<AccessBasis>() else {
        return StatusCode::FORBIDDEN.into_response();
    };
    if !text(request.cid).is_ok_and(|expected| &expected == cid) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match timeout_at(end, request.migrate(req.into_body(), end)).await {
        Ok(Some(wire)) => wire.to_vec().into_response(),
        _ => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}
