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

fn parse_jid(value: &str) -> Result<[u8; 16], ()> {
    let hex = value.replace('-', "");
    if !hex.is_ascii() || hex.len() != 32 {
        return Err(());
    }
    let mut out = [0; 16];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| ())?;
    }
    Ok(out)
}

#[derive(Ord, PartialOrd, Eq, PartialEq)]
enum Claim {
    Root(std::path::PathBuf),
    Journal(String),
}

fn reserve(key: Claim, owner: &Arc<()>) -> Result<(), ()> {
    use std::collections::BTreeMap;
    use std::sync::{LazyLock, Weak};
    static CLAIMS: LazyLock<Mutex<BTreeMap<Claim, Weak<()>>>> = LazyLock::new(Default::default);
    let mut claims = CLAIMS.lock().map_err(|_| ())?;
    claims.retain(|_, old| old.strong_count() != 0);
    let prior = claims.entry(key).or_default();
    let next = Arc::downgrade(owner);
    if prior.strong_count() != 0 && !prior.ptr_eq(&next) {
        return Err(());
    }
    *prior = next;
    Ok(())
}

struct State {
    owner: Option<Arc<()>>,
    drained: bool,
    proofs: Option<Arc<crate::door::linked::Service>>,
    stopped: bool,
    live: Arc<crate::door::Registry>,
    tasks: Vec<JoinHandle<()>>,
    reaper: Option<JoinHandle<()>>,
    pairing: Option<Arc<crate::door::PairingCarrierRegistry>>,
}

