// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One final decision under restore exclusion, authorization then generation
//! locks. Only an attached journal can admit SPL/2 traffic.

use super::*;
use solstone_core_journal_io as io;
use solstone_core_sol_link::generations::{
    AdmissionLedger, Cid, HomeFiles,
    carriers::{Drain, Lease},
    publication::{
        self, ProofView,
        admission::{AdmissionGuard, Candidate, Committed, PairProjection, Status},
    },
};
use spl_home::{Admission, ProofKind, ProofRefusal as Refusal};
use tokio::sync::oneshot;

mod direct;
pub(super) mod hosted;
pub(super) mod migration;
pub(super) use direct::pair;

pub(super) struct Service {
    pub(super) direct: direct::Windows,
    pub(super) migration: migration::Switch,
    pub(super) files: HomeFiles,
    pub(super) view: ProofView,
    pub(super) stopped: AtomicBool,
    #[cfg(test)]
    pub(super) locking: tokio::sync::Notify,
    #[cfg(test)]
    pub(super) lose_registration: AtomicBool,
    #[cfg(test)]
    pub(super) interrupt_pair: std::sync::atomic::AtomicU8,
    #[cfg(test)]
    pub(super) registered: tokio::sync::Notify,
    #[cfg(test)]
    pub(super) draining: tokio::sync::Notify,
    pub(super) choice_drain_limit: Duration,
    #[cfg(test)]
    pub(super) hold_legacy: Mutex<Option<Hold>>,
    #[cfg(test)]
    pub(super) hold_move: Mutex<Option<Hold>>,
}

#[cfg(test)]
type Hold = (oneshot::Sender<()>, std::sync::mpsc::Receiver<()>);

impl Service {
    pub(super) fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        self.direct.close();
    }

    pub(super) fn matches(&self, root: &io::JournalRoot, jid: &str) -> bool {
        !self.stopped.load(Ordering::Acquire)
            && solstone_core_sol_link::committed::load_committed_identity_bound(root)
                .is_ok_and(|current| current.instance_id() == jid)
            && self.files.owns_journal(root)
    }
}

struct Locked<'a> {
    config: &'a DoorConnectionConfig,
    service: &'a Service,
    ledger: AdmissionLedger<'a>,
}

impl<'a> Locked<'a> {
    fn acquire(config: &'a DoorConnectionConfig) -> Option<Self> {
        let service = config.dual.proofs.as_deref()?;
        let target = config.dual.target.begin().ok()?;
        if io::read_only_locks_enabled() || service.stopped.load(Ordering::Acquire) {
            return None;
        }
        #[cfg(test)]
        service.locking.notify_one();
        let ledger = service.files.admission_ledger(target).ok()?;
        let guard = Self {
            config,
            service,
            ledger,
        };
        guard.current().then_some(guard)
    }

    fn current(&self) -> bool {
        !self.service.stopped.load(Ordering::Acquire) && self.ledger.current()
    }

    fn authorize(&self, cid: Cid) -> Result<(), Refusal> {
        if !self.current() {
            return Err(Refusal::Unavailable);
        }
        match self.ledger.permits(cid) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Refusal::Unknown),
            Err(_) => Err(Refusal::Unavailable),
        }
    }

    fn authorizes_legacy(&self, cid: Cid) -> bool {
        self.current() && self.ledger.permits_legacy(cid).is_ok_and(|ok| ok)
    }
}

fn text(cid: Cid) -> Result<LinkedDeviceCid, Refusal> {
    use std::fmt::Write;
    let mut s = String::from("sha256:");
    for b in cid {
        write!(s, "{b:02x}").map_err(|_| Refusal::Unavailable)?;
    }
    LinkedDeviceCid::try_from(s.as_str()).map_err(|_| Refusal::Unavailable)
}

#[derive(Default)]
struct Effects {
    prior: Option<Drain>,
    predecessor: Option<(Cid, Drain)>,
    signer: Option<spl_home::JournalSigner>,
    registered: Option<(Lease, LinkedDeviceCid)>,
    moved: Option<LinkedDeviceCid>,
}

struct Policy<'a> {
    guard: Locked<'a>,
    effects: &'a mut Effects,
    active: &'a dyn Fn() -> bool,
}

