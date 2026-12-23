// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An 08 registration owns its inner TLS tunnel. No anonymous-port fallback.

use super::*;
use crate::relay_admission::DoorAvailability;
use solstone_core_sol_link::generations::publication::admission::pairing::{
    PairWindow, Registration,
};
use solstone_core_spl::{
    LinkServiceTokenRead, RelayPairKey, ServiceToken, attach_pair_window_tunnel,
    load_link_service_token, register_pair_window,
    relay_access::{ServicePostureVersion, while_service_posture_current},
};
use spl_core::{
    pairing::Secret,
    pairlink::{
        DEFAULT_RELAY_ORIGIN as ORIGIN,
        v2::{Fragment, RelayBundle, Route, encode},
    },
};
use tokio::time::Instant;
use zeroize::Zeroizing;

pub(super) struct Grant {
    config: Arc<DoorConnectionConfig>,
    door: DoorAvailability,
    epoch: u64,
    posture: ServicePostureVersion,
    access: Arc<RelayBundle>,
}

impl Grant {
    fn fresh(&self) -> bool {
        self.config.dual.proofs.as_ref().is_some_and(|s| {
            self.access
                .wire(ORIGIN, s.view.journal_id(), unix_seconds() as u64)
                .is_some()
        })
    }

    // Order as for legacy relay issuance. Never wait on either lock while
    // holding authorization. Recheck expiry through the last write guard.
    pub(super) fn decide<T>(&self, run: impl FnOnce(&dyn Fn() -> bool) -> Option<T>) -> Option<T> {
        solstone_core_spl::relay_access::try_while_service_posture_current(
            &self.config.journal_root,
            &self.posture,
            || {
                self.config
                    .relay_admissions
                    .try_while_current(self.door, self.epoch, || run(&|| self.fresh()))
            },
        )??
    }

    fn live(&self) -> bool {
        let c = &self.config;
        c.relay_admissions.is_current(self.door)
            && c.relay_admissions.service_epoch() == self.epoch
            && c.dual
                .population
                .upgrade()
                .is_some_and(|p| c.dual.current(&p))
            && self.fresh()
    }

    fn current(&self) -> bool {
        self.live()
            && while_service_posture_current(&self.config.journal_root, &self.posture, || {
                self.live()
            }) == Some(true)
    }

    fn token(&self) -> Option<ServiceToken> {
        let root = &self.config.journal_root;
        while_service_posture_current(root, &self.posture, || {
            if !self.live() || solstone_core_spl::relay_url(root) != ORIGIN {
                return None;
            }
            let LinkServiceTokenRead::Present(token) = load_link_service_token(root) else {
                return None;
            };
            Some(ServiceToken::new(token.as_str().to_owned()))
        })?
    }

    async fn read<T: Send + 'static>(
        self: &Arc<Self>,
        scope: &mut recovery::Scope,
        read: impl FnOnce(&Self) -> Option<T> + Send + 'static,
    ) -> Option<T> {
        let grant = self.clone();
        let (send, recv) = oneshot::channel();
        scope.workers.spawn_blocking(move || {
            let _ = send.send(read(&grant));
        });
        recv.await.ok()?
    }
    pub(super) async fn verify(self: &Arc<Self>, scope: &mut recovery::Scope) -> bool {
        self.read(scope, |g| g.current().then_some(()))
            .await
            .is_some()
    }
}

// A failed or cancelled invitation cannot leave its registration running.
// A newer window may already own the slot by the time this future drops.
struct Opening<'a>(&'a Service, Option<Arc<PairWindow>>);

impl Drop for Opening<'_> {
    fn drop(&mut self) {
        if let Some(window) = self.1.take() {
            self.0.direct.close_if_current(&window);
        }
    }
}

use solstone_core_spl::relay_access::CurrentRelayAccess;

