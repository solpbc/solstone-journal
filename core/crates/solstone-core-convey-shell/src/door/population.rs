// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    future::Future,
    sync::{Arc, Mutex},
};
use tokio::{sync::watch, task::JoinHandle};

pub(in crate::door) type Task<'a> = std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'a>>;

// Outlive the outer select. Dropping a JoinSet merely requests abort.
// Keep the registry entry until every stream worker has actually ended.
#[derive(Default)]
pub(in crate::door) struct Scope {
    pub(in crate::door) stopping: Option<watch::Receiver<bool>>,
    pub(in crate::door) workers: tokio::task::JoinSet<()>,
    pub(in crate::door) lease: Option<solstone_core_sol_link::generations::carriers::Lease>,
}
impl Scope {
    pub(in crate::door) async fn finish(mut self) {
        if let Some(lease) = &self.lease {
            lease.close();
        }
        self.workers.shutdown().await;
    }
}

struct State {
    proofs: Option<Arc<crate::door::linked::Service>>,
    stopped: bool,
    live: Arc<crate::door::Registry>,
    tasks: Vec<JoinHandle<()>>,
    reaper: Option<JoinHandle<()>>,
    pairing: Option<Arc<crate::door::PairingCarrierRegistry>>,
}

pub(in crate::door) struct Carriers {
    #[cfg(test)]
    pub(in crate::door) managed_fixture:
        std::sync::OnceLock<(crate::door::installed::Desktop, std::path::PathBuf)>,
    // Keep installation exclusive with removal, including a request
    // on a network carrier accepted by a previous listener.
    pub(in crate::door) installation: std::sync::RwLock<()>,
    pub(in crate::door) connection: Mutex<std::sync::Weak<crate::door::DoorConnectionConfig>>,
    // The loopback population spans ordinary rebinds and recovery.
    // Only reuse the generic leaf while serving the same home.
    transport: Mutex<Option<(String, Option<spl_home::InnerTls>)>>,
    stop: watch::Sender<bool>,
    state: Mutex<State>,
}

impl Drop for State {
    fn drop(&mut self) {
        if let Some(task) = &self.reaper {
            task.abort();
        }
    }
}

impl Carriers {
    pub(in crate::door) fn new() -> Self {
        let (stop, _) = watch::channel(false);
        Self {
            #[cfg(test)]
            managed_fixture: Default::default(),
            installation: Default::default(),
            connection: Default::default(),
            transport: Default::default(),
            stop,
            state: Mutex::new(State {
                stopped: false,
                proofs: None,
                live: Default::default(),
                tasks: Vec::new(),
                reaper: None,
                pairing: None,
            }),
        }
    }

    pub(in crate::door) fn managed(&self) -> bool {
        #[cfg(test)]
        return self.managed_fixture.get().is_some();
        #[cfg(not(test))]
        true
    }

    // Rebind must keep the original population. Recovery is allowed a new
    // service only after the old one's carriers have drained.
    pub(in crate::door) fn reopen(&self, journal: &std::path::Path, jid: &str) -> Result<(), ()> {
        let _install = self.installation.write().map_err(|_| ())?;
        #[cfg(test)]
        let (desktop, home) = self.managed_fixture.get().ok_or(())?.clone();
        #[cfg(all(not(test), windows))]
        let (desktop, home) = {
            let desktop = crate::door::installed::Desktop::current().map_err(|_| ())?;
            let home = desktop.profile().map_err(|_| ())?;
            (desktop, home)
        };
        #[cfg(all(not(test), unix))]
        let (desktop, home) = (
            crate::door::installed::Desktop::current().map_err(|_| ())?,
            std::path::PathBuf::from(std::env::var_os("HOME").ok_or(())?),
        );
        let previous = self.proofs();
        let live = || !*self.stop.borrow();
        let service = desktop
            .reopen(&home, journal, jid, previous.as_ref(), &live)
            .map_err(|_| ())?;
        let mut state = self.state.lock().map_err(|_| ())?;
        if state.stopped || (previous.is_none() && !state.tasks.is_empty()) {
            return Err(());
        }
        state.proofs = Some(service);
        Ok(())
    }