impl AdmissionGuard for Policy<'_> {
    fn still_current(&self) -> bool {
        self.guard.current() && (self.active)()
    }

    fn authorize(&mut self, c: Candidate) -> Result<(), Refusal> {
        if c.kind == ProofKind::Move && c.status != Status::Active {
            return Err(Refusal::Unavailable);
        }
        if c.predecessor.is_some() {
            self.guard
                .ledger
                .check_successor(c)
                .map_err(|_| Refusal::Unavailable)?;
        } else {
            if c.status == Status::Moving {
                return Err(Refusal::Unavailable);
            }
            self.guard.authorize(c.identity.cid)?;
        }
        if c.kind == ProofKind::Move {
            self.effects.signer = Some(
                self.guard
                    .ledger
                    .move_signer()
                    .map_err(|_| Refusal::Unavailable)?,
            );
        }
        Ok(())
    }

    fn pairing(&mut self, pair: PairProjection<'_>) -> Result<(), Refusal> {
        if !self.still_current() {
            return Err(Refusal::Unavailable);
        }
        #[cfg(test)]
        let interrupt = if pair.committed() {
            self.guard.service.interrupt_pair.swap(0, Ordering::AcqRel)
        } else {
            0
        };
        #[cfg(test)]
        if interrupt == 1 {
            return Err(Refusal::Unavailable);
        }
        self.guard
            .ledger
            .pairing(pair)
            .map_err(|_| Refusal::Unavailable)?;
        #[cfg(test)]
        if interrupt == 2 {
            return Err(Refusal::Unavailable);
        }
        Ok(())
    }

    fn fence(&mut self, c: Candidate) {
        let live = &self.guard.config.dual.live;
        self.effects.prior = Some(live.enforce(c.identity.cid));
        if let Some(parent) = c.predecessor {
            self.effects.predecessor = Some((parent.cid, live.predecessor(parent.id)));
        }
    }

    fn retries_projection(&self) -> bool {
        true
    }

    fn register(&mut self, decision: &Committed) -> Result<oneshot::Receiver<()>, Refusal> {
        let c = decision.candidate;
        // Repeat even on an active retry after a lost acknowledgement.
        self.fence(c);
        let cid = text(c.identity.cid)?;
        #[cfg(test)]
        if self
            .guard
            .service
            .lose_registration
            .swap(false, Ordering::AcqRel)
        {
            return Err(Refusal::Unavailable);
        }
        if c.predecessor.is_some()
            && self
                .guard
                .ledger
                .project_successor(decision)
                .map_err(|_| Refusal::Unavailable)?
        {
            self.effects.moved = Some(text(c.identity.cid)?);
        }
        self.guard.authorize(c.identity.cid)?;
        if !self.still_current() {
            return Err(Refusal::Unavailable);
        }
        let (lease, cancel) = self
            .guard
            .config
            .dual
            .live
            .generation(c.identity)
            .ok_or(Refusal::Unavailable)?;
        self.effects.registered = Some((lease, cid));
        #[cfg(test)]
        self.guard.service.registered.notify_one();
        Ok(cancel)
    }
}

pub(super) struct Ready {
    pub(super) basis: AccessBasis,
    pub(super) connection: spl_home::HomeConnection,
    pub(super) driver: Pin<Box<dyn Future<Output = ()> + Send>>,
    pub(super) lease: Lease,
    pub(super) migration: Option<(Cid, spl_home::MigrationSource)>,
}

// A cancelled leg drops the receiver. Retain the pre-auth permit and
// join the worker even then, so replacement cannot race a late write.
async fn blocking<T: Send + 'static>(
    scope: &mut recovery::Scope,
    slot: &Arc<preauth::Slot>,
    run: impl FnOnce(&dyn Fn() -> bool) -> Option<T> + Send + 'static,
) -> Option<T> {
    blocking_until(scope, slot, slot.end, run).await
}

async fn blocking_until<T: Send + 'static>(
    scope: &mut recovery::Scope,
    slot: &Arc<preauth::Slot>,
    end: tokio::time::Instant,
    run: impl FnOnce(&dyn Fn() -> bool) -> Option<T> + Send + 'static,
) -> Option<T> {
    let (send, recv) = oneshot::channel();
    let held = slot.clone();
    let stopping = scope.stopping.clone();
    let stopped = move || stopping.as_ref().is_some_and(|s| *s.borrow());
    let retiring = stopped.clone();
    scope.workers.spawn_blocking(move || {
        let active = || !send.is_closed() && !retiring() && tokio::time::Instant::now() < end;
        if active() {
            let result = run(&active);
            let _ = send.send(result);
        }
        drop(held);
    });
    let result = tokio::time::timeout_at(end, recv).await.ok()?.ok()?;
    if stopped() || tokio::time::Instant::now() >= end {
        return None;
    }
    result
}