// Keep the network waits separate from the registration lifecycle. Tests
// can suspend each one without replacing the admission or retry logic.
pub(in crate::door) trait Relay: Send + Sync + 'static {
    type Registered: Send;
    type Offer: Send;
    type Tunnel: AsyncRead + AsyncWrite + Unpin + Send + 'static;
    fn access(
        &self,
        config: &DoorConnectionConfig,
    ) -> impl Future<Output = Option<CurrentRelayAccess>> + Send;
    fn register(
        &self,
        token: &ServiceToken,
        id: [u8; 16],
        deadline: Instant,
    ) -> impl Future<Output = Option<Self::Registered>> + Send;
    fn offer(
        &self,
        registration: &mut Self::Registered,
    ) -> impl Future<Output = Option<Self::Offer>> + Send;
    fn attach(
        &self,
        token: &ServiceToken,
        id: [u8; 16],
        offer: Self::Offer,
    ) -> impl Future<Output = Option<Self::Tunnel>> + Send;
}

struct Hosted;
impl Relay for Hosted {
    type Registered = solstone_core_spl::PairWindowRegistration;
    type Offer = solstone_core_spl::PairWindowOffer;
    type Tunnel = solstone_core_spl::PairWindowTunnel;

    async fn access(&self, config: &DoorConnectionConfig) -> Option<CurrentRelayAccess> {
        config
            .relay_admissions
            .access
            .acquire_hosted(&config.journal_root, unix_seconds())
            .await
            .ok()
    }

    async fn register(
        &self,
        token: &ServiceToken,
        id: [u8; 16],
        _deadline: Instant,
    ) -> Option<Self::Registered> {
        register_pair_window(ORIGIN, token, &RelayPairKey::from_window(id))
            .await
            .ok()
    }

    async fn offer(&self, registration: &mut Self::Registered) -> Option<Self::Offer> {
        registration.next_offer().await.ok()
    }