pub(in crate::door) struct Carriers {
    #[cfg(test)]
    pub(in crate::door) managed_enabled: std::sync::atomic::AtomicBool,
    // Keep installation exclusive with removal, including a request
    // on a network carrier accepted by a previous listener.
    pub(in crate::door) installation: Arc<std::sync::RwLock<()>>,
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
        let owner = Arc::new(());
        Self {
            #[cfg(test)]
            managed_enabled: std::sync::atomic::AtomicBool::new(false),
            installation: Default::default(),
            connection: Default::default(),
            transport: Default::default(),
            stop,
            state: Mutex::new(State {
                stopped: false,
                proofs: None,
                live: Arc::new(crate::door::Registry::owned_by(owner.clone())),
                owner: Some(owner),
                drained: false,
                tasks: Vec::new(),
                reaper: None,
                pairing: None,
            }),
        }
    }

    pub(crate) fn reserve_root(
        root: &std::path::Path,
        port: u16,
    ) -> Result<Arc<()>, crate::ConveyServeError> {
        let owner = Arc::new(());
        let key = Claim::Root(root.canonicalize().unwrap_or_else(|_| root.to_owned()));
        reserve(key, &owner).map_err(|_| crate::ConveyServeError::LoopbackBind {
            port,
            source: std::io::ErrorKind::AddrInUse.into(),
        })?;
        Ok(owner)
    }

    pub(crate) fn adopt(&self, owner: Arc<()>) {
        let mut state = self.state.lock().expect("new population");
        state.live = Arc::new(crate::door::Registry::owned_by(owner.clone()));
        state.owner = Some(owner);
    }

    pub(in crate::door) fn managed(&self) -> bool {
        #[cfg(test)]
        return self
            .managed_enabled
            .load(std::sync::atomic::Ordering::Acquire);
        #[cfg(not(test))]
        true
    }

    // Rebind keeps the original population. Recovery opens a fresh service
    // after `resume()` clears `state.proofs`, so in-place point-in-time
    // restores always re-run `start_view` and `recover_retirements`.
    // `step` names what was being checked when it fails, for the log.
    pub(in crate::door) fn reopen(
        &self,
        journal: &std::path::Path,
        jid: &str,
        step: &mut &'static str,
    ) -> Result<(), ()> {
        use solstone_core_journal_io::{
            JournalRoot, read_only_locks_enabled,
            whole_journal_restore::{begin_target_use_bound, whole_journal_restore_blocks},
        };
        use solstone_core_sol_link::{
            committed::load_committed_identity_bound,
            generations::{HomeFiles, publication},
        };
        use std::time::{SystemTime, UNIX_EPOCH};

        let _install = self.installation.write().map_err(|_| ())?;
        if !self.managed() || read_only_locks_enabled() {
            return Err(());
        }
        let id = parse_jid(jid)?;
        *step = "another door holds this journal";
        {
            let state = self.state.lock().map_err(|_| ())?;
            if state.stopped {
                return Err(());
            }
            reserve(
                Claim::Journal(jid.to_ascii_lowercase()),
                state.owner.as_ref().ok_or(())?,
            )?;
        }
        *step = "journal identity or a pending restore";
        let root = Arc::new(JournalRoot::open(journal).map_err(|_| ())?);
        root.revalidate_canonical_binding().map_err(|_| ())?;
        if whole_journal_restore_blocks(root.canonical_path())
            || load_committed_identity_bound(&root)
                .map_err(|_| ())?
                .instance_id()
                != jid
        {
            return Err(());
        }
        let usage = begin_target_use_bound(Arc::clone(&root)).map_err(|_| ())?;
        let previous = self.proofs();
        let live = || {
            !*self.stop.borrow()
                && !whole_journal_restore_blocks(root.canonical_path())
                && root.revalidate_canonical_binding().is_ok()
                && load_committed_identity_bound(&root)
                    .is_ok_and(|current| current.instance_id() == jid)
        };
        if !live() {
            return Err(());
        }
        let service = if let Some(service) = previous.as_ref() {
            if !service.matches(&root, jid) {
                return Err(());
            }
            *step = "device key record";
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| ())?
                .as_secs();
            service
                .files
                .with_lock(|s| publication::inspect_legacy(s, &service.view, now, |_| ()))
                .map_err(|_| ())?
                .map_err(|_| ())?;
            service.clone()
        } else {
            *step = "journal or link folder owner, permissions or identity";
            let files = HomeFiles::open(root.canonical_path(), id).map_err(|_| ())?;
            let view =
                crate::door::removal::recover(&files, &usage, &live, step).map_err(|_| ())?;
            *step = "journal unchanged during startup";
            if !live() {
                return Err(());
            }
            crate::door::removal::service(files, view)
        };
        *step = "door still starting";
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

    #[cfg(test)]
    pub(in crate::door) fn enable_managed(&self) {
        self.managed_enabled
            .store(true, std::sync::atomic::Ordering::Release);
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
        // A previous waiter may have been dropped with the join handles.
        // Each task retains its stop receiver through scope.finish().
        self.stop.closed().await;
        let live = self.live();
        live.stop_and_drain().await;
        // Committed removal can outlive its cancelling stream. It holds
        // installation shared through cleanup, outside the retired cid.
        let installation = self.installation.clone();
        if installation.try_write().is_err() {
            let _ = tokio::task::spawn_blocking(move || {
                drop(installation.write().unwrap_or_else(|p| p.into_inner()));
            })
            .await;
        }
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.stopped && Arc::ptr_eq(&state.live, &live) {
            state.drained = true;
        }
    }

    pub(in crate::door) fn needs_drain(&self) -> bool {
        *self.stop.borrow()
    }

    pub(in crate::door) async fn drain_for_rebind(&self) -> bool {
        tokio::time::timeout(crate::CONVEY_RUNTIME_SHUTDOWN_TIMEOUT, self.stop_and_join())
            .await
            .is_ok()
            && self.resume().is_ok()
    }

    pub(in crate::door) fn release(&self) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.drained && state.owner.take().is_some() {
            state.proofs = None;
            state.live = Default::default();
            drop(state.live.stop());
        }
    }

    pub(in crate::door) fn resume(&self) -> Result<(), String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "paired door is unavailable")?;
        if !state.drained || !state.tasks.is_empty() {
            return Err("paired door has not drained".into());
        }
        if self.managed() {
            state.proofs = None;
        }
        state.pairing = None;
        let owner = state.owner.clone().ok_or("paired door has stopped")?;
        state.live = Arc::new(crate::door::Registry::owned_by(owner));
        state.drained = false;
        state.stopped = false;
        self.stop.send_replace(false);
        Ok(())
    }
}