pub(super) async fn legacy(
    config: Arc<DoorConnectionConfig>,
    slot: &Arc<preauth::Slot>,
    scope: &mut recovery::Scope,
    digest: Option<Cid>,
    stop: spl_home::LegacyStop,
) -> Option<Lease> {
    if config.dual.proofs.is_none() {
        return config.dual.live.legacy(digest, stop);
    }
    blocking(scope, slot, move |active| {
        let guard = Locked::acquire(&config)?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs();
        let service = guard.service;
        service
            .files
            .with_lock(|store| {
                publication::inspect_legacy(store, &service.view, now, |home| {
                    if let Some(cid) = digest
                        && (!home.permits_legacy(cid) || !guard.authorizes_legacy(cid))
                    {
                        return None;
                    }
                    #[cfg(test)]
                    if let Some((notify, release)) = service.hold_legacy.lock().unwrap().take() {
                        notify.send(()).unwrap();
                        release.recv_timeout(Duration::from_secs(10)).unwrap();
                    }
                    if !guard.current() || !active() {
                        return None;
                    }
                    config.dual.live.legacy(digest, stop)
                })
            })
            .ok()?
            .ok()?
    })
    .await
}

pub(super) async fn proof<S: AsyncRead + AsyncWrite + Unpin + Send + 'static>(
    config: Arc<DoorConnectionConfig>,
    slot: &Arc<preauth::Slot>,
    scope: &mut recovery::Scope,
    peer: Option<SocketAddr>,
    leg: spl_home::AuthLeg<S>,
) -> Option<Ready> {
    let limits = MuxLimits {
        max_concurrent_streams: MAX_CONCURRENT_STREAMS,
        decoder_buffer_bytes: DEFAULT_DECODER_BUFFER_BYTES,
    };
    let Some(service) = config.dual.proofs.clone() else {
        let reply = leg
            .decide(spl_home::Lookup::Unavailable, limits, |_, _| {
                Err(Refusal::Unavailable)
            })
            .ok()?;
        let _ = reply.finish(slot.end).await;
        return None;
    };
    let admission = config.clone();
    let (reply, effects) = blocking(scope, slot, move |active| {
        let mut effects = Effects::default();
        let reply = service
            .files
            .decide(&service.view, leg, limits, || {
                Some(Policy {
                    guard: Locked::acquire(&admission)?,
                    effects: &mut effects,
                    active,
                })
            })
            .ok()?;
        // No admission or ledger lock crosses notice I/O. An ordinary
        // reconnect has no new projection and cannot repeat the event.
        if let Some(cid) = effects.moved.take()
            && let Ok(_target) = admission.dual.target.begin()
            && let Ok(root) = io::JournalRoot::open(&admission.journal_root)
            && service.files.owns_journal(&root)
        {
            crate::network::emit_move(&admission.journal_root, cid.as_str());
        }
        Some((reply, effects))
    })
    .await?;
    if let Some(prior) = effects.prior {
        tokio::time::timeout_at(slot.end, prior.wait()).await.ok()?;
    }
    if let Some((cid, drain)) = effects.predecessor {
        tokio::time::timeout_at(slot.end, drain.wait()).await.ok()?;
        let end = slot.end.into_std();
        let old = config.clone();
        blocking(scope, slot, move |_| {
            old.dual.live.wait_writers(cid, end).then_some(())
        })
        .await?;
    }
    let admitted = reply.finish(slot.end).await.ok()?;
    let (lease, cid) = effects.registered?;
    let (connection, driver) = match admitted {
        Admission::Closed => return None,
        Admission::Traffic {
            connection, driver, ..
        } => (connection, driver),
        Admission::Move(leg) => {
            let work = scope.lease.insert(lease).work();
            let exchange = leg.receive(&effects.signer?, slot.end).await.ok()?;
            let issuing = work.clone();
            let (exchange, receipt) = blocking(scope, slot, move |active| {
                let _writer = issuing.writer()?;
                let guard = Locked::acquire(&config)?;
                let service = guard.service;
                let receipt = guard
                    .ledger
                    .move_receipt(&service.view, &exchange, &|| {
                        active() && issuing.live() && !service.stopped.load(Ordering::Acquire)
                    })
                    .ok()?;
                drop(guard);
                #[cfg(test)]
                if let Some((notify, release)) = service.hold_move.lock().unwrap().take() {
                    notify.send(()).ok()?;
                    release.recv_timeout(Duration::from_secs(10)).ok()?;
                }
                (active() && issuing.live() && !service.stopped.load(Ordering::Acquire))
                    .then_some((exchange, receipt))
            })
            .await?;
            if work.live() {
                let _ = exchange.respond(&receipt).await;
            }
            return None;
        }
    };
    let basis = AccessBasis::LinkedDevice {
        cid,
        carrier: carrier_from_peer(peer),
        leaf_spki: Vec::new(),
    };
    Some(Ready {
        basis,
        connection,
        driver,
        lease,
        migration: None,
    })
}