    async fn attach(
        &self,
        token: &ServiceToken,
        id: [u8; 16],
        offer: Self::Offer,
    ) -> Option<Self::Tunnel> {
        attach_pair_window_tunnel(
            ORIGIN,
            &offer.tunnel_id,
            token,
            &RelayPairKey::from_window(id),
        )
        .await
        .ok()
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
impl DoorLifecycle {
    // Only merge into an account-checked socket or pipe. The application
    // supplies the identity it showed, never an address or a port.
    pub(crate) fn local_invitation_routes(self: &Arc<Self>) -> Router {
        use axum::{
            extract::DefaultBodyLimit,
            http::{StatusCode, header},
            response::IntoResponse,
            routing::post,
        };
        let door = self.clone();
        Router::new().route(
            "/app/network/spl-local",
            post(move |expected: String| async move {
                let Some(result) = door.local_invitation(&expected).await else {
                    return StatusCode::SERVICE_UNAVAILABLE.into_response();
                };
                let Ok((jid, fragment)) = result else {
                    return StatusCode::CONFLICT.into_response();
                };
                (
                    [(header::CACHE_CONTROL, "no-store")],
                    axum::Json(serde_json::json!({
                        "jid":jid, "fragment":fragment.expose()
                    })),
                )
                    .into_response()
            })
            .layer(DefaultBodyLimit::max(64)),
        )
    }

    async fn local_invitation(&self, expected: &str) -> Option<Result<(String, Fragment), ()>> {
        let _serial = self.rebinding.lock().await;
        let config = self.loopback_carriers.connection.lock().ok()?.upgrade()?;
        let service = config.dual.proofs.as_ref()?;
        let addr = self.bound_addr()?;
        let available = config.relay_admissions.door_availability()?;
        let _target = config.dual.target.begin().ok()?;
        let jid = config
            .server_identity
            .lock()
            .ok()?
            .identity
            .instance_id()
            .to_owned();
        let root = io::JournalRoot::open(&config.journal_root).ok()?;
        if addr.port() != available.port()
            || !(addr.ip().is_loopback() || addr.ip().is_unspecified())
            || !config.relay_admissions.is_current(available)
            || !config.dual.current(&self.loopback_carriers)
            || !service.matches(&root, &jid)
        {
            return None;
        }
        if jid != expected {
            return Some(Err(()));
        }
        let mut id = [0; 16];
        getrandom::fill(&mut id).ok()?;
        let mut secret = Zeroizing::new([0; 32]);
        getrandom::fill(&mut *secret).ok()?;
        let fragment = encode(
            &Route::Direct {
                addresses: vec![Ipv4Addr::LOCALHOST],
                port: addr.port(),
            },
            id,
            &secret,
        )?;
        service.open_direct(id, Secret::new(*secret))?;
        Some(Ok((jid, fragment)))
    }
}

impl DoorLifecycle {
    pub(crate) fn invitation_identity_matches(&self, jid: &str) -> bool {
        let Ok(root) = io::JournalRoot::open(self.journal_root()) else {
            return false;
        };
        self.loopback_carriers
            .proofs()
            .is_some_and(|service| service.matches(&root, jid))
    }

    pub(crate) fn invitation_status(&self, id: &str, close: bool) -> Option<(u64, Option<String>)> {
        self.loopback_carriers.proofs()?.direct.inspect(id, close)
    }

    pub(crate) async fn invitation(&self, direct: Option<Vec<Ipv4Addr>>) -> Option<Fragment> {
        self.invitation_using(direct, Hosted).await
    }

    pub(in crate::door) async fn invitation_using(
        &self,
        direct: Option<Vec<Ipv4Addr>>,
        relay: impl Relay,
    ) -> Option<Fragment> {
        let population = &self.loopback_carriers;
        let config = population.connection.lock().ok()?.upgrade()?;
        let service = config.dual.proofs.clone()?;
        let available = config.relay_admissions.door_availability()?;
        let epoch = config.relay_admissions.service_epoch();
        let addr = self.bound_addr()?;
        let current = || {
            self.bound_addr() == Some(addr)
                && available.port() == addr.port()
                && config.relay_admissions.is_current(available)
                && config.dual.current(population)
        };
        if !current() {
            return None;
        }
        let mut id = [0; 16];
        getrandom::fill(&mut id).ok()?;
        let mut secret = Zeroizing::new([0; 32]);
        getrandom::fill(&mut *secret).ok()?;
        if let Some(addresses) = direct {
            if addr.ip().is_loopback() || !self.listening_on_network()? {
                return None;
            }
            let fragment = encode(
                &Route::Direct {
                    addresses,
                    port: addr.port(),
                },
                id,
                &secret,
            )?;
            let _serial = self.rebinding.lock().await;
            if !current() {
                return None;
            }
            service.open_direct(id, Secret::new(*secret))?;
            return Some(fragment);
        }
        let window = Arc::new(PairWindow::hosted(&service.view, id, Secret::new(*secret)));
        let fragment = encode(&Route::Relay(ORIGIN.to_owned()), id, &secret)?;
        drop(secret);
        let mut closed = service.install_window(id, window.clone())?;
        let mut opening = Opening(&service, Some(window.clone()));
        let access = tokio::select! {
            _ = closed.changed()=>return None,
            result=relay.access(&config)=> result?,
        };
        let snapshot = access.snapshot;
        let device_token = Zeroizing::new(snapshot.device_token);
        let expires = time::OffsetDateTime::parse(
            &snapshot.expires_at,
            &time::format_description::well_known::Rfc3339,
        )
        .ok()?
        .unix_timestamp()
        .try_into()
        .ok()?;
        if snapshot.relay_origin != ORIGIN || snapshot.protocol_version != 2 || !current() {
            return None;
        }
        let bundle = RelayBundle::new(
            ORIGIN,
            service.view.journal_id(),
            &device_token,
            expires,
            unix_seconds().try_into().ok()?,
        )?;
        drop(device_token);
        let grant = Arc::new(Grant {
            config: config.clone(),
            door: available,
            epoch,
            posture: access.posture,
            access: Arc::new(bundle),
        });
        let (ready, wait) = oneshot::channel();
        let until = window.deadline();
        let task_window = window.clone();
        let task_grant = grant.clone();
        let owner = Arc::downgrade(&service);
        population.spawn(move |scope| {
            Box::pin(async move {
                tokio::select! {
                    _ = closed.changed() => {},
                    _ = tokio::time::sleep_until(until)=>{},
                    // Lend the relay, so the window is closed before the relay is dropped.
                    _ = registrations(scope, task_grant, task_window.clone(), ready, &relay)=>{
                        if task_window.outcome().is_none() && let Some(service) = owner.upgrade() {
                            service.direct.close_if_current(&task_window);
                        }
                    },
                }
            })
        });
        wait.await.ok()?;
        let fragment = (current()
            && grant.live()
            && Instant::now() < until
            && service
                .direct
                .current()
                .is_some_and(|w| Arc::ptr_eq(&w, &window)))
        .then_some(fragment)?;
        opening.1 = None;
        Some(fragment)
    }
}

impl crate::ConveyServeHandle {
    /// Open a direct invitation from the local control surface.
    pub async fn open_network_invitation(&self, addresses: Vec<Ipv4Addr>) -> Option<Fragment> {
        self.door.invitation(Some(addresses)).await
    }

    pub async fn open_hosted_invitation(&self) -> Option<Fragment> {
        self.door.invitation(None).await
    }

    pub fn close_invitation(&self) {
        if let Some(service) = self.door.loopback_carriers.proofs() {
            service.direct.close();
        }
    }
}

async fn registrations(
    scope: &mut recovery::Scope,
    grant: Arc<Grant>,
    window: Arc<PairWindow>,
    ready: oneshot::Sender<()>,
    relay: &impl Relay,
) {
    let mut first = Some(ready);
    while grant.live() {
        // The window grants another registration only after an uncommitted
        // bridge or a definite failed write. Uncertainty closes the window.
        let Some(lease) = window.register(grant.access.clone()) else {
            return;
        };
        let Some((id, deadline)) = lease.rendezvous() else {
            return;
        };
        let Some(token) = grant.read(scope, Grant::token).await else {
            return;
        };
        if lease.rendezvous().is_none() {
            return;
        }
        let response = relay.register(&token, id, deadline).await;
        drop(token);
        if let Some(mut registration) = response {
            if !grant.verify(scope).await || lease.rendezvous().is_none() {
                return;
            }
            if let Some(signal) = first.take()
                && signal.send(()).is_err()
            {
                return;
            }
            if let Some(offer) = relay.offer(&mut registration).await {
                let Some(token) = grant.read(scope, Grant::token).await else {
                    return;
                };
                if lease.rendezvous().is_none() {
                    return;
                }
                let tunnel = relay.attach(&token, id, offer).await;
                drop(token);
                if let Some(tunnel) = tunnel {
                    let _ = bridge(scope, grant.clone(), window.clone(), lease, tunnel).await;
                }
            }
        } else if first.is_some() {
            return;
        }
        while scope.workers.try_join_next().is_some() {}
        // Bounded delay, never a persistent lockout.
        sleep(Duration::from_millis(250)).await;
    }
}

async fn bridge<S: AsyncRead + AsyncWrite + Send + Unpin + 'static>(
    scope: &mut recovery::Scope,
    grant: Arc<Grant>,
    window: Arc<PairWindow>,
    lease: Registration,
    tunnel: S,
) -> Option<()> {
    let config = grant.config.clone();
    let accepted = Instant::now();
    let slot = preauth::reserve(
        SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        accepted,
        config.handshake_timeout,
    )?
    .enter()
    .await?;
    #[cfg(test)]
    slot.assert_shared_loopback();
    if !tokio::time::timeout_at(slot.end, grant.verify(scope))
        .await
        .ok()?
        || lease.rendezvous().is_none()
    {
        return None;
    }
    let spl_home::SelectedTls::Pair(leg) = config
        .dual
        .transport
        .select_at(
            tunnel,
            || async { None },
            accepted,
            config.handshake_timeout,
        )
        .await
        .ok()?
    else {
        return None;
    };
    let claim = lease.claim(leg)?;
    direct::exchange(config, &slot, scope, window, claim, Some(grant)).await
}