    // Shared by all configurations of the loopback population, including
    // direct carriers that are owned by a single listener task group.
    pub(in crate::door) fn live(&self) -> Arc<crate::door::Registry> {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .live
            .clone()
    }

    pub(in crate::door) fn proofs(&self) -> Option<Arc<crate::door::linked::Service>> {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .proofs
            .clone()
    }

    #[cfg(all(test, unix))]
    pub(in crate::door) fn attach(&self, service: Arc<crate::door::linked::Service>) {
        let _install = self.installation.write().unwrap();
        let mut state = self.state.lock().unwrap();
        assert!(state.tasks.is_empty());
        let old = state.proofs.replace(service);
        drop(state);
        if let Some(old) = old {
            old.stop();
        }
    }

    pub(in crate::door) fn transport_for(&self, jid: &str) -> Option<spl_home::InnerTls> {
        let mut cache = self.transport.lock().ok()?;
        if let Some((owner, tls)) = cache.as_ref()
            && owner == jid
        {
            return tls.clone();
        }
        let tls = spl_home::InnerTls::new().ok();
        *cache = Some((jid.to_owned(), tls.clone()));
        tls
    }

    #[cfg(test)]
    pub(in crate::door) fn fail_transport(&self, jid: &str) {
        *self.transport.lock().unwrap() = Some((jid.to_owned(), None));
    }

    // A listener change cannot reset the cap or orphan a surviving
    // relay pairing. Keep supervision even if the replacement bind fails.
    pub(in crate::door) fn pairing(
        &self,
        root: &std::path::Path,
    ) -> Arc<crate::door::PairingCarrierRegistry> {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        let registry = state
            .pairing
            .get_or_insert_with(|| {
                Arc::new(crate::door::PairingCarrierRegistry::new(Arc::new(
                    crate::door::TokioPairingDelay,
                )))
            })
            .clone();
        if !state.stopped && state.reaper.as_ref().is_none_or(JoinHandle::is_finished) {
            state.reaper = Some(tokio::spawn(crate::door::pairing_reaper(
                root.to_owned(),
                registry.clone(),
            )));
        }
        registry
    }

    pub(in crate::door) async fn stop_pairing_reaper(&self) {
        let reaper = self
            .state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .reaper
            .take();
        if let Some(task) = reaper {
            task.abort();
            let _ = task.await;
        }
    }

    pub(in crate::door) fn spawn(
        &self,
        carrier: impl for<'a> FnOnce(&'a mut Scope) -> Task<'a> + Send + 'static,
    ) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.stopped {
            return;
        }
        state.tasks.retain(|task| !task.is_finished());
        let mut stop = self.stop.subscribe();
        state.tasks.push(tokio::spawn(async move {
            if *stop.borrow() {
                return;
            }
            let mut scope = Scope {
                stopping: Some(stop.clone()),
                ..Default::default()
            };
            tokio::select! {
                () = carrier(&mut scope) => {},
                _ = stop.changed() => {},
            }
            scope.finish().await;
        }));
    }

    pub(in crate::door) fn request_stop(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.stopped = true;
        if let Some(proofs) = &state.proofs {
            proofs.stop();
        }
        if let Some(task) = &state.reaper {
            task.abort();
        }
        let live = state.live.clone();
        self.stop.send_replace(true);
        drop(state);
        drop(live.stop());
    }

    pub(in crate::door) async fn stop_and_join(&self) {
        self.request_stop();
        self.stop_pairing_reaper().await;
        let tasks = {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            std::mem::take(&mut state.tasks)
        };
        for task in tasks {
            let _ = task.await;
        }
    }

    pub(in crate::door) fn resume(&self) -> Result<(), String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "paired door is unavailable")?;
        if !state.tasks.is_empty() {
            return Err("paired door has not drained".into());
        }
        if self.managed() {
            state.proofs = None;
        }
        state.pairing = None;
        state.live = Default::default();
        state.stopped = false;
        self.stop.send_replace(false);
        Ok(())
    }
}