use solstone_core_sol_link::{
    device_migration::{
        MigrationError, MigrationIssuanceContext, MigrationReasonCode, RekeyAccess, RekeyOutcome,
        rekey_checked,
    },
    generations::carriers::Work,
};

// Explicit on every stream. Missing context is never upgrade authority.
#[derive(Clone)]
pub(crate) struct RekeyContext(Option<(Arc<DoorConnectionConfig>, Work)>);

impl RekeyContext {
    pub(super) fn new(config: &Arc<DoorConnectionConfig>, work: &Work) -> Self {
        Self(Some((config.clone(), work.clone())))
    }

    #[cfg(test)]
    pub(crate) fn uninstalled() -> Self {
        Self(None)
    }

    pub(crate) fn run(
        &self,
        root: &std::path::Path,
        cid: &str,
        leaf: &[u8],
        body: &[u8],
        issuance: &MigrationIssuanceContext,
    ) -> Result<RekeyOutcome, MigrationError> {
        let Some((config, work)) = &self.0 else {
            return solstone_core_sol_link::device_migration::rekey(
                root, cid, leaf, body, issuance,
            );
        };
        let off = MigrationError {
            reason: MigrationReasonCode::MigrationStateUnavailable,
        };
        let population = config.dual.population.upgrade().ok_or(off)?;
        let _stable = population.installation.try_read().map_err(|_| off)?;
        if !config.dual.current(&population) || !work.live() {
            return Err(off);
        }
        let Some(service) = config.dual.proofs.as_ref() else {
            return solstone_core_sol_link::device_migration::rekey(
                root, cid, leaf, body, issuance,
            );
        };
        let _writer = work.writer().ok_or(off)?;
        let target = config.dual.target.begin().map_err(|_| off)?;
        let active = || work.live() && !service.stopped.load(Ordering::Acquire);
        let access = RekeyAccess {
            files: &service.files,
            view: &service.view,
            target: &target,
            active: &active,
        };
        rekey_checked(root, cid, leaf, body, issuance, &access)
    }
}

impl RekeyContext {
    pub(crate) async fn choose(
        &self,
        root: &std::path::Path,
        cid: &str,
        keyed: bool,
        body: &[u8],
    ) -> Result<solstone_core_sol_link::device_migration::DecisionResponse, MigrationError> {
        use solstone_core_sol_link::device_migration::ChoiceAccess;
        let Some((config, work)) = &self.0 else {
            return crate::device_migration::decide_and_resume(root, cid, body);
        };
        let root = root.to_owned();
        let cid = cid.to_owned();
        let body = body.to_vec();
        let (config_for_choice, work) = (config.clone(), work.clone());
        let off = MigrationError {
            reason: MigrationReasonCode::MigrationStateUnavailable,
        };
        let (decision, drain) = tokio::task::spawn_blocking(move || {
            let config = &config_for_choice;
            let population = config.dual.population.upgrade().ok_or(off)?;
            let _stable = population.installation.try_read().map_err(|_| off)?;
            if !config.dual.current(&population) || !work.live() {
                return Err(off);
            }
            let Some(service) = config.dual.proofs.as_ref() else {
                return Ok::<_, MigrationError>((
                    crate::device_migration::decide_and_resume(&root, &cid, &body),
                    None,
                ));
            };
            let _writer = work.writer().ok_or(off)?;
            let target = config.dual.target.begin().map_err(|_| off)?;
            let active = || work.live() && !service.stopped.load(Ordering::Acquire);
            let access = ChoiceAccess {
                link: RekeyAccess {
                    files: &service.files,
                    view: &service.view,
                    target: &target,
                    active: &active,
                },
                keyed,
                live: &config.dual.live,
                drain: Default::default(),
            };
            let result = crate::device_migration::decide_linked(&root, &cid, &body, Some(&access));
            Ok((result, access.drain.into_inner()))
        })
        .await
        .map_err(|_| off)??;
        if let Some(drain) = drain {
            let service = config.dual.proofs.as_ref().expect("attached service");
            #[cfg(test)]
            service.draining.notify_one();
            // Cancellation and the stored decision survive a slow worker.
            // A retry joins the same retirement after the worker exits.
            tokio::time::timeout(service.choice_drain_limit, drain.wait())
                .await
                .map_err(|_| MigrationError {
                    reason: MigrationReasonCode::MigrationStateUnavailable,
                })?;
        }
        decision
    }
}
